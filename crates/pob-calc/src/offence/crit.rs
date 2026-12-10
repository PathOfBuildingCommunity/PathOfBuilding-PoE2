//! Crit chance, crit multiplier and their combined effect, triple and double damage and
//! the DPS multiplier of a damage pass (`CalcOffence.lua`, "Calculate crit chance, crit
//! multiplier, and their combined effect" up to the hit rate).

use pob_core::common::{floor_to, round, round_to};
use pob_core::{Mod, ModType};

use super::warcry::warcry_max_hit;
use super::{Ctx, Pass};
use crate::breakdown::fmt;
use crate::calc_tools::mod_mult;
use crate::model::{ActorRef, OutputRef, TableExt};

pub(super) fn run_pass(ctx: &mut Ctx, pass: &Pass) {
    let inevitable_crits = crit_chance(ctx, pass);
    crit_multiplier(ctx, pass, inevitable_crits);
    scaled_damage_effect(ctx, pass);
    dps_multiplier(ctx, pass);
}

/// Sets the pass's crit chance outputs. Returns `inevitableCrits`.
fn crit_chance(ctx: &Ctx, pass: &Pass) -> bool {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&pass.cfg);
    if sml.flag(cfg, &["NeverCrit"]) {
        set_no_crit(&pass.output);
        return false;
    }
    if sml.flag(cfg, &["SpellSkillsCannotDealCriticalStrikesExceptOnFinalRepeat"]) {
        final_repeat_crit_chance(ctx, pass);
        return false;
    }

    let mut crit_override = sml.override_num(cfg, &["CritChance"]);
    if sml.flag(cfg, &["MainHandCritIsEqualToParent"]) {
        crit_override = ctx.actor.parent().and_then(|parent| main_hand_crit_chance(&parent));
    } else if sml.flag(cfg, &["MainHandCritIsEqualToPartyMember"]) {
        crit_override = ctx.actor.party_members().map(|party| main_hand_crit_chance(&party).unwrap_or(0.0));
    }
    let mut base_crit = crit_override.or_else(|| pass.source(ctx.skill).borrow().opt_num("CritChance")).unwrap_or(0.0);

    let base_crit_from_main_hand = sml.flag(cfg, &["BaseCritFromMainHand"]);
    let base_crit_from_parent_main_hand = sml.flag(cfg, &["AttackCritIsEqualToParentMainHand"]);
    if let Some(base_override) = sml.override_num(cfg, &["CritChanceBase"]) {
        base_crit = base_override;
    } else if base_crit_from_main_hand {
        // A nil weapon crit chance makes the Lua arithmetic below error; 0 is used instead.
        base_crit = ctx.actor.weapon_data1().borrow().opt_num("CritChance").unwrap_or(0.0);
    } else if base_crit_from_parent_main_hand {
        base_crit = ctx.actor.parent().and_then(|p| p.weapon_data1().borrow().opt_num("CritChance")).unwrap_or(base_crit);
    }

    let set = |key: &str, value: f64| pass.output.borrow_mut().set(key, value);
    if crit_override == Some(100.0) {
        set("PreEffectiveCritChance", 100.0);
        set("PreBifurcateCritChance", 100.0);
        set("CritChance", 100.0);
        return false;
    }

    let effective = ctx.env.mode_effective.get();
    let (mut base, mut inc, mut more, mut enemy_crit_chance) = (0.0, 0.0, 1.0, 0.0);
    if crit_override.is_none() {
        base = sml.sum(ModType::Base, cfg, &["CritChance"]);
        if effective {
            enemy_crit_chance = ctx.enemy_db.sum(ModType::Base, None, &["SelfCritChance"]);
        }
        let enemy_inc = if effective { ctx.enemy_db.sum(ModType::Inc, None, &["SelfCritChance"]) } else { 0.0 };
        inc = sml.sum(ModType::Inc, cfg, &["CritChance"]) + enemy_inc;
        more = sml.more(cfg, &["CritChance"]);
    }
    // The game uses an integer permyriad chance for each critical strike roll.
    let mut crit = round(((base_crit + base) * (1.0 + inc / 100.0) * more + enemy_crit_chance) * 100.0) / 100.0;
    set("CritChance", crit);
    let pre_cap_crit_chance = crit;
    let cap = sml.override_num(None, &["CritChanceCap"]).unwrap_or_else(|| sml.sum(ModType::Base, cfg, &["CritChanceCap"]));
    crit = crit.min(cap);
    if base_crit + base > 0.0 {
        crit = crit.max(0.0);
    }
    set("CritChance", crit);
    let pre_effective_crit_chance = crit;
    set("PreEffectiveCritChance", crit);
    let pre_hit_check_crit_chance = crit;
    let accuracy_hit_chance = pass.output.borrow().num("AccuracyHitChance");
    if effective {
        // A crit from a hit that checks accuracy rolls accuracy again; a miss turns it into
        // a normal hit.
        crit = crit * accuracy_hit_chance / 100.0;
        set("CritChance", crit);
    }
    let pre_lucky_crit_chance = crit;
    let lucky = effective && sml.flag(cfg, &["CritChanceLucky"]);
    if lucky {
        crit = (1.0 - (1.0 - crit / 100.0).powi(2)) * 100.0;
        set("CritChance", crit);
    }
    set("PreBifurcateCritChance", crit);
    let pre_bifurcate_crit_chance = crit;
    let bifurcate = effective && sml.flag(cfg, &["BifurcateCrit"]);
    if bifurcate {
        crit = (1.0 - (1.0 - crit / 100.0).powi(2)) * 100.0;
        set("CritChance", crit);
    }
    let pre_inevitable_crit_chance = crit;
    let inevitable_crits = effective && sml.flag(cfg, &["InevitableCriticalHits"]) && crit > 0.0;
    if inevitable_crits {
        inevitable_crit_bonus(ctx, pass, crit, pre_bifurcate_crit_chance);
        crit = 100.0;
        set("CritChance", crit);
    }

    let Some(b) = &pass.breakdown else { return inevitable_crits };
    if crit == base_crit {
        return inevitable_crits;
    }
    let source = if base_crit_from_main_hand {
        " from main weapon"
    } else if base_crit_from_parent_main_hand {
        " from parent main weapon"
    } else {
        ""
    };
    let mut lines = Vec::new();
    if base != 0.0 {
        lines.push(fmt("(%g + %g) ^8(base%s)", &[base_crit.into(), base.into(), source.into()]));
    } else {
        lines.push(fmt("%g ^8(base%s)", &[(base_crit + base).into(), source.into()]));
    }
    if inc != 0.0 {
        lines.push(fmt("x %.2f", &[(1.0 + inc / 100.0).into()]) + " ^8(increased/reduced)");
    }
    if more != 1.0 {
        lines.push(fmt("x %.2f", &[more.into()]) + " ^8(more/less)");
    }
    if enemy_crit_chance != 0.0 {
        lines.push(fmt("+ %g ^8(Critical Weakness)", &[enemy_crit_chance.into()]));
    }
    lines.push(fmt("= %.2f%% ^8(crit chance)", &[pre_effective_crit_chance.into()]));
    if pre_cap_crit_chance > 100.0 {
        let over_cap = pre_cap_crit_chance - 100.0;
        lines.push(fmt(
            "Crit is overcapped by %.2f%% (%d%% increased Critical Hit Chance)",
            &[over_cap.into(), (over_cap / more / (base_crit + base) * 100.0).into()],
        ));
    }
    b.borrow_mut().set_lines("PreEffectiveCritChance", lines.clone());
    if effective && accuracy_hit_chance < 100.0 {
        lines.push(String::new());
        lines.push("Crit confirmation roll:".into());
        lines.push(fmt("%.2f%%", &[pre_hit_check_crit_chance.into()]));
        lines.push(fmt("x %.2f ^8(chance to hit)", &[(accuracy_hit_chance / 100.0).into()]));
        lines.push(fmt("= %.2f%%", &[pre_lucky_crit_chance.into()]));
    }
    if lucky {
        lines.push("Crit Chance is Lucky:".into());
        let chance = pre_lucky_crit_chance / 100.0;
        lines.push(fmt("1 - (1 - %.4f) x (1 - %.4f)", &[chance.into(), chance.into()]));
        lines.push(fmt("= %.2f%%", &[pre_bifurcate_crit_chance.into()]));
    }
    if bifurcate {
        lines.push("Critical Strike Bifurcates:".into());
        let chance = pre_bifurcate_crit_chance / 100.0;
        lines.push(fmt("1 - (1 - %.4f) x (1 - %.4f)", &[chance.into(), chance.into()]));
        lines.push(fmt("= %.2f%%", &[pre_inevitable_crit_chance.into()]));
    }
    if inevitable_crits {
        lines.push("Inevitable Critical Hits:".into());
        lines.push("= 100% ^8(override)".into());
    }
    b.borrow_mut().set_lines("CritChance", lines);
    inevitable_crits
}

fn set_no_crit(output: &OutputRef) {
    let mut output = output.borrow_mut();
    output.set("PreEffectiveCritChance", 0.0);
    output.set("CritChance", 0.0);
    output.set("CritMultiplier", 0.0);
    output.set("BonusCritDotMultiplier", 0.0);
    output.set("CritEffect", 1.0);
}

/// Spells that can only crit on their final repeat.
fn final_repeat_crit_chance(ctx: &Ctx, pass: &Pass) {
    let repeats = pass.output.borrow().get("Repeats").unwrap_or(1.0);
    if repeats == 1.0 {
        set_no_crit(&pass.output);
        return;
    }
    if !ctx.skill_mod_list.flag(Some(&pass.cfg), &["SpellSkillsAlwaysDealCriticalStrikesOnFinalRepeat"]) {
        return;
    }
    let repeat_mode = ctx.env.config_input().opt_str("repeatMode");
    let chance = match repeat_mode {
        Some("None") => 0.0,
        Some("AVERAGE") => 100.0 / repeats,
        _ => 100.0,
    };
    {
        let mut output = pass.output.borrow_mut();
        output.set("PreEffectiveCritChance", chance);
        output.set("CritChance", chance);
    }
    if let Some(b) = &pass.breakdown
        && repeat_mode == Some("AVERAGE")
    {
        b.borrow_mut().set_lines("CritChance", vec![
            fmt("100%%", &[]),
            fmt("/ %d ^8(number of repeats)", &[repeats.into()]),
            fmt("= %.2f%% average critical strike chance", &[chance.into()]),
        ]);
    }
}

/// `actor.output.MainHand.CritChance`, falling back to `actor.weaponData1.CritChance`.
fn main_hand_crit_chance(actor: &ActorRef) -> Option<f64> {
    let main_hand = actor.output().borrow().child("MainHand");
    main_hand
        .and_then(|hand| hand.borrow().get("CritChance"))
        .or_else(|| actor.weapon_data1().borrow().opt_num("CritChance"))
}

/// Inevitable Critical Hits: every hit crits, but crits after a roll-down deal less
/// bonus damage. Adds the resulting less crit damage mod.
fn inevitable_crit_bonus(ctx: &Ctx, pass: &Pass, crit: f64, pre_bifurcate_crit_chance: f64) {
    // Lucky crits use their effective crit chance without an extra roll-down penalty.
    // Bifurcated crits roll twice per roll-down; only both rolls failing advances the penalty.
    let crit_chance = crit / 100.0;
    let non_crit_chance = 1.0 - crit_chance;
    let mut bonus_multiplier = crit_chance
        + 0.7 * non_crit_chance * crit_chance
        + 0.4 * non_crit_chance.powf(2.0) * crit_chance
        + 0.1 * non_crit_chance.powf(3.0) * crit_chance;
    if ctx.skill_mod_list.flag(Some(&pass.cfg), &["BifurcateCrit"]) {
        // The terminating stage can crit twice, so its bonus scales with the expected
        // number of crits on that stage.
        bonus_multiplier = bonus_multiplier * 2.0 * pre_bifurcate_crit_chance / crit;
        pass.output.borrow_mut().set("CritBifurcates", pre_bifurcate_crit_chance.powi(2) / crit);
    }
    // Rounded like the damage calculation rounds it, so the breakdown matches.
    let less_crit_bonus = round_to((1.0 - bonus_multiplier) * -100.0, 0);
    ctx.skill_mod_list.add_mod(Mod::new("CritMultiplier", ModType::More, less_crit_bonus).with_source("Tree:55135"));
}

/// The crit multiplier and the combined crit effect, unless the crit chance step already
/// set `CritEffect`.
fn crit_multiplier(ctx: &Ctx, pass: &Pass, inevitable_crits: bool) {
    if pass.output.borrow().flag("CritEffect") {
        return;
    }
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&pass.cfg);
    if sml.flag(cfg, &["NoCritMultiplier"]) {
        pass.output.borrow_mut().set("CritMultiplier", 1.0);
    } else {
        let multiplier = 1.0 + extra_crit_damage(ctx, pass, inevitable_crits).max(0.0);
        pass.output.borrow_mut().set("CritMultiplier", multiplier);
    }
    let (crit_chance, multiplier) = {
        let output = pass.output.borrow();
        (output.num("CritChance") / 100.0, output.num("CritMultiplier"))
    };
    let crit_effect = 1.0 - crit_chance + crit_chance * multiplier;
    let bonus_dot = (sml.sum(ModType::Base, cfg, &["CritMultiplier"]) - 50.0)
        * sml.sum(ModType::Base, cfg, &["CritMultiplierAppliesToDegen"])
        / 10000.0;
    {
        let mut output = pass.output.borrow_mut();
        output.set("CritEffect", crit_effect);
        output.set("BonusCritDotMultiplier", bonus_dot);
    }
    if crit_effect == 1.0 {
        return;
    }
    if let Some(b) = &pass.breakdown {
        b.borrow_mut().set_lines("CritEffect", vec![
            fmt("(1 - %.4f) ^8(portion of damage from non-crits)", &[crit_chance.into()]),
            fmt("+ [ (%.4f x %g) ^8(portion of damage from crits)", &[crit_chance.into(), multiplier.into()]),
            fmt("= %.3f", &[crit_effect.into()]),
        ]);
    }
}

/// The extra damage of crits (the crit multiplier minus 1), including bifurcated crits and
/// the enemy's extra crit damage taken.
fn extra_crit_damage(ctx: &Ctx, pass: &Pass, inevitable_crits: bool) -> f64 {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&pass.cfg);
    let base = sml.sum(ModType::Base, cfg, &["CritMultiplier"]) / 100.0;
    let inc = 1.0 + sml.sum(ModType::Inc, cfg, &["CritMultiplier"]) / 100.0;
    let more = sml.more(cfg, &["CritMultiplier"]);
    let mut extra_damage = base * inc * more;
    if let Some(multi_override) = sml.override_num(Some(&ctx.skill_cfg), &["CritMultiplier"]) {
        extra_damage = multi_override / 100.0;
    }
    pass.output.borrow_mut().set("PreEffectiveCritMultiplier", 1.0 + extra_damage);

    let effective = ctx.env.mode_effective.get();
    if effective && sml.flag(cfg, &["BifurcateCrit"]) && !inevitable_crits {
        extra_damage += bifurcated_crit_bonus(ctx, pass, extra_damage);
    }
    if !effective {
        return extra_damage;
    }
    let enemy_db = &ctx.enemy_db;
    let enemy_inc = 1.0 + enemy_db.sum(ModType::Inc, None, &["SelfCritMultiplier"]) / 100.0;
    extra_damage += enemy_db.sum(ModType::Base, None, &["SelfCritMultiplier"]) / 100.0;
    extra_damage = round_to(extra_damage * enemy_inc, 2);
    if let Some(b) = &pass.breakdown
        && enemy_inc != 1.0
    {
        let additional = (enemy_db.sum(ModType::Base, None, &["SelfCritMultiplier"])
            + sml.sum(ModType::Base, cfg, &["CritMultiplier"]))
            / 100.0;
        b.borrow_mut().set_lines("CritMultiplier", vec![
            fmt("%d%% ^8(additional extra damage)", &[additional.into()]),
            fmt("x %.2f ^8(increased/reduced extra crit damage taken by enemy)", &[enemy_inc.into()]),
            fmt("= %d%% ^8(extra crit damage)", &[(extra_damage * 100.0).into()]),
        ]);
    }
    extra_damage
}

/// Bifurcated crits roll twice and add the multiplier for each crit. Returns the extra
/// damage they add and adds their crit multiplier mod.
fn bifurcated_crit_bonus(ctx: &Ctx, pass: &Pass, extra_damage: f64) -> f64 {
    let (crit_chance_percentage, effective_crit_chance) = {
        let output = pass.output.borrow();
        (output.num("PreBifurcateCritChance"), output.num("CritChance"))
    };
    let both_crit_chance = crit_chance_percentage.powi(2) / 100.0;
    let conditional_chance = if effective_crit_chance > 0.0 { both_crit_chance / effective_crit_chance } else { 0.0 };
    pass.output.borrow_mut().set("CritBifurcates", 1.0 + conditional_chance);
    if let Some(b) = &pass.breakdown {
        b.borrow_mut().set_lines("CritBifurcates", vec![
            fmt("%.2f%% ^8(pre-bifurcate crit chance)", &[crit_chance_percentage.into()]),
            fmt("x %.2f%%", &[crit_chance_percentage.into()]),
            fmt("= %.2f%% ^8(chance both crit rolls succeed)", &[both_crit_chance.into()]),
            fmt("/ %.2f%% ^8(chance at least one crit roll succeeds)", &[effective_crit_chance.into()]),
            fmt("= %.2f ^8(crit Bifurcates effect)", &[(1.0 + conditional_chance).into()]),
        ]);
    }
    ctx.skill_mod_list.add_mod(
        Mod::new("CritMultiplier", ModType::More, floor_to(conditional_chance * 100.0, 2))
            .with_source("Bifurcated Crit Damage Bonus"),
    );
    conditional_chance * extra_damage
}

/// Triple and double damage chances and their combined `ScaledDamageEffect`.
fn scaled_damage_effect(ctx: &Ctx, pass: &Pass) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&pass.cfg);
    let set = |key: &str, value: f64| pass.output.borrow_mut().set(key, value);
    set("ScaledDamageEffect", 1.0);

    set("TripleDamageChanceOnCrit", sml.sum(ModType::Base, cfg, &["TripleDamageChanceOnCrit"]).min(100.0));
    // `Sum(...) or 0 + (...)`: the enemy's and the on-crit chances are never added.
    let triple_chance = sml.sum(ModType::Base, cfg, &["TripleDamageChance"]).min(100.0);
    let triple_effect = 2.0 * triple_chance / 100.0;
    set("TripleDamageChance", triple_chance);
    set("TripleDamageEffect", triple_effect);

    let double_on_crit = sml.sum(ModType::Base, cfg, &["DoubleDamageChanceOnCrit"]).min(100.0);
    set("DoubleDamageChanceOnCrit", double_on_crit);
    let enemy_chance = if ctx.env.mode_effective.get() {
        ctx.enemy_db.sum(ModType::Base, cfg, &["SelfDoubleDamageChance"])
    } else {
        0.0
    };
    let crit_chance = pass.output.borrow().num("CritChance");
    let mut double_chance =
        (sml.sum(ModType::Base, cfg, &["DoubleDamageChance"]) + enemy_chance + double_on_crit * crit_chance / 100.0).min(100.0);
    let intimidating_uptime = ctx.output.borrow().get("IntimidatingUpTimeRatio");
    if let Some(uptime) = intimidating_uptime {
        double_chance = if warcry_max_hit(ctx) { 100.0 } else { (double_chance + uptime).min(100.0) };
    }
    // Triple damage overrides double damage, so the chance of both counts as triple.
    if triple_chance > 0.0 {
        double_chance = (double_chance - triple_chance * double_chance / 100.0).max(0.0);
    }
    let double_effect = double_chance / 100.0;
    set("DoubleDamageChance", double_chance);
    set("DoubleDamageEffect", double_effect);
    set("ScaledDamageEffect", 1.0 + double_effect + triple_effect);
}

/// `DpsMultiplier`, including the overlap of triggered skills that keep hitting for
/// their duration.
fn dps_multiplier(ctx: &Ctx, pass: &Pass) {
    let skill = ctx.skill;
    let dps_multiplier =
        skill.data_num("dpsMultiplier").unwrap_or(1.0) * mod_mult(&ctx.skill_mod_list, Some(&ctx.skill_cfg), &["DPS"]);
    pass.output.borrow_mut().set("DpsMultiplier", dps_multiplier);
    if !skill.data_flag("triggerOverlapsDuration") {
        return;
    }
    let duration = ctx.output.borrow().get("Duration");
    let (Some(trigger_rate), Some(duration)) = (skill.data_num("triggerRate"), duration) else { return };
    let overlaps = trigger_rate * duration;
    ctx.output.borrow_mut().set("TriggerOverlaps", overlaps);
    pass.output.borrow_mut().set("DpsMultiplier", dps_multiplier * overlaps);
    if let Some(b) = &ctx.breakdown {
        b.borrow_mut().set_lines("TriggerOverlaps", vec![
            fmt("%.2f ^8(trigger rate)", &[trigger_rate.into()]),
            fmt("x %.2fs ^8(duration)", &[duration.into()]),
            fmt("= %.2f ^8(average active at once)", &[overlaps.into()]),
        ]);
    }
}
