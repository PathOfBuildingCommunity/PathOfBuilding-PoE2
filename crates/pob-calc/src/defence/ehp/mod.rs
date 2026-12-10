//! Damage taken, pool reduction and EHP estimations from `Modules/CalcDefence.lua`
//! (`calcs.applyDmgTakenConversion` .. `incomingDamageBreakdown`, `numberOfHitsToDie`,
//! `calcs.buildDefenceEstimations`).

mod damage_taken;
mod degen;
mod incoming;
mod max_hit;
mod pool_stats;
mod pools;
mod survival;

use pob_core::{ModType, Table, Value};

pub use damage_taken::{DamageParts, apply_dmg_taken_conversion, taken_hit_from_damage};
pub use pools::{Pools, reduce_pools_by_damage};

use crate::breakdown::BreakdownRef;
use crate::model::{ActorRef, Env, OutputRef, TableExt};
use crate::mod_store::StoreRef;

/// `dmgTypeList`: every damage type, in conversion order.
pub(crate) const DMG_TYPES: [&str; 5] = ["Physical", "Lightning", "Cold", "Fire", "Chaos"];

/// `colorCodes` entries used by the breakdowns.
mod color {
    pub const GEM: &str = "^x74CABF";
    pub const SCOURGE: &str = "^xFF6E25";
    pub const ES: &str = "^x88FFFF";
    pub const POSITIVE: &str = "^x33FF77";
    pub const NEGATIVE: &str = "^xDD0022";
    pub const MANA: &str = "^x7070FF";
    pub const LIFE: &str = "^xE05030";
    pub const WARD: &str = "^xFFFF77";
    pub const CUSTOM: &str = "^x5CF0BB";
}

/// `calcs.buildDefenceEstimations(env, actor)`: chance to be hit, enemy damage, damage
/// taken multipliers, stun, pools, EHP, recoup, maximum hit taken and degens.
pub fn build_defence_estimations(env: &Env, actor: &ActorRef) {
    let ctx = Ctx {
        env,
        actor,
        mod_db: actor.mod_db(),
        enemy_db: actor.enemy().expect("actor without enemy").mod_db(),
        out: Out(actor.output()),
        bd: actor.breakdown(),
        category: env.config_input().opt_str("enemyDamageType").unwrap_or("Average").to_string(),
    };
    incoming::not_hit_chance(&ctx);
    incoming::enemy_damage(&ctx);
    incoming::damage_taken_as(&ctx);
    incoming::taken_multipliers(&ctx);
    incoming::incoming_hit_multipliers(&ctx);
    pool_stats::stun(&ctx);
    pool_stats::life_recoverable(&ctx);
    pool_stats::prevented_life_loss(&ctx);
    pool_stats::energy_shield_bypass(&ctx);
    pool_stats::mind_over_matter(&ctx);
    pool_stats::guard(&ctx);
    pool_stats::aegis(&ctx);
    pool_stats::allies_taken_before_you(&ctx);
    pool_stats::vaal_arctic_armour(&ctx);
    pool_stats::total_pool(&ctx);
    if ctx.category != "DamageOverTime" {
        survival::hits_and_ehp(&ctx);
    }
    survival::recoup(&ctx);
    survival::petrified_blood(&ctx);
    survival::net_recovery(&ctx);
    survival::pvp(&ctx);
    max_hit::maximum_hit_taken(&ctx);
    degen::dot_ehp(&ctx);
    degen::degens(&ctx);
    degen::incoming_damage_breakdowns(&ctx);
}

/// The locals `calcs.buildDefenceEstimations` shares between its sections.
pub(super) struct Ctx<'a> {
    pub env: &'a Env,
    pub actor: &'a ActorRef,
    pub mod_db: StoreRef,
    pub enemy_db: StoreRef,
    pub out: Out,
    pub bd: Option<BreakdownRef>,
    /// `damageCategoryConfig`.
    pub category: String,
}

impl Ctx<'_> {
    fn sum(&self, ty: ModType, names: &[&str]) -> f64 {
        self.mod_db.sum(ty, None, names)
    }

    fn more(&self, names: &[&str]) -> f64 {
        self.mod_db.more(None, names)
    }

    fn flag(&self, names: &[&str]) -> bool {
        self.mod_db.flag(None, names)
    }

    fn override_num(&self, name: &str) -> Option<f64> {
        self.mod_db.override_num(None, &[name])
    }

    /// `env.configInput[key]` as a number (`tonumber`).
    fn config_num(&self, key: &str) -> Option<f64> {
        tonumber(self.env.config_input().value(key))
    }

    fn config_flag(&self, key: &str) -> bool {
        self.env.config_input().flag(key)
    }

    /// `env.configInput.EHPUnluckyWorstOf or 1`.
    fn worst_of(&self) -> f64 {
        self.config_num("EHPUnluckyWorstOf").unwrap_or(1.0)
    }

    /// `breakdown[stat] = lines`.
    fn bd_lines(&self, stat: &str, lines: Vec<String>) {
        if let Some(bd) = &self.bd {
            bd.borrow_mut().set_lines(stat, lines);
        }
    }

    /// `breakdown[stat] = table`.
    fn bd_set(&self, stat: &str, table: Table) {
        if let Some(bd) = &self.bd {
            bd.borrow_mut().set(stat, Value::table(table));
        }
    }

    /// `t_insert(breakdown[stat], line)`.
    fn bd_push(&self, stat: &str, line: String) {
        if let Some(bd) = &self.bd {
            bd.borrow_mut().entry(stat).push(line);
        }
    }

    /// `t_insert(breakdown[stat].rowList, row)`.
    fn bd_row(&self, stat: &str, row: Table) {
        let Some(bd) = &self.bd else { return };
        let mut bd = bd.borrow_mut();
        let entry = bd.entry(stat);
        let rows = entry.map.entry("rowList".to_string()).or_insert_with(|| Value::table(Table::new()));
        if let Some(rows) = rows.as_table_mut() {
            rows.push(row);
        }
    }

    fn bd_has(&self, stat: &str) -> bool {
        self.bd.as_ref().is_some_and(|bd| bd.borrow().get(stat).is_some())
    }
}

/// `actor.output` read and written through short borrows, so mod queries that read
/// the output (`PerStat` tags) never overlap a mutable borrow.
#[derive(Clone)]
pub(super) struct Out(pub OutputRef);

impl Out {
    fn get(&self, key: &str) -> Option<f64> {
        self.0.borrow().get(key)
    }

    /// `output[key]`, which the Lua uses in arithmetic, so it is never nil there.
    fn num(&self, key: &str) -> f64 {
        self.0.borrow().num(key)
    }

    fn flag(&self, key: &str) -> bool {
        self.0.borrow().flag(key)
    }

    fn set(&self, key: &str, value: impl Into<Value>) {
        self.0.borrow_mut().set(key, value);
    }
}

pub(super) fn is_elemental(damage_type: &str) -> bool {
    matches!(damage_type, "Fire" | "Cold" | "Lightning")
}

/// Lua `tonumber`.
pub(super) fn tonumber(value: &Value) -> Option<f64> {
    match value {
        Value::Num(n) => Some(*n),
        Value::Str(s) => s.trim().parse().ok(),
        _ => None,
    }
}

/// A breakdown table with a label, an empty `rowList` and the given columns.
pub(super) fn row_table(label: Option<&str>, cols: &[(&str, &str)]) -> Table {
    let mut col_list = Table::new();
    for (label, key) in cols {
        col_list.push(Table::new().with("label", *label).with("key", *key));
    }
    let mut table = Table::new().with("rowList", Table::new()).with("colList", col_list);
    if let Some(label) = label {
        table.set("label", label);
    }
    table
}

/// A `rowList` entry.
pub(super) fn row(cells: &[(&str, String)]) -> Table {
    let mut table = Table::new();
    for (key, value) in cells {
        table.set(*key, value.clone());
    }
    table
}
