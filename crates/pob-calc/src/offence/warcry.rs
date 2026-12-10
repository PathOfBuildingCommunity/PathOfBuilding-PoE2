//! The start of the damage pass loop (`CalcOffence.lua`, "Exerted Attack members" up to
//! the Explosive Arrow fuses): exerting warcries, ancestral boosts and the empowered and
//! boosted attack uptimes. The ancestral boost and uptime parts live in [`super::boost`].

use pob_core::{Mod, ModFlag, ModType, SkillType};

use super::helpers::{calc_area_of_effect, calc_skill_cooldown, calc_skill_duration, calc_warcry_cast_time};
use super::{Ctx, Pass, boost};
use crate::breakdown::fmt;
use crate::model::SkillRef;

/// The output keys and breakdown wording of an exerting warcry's uptime.
struct Cry {
    /// Prefix of the `Duration`, `Cooldown` and `CastTime` outputs.
    name: &'static str,
    count: &'static str,
    count_stat: &'static str,
    ratio: &'static str,
    count_line: &'static str,
    cast_time_line: &'static str,
}

const ANCESTRAL: Cry = Cry {
    name: "AncestralCry",
    count: "AncestralExertsCount",
    count_stat: "NumAncestralExerts",
    ratio: "AncestralUpTimeRatio",
    count_line: "(%d ^8(number of exerts)",
    cast_time_line: "+ %.2f) ^8(warcry casttime)",
};

const INFERNAL: Cry = Cry {
    name: "InfernalCry",
    count: "InfernalEmpoweredCount",
    count_stat: "NumInfernalEmpowers",
    ratio: "InfernalCryUptimeRatio",
    count_line: "(%.2f ^8(number of empowered)",
    cast_time_line: "+ %.2f) ^8(warcry cast time)",
};

const INTIMIDATING: Cry = Cry {
    name: "IntimidatingCry",
    count: "IntimidatingExertsCount",
    count_stat: "NumIntimidatingExerts",
    ratio: "IntimidatingUpTimeRatio",
    count_line: "(%d ^8(number of exerts)",
    cast_time_line: "+ %.2f) ^8(warcry casttime)",
};

const RALLYING: Cry = Cry {
    name: "RallyingCry",
    count: "RallyingExertsCount",
    count_stat: "NumRallyingExerts",
    ratio: "RallyingUpTimeRatio",
    count_line: "(%d ^8(number of exerts)",
    cast_time_line: "+ %.2f) ^8(warcry casttime)",
};

const SEISMIC: Cry = Cry {
    name: "SeismicCry",
    count: "SeismicExertsCount",
    count_stat: "NumSeismicExerts",
    ratio: "SeismicUpTimeRatio",
    count_line: "(%d ^8(number of exerts)",
    cast_time_line: "+ %.2f) ^8(warcry casttime)",
};

const BATTLEMAGE: Cry = Cry {
    name: "BattleMageCry",
    count: "BattleCryExertsCount",
    count_stat: "NumBattlemageExerts",
    ratio: "BattlemageUpTimeRatio",
    count_line: "(%d ^8(number of exerts)",
    cast_time_line: "+ %.2f) ^8(warcry casttime)",
};

pub(super) fn run_pass(ctx: &mut Ctx, pass: &Pass) {
    let env = ctx.env;
    // The Lua also computes `exertingWarcryCount` and `warcryPower` here but never reads them.
    let exerted_double_damage = env.mod_db.sum(ModType::Base, Some(&pass.cfg), &["ExertDoubleDamageChance"]);
    {
        let mut global = ctx.output.borrow_mut();
        for key in [
            "OffensiveWarcryEffect",
            "MaxOffensiveWarcryEffect",
            "TheoreticalOffensiveWarcryEffect",
            "TheoreticalMaxOffensiveWarcryEffect",
            "RallyingHitEffect",
            "AilmentWarcryEffect",
        ] {
            global.set(key, 1.0);
        }
        global.set("GlobalWarcryUptimeRatio", 0.0);
    }

    if env.mode_buffs.get() && can_be_exerted(ctx) {
        for value in ctx.actor.active_skills() {
            apply_warcry(ctx, pass, &value, exerted_double_damage);
        }
        if warcry_max_hit(ctx) {
            let max = ctx.output.borrow().value("MaxOffensiveWarcryEffect").clone();
            ctx.output.borrow_mut().set("AilmentWarcryEffect", max);
            ctx.skill.set_data("showAverage", true);
            ctx.set_flag("showAverage", true);
            ctx.set_flag("notAverage", false);
        } else {
            let effect = ctx.output.borrow().value("OffensiveWarcryEffect").clone();
            ctx.output.borrow_mut().set("AilmentWarcryEffect", effect);
        }
    }

    {
        let mut output = pass.output.borrow_mut();
        for key in [
            "FistOfWarDamageEffect",
            "AncestralCallDamageEffect",
            "AncestralEmpowermentDamageEffect",
            "AncestralEmpowermentCombinedDamageEffect",
        ] {
            output.set(key, 1.0);
        }
    }
    if env.mode_combat.get() {
        boost::run_combat(ctx, pass);
    }
    boost::empowered_uptime(ctx, pass);
    boost::boosted_uptime(ctx, pass);
    // The Explosive Arrow fuse calculation (`grantedEffect.explosiveArrowFunc`) never runs:
    // no granted effect in the data is named "Explosive Arrow".
}

/// `activeSkill.skillModList:Flag(nil, "Condition:WarcryMaxHit")`.
pub(super) fn warcry_max_hit(ctx: &Ctx) -> bool {
    ctx.skill_mod_list.flag(None, &["Condition:WarcryMaxHit"])
}

/// `globalOutput[key] = globalOutput[key] * factor`.
pub(super) fn scale_global(ctx: &Ctx, key: &str, factor: f64) {
    let mut global = ctx.output.borrow_mut();
    let value = global.num(key) * factor;
    global.set(key, value);
}

/// `SkillType.NeverExertable` and `SkillType.OtherThingUsesSkill` don't exist, so the Lua
/// reads `skillTypes[nil]` (nil) for them and only the other two types are checked.
fn can_be_exerted(ctx: &Ctx) -> bool {
    !ctx.skill.has_type(SkillType::Triggered) && !ctx.skill.has_type(SkillType::Retaliation)
}

/// One iteration of the `actor.activeSkillList` loop: the effect of `value` if it is an
/// exerting warcry not yet calculated for this skill.
fn apply_warcry(ctx: &Ctx, pass: &Pass, value: &SkillRef, exerted_double_damage: f64) {
    let skill = ctx.skill;
    let not_calculated = |key: &str| !ctx.output.borrow().flag(key);
    let set_global = |key: &str| ctx.output.borrow_mut().set(key, true);
    match value.granted_effect().name.as_str() {
        "Ancestral Cry" if skill.has_type(SkillType::MeleeSingleTarget) && not_calculated("AncestralCryCalculated") => {
            set_cry_timings(ctx, value, &ANCESTRAL);
            cry_uptime(ctx, value, &ANCESTRAL);
            set_global("AncestralCryCalculated");
        }
        "Infernal Cry" if skill.has_type(SkillType::Melee) && not_calculated("InfernalCryCalculated") => {
            set_global("CreateWarcryOffensiveCalcSection");
            set_cry_timings(ctx, value, &INFERNAL);
            let uptime = cry_uptime(ctx, value, &INFERNAL);
            let gain_as_fire = ctx.mod_db.sum(ModType::Base, None, &["InfernalExtraFireDamage"]);
            if gain_as_fire > 0.0 {
                let uptime = if warcry_max_hit(ctx) { 100.0 } else { uptime };
                ctx.skill_mod_list.add_mod(
                    Mod::new("DamageGainAsFire", ModType::Base, gain_as_fire * uptime / 100.0)
                        .with_source("Uptime Scaled Infernal Cry")
                        .with_flags(ModFlag::Melee),
                );
            }
            set_global("InfernalCryCalculated");
        }
        "Intimidating Cry" if skill.has_type(SkillType::Melee) && not_calculated("IntimidatingCryCalculated") => {
            set_global("CreateWarcryOffensiveCalcSection");
            set_cry_timings(ctx, value, &INTIMIDATING);
            let uptime = cry_uptime(ctx, value, &INTIMIDATING);
            intimidating_effect(ctx, pass, uptime, exerted_double_damage);
            set_global("IntimidatingCryCalculated");
        }
        "Rallying Cry" if skill.has_type(SkillType::Melee) && not_calculated("RallyingCryCalculated") => {
            set_global("CreateWarcryOffensiveCalcSection");
            set_cry_timings(ctx, value, &RALLYING);
            let uptime = cry_uptime(ctx, value, &RALLYING);
            rallying_effect(ctx, pass, uptime);
            set_global("RallyingCryCalculated");
        }
        "Seismic Cry" if skill.has_type(SkillType::Slam) && not_calculated("SeismicCryCalculated") => {
            set_global("CreateWarcryOffensiveCalcSection");
            set_cry_timings(ctx, value, &SEISMIC);
            let uptime = cry_uptime(ctx, value, &SEISMIC);
            let more_aoe = ctx.env.mod_db.sum(ModType::Base, None, &["SeismicMoreAoE"]);
            let aoe = if warcry_max_hit(ctx) {
                Mod::new("AreaOfEffect", ModType::More, more_aoe).with_source("Max Seismic Exert AoE")
            } else {
                Mod::new("AreaOfEffect", ModType::More, (more_aoe / 100.0 * uptime).floor()).with_source("Avg Seismic Exert AoE")
            };
            ctx.skill_mod_list.add_mod(aoe);
            calc_area_of_effect(ctx);
            set_global("SeismicCryCalculated");
        }
        "Battlemage's Cry" if not_calculated("BattleMageCryCalculated") => {
            set_cry_timings(ctx, value, &BATTLEMAGE);
            if skill.has_type(SkillType::Melee) {
                cry_uptime(ctx, value, &BATTLEMAGE);
            }
            set_global("BattleMageCryCalculated");
        }
        _ => {}
    }
}

/// Sets the warcry's `Duration`, `Cooldown` and `CastTime` outputs.
fn set_cry_timings(ctx: &Ctx, value: &SkillRef, cry: &Cry) {
    let (duration, cooldown, cast_time) = {
        let skill_mod_list = value.skill_mod_list();
        let skill_cfg = value.skill_cfg();
        let skill_data = value.skill_data.borrow();
        (
            calc_skill_duration(&skill_mod_list, &skill_cfg, &skill_data, ctx.env, &ctx.enemy_db),
            calc_skill_cooldown(&skill_mod_list, &skill_cfg, &skill_data).cooldown,
            calc_warcry_cast_time(&skill_mod_list, &skill_cfg, &skill_data, ctx.actor),
        )
    };
    let mut global = ctx.output.borrow_mut();
    global.set(format!("{}Duration", cry.name), duration);
    global.set(format!("{}Cooldown", cry.name), cooldown);
    global.set(format!("{}CastTime", cry.name), cast_time);
}

/// The exert count and uptime ratio of a warcry (added to `GlobalWarcryUptimeRatio`),
/// with its breakdown. Returns the uptime ratio.
fn cry_uptime(ctx: &Ctx, value: &SkillRef, cry: &Cry) -> f64 {
    let count = ctx.env.mod_db.sum(ModType::Base, None, &[cry.count_stat]);
    // `skillData.storedUses or 0 + Sum(...)`: the sum is only used when storedUses is nil.
    let stored_uses = value.data_num("storedUses").unwrap_or_else(|| {
        value.skill_mod_list().sum(ModType::Base, Some(&value.skill_cfg()), &["AdditionalCooldownUses"])
    });
    let (speed, cooldown, cast_time, ratio) = {
        let mut global = ctx.output.borrow_mut();
        global.set(cry.count, count);
        let speed = global.num("Speed");
        let cooldown = global.num(&format!("{}Cooldown", cry.name));
        let cast_time = global.num(&format!("{}CastTime", cry.name));
        let base_uptime_ratio = ((count / speed) / (cooldown + cast_time)).min(1.0) * 100.0;
        let ratio = (base_uptime_ratio * stored_uses).min(100.0);
        global.set(cry.ratio, ratio);
        global.add("GlobalWarcryUptimeRatio", ratio);
        (speed, cooldown, cast_time, ratio)
    };
    if let Some(b) = &ctx.breakdown {
        let mut lines = vec![fmt(cry.count_line, &[count.into()]), fmt("/ %.2f) ^8(attacks per second)", &[speed.into()])];
        if cast_time > 0.0 {
            lines.push(fmt("/ (%.2f ^8(warcry cooldown)", &[cooldown.into()]));
            lines.push(fmt(cry.cast_time_line, &[cast_time.into()]));
        } else {
            lines.push(fmt("/ %.2f ^8(average warcry cooldown)", &[cooldown.into()]));
        }
        lines.push(fmt("= %d%%", &[ratio.into()]));
        b.borrow_mut().set_lines(cry.ratio, lines);
    }
    ratio
}

/// Intimidating Cry: exerted hits deal double damage.
fn intimidating_effect(ctx: &Ctx, pass: &Pass, uptime: f64, exerted_double_damage: f64) {
    let cfg = Some(&pass.cfg);
    let enemy_chance = if ctx.env.mode_effective.get() {
        ctx.enemy_db.sum(ModType::Base, cfg, &["SelfDoubleDamageChance"])
    } else {
        0.0
    };
    let dd_chance =
        (ctx.skill_mod_list.sum(ModType::Base, cfg, &["DoubleDamageChance"]) + enemy_chance + exerted_double_damage).min(100.0);
    let avg_dmg = 2.0 * (1.0 - dd_chance / 100.0);
    let hit_effect = 1.0 + avg_dmg * uptime / 100.0;
    let max_hit_effect = 1.0 + avg_dmg;
    {
        let mut global = ctx.output.borrow_mut();
        global.set("IntimidatingAvgDmg", avg_dmg);
        global.set("IntimidatingHitEffect", hit_effect);
        global.set("IntimidatingMaxHitEffect", max_hit_effect);
    }
    if let Some(b) = &ctx.breakdown {
        let mut b = b.borrow_mut();
        b.set_lines("IntimidatingAvgDmg", vec![
            "Average Intimidating Cry Damage:".into(),
            fmt("%.2f%% ^8(base double damage increase to hit 100%%)", &[((1.0 - dd_chance / 100.0) * 100.0).into()]),
            fmt("x %d ^8(double damage multiplier)", &[2.0.into()]),
            fmt("= %.2f", &[avg_dmg.into()]),
        ]);
        b.set_lines("IntimidatingHitEffect", hit_effect_lines(avg_dmg, uptime, hit_effect));
    }
    scale_global(ctx, "TheoreticalOffensiveWarcryEffect", hit_effect);
    scale_global(ctx, "TheoreticalMaxOffensiveWarcryEffect", max_hit_effect);
}

/// Rallying Cry: exerted hits deal more damage per nearby ally.
fn rallying_effect(ctx: &Ctx, pass: &Pass, uptime: f64) {
    let env_db = &ctx.env.mod_db;
    let allies = env_db.sum(ModType::Base, Some(&pass.cfg), &["Multiplier:NearbyAlly"]).min(5.0);
    let per_ally = env_db.sum(ModType::Base, None, &["RallyingExertMoreDamagePerAlly"]) / 100.0;
    let avg_dmg = allies * per_ally;
    let hit_effect = 1.0 + avg_dmg * uptime / 100.0;
    let max_hit_effect = 1.0 + avg_dmg;
    {
        let mut global = ctx.output.borrow_mut();
        global.set("RallyingAvgDmg", avg_dmg);
        global.set("RallyingHitEffect", hit_effect);
        global.set("RallyingMaxHitEffect", max_hit_effect);
    }
    if let Some(b) = &ctx.breakdown {
        let mut b = b.borrow_mut();
        b.set_lines("RallyingAvgDmg", vec![
            "Average Rallying Cry Damage:".into(),
            fmt("%.2f ^8(average damage multiplier per ally)", &[per_ally.into()]),
            fmt("x %d ^8(number of nearby allies (max=5))", &[allies.into()]),
            fmt("= %.2f", &[avg_dmg.into()]),
        ]);
        b.set_lines("RallyingHitEffect", hit_effect_lines(avg_dmg, uptime, hit_effect));
    }
    scale_global(ctx, "OffensiveWarcryEffect", hit_effect);
    scale_global(ctx, "MaxOffensiveWarcryEffect", max_hit_effect);
    scale_global(ctx, "TheoreticalOffensiveWarcryEffect", hit_effect);
    scale_global(ctx, "TheoreticalMaxOffensiveWarcryEffect", max_hit_effect);
}

fn hit_effect_lines(avg_dmg: f64, uptime: f64, hit_effect: f64) -> Vec<String> {
    vec![
        fmt("1 + (%.2f ^8(average exerted damage)", &[avg_dmg.into()]),
        fmt("x %.2f) ^8(uptime %%)", &[(uptime / 100.0).into()]),
        fmt("= %.2f", &[hit_effect.into()]),
    ]
}
