//! Ailments and debuffs (`CalcOffence.lua`, "Calculate ailment thresholds" to "Combine
//! secondary effect stats"): the per-pass ailment loop and the combined hand stats.

mod chance;
mod damaging;
mod non_damaging;
mod source;
mod stun_impale;

use pob_core::Value;

use super::helpers::level_table;
use super::{Combine, Ctx, Pass};
use crate::breakdown::BreakdownRef;
use crate::calc_tools::mod_mult;
use crate::mod_store::ModCfg;
use crate::model::{OutputRef, TableExt};

pub(super) fn run(ctx: &mut Ctx) {
    for ailment in ailment_type_list() {
        ctx.set_flag(&ailment.to_lowercase(), false);
    }
    ctx.set_flag("impale", false);

    // A level past the end of the table is nil in the Lua, which fails the arithmetic.
    let level_threshold = level_table("monsterAilmentThresholdTable", ctx.env.enemy_level).unwrap_or(f64::NAN);
    let enemy_threshold = level_threshold * mod_mult(&ctx.enemy_db, None, &["EnemyAilmentThreshold"]);
    ctx.output.borrow_mut().set("EnemyAilmentThreshold", enemy_threshold);

    let crit_mode = ctx.env.config_input().opt_str("ailmentMode").unwrap_or("AVERAGE") == "CRIT";
    for pass in ctx.passes.clone().iter() {
        run_pass(&Scope { ctx, pass, enemy_threshold, crit_mode });
    }

    if ctx.is_attack {
        combine_hands(ctx);
    }
}

/// The locals of one iteration of the ailment pass loop (`output`, `cfg` and `breakdown`
/// are the pass's own) plus the enclosing locals its local functions read.
struct Scope<'s, 'a> {
    ctx: &'s Ctx<'a>,
    pass: &'s Pass,
    enemy_threshold: f64,
    /// `ailmentMode == "CRIT"`.
    crit_mode: bool,
}

impl Scope<'_, '_> {
    fn output(&self) -> &OutputRef {
        &self.pass.output
    }

    fn cfg(&self) -> &ModCfg {
        &self.pass.cfg
    }

    fn breakdown(&self) -> Option<&BreakdownRef> {
        self.pass.breakdown.as_ref()
    }

    /// `output[key] or 0` on the pass output.
    fn out_num(&self, key: &str) -> f64 {
        self.pass.output.borrow().num(key)
    }

    fn set_out(&self, key: impl Into<String>, value: impl Into<Value>) {
        self.pass.output.borrow_mut().set(key, value);
    }

    /// `globalOutput[key] = value`.
    fn set_global(&self, key: impl Into<String>, value: impl Into<Value>) {
        self.ctx.output.borrow_mut().set(key, value);
    }

    /// `globalOutput.HitSpeed or globalOutput.Speed`.
    fn global_hit_speed(&self) -> f64 {
        let out = self.ctx.output.borrow();
        out.get("HitSpeed").unwrap_or_else(|| out.num("Speed"))
    }

    /// `"Ailment mode: ..."`, the first line of the non-damaging ailment breakdowns.
    fn ailment_mode_line(&self) -> String {
        let mode = if self.crit_mode { "Crits Only" } else { "Average Damage" };
        crate::breakdown::fmt("Ailment mode: %s ^8(can be changed in the Configuration tab)", &[mode.into()])
    }
}

/// The body of the ailment pass loop, in the Lua statement order.
fn run_pass(scope: &Scope) {
    for key in ["ImpaleChance", "ImpaleChanceOnCrit", "ScorchChance", "BrittleChance", "SappedChance", "ChaosPoisonChance"] {
        scope.set_out(key, 0.0);
    }
    chance::knockback_base(scope);
    chance::flat_ailment_chances(scope);
    chance::chill_threshold(scope);
    scope.set_out("FreezeChanceOnHit", 0.0);
    scope.set_out("FreezeChanceOnCrit", 0.0);
    scope.ctx.set_flag("inflictFreeze", false);
    scope.ctx.set_flag("inflictElectrocute", false);
    chance::poise_buildups(scope);
    chance::scaling_threshold_chances(scope);
    chance::exposure(scope);
    if scope.crit_mode {
        for ailment in ailment_type_list() {
            scope.set_out(format!("{ailment}ChanceOnHit"), 0.0);
        }
    }
    damaging::run(scope);
    non_damaging::run(scope);
    stun_impale::knockback(scope);
    stun_impale::stun(scope);
    stun_impale::impale(scope);
}

/// "Combine secondary effect stats".
fn combine_hands(ctx: &Ctx) {
    for (ailment, chance_stat) in [("Bleed", "BleedChance"), ("Poison", "PoisonChance"), ("Ignite", "IgniteChance")] {
        ctx.combine_stat(chance_stat, Combine::Average);
        ctx.combine_stat(&format!("{ailment}DPS"), Combine::ChanceAilment(chance_stat));
        if ctx.flag(&format!("{}CanStack", ailment.to_lowercase())) {
            ctx.combine_stat(&format!("{ailment}Damage"), Combine::Chance(chance_stat));
            ctx.combine_stat(&format!("Total{ailment}DPS"), Combine::Dps);
            ctx.combine_stat(&format!("{ailment}StacksMax"), Combine::Dps);
        }
    }
    for stat in [
        "ChillEffectMod",
        "ChillDuration",
        "ShockChance",
        "ShockDuration",
        "ShockEffectMod",
        "FreezeChance",
        "FreezeDurationMod",
        "ImpaleChance",
        "ImpaleStoredDamage",
    ] {
        ctx.combine_stat(stat, Combine::Average);
    }
    ctx.combine_stat("ImpaleModifier", Combine::Chance("ImpaleChance"));
}

/// `data.ailmentTypeList`.
fn ailment_type_list() -> Vec<&'static str> {
    let list = pob_data::global().constant("ailmentTypeList");
    list.as_table().map(|t| t.seq.iter().filter_map(Value::as_str).collect()).unwrap_or_default()
}

/// `data.nonDamagingAilment[ailment]`.
fn ailment_data(ailment: &str) -> &'static Value {
    pob_data::global().constant("nonDamagingAilment").get(ailment)
}

/// `data.<table>[ailment].ScalesFrom` (`defaultAilmentDamageTypes`, `buildupTypes`), the
/// `defaultDamageTypes` argument of the source damage functions.
fn scales_from(table: &str, ailment: &str) -> Option<&'static Value> {
    let types = pob_data::global().constant(table).get(ailment).get("ScalesFrom");
    (!types.is_nil()).then_some(types)
}
