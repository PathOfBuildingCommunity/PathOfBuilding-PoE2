//! Decay, burning ground from `DropsBurningGround`, the skill's own damage over time, the
//! cost per second of upfront costs and the self-hit damage (`CalcOffence.lua`, from
//! "Calculate DPS for Decay effect" to "Self hit dmg calcs").

use pob_core::{KeywordFlag, ModFlag, ModType, SkillType, Table, Value};

use super::helpers::calc_resist_for_type;
use super::{Ctx, DMG_TYPES, is_elemental, push_line, self_hit};
use crate::breakdown::{self, EffMultExtra, fmt};
use crate::calc_tools::mod_mult;
use crate::mod_store::ModCfg;

pub(super) fn run(ctx: &mut Ctx) {
    decay(ctx);
    burning_ground(ctx);
    skill_dot(ctx);
    cost_per_second(ctx);
    self_hit::run(ctx);
}

/// `skillData.decay`: the Decay debuff's DPS and duration.
fn decay(ctx: &Ctx) {
    let Some(decay) = ctx.skill.data_num("decay") else {
        return;
    };
    if !ctx.can_deal("Chaos") {
        return;
    }
    ctx.set_flag("decay", true);
    let mut dot_cfg = skill_based_cfg(&ctx.skill_cfg);
    dot_cfg.flags = ModFlag::Dot;
    dot_cfg.keyword_flags = (ctx.skill_cfg.keyword_flags & !KeywordFlag::Hit) | KeywordFlag::ChaosDot;
    ctx.skill.named_cfgs.borrow_mut().insert("decay".into(), dot_cfg.clone());
    let mut eff_mult = 1.0;
    if ctx.env.mode_effective.get() {
        let resist = calc_resist_for_type(ctx, "Chaos", Some(&dot_cfg));
        let names = ["DamageTaken", "DamageTakenOverTime", "ChaosDamageTaken", "ChaosDamageTakenOverTime"];
        let taken_inc = ctx.enemy_db.sum(ModType::Inc, None, &names);
        let taken_more = ctx.enemy_db.more(None, &names);
        eff_mult = (1.0 - resist / 100.0) * (1.0 + taken_inc / 100.0) * taken_more;
        ctx.output.borrow_mut().set("DecayEffMult", eff_mult);
        if let Some(b) = &ctx.breakdown
            && eff_mult != 1.0
        {
            let source = source_res(ctx, "Chaos");
            let lines = breakdown::eff_mult("Chaos", resist, 0.0, taken_inc, eff_mult, taken_more, Some(&source), true, EffMultExtra::default());
            b.borrow_mut().set_lines("DecayEffMult", lines);
        }
    }
    let sml = &ctx.skill_mod_list;
    let inc = sml.sum(ModType::Inc, Some(&dot_cfg), &["Damage", "ChaosDamage"]);
    let more = sml.more(Some(&dot_cfg), &["Damage", "ChaosDamage"]);
    // The Lua queries with `dotTypeCfg`, an undefined global here, so the cfg is nil.
    let mult = sml
        .override_num(None, &["DotMultiplier"])
        .unwrap_or_else(|| sml.sum(ModType::Base, None, &["DotMultiplier"]) + sml.sum(ModType::Base, None, &["ChaosDotMultiplier"]));
    let dps = decay * (1.0 + inc / 100.0) * more * (1.0 + mult / 100.0) * eff_mult;
    let duration = 8.0 * ctx.debuff_duration_mult;
    {
        let mut out = ctx.output.borrow_mut();
        out.set("DecayDPS", dps);
        out.set("DecayDuration", duration);
    }
    let Some(b) = &ctx.breakdown else {
        return;
    };
    let mut lines = Vec::new();
    breakdown::dot(&mut lines, decay, inc, more, Some(mult), 1.0, 1.0, eff_mult, dps);
    b.borrow_mut().set_lines("DecayDPS", lines);
    if duration == 8.0 {
        return;
    }
    let mut lines = vec![fmt("%.2fs ^8(base duration)", &[8.0.into()])];
    if ctx.debuff_duration_mult != 1.0 {
        lines.push(fmt("/ %.2f ^8(debuff expires slower/faster)", &[(1.0 / ctx.debuff_duration_mult).into()]));
    }
    lines.push(fmt("= %.2fs", &[duration.into()]));
    b.borrow_mut().set_lines("DecayDuration", lines);
}

/// The burning ground dropped by `DropsBurningGround` mods.
fn burning_ground(ctx: &Ctx) {
    let base = ctx.mod_db.sum(ModType::Base, None, &["DropsBurningGround"]);
    if base <= 0.0 || !ctx.can_deal("Fire") {
        return;
    }
    let dot_cfg = ModCfg::flags(ModFlag::Dot);
    let dot_taken_cfg = dot_cfg.clone();
    let mut dot_type_cfg = dot_cfg.clone();
    dot_type_cfg.keyword_flags |= KeywordFlag::FireDot;
    let mut eff_mult = 1.0;
    if ctx.env.mode_effective.get() {
        let resist = calc_resist_for_type(ctx, "Fire", Some(&dot_type_cfg));
        let names = ["DamageTaken", "DamageTakenOverTime", "FireDamageTaken", "FireDamageTakenOverTime", "ElementalDamageTaken"];
        let taken_inc = ctx.enemy_db.sum(ModType::Inc, Some(&dot_taken_cfg), &names);
        let taken_more = ctx.enemy_db.more(Some(&dot_taken_cfg), &names);
        eff_mult = (1.0 - resist / 100.0) * (1.0 + taken_inc / 100.0) * taken_more;
    }
    let db = &ctx.mod_db;
    let cfg = Some(&dot_type_cfg);
    let names = ["Damage", "FireDamage", "ElementalDamage"];
    let inc = db.sum(ModType::Inc, cfg, &names);
    let more = db.more(cfg, &names);
    let mult = db
        .override_num(cfg, &["DotMultiplier"])
        .unwrap_or_else(|| db.sum(ModType::Base, cfg, &["DotMultiplier"]) + db.sum(ModType::Base, cfg, &["FireDotMultiplier"]));
    let total = base * (1.0 + inc / 100.0) * more * (1.0 + mult / 100.0) * eff_mult;
    let mut out = ctx.output.borrow_mut();
    if out.get("BurningGroundDPS").is_none_or(|dps| dps < total) {
        out.set("BurningGroundDPS", total);
        out.set("BurningGroundFromIgnite", false);
    }
}

/// The skill's own damage over time (`skillData.<Type>Dot`) and `TotalDot`.
fn skill_dot(ctx: &Ctx) {
    let skill = ctx.skill;
    let mut dot_cfg = skill_based_cfg(&ctx.skill_cfg);
    dot_cfg.flags = ModFlag::Dot | ctx.skill_cfg.flags;
    dot_cfg.keyword_flags = ctx.skill_cfg.keyword_flags & !KeywordFlag::Hit;
    for (flag, data_key) in [
        (ModFlag::Area, "dotIsArea"),
        (ModFlag::Projectile, "dotIsProjectile"),
        (ModFlag::Spell, "dotIsSpell"),
        (ModFlag::Attack, "dotIsAttack"),
        (ModFlag::Hit, "dotIsHit"),
    ] {
        if dot_cfg.flags & flag == flag && !skill.data_flag(data_key) {
            dot_cfg.flags &= !flag;
        }
    }
    // spell_damage_modifiers_apply_to_skill_dot does not apply to enemy damage taken.
    let mut dot_taken_cfg = dot_cfg.clone();
    if skill.data_flag("dotIsSpell") {
        dot_taken_cfg.flags &= !ModFlag::Spell;
    }
    ctx.skill.named_cfgs.borrow_mut().insert("dot".into(), dot_cfg.clone());
    ctx.output.borrow_mut().set("TotalDotInstance", 0.0);
    // `runSkillFunc("preDotFunc")`: no granted effect defines a `preDotFunc`.

    let cap = pob_data::global().misc_num("DotDpsCap");
    for damage_type in DMG_TYPES {
        let mut dot_type_cfg = dot_cfg.clone();
        dot_type_cfg.keyword_flags |= KeywordFlag::from_name(&format!("{damage_type}Dot")).expect("dot keyword flag");
        ctx.skill.named_cfgs.borrow_mut().insert(format!("dot{damage_type}"), dot_type_cfg.clone());
        damage_type_dot(ctx, damage_type, &dot_type_cfg, &dot_taken_cfg, cap);
    }
    total_dot(ctx, &dot_cfg, cap);
}

/// One damage type of the skill's damage over time.
fn damage_type_dot(ctx: &Ctx, damage_type: &str, dot_type_cfg: &ModCfg, dot_taken_cfg: &ModCfg, cap: f64) {
    let dot_key = format!("{damage_type}Dot");
    let base_val = if ctx.can_deal(damage_type) { ctx.skill.data_num(&dot_key).unwrap_or(0.0) } else { 0.0 };
    let existing = ctx.output.borrow().get(&dot_key);
    if base_val <= 0.0 && existing.unwrap_or(0.0) <= 0.0 {
        return;
    }
    ctx.set_flag("dot", true);
    let elemental = is_elemental(damage_type);
    let mut eff_mult = 1.0;
    if ctx.env.mode_effective.get() {
        let enemy_db = &ctx.enemy_db;
        let taken_cfg = Some(dot_taken_cfg);
        let taken = [
            "DamageTaken".to_string(),
            "DamageTakenOverTime".to_string(),
            format!("{damage_type}DamageTaken"),
            format!("{damage_type}DamageTakenOverTime"),
        ];
        let taken: Vec<&str> = taken.iter().map(String::as_str).collect();
        let elemental_inc = if elemental { enemy_db.sum(ModType::Inc, taken_cfg, &["ElementalDamageTaken"]) } else { 0.0 };
        let taken_inc = enemy_db.sum(ModType::Inc, taken_cfg, &taken) + elemental_inc;
        let elemental_more = if elemental { enemy_db.more(taken_cfg, &["ElementalDamageTaken"]) } else { 1.0 };
        let taken_more = enemy_db.more(taken_cfg, &taken) * elemental_more;
        let resist = if damage_type == "Physical" {
            let cap = pob_data::global().misc_num("EnemyPhysicalDamageReductionCap");
            enemy_db.sum(ModType::Base, None, &["PhysicalDamageReduction"]).min(cap).max(0.0)
        } else {
            calc_resist_for_type(ctx, damage_type, Some(dot_type_cfg))
        };
        eff_mult = (1.0 - resist / 100.0) * (1.0 + taken_inc / 100.0) * taken_more;
        let eff_key = format!("{damage_type}DotEffMult");
        ctx.output.borrow_mut().set(eff_key.as_str(), eff_mult);
        if let Some(b) = &ctx.breakdown
            && eff_mult != 1.0
        {
            let source = source_res(ctx, damage_type);
            let lines = breakdown::eff_mult(damage_type, resist, 0.0, taken_inc, eff_mult, taken_more, Some(&source), true, EffMultExtra::default());
            b.borrow_mut().set_lines(eff_key, lines);
        }
    }
    let sml = &ctx.skill_mod_list;
    let type_cfg = Some(dot_type_cfg);
    let type_damage = format!("{damage_type}Damage");
    let mut names = vec!["Damage", type_damage.as_str()];
    if elemental {
        names.push("ElementalDamage");
    }
    let mut inc = sml.sum(ModType::Inc, type_cfg, &names);
    if sml.flag(None, &["dotIsHeraldOfAsh"]) {
        inc -= sml.sum(ModType::Inc, Some(&ctx.skill_cfg), &names);
    }
    let more = sml.more(type_cfg, &names);
    let mult = sml.override_num(type_cfg, &["DotMultiplier"]).unwrap_or_else(|| {
        sml.sum(ModType::Base, type_cfg, &["DotMultiplier"]) + sml.sum(ModType::Base, type_cfg, &[&format!("{damage_type}DotMultiplier")])
    });
    let aura = if ctx.skill.has_type(SkillType::Aura) && !ctx.skill.has_type(SkillType::RemoteMined) {
        mod_mult(sml, type_cfg, &["AuraEffect"]) * mod_mult(sml, Some(&ctx.skill_cfg), &["Magnitude"])
    } else {
        1.0
    };
    let total = base_val * (1.0 + inc / 100.0) * more * (1.0 + mult / 100.0) * aura * eff_mult;
    {
        let mut out = ctx.output.borrow_mut();
        let instance = out.num("TotalDotInstance");
        match existing.filter(|v| *v != 0.0) {
            None => {
                out.set(dot_key.as_str(), total);
                out.set("TotalDotInstance", (instance + total).min(cap));
            }
            Some(existing) => out.set("TotalDotInstance", (instance + total + existing).min(cap)),
        }
    }
    if let Some(b) = &ctx.breakdown {
        let mut lines = Vec::new();
        breakdown::dot(&mut lines, base_val, inc, more, Some(mult), 1.0, aura, eff_mult, total);
        b.borrow_mut().set_lines(dot_key, lines);
    }
}

/// `TotalDot` and `TotalDotCalcSection`: stacking dots, ground effects or a single instance.
fn total_dot(ctx: &Ctx, dot_cfg: &ModCfg, cap: f64) {
    let sml = &ctx.skill_mod_list;
    if sml.flag(None, &["DotCanStack"]) {
        ctx.set_flag("DotCanStack", true);
        stacking_dot(ctx, dot_cfg, cap);
        return;
    }
    let ground = if sml.flag(None, &["dotIsBurningGround"]) {
        Some(("BurningGroundDPS", Some("BurningGroundFromIgnite")))
    } else if sml.flag(None, &["dotIsCausticGround"]) {
        Some(("CausticGroundDPS", Some("CausticGroundFromPoison")))
    } else if sml.flag(None, &["dotIsCorruptingBlood"]) {
        Some(("CorruptingBloodDPS", None))
    } else {
        None
    };
    let Some((dps_key, from_ailment_key)) = ground else {
        if sml.flag(None, &["DotCanStackAsTotems"]) && ctx.flag("totem") {
            ctx.set_flag("DotCanStack", true);
        }
        let mut out = ctx.output.borrow_mut();
        let instance = out.num("TotalDotInstance");
        out.set("TotalDot", instance);
        out.set("TotalDotCalcSection", instance);
        return;
    };
    let mut out = ctx.output.borrow_mut();
    let instance = out.num("TotalDotInstance");
    out.set("TotalDot", 0.0);
    out.set("TotalDotCalcSection", instance);
    let current = out.get(dps_key);
    if current.is_none_or(|dps| dps < instance) {
        out.set(dps_key, current.unwrap_or(0.0).max(instance));
        if let Some(key) = from_ailment_key {
            out.set(key, false);
        }
    }
}

/// `TotalDot` of a skill whose damage over time instances stack.
fn stacking_dot(ctx: &Ctx, dot_cfg: &ModCfg, cap: f64) {
    let mut out = ctx.output.borrow_mut();
    // Mines and traps (Blastchain Mine Support, ...) apply the dot at their laying or throwing rate.
    let speed = if dot_cfg.keyword_flags & KeywordFlag::Mine != 0 {
        out.num("MineLayingSpeed")
    } else if dot_cfg.keyword_flags & KeywordFlag::Trap != 0 {
        out.num("TrapThrowingSpeed")
    } else {
        out.num("Speed")
    };
    let instance = out.num("TotalDotInstance");
    let duration = out.num("Duration");
    let dps_multiplier = out.num("DpsMultiplier");
    let quantity_multiplier = ctx.quantity_multiplier;
    let total = (instance * speed * duration * dps_multiplier * quantity_multiplier).min(cap);
    out.set("TotalDot", total);
    out.set("TotalDotCalcSection", total);
    let Some(b) = &ctx.breakdown else {
        return;
    };
    let mut lines = vec![
        fmt("%.1f ^8(Damage per Instance)", &[instance.into()]),
        fmt("x %.2f ^8(hits per second)", &[speed.into()]),
        fmt("x %.2f ^8(skill duration)", &[duration.into()]),
    ];
    if dps_multiplier != 1.0 {
        lines.push(fmt("x %g ^8(DPS multiplier for this skill)", &[dps_multiplier.into()]));
    }
    if quantity_multiplier > 1.0 {
        lines.push(fmt("x %g ^8(quantity multiplier for this skill)", &[quantity_multiplier.into()]));
    }
    lines.push(fmt("= %.1f", &[total.into()]));
    b.borrow_mut().set_lines("TotalDot", lines);
}

/// The cost per second of skills whose costs are only paid upfront (link skills, ...).
fn cost_per_second(ctx: &Ctx) {
    for cost in &ctx.costs {
        let resource = cost.resource;
        let eb = ctx.env.mod_db.flag(None, &["EnergyShieldProtectsMana"]);
        let has_cost = {
            let out = ctx.output.borrow();
            // `not (EB and skillModList:Sum(...))`: the sum is a number and always truthy,
            // so only `EB` decides.
            cost.upfront
                && out.flag(&format!("{resource}HasCost"))
                && out.num(&format!("{resource}Cost")) > 0.0
                && !(out.flag(&format!("{resource}PerSecondHasCost")) && !eb)
                && (out.num("Speed") > 0.0 || out.flag("Cooldown"))
        };
        if !has_cost {
            continue;
        }
        let used_resource = if eb && resource == "Mana" { "ES" } else { resource };
        let (use_speed, time_type) = cost_use_speed(ctx);
        let per_second_key = format!("{used_resource}PerSecondCost");
        let per_second = {
            let mut out = ctx.output.borrow_mut();
            out.set(format!("{used_resource}PerSecondHasCost"), true);
            let per_second = out.num(&per_second_key) + out.num(&format!("{resource}Cost")) * use_speed;
            out.set(per_second_key.as_str(), per_second);
            per_second
        };
        let Some(b) = &ctx.breakdown else {
            continue;
        };
        let mut lines = b.borrow().get(&format!("{resource}Cost")).and_then(Value::as_table).cloned().unwrap_or_else(Table::new);
        lines.seq.pop();
        b.borrow_mut().set(per_second_key.as_str(), Value::table(lines));
        push_line(b, &per_second_key, fmt(&format!("x %.2f ^8({time_type} speed)"), &[use_speed.into()]));
        push_line(b, &per_second_key, fmt("= %.2f per second", &[per_second.into()]));
    }
}

/// `useSpeed` and `timeType`: how often an upfront cost is paid.
fn cost_use_speed(ctx: &Ctx) -> (f64, &'static str) {
    let sml = &ctx.skill_mod_list;
    let max_unleash = sml.flag(None, &["HasSeals"]) && sml.flag(None, &["DamageSeal"]) && sml.flag(None, &["UseMaxUnleash"]);
    let out = ctx.output.borrow();
    let repeats = out.get("Repeats").unwrap_or(1.0);
    let cooldown = out.get("Cooldown").filter(|c| *c > 0.0);
    if ctx.flag("trap") || ctx.flag("mine") {
        let pre_speed = out.get("TrapThrowingSpeed").or_else(|| out.get("MineLayingSpeed"));
        let cooldown = out.get("TrapCooldown").or_else(|| out.get("Cooldown"));
        let use_speed = match cooldown {
            Some(c) if c > 0.0 => 1.0 / c,
            _ => pre_speed.unwrap_or(f64::NAN),
        };
        return (use_speed, if ctx.flag("trap") { "trap throwing" } else { "mine laying" });
    }
    if ctx.flag("totem") {
        let placement = out.num("TotemPlacementSpeed");
        let speed = match cooldown {
            Some(c) if placement <= 0.0 => 1.0 / c,
            _ => placement,
        };
        return (speed / repeats, "totem placement");
    }
    if max_unleash {
        let hit_time = ctx.env.player.main_skill().and_then(|s| s.data_num("hitTimeOverride")).unwrap_or(f64::NAN);
        return (hit_time / repeats, "full unleash");
    }
    // Crossbows pay the cost on reload, once every bolt is fired.
    if let Some(reload) = out.get("EffectiveReloadTime") {
        let use_speed = if out.flag("EffectiveBoltCount") { 1.0 / (out.num("TotalFiringTime") + reload) } else { 0.0 };
        return (use_speed, "effective reload");
    }
    let speed = out.num("Speed");
    let use_speed = match cooldown {
        Some(c) if speed <= 0.0 => 1.0 / c,
        _ => speed,
    };
    let time_type = if ctx.skill.data_flag("triggered") {
        "trigger"
    } else if ctx.flag("totem") {
        "totem placement"
    } else if ctx.flag("attack") {
        "attack"
    } else {
        "cast"
    };
    (use_speed / repeats, time_type)
}

/// A dot cfg carrying the skill identity fields of `skillCfg`, with no flags yet.
fn skill_based_cfg(skill_cfg: &ModCfg) -> ModCfg {
    ModCfg {
        skill_name: skill_cfg.skill_name.clone(),
        skill_part: skill_cfg.skill_part,
        skill_types: skill_cfg.skill_types.clone(),
        summon_skill_name: skill_cfg.summon_skill_name.clone(),
        slot_name: skill_cfg.slot_name.clone(),
        ..Default::default()
    }
}

/// The `sourceRes` label of an effective DPS modifier breakdown.
fn source_res(ctx: &Ctx, damage_type: &str) -> String {
    let flag = format!("Enemy{damage_type}ResistEqualToYours");
    if ctx.env.mod_db.flag(None, &[&flag]) {
        return format!("Your {damage_type} Resistance");
    }
    if ctx.env.party_members().is_some_and(|p| p.mod_db().flag(None, &[&flag])) {
        return format!("Party Member {damage_type} Resistance");
    }
    damage_type.to_string()
}
