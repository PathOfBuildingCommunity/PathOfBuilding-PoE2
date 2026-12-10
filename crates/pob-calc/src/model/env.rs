//! The calculation environment (`env`) built by `calcs.initEnv`.

use std::cell::{Cell, Ref, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use pob_core::Table;
use pob_modparser::RadiusFunc;
use pob_tree::{NodeId, PassiveSpec, SpecNode};

use super::actor::ActorRef;
use super::build::{CalcBuild, GemRef, GrantedSkill, RuneChoice};
use super::effect::EffectRef;
use super::item::ItemRef;
use super::skill::SkillRef;
use crate::calcs::CachedSkillData;
use crate::mod_store::{ModRef, StoreRef, Tabulated};

pub type TriggerSourceCache = Rc<RefCell<BTreeMap<String, CachedSkillData>>>;

/// `CalcEnvMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    Main,
    Calcs,
    Calculator,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Main => "MAIN",
            Mode::Calcs => "CALCS",
            Mode::Calculator => "CALCULATOR",
        }
    }

    pub fn is_calcs(self) -> bool {
        self == Mode::Calcs
    }
}

/// `CalcOverride`: transient changes evaluated without touching the build.
#[derive(Clone, Default)]
pub struct Override {
    pub spec: Option<Rc<RefCell<PassiveSpec>>>,
    pub add_nodes: Vec<Rc<SpecNode>>,
    /// Node ids to remove (`removeNodes`, keyed by node or by id in the Lua).
    pub remove_nodes: BTreeSet<NodeId>,
    pub has_node_changes: bool,
    pub rep_slot_name: Option<String>,
    pub rep_item: Option<ItemRef>,
    pub rep_rune: Option<RuneChoice>,
    pub toggle_flask: Option<ItemRef>,
    pub toggle_charm: Option<ItemRef>,
    pub conditions: Vec<String>,
    /// `override.extraJewelFuncs`; `Some` once tabulated, even when empty.
    pub extra_jewel_funcs: Option<StoreRef>,
    pub weapon_set: Option<u8>,
    pub main_socket_group: Option<usize>,
    pub skip_weapon_set_contexts: bool,
}

/// `accelerate` flags: parts of a reused environment that are kept.
#[derive(Clone, Copy, Debug, Default)]
pub struct Accelerate {
    pub node_alloc: bool,
    pub requirements_items: bool,
    pub requirements_gems: bool,
    pub skills: bool,
    pub everything: bool,
}

/// `specEnv`: cached databases and an environment to reuse.
#[derive(Default)]
pub struct SpecEnv {
    pub cached_player_db: Option<StoreRef>,
    pub cached_enemy_db: Option<StoreRef>,
    pub cached_minion_db: Option<StoreRef>,
    pub env: Option<Env>,
    pub accelerate: Accelerate,
    /// `specEnv.triggerSourceCache`, shared with the full DPS environments.
    pub trigger_source_cache: Option<TriggerSourceCache>,
}

/// The result of `calcs.initEnv`: the environment and the cached databases.
pub struct InitEnv {
    pub env: Env,
    pub cached_player_db: Option<StoreRef>,
    pub cached_enemy_db: Option<StoreRef>,
    pub cached_minion_db: Option<StoreRef>,
}

/// An entry of `env.requirementsTable`.
#[derive(Clone, Debug, Default)]
pub struct Requirement {
    /// `"Item"`, `"Gem"` or `"Support Gems"`.
    pub source: String,
    pub source_item: Option<ItemRef>,
    pub source_slot: Option<String>,
    pub source_gem: Option<GemRef>,
    pub str_req: Option<f64>,
    pub dex_req: Option<f64>,
    pub int_req: Option<f64>,
}

/// What a radius jewel does to the nodes in its radius.
#[derive(Clone, Debug)]
pub enum JewelFunc {
    /// `defaultRadiusJewelFunc`: the tally of Str/Dex/Int in radius.
    DefaultTally,
    /// A `jewelFuncList` or `ExtraJewelFunc` function.
    Radius(Rc<RadiusFunc>),
}

/// An entry of `env.radiusJewelList`.
#[derive(Clone, Debug)]
pub struct RadiusJewel {
    pub nodes: BTreeSet<NodeId>,
    pub func: JewelFunc,
    /// `"Self"`, `"SelfUnalloc"`, `"Other"` or `"Threshold"`.
    pub ty: String,
    pub item: ItemRef,
    pub node_id: NodeId,
    pub data: Rc<RefCell<Table>>,
    pub effect_scale: Option<f64>,
    /// `rad.jewelHash`, compared with the cached Time-Lost/Timeless stats. Only equality
    /// matters, so this is the text the Lua hashes rather than its SHA-1.
    pub jewel_hash: Option<String>,
}

/// A source of the on-kill monster explosion skill.
#[derive(Clone, Debug)]
pub enum ExplodeSource {
    Item(ItemRef),
    Node(Rc<SpecNode>),
}

impl ExplodeSource {
    /// `explodeSource.modSource or explodeSource.id`.
    pub fn key(&self) -> String {
        match self {
            ExplodeSource::Item(item) => item.mod_source.clone(),
            ExplodeSource::Node(node) => node.id().to_string(),
        }
    }
}

/// `virtuousMoteSkillCount`.
#[derive(Clone, Copy, Debug)]
pub struct MoteCount {
    pub str_count: f64,
    pub dex_count: f64,
    pub int_count: f64,
}

impl Default for MoteCount {
    fn default() -> Self {
        Self { str_count: 3.0, dex_count: 3.0, int_count: 3.0 }
    }
}

/// A curse slot filled by `calcs.perform` (`env.curseSlots[i]`).
#[derive(Clone, Debug, Default)]
pub struct CurseSlot {
    pub name: String,
    pub mod_list: Option<Vec<ModRef>>,
}

/// Environment state created by `calcs.perform`.
#[derive(Default)]
pub struct PerformState {
    pub buffs: BTreeMap<String, Vec<ModRef>>,
    pub minion_buffs: BTreeMap<String, Vec<ModRef>>,
    pub debuffs: BTreeMap<String, StoreRef>,
    pub curse_slots: Vec<CurseSlot>,
    pub keystones_added: BTreeSet<String>,
}

/// The `*Used` tables `calcs.buildOutput` collects for the configuration tab.
#[derive(Default)]
pub struct UsedTables {
    pub skills_used: BTreeSet<String>,
    pub conditions_used: BTreeMap<String, Vec<ModRef>>,
    pub enemy_conditions_used: BTreeMap<String, Vec<ModRef>>,
    pub minion_conditions_used: BTreeMap<String, Vec<ModRef>>,
    pub multipliers_used: BTreeMap<String, Vec<ModRef>>,
    pub enemy_multipliers_used: BTreeMap<String, Vec<ModRef>>,
    pub per_stats_used: BTreeMap<String, Vec<ModRef>>,
    pub enemy_per_stats_used: BTreeMap<String, Vec<ModRef>>,
    pub tag_types_used: BTreeMap<String, Vec<ModRef>>,
    pub mods_used: BTreeMap<String, Vec<ModRef>>,
}

pub struct Env {
    pub build: Rc<CalcBuild>,
    pub mode: Mode,
    pub build_breakdown: Cell<bool>,
    pub spec: Rc<RefCell<PassiveSpec>>,
    pub over: RefCell<Override>,
    pub class_id: u32,
    pub mod_db: StoreRef,
    pub enemy_db: StoreRef,
    pub item_mod_db: StoreRef,
    pub enemy_level: f64,
    pub player: ActorRef,
    pub enemy: ActorRef,
    /// The main skill's minion, set by `calcs.perform`.
    pub minion: RefCell<Option<ActorRef>>,
    /// `env.partyMembers`, set by `calcs.perform`.
    pub party_members: RefCell<Option<ActorRef>>,
    pub mode_buffs: Cell<bool>,
    pub mode_combat: Cell<bool>,
    pub mode_effective: Cell<bool>,
    pub main_socket_group: Cell<usize>,
    pub weapon_set: Cell<u8>,
    pub output_revision: f64,
    pub use_alt_gem_quality_stats: Cell<bool>,
    pub requirements_table_items: RefCell<Vec<Requirement>>,
    pub requirements_table_gems: RefCell<Vec<Requirement>>,
    pub requirements_table: RefCell<Vec<Requirement>>,
    pub radius_jewel_list: RefCell<Vec<RadiusJewel>>,
    pub extra_radius_node_list: RefCell<BTreeMap<NodeId, Rc<SpecNode>>>,
    pub alloc_nodes: RefCell<BTreeMap<NodeId, Rc<SpecNode>>>,
    pub granted_passives: RefCell<BTreeSet<NodeId>>,
    /// `node.grantedSkills`, kept here instead of on the shared spec nodes.
    pub node_granted_skills: RefCell<BTreeMap<NodeId, Vec<GrantedSkill>>>,
    /// `node.finalModList` (MAIN mode), kept here instead of on the shared spec nodes.
    pub node_final_mod_lists: RefCell<BTreeMap<NodeId, StoreRef>>,
    /// `rad.item.jewelRadiusData[nodeId]` (MAIN mode).
    pub jewel_radius_data: RefCell<BTreeMap<NodeId, Table>>,
    pub granted_skills: RefCell<Vec<GrantedSkill>>,
    pub granted_skills_nodes: RefCell<Vec<GrantedSkill>>,
    pub granted_skills_items: RefCell<Vec<GrantedSkill>>,
    pub explode_sources: RefCell<Vec<ExplodeSource>>,
    pub item_warnings: RefCell<BTreeMap<String, Vec<String>>>,
    /// String values the Lua stores in `env.itemModDB.conditions` (item class restrictions).
    pub item_string_conditions: RefCell<BTreeMap<String, String>>,
    /// Active flasks and charms, in activation order (Lua sets keyed by item).
    pub flasks: RefCell<Vec<ItemRef>>,
    pub charms: RefCell<Vec<ItemRef>>,
    /// `env.itemSlotIndex[item]`, keyed by item pointer.
    pub item_slot_index: RefCell<Vec<(ItemRef, f64)>>,
    pub talisman_mod_list: RefCell<Option<StoreRef>>,
    pub the_iron_mass: RefCell<Option<StoreRef>>,
    pub weapon_mod_list1: RefCell<Option<StoreRef>>,
    pub cross_linked_support_groups: RefCell<BTreeMap<String, Vec<String>>>,
    pub aux_skill_list: RefCell<Vec<SkillRef>>,
    /// `env.sourceGemPropertyInfo[gem]`.
    pub source_gem_property_info: RefCell<Vec<(GemRef, Rc<Vec<Tabulated>>)>>,
    /// Support effects created for this environment. Gem instances only hold weak
    /// references to their display/support effect.
    pub support_effects: RefCell<Vec<EffectRef>>,
    pub virtuous_mote_skill_count: Cell<MoteCount>,
    pub weapon_set_envs: RefCell<Option<BTreeMap<u8, Rc<Env>>>>,
    pub weapon_set_validation_skill_list: RefCell<Option<Vec<SkillRef>>>,
    pub limited_skills: RefCell<BTreeSet<String>>,
    /// `env.triggerSourceCache`: trigger source calculations keyed by skill UUID, shared by
    /// the environments of one calculator override (`None` outside CALCULATOR mode).
    pub trigger_source_cache: RefCell<Option<TriggerSourceCache>>,
    pub perform:RefCell<PerformState>,
    pub used: RefCell<Option<UsedTables>>,
    /// Fields the later calculation stages add to the environment that have no typed home yet.
    pub extra: RefCell<Table>,
}

impl Env {
    /// `env.configInput`.
    pub fn config_input(&self) -> &Table {
        &self.build.config.input
    }

    /// `env.configPlaceholder`.
    pub fn config_placeholder(&self) -> &Table {
        &self.build.config.placeholder
    }

    /// `env.calcsInput`.
    pub fn calcs_input(&self) -> Ref<'_, Table> {
        self.build.calcs_input.borrow()
    }

    pub fn minion(&self) -> Option<ActorRef> {
        self.minion.borrow().clone()
    }

    pub fn party_members(&self) -> Option<ActorRef> {
        self.party_members.borrow().clone()
    }

    pub fn is_calcs(&self) -> bool {
        self.mode.is_calcs()
    }

    pub fn alloc_node(&self, id: NodeId) -> Option<Rc<SpecNode>> {
        self.alloc_nodes.borrow().get(&id).cloned()
    }

    pub fn is_allocated(&self, id: NodeId) -> bool {
        self.alloc_nodes.borrow().contains_key(&id)
    }

    /// `env.spec.nodes[id]` as a shared node.
    pub fn spec_node(&self, id: NodeId) -> Option<Rc<SpecNode>> {
        self.spec.borrow().nodes.get(&id).cloned().map(Rc::new)
    }

    pub fn has_flask(&self, item: &ItemRef) -> bool {
        self.flasks.borrow().iter().any(|f| Rc::ptr_eq(f, item))
    }

    pub fn has_charm(&self, item: &ItemRef) -> bool {
        self.charms.borrow().iter().any(|c| Rc::ptr_eq(c, item))
    }

    pub fn item_slot_index(&self, item: &ItemRef) -> Option<f64> {
        self.item_slot_index.borrow().iter().find(|(i, _)| Rc::ptr_eq(i, item)).map(|(_, v)| *v)
    }
}
