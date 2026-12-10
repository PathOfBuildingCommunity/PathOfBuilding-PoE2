//! The build as `calcs.initEnv` reads it (the Lua `build` object): character level,
//! passive spec, items tab, skills tab and configuration.
//!
//! `pob-engine` assembles it from a build document. The skills tab state is mutated by
//! the calculations (MAIN mode adds groups for granted skills and records selections on
//! gem instances), so groups and gems are shared, interior-mutable objects.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::{Rc, Weak};

use pob_core::Table;
use pob_data::{Gem, GrantedEffect};
use pob_tree::{NodeId, PassiveSpec};

use super::effect::SkillEffect;
use super::item::ItemRef;
use super::party::{BuffExports, PartyMembers};
use super::skill::ActiveSkill;
use crate::mod_store::{ModRef, StoreRef};

pub type GroupRef = Rc<RefCell<SocketGroup>>;
pub type GemRef = Rc<RefCell<GemInstance>>;

/// A gem in a socket group (`socketGroup.gemList[i]`).
#[derive(Clone, Debug, Default)]
pub struct GemInstance {
    pub name_spec: String,
    pub gem_id: Option<String>,
    pub skill_id: Option<String>,
    pub gem_data: Option<&'static Gem>,
    /// Set for skills without a gem (item and tree skills).
    pub granted_effect: Option<&'static GrantedEffect>,
    pub level: f64,
    pub quality: f64,
    pub quality_id: Option<String>,
    pub enabled: bool,
    pub enable_global1: bool,
    pub enable_global2: bool,
    pub count: f64,
    pub corrupted: bool,
    pub corrupt_level: f64,
    pub stat_set: Option<BTreeMap<String, f64>>,
    pub stat_set_calcs: Option<BTreeMap<String, f64>>,
    pub skill_part: Option<f64>,
    pub skill_part_calcs: Option<f64>,
    pub skill_stage_count: Option<f64>,
    pub skill_stage_count_calcs: Option<f64>,
    pub skill_mine_count: Option<f64>,
    pub skill_mine_count_calcs: Option<f64>,
    pub skill_minion: Option<String>,
    pub skill_minion_calcs: Option<String>,
    pub skill_minion_item_set: Option<f64>,
    pub skill_minion_item_set_calcs: Option<f64>,
    pub skill_minion_skill: Option<f64>,
    pub skill_minion_skill_calcs: Option<f64>,
    /// Granted effect id -> (minion skill index -> stat set index).
    pub skill_minion_skill_stat_set_index_lookup: Option<BTreeMap<String, BTreeMap<usize, f64>>>,
    pub skill_minion_skill_stat_set_index_lookup_calcs: Option<BTreeMap<String, BTreeMap<usize, f64>>>,
    pub req_level: Option<f64>,
    pub req_str: Option<f64>,
    pub req_dex: Option<f64>,
    pub req_int: Option<f64>,
    pub natural_max_level: Option<f64>,
    pub color: String,
    pub err_msg: Option<String>,
    // Granted skill state (set by the calculations).
    pub from_item: bool,
    pub from_tree: bool,
    pub from_node: bool,
    pub source_level: Option<f64>,
    pub no_supports: bool,
    pub no_reservation: bool,
    pub triggered: bool,
    pub trigger_chance: Option<f64>,
    pub self_cast: Option<bool>,
    /// `explodeSource` of a monster explosion gem.
    pub explode_source: Option<GemExplodeSource>,
    // Set by the calculations for display; weak so effects and gems don't form cycles.
    pub display_effect: Option<Weak<SkillEffect>>,
    pub support_effect: Option<Weak<SkillEffect>>,
}

/// The item or passive node an `EnemyExplode` gem explodes from.
#[derive(Clone, Debug, PartialEq)]
pub struct GemExplodeSource {
    /// `modSource or id`: the item's mod source, or the node id.
    pub key: String,
    /// `name or dn`.
    pub name: String,
    /// The item's rarity; nodes have none.
    pub rarity: Option<String>,
}

impl GemInstance {
    /// `gemInstance.gemData.grantedEffect or gemInstance.grantedEffect`.
    pub fn effect(&self) -> Option<&'static GrantedEffect> {
        match self.gem_data {
            Some(gem) => pob_data::global().gem_effect(gem),
            None => self.granted_effect,
        }
    }

    /// `gemInstance["enableGlobal" .. index]`.
    pub fn enable_global(&self, index: usize) -> bool {
        match index {
            1 => self.enable_global1,
            2 => self.enable_global2,
            _ => false,
        }
    }

    pub fn display_effect(&self) -> Option<Rc<SkillEffect>> {
        self.display_effect.as_ref().and_then(Weak::upgrade)
    }

    pub fn support_effect(&self) -> Option<Rc<SkillEffect>> {
        self.support_effect.as_ref().and_then(Weak::upgrade)
    }
}

/// `socketGroup`.
#[derive(Clone, Debug, Default)]
pub struct SocketGroup {
    pub label: Option<String>,
    pub enabled: bool,
    pub include_in_full_dps: bool,
    pub group_count: Option<f64>,
    /// `"Default Attack"`, `"Explode"`, `"Thorns"`, an item/tree source, or `None` for user groups.
    pub source: Option<String>,
    pub slot: Option<String>,
    pub set1: bool,
    pub set2: bool,
    pub main_active_skill: Option<f64>,
    pub main_active_skill_calcs: Option<f64>,
    pub gem_list: Vec<GemRef>,
    pub source_item: Option<ItemRef>,
    pub source_node: Option<NodeId>,
    pub no_supports: bool,
    pub forced_both: bool,
    pub explode_sources: Vec<String>,
    /// `usingSkillSet`: the weapon set the group's skills use (set by the calculations).
    pub using_skill_set: Option<u8>,
    pub display_label: Option<String>,
    pub display_skill_list: Option<Vec<Weak<ActiveSkill>>>,
    pub display_skill_list_calcs: Option<Vec<Weak<ActiveSkill>>>,
    pub display_gem_list: Option<Vec<GemRef>>,
}

impl SocketGroup {
    pub fn new_ref(group: SocketGroup) -> GroupRef {
        Rc::new(RefCell::new(group))
    }
}

/// `build.skillsTab` state.
#[derive(Default)]
pub struct SkillsTabState {
    pub socket_group_list: Vec<GroupRef>,
    /// `skillSets[activeSkillSetId].removedSocketGroupList`, keyed by `source\0slot\0skillId`.
    pub removed_socket_group_list: BTreeMap<String, GroupRef>,
    pub display_group: Option<GroupRef>,
}

impl SkillsTabState {
    /// 1-based position of a group (`isValueInArray(socketGroupList, group)`).
    pub fn index_of(&self, group: &GroupRef) -> Option<usize> {
        self.socket_group_list.iter().position(|g| Rc::ptr_eq(g, group)).map(|i| i + 1)
    }
}

/// An entry of `itemsTab.orderedSlots`.
#[derive(Clone, Debug, Default)]
pub struct ItemSlot {
    pub slot_name: String,
    /// `slot.slotNum`: the number in the slot name, if any.
    pub slot_num: Option<usize>,
    pub weapon_set: Option<u8>,
    /// Set for passive tree jewel sockets.
    pub node_id: Option<NodeId>,
    /// `selItemId`; 0 when empty.
    pub sel_item_id: i64,
    /// Flask/charm activation.
    pub active: bool,
    /// The item slot an item jewel socket belongs to.
    pub parent_slot: Option<String>,
}

/// A selectable augment of a character rune slot (`runeSlot:GetSelValue()`).
#[derive(Clone, Debug, Default)]
pub struct RuneChoice {
    pub name: String,
    pub mods: Vec<ModRef>,
}

/// An item set: slot name -> selected item id, and the weapon swap state.
#[derive(Clone, Debug, Default)]
pub struct ItemSet {
    pub use_second_weapon_set: bool,
    pub slots: BTreeMap<String, i64>,
}

/// `build.itemsTab`.
#[derive(Default)]
pub struct ItemsTab {
    pub items: BTreeMap<i64, ItemRef>,
    pub ordered_slots: Vec<ItemSlot>,
    /// Character rune slots in display order with the selected augment.
    pub rune_slots: Vec<(String, RuneChoice)>,
    pub item_sets: BTreeMap<u32, ItemSet>,
    pub item_set_order: Vec<u32>,
    pub use_second_weapon_set: bool,
    /// `lastWeaponFlagState`.
    pub last_weapon_flag_state: RefCell<Option<crate::setup::WeaponFlagState>>,
}

impl ItemsTab {
    pub fn item(&self, id: i64) -> Option<ItemRef> {
        self.items.get(&id).cloned()
    }

    pub fn slot(&self, name: &str) -> Option<&ItemSlot> {
        self.ordered_slots.iter().find(|s| s.slot_name == name)
    }

    /// The item selected in a slot (`items[slots[name].selItemId]`).
    pub fn slot_item(&self, name: &str) -> Option<ItemRef> {
        self.slot(name).and_then(|s| self.item(s.sel_item_id))
    }
}

/// `build.configTab`.
pub struct ConfigState {
    pub input: Table,
    pub placeholder: Table,
    pub enemy_level: Option<f64>,
    pub mod_list: StoreRef,
    pub enemy_mod_list: StoreRef,
}

/// Behaviour that lives in crates above this one.
pub trait BuildHooks {
    /// The "Energy Blade One/Two Handed" item replacing a weapon, keeping its sockets.
    fn energy_blade_item(&self, _name: &str, _previous: &ItemRef) -> Option<ItemRef> {
        None
    }
}

/// No energy blade items.
pub struct NoHooks;

impl BuildHooks for NoHooks {}

/// The Lua `build` object, as far as the calculations use it.
pub struct CalcBuild {
    pub character_level: f64,
    /// `build.mainSocketGroup` (1-based).
    pub main_socket_group: Cell<usize>,
    pub spec: Rc<RefCell<PassiveSpec>>,
    pub items_tab: ItemsTab,
    pub skills_tab: RefCell<SkillsTabState>,
    pub config: ConfigState,
    /// `build.calcsTab.input` (`skill_number`, `misc_buffMode`, ...).
    pub calcs_input: RefCell<Table>,
    /// `build.partyTab.enemyModList`.
    pub party_enemy_mod_list: StoreRef,
    /// `build.partyTab.actor`, filled by the party tab.
    pub party: RefCell<PartyMembers>,
    /// `build.partyTab.enableExportBuffs`: the import tab's "Export Support".
    pub party_export_buffs: Cell<bool>,
    /// `build.partyTab.buffExports`, from the last calculation outside the calculator.
    pub buff_exports: RefCell<Option<BuffExports>>,
    pub spectre_list: Vec<String>,
    pub beast_list: Vec<String>,
    pub output_revision: f64,
    pub hooks: Box<dyn BuildHooks>,
}

impl CalcBuild {
    /// `skillsTab:GetSocketGroupWeaponSet(group)`.
    pub fn socket_group_weapon_set(&self, group: Option<&SocketGroup>) -> u8 {
        match group {
            Some(g) if !g.set1 || !g.set2 => {
                if g.set2 {
                    2
                } else {
                    1
                }
            }
            _ => {
                if self.items_tab.use_second_weapon_set {
                    2
                } else {
                    1
                }
            }
        }
    }

    pub fn socket_groups(&self) -> Vec<GroupRef> {
        self.skills_tab.borrow().socket_group_list.clone()
    }

    pub fn socket_group(&self, index: usize) -> Option<GroupRef> {
        index.checked_sub(1).and_then(|i| self.skills_tab.borrow().socket_group_list.get(i).cloned())
    }
}

/// Stored for the `GrantedSkill`/`ExtraSkill` sources: items and tree nodes.
#[derive(Clone, Debug, Default)]
pub struct GrantedSkill {
    pub skill_id: String,
    pub level: f64,
    pub no_supports: bool,
    pub no_reservation: bool,
    pub triggered: bool,
    pub trigger_chance: Option<f64>,
    pub source: Option<String>,
    pub slot_name: Option<String>,
    pub name_spec: Option<String>,
    pub source_item: Option<ItemRef>,
    pub source_node: Option<NodeId>,
}
