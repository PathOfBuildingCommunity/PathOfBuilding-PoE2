//! Actors: the player, the enemy and minions (`env.player`, `env.enemy`, `activeSkill.minion`).

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::{Rc, Weak};

use pob_core::{SkillType, Table};
use pob_data::MinionData;

use crate::breakdown::BreakdownRef;
use super::build::ItemSet;
use super::item::ItemRef;
use super::output::{Output, OutputRef};
use super::skill::SkillRef;
use super::table::TableExt;
use crate::mod_store::{ActorEnv, ItemView, ModCfg, ModRef, ModStore, StoreRef};

pub type ActorRef = Rc<Actor>;

/// A weapon data table (`actor.weaponData1`). Shared by reference: the player's main
/// hand table is the equipped item's own `weaponData[1]`, and minions may reuse it.
pub type TableRef = Rc<RefCell<Table>>;

pub fn table_ref(t: Table) -> TableRef {
    Rc::new(RefCell::new(t))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActorKind {
    Player,
    Enemy,
    Minion,
    /// `build.partyTab.actor`: the party members whose buffs the party tab imports.
    Party,
}

/// An entry of `actor.spectreLifeList` / `actor.companionLifeList`.
#[derive(Clone, Debug, Default)]
pub struct AllyLife {
    pub name: String,
    pub life: f64,
}

/// Minion-only fields set when the summoning skill creates the minion.
#[derive(Clone, Debug, Default)]
pub struct MinionInfo {
    /// `minion.type`: the key in `data.minions`.
    pub minion_type: String,
    pub minion_data: Option<&'static MinionData>,
    pub hostile: bool,
    /// `minion.uses`: the player item slots the minion uses.
    pub uses: Option<BTreeSet<String>>,
    /// `minion.lifeTable`: the name of the `data` life table (`monsterAllyLifeTable`, ...).
    pub life_table: &'static str,
    pub hidden_damage_fixup: f64,
    pub item_set: Option<ItemSet>,
}

#[derive(Default)]
struct Links {
    player: Weak<Actor>,
    enemy: Weak<Actor>,
    parent: Weak<Actor>,
    party_members: Weak<Actor>,
}

pub struct Actor {
    pub kind: ActorKind,
    /// Replaced when the minion database is rebuilt.
    mod_db: RefCell<StoreRef>,
    pub level: Cell<f64>,
    links: RefCell<Links>,
    pub item_list: RefCell<BTreeMap<String, ItemRef>>,
    pub weapon_data1: RefCell<TableRef>,
    pub weapon_data2: RefCell<TableRef>,
    pub active_skill_list: RefCell<Vec<SkillRef>>,
    pub main_skill: RefCell<Option<SkillRef>>,
    /// `actor.output`; `None` until the calculations create it.
    pub output: RefCell<Option<OutputRef>>,
    pub breakdown: RefCell<Option<BreakdownRef>>,
    pub minion: Option<MinionInfo>,
    /// `actor.spectreLifeList`, set by `calcs.perform` for the EHP estimations.
    pub spectre_life_list: RefCell<Option<Vec<AllyLife>>>,
    /// `actor.companionLifeList`, set by `calcs.perform` for the EHP estimations.
    pub companion_life_list: RefCell<Option<Vec<AllyLife>>>,
    /// `actor.appliedEnemyModifiers`: the `EnemyModifier` mods already copied to the enemy,
    /// compared by identity.
    pub applied_enemy_modifiers: RefCell<Option<Vec<ModRef>>>,
    /// `actor.damageShiftTable[from][to]`: percent of hit damage of one type taken as
    /// another, indexed in `Physical, Lightning, Cold, Fire, Chaos` order. Set by
    /// `calcs.buildDefenceEstimations`.
    pub damage_shift_table: RefCell<[[f64; 5]; 5]>,
    /// `actor.damageOverTimeShiftTable`, like `damage_shift_table` for damage over time.
    pub damage_over_time_shift_table: RefCell<[[f64; 5]; 5]>,
    /// Fields the later calculation stages add to the actor (`damageShiftTable`,
    /// `strDmgBonus`, ...) that have no typed home yet.
    pub extra: RefCell<Table>,
}

impl Actor {
    pub fn new(kind: ActorKind, mod_db: StoreRef, level: f64) -> ActorRef {
        Self::with_minion(kind, mod_db, level, None)
    }

    pub fn with_minion(kind: ActorKind, mod_db: StoreRef, level: f64, minion: Option<MinionInfo>) -> ActorRef {
        let actor = Rc::new(Actor {
            kind,
            mod_db: RefCell::new(mod_db),
            level: Cell::new(level),
            links: RefCell::default(),
            item_list: RefCell::default(),
            weapon_data1: RefCell::new(table_ref(Table::new())),
            weapon_data2: RefCell::new(table_ref(Table::new())),
            active_skill_list: RefCell::default(),
            main_skill: RefCell::default(),
            output: RefCell::default(),
            breakdown: RefCell::default(),
            minion,
            spectre_life_list: RefCell::default(),
            companion_life_list: RefCell::default(),
            applied_enemy_modifiers: RefCell::default(),
            damage_shift_table: RefCell::default(),
            damage_over_time_shift_table: RefCell::default(),
            extra: RefCell::default(),
        });
        actor.attach_mod_db();
        actor
    }

    pub fn mod_db(&self) -> StoreRef {
        self.mod_db.borrow().clone()
    }

    /// `actor.modDB = db; db.actor = actor`.
    pub fn set_mod_db(self: &Rc<Self>, db: StoreRef) {
        *self.mod_db.borrow_mut() = db;
        self.attach_mod_db();
    }

    fn attach_mod_db(self: &Rc<Self>) {
        let me: Rc<dyn ActorEnv> = self.clone();
        self.mod_db.borrow().set_actor(Rc::downgrade(&me));
    }

    pub fn player(&self) -> Option<ActorRef> {
        self.links.borrow().player.upgrade()
    }

    pub fn enemy(&self) -> Option<ActorRef> {
        self.links.borrow().enemy.upgrade()
    }

    pub fn parent(&self) -> Option<ActorRef> {
        self.links.borrow().parent.upgrade()
    }

    pub fn party_members(&self) -> Option<ActorRef> {
        self.links.borrow().party_members.upgrade()
    }

    pub fn set_player(&self, actor: &ActorRef) {
        self.links.borrow_mut().player = Rc::downgrade(actor);
    }

    pub fn set_enemy(&self, actor: &ActorRef) {
        self.links.borrow_mut().enemy = Rc::downgrade(actor);
    }

    pub fn set_parent(&self, actor: &ActorRef) {
        self.links.borrow_mut().parent = Rc::downgrade(actor);
    }

    pub fn set_party_members(&self, actor: &ActorRef) {
        self.links.borrow_mut().party_members = Rc::downgrade(actor);
    }

    pub fn minion_data(&self) -> Option<&'static MinionData> {
        self.minion.as_ref().and_then(|m| m.minion_data)
    }

    pub fn item(&self, slot: &str) -> Option<ItemRef> {
        self.item_list.borrow().get(slot).cloned()
    }

    pub fn weapon_data1(&self) -> TableRef {
        self.weapon_data1.borrow().clone()
    }

    pub fn weapon_data2(&self) -> TableRef {
        self.weapon_data2.borrow().clone()
    }

    pub fn main_skill(&self) -> Option<SkillRef> {
        self.main_skill.borrow().clone()
    }

    pub fn active_skills(&self) -> Vec<SkillRef> {
        self.active_skill_list.borrow().clone()
    }

    /// `actor.output`, creating it when missing.
    pub fn output(&self) -> OutputRef {
        self.output.borrow_mut().get_or_insert_with(Output::new_ref).clone()
    }

    pub fn has_output(&self) -> bool {
        self.output.borrow().is_some()
    }

    pub fn breakdown(&self) -> Option<BreakdownRef> {
        self.breakdown.borrow().clone()
    }
}

impl ActorEnv for Actor {
    fn mod_db(&self) -> Rc<ModStore> {
        Actor::mod_db(self)
    }

    fn linked(&self, kind: &str) -> Option<Rc<dyn ActorEnv>> {
        let actor = match kind {
            "player" => self.player(),
            "enemy" => self.enemy(),
            "parent" => self.parent(),
            "partyMembers" => self.party_members(),
            _ => None,
        };
        actor.map(|a| a as Rc<dyn ActorEnv>)
    }

    fn output(&self, stat: &str) -> Option<f64> {
        let output = self.output.borrow().clone()?;
        output.borrow().get(stat)
    }

    fn reserved_percent(&self, stat: &str, cfg: Option<&ModCfg>) -> Option<f64> {
        let (pool, base_key, by_aura) = match stat {
            "ManaReservedPercent" => ("Mana", "ManaReservedBase", true),
            "LifeReservedPercent" => ("Life", "LifeReservedBase", false),
            _ => return None,
        };
        let total = ActorEnv::output(self, pool).unwrap_or(0.0);
        if total == 0.0 {
            return Some(0.0);
        }
        let skill_name = cfg.and_then(|c| c.skill_name.as_deref());
        let summon_name = cfg.and_then(|c| c.summon_skill_name.as_deref());
        let mut percent = 0.0;
        for skill in self.active_skill_list.borrow().iter() {
            let buffs = skill.buff_list.borrow();
            let Some(first) = buffs.first() else { continue };
            if skill.has_flag(false, "disable") {
                continue;
            }
            let matches = if by_aura {
                skill.has_type(SkillType::Aura) && Some(first.name.as_str()) == skill_name
            } else {
                cfg.is_some()
                    && skill.has_type(SkillType::HasReservation)
                    && buffs.iter().any(|b| Some(b.name.as_str()) == skill_name || Some(b.name.as_str()) == summon_name)
            };
            if matches {
                let base = skill.data_num(base_key).unwrap_or(0.0);
                percent = (base / total * 100.0).floor();
                break;
            }
        }
        Some(percent.min(100.0))
    }

    fn all_one_handed_added(&self, var: &str) -> Option<bool> {
        let key = format!("Added{var}");
        for data in [self.weapon_data1(), self.weapon_data2()] {
            let data = data.borrow();
            if data.flag("countsAsAll1H") {
                let added = data.value(&key);
                return (!added.is_nil()).then(|| added.truthy());
            }
        }
        None
    }

    fn item_list(&self) -> Option<Vec<(String, Rc<dyn ItemView>)>> {
        Some(self.item_list.borrow().iter().map(|(k, v)| (k.clone(), v.clone() as Rc<dyn ItemView>)).collect())
    }

    fn item_in_slot(&self, slot: &str) -> Option<Rc<dyn ItemView>> {
        self.item(slot).map(|i| i as Rc<dyn ItemView>)
    }

    fn monster_tags(&self) -> Option<Vec<String>> {
        self.minion_data().map(|m| m.monster_tags.clone())
    }
}

impl std::fmt::Debug for Actor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Actor").field("kind", &self.kind).field("level", &self.level.get()).finish()
    }
}
