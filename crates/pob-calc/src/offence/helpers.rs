//! The module-level helpers of `CalcOffence.lua` and the small local functions of
//! `calcs.offence` that several sections call.

use std::collections::BTreeMap;

use pob_core::common::{round, round_symmetric, round_to};
use pob_core::lua_fmt::num_to_string;
use pob_core::{Mod, ModTag, ModType, SkillType, Table, TagType, Value};

use super::{Ctx, DMG_TYPES, dmg_index, is_elemental};
use crate::breakdown::{self, Chain, ChainLink, fmt};
use crate::calc_tools::{mod_mult, mods};
use crate::mod_store::{ModCfg, ModStore, StoreRef};
use crate::model::{ActiveSkill, ActorRef, Env, OutputRef, SkillRef, TableExt};

/// `data.gameConstants[name]`.
pub(crate) fn game_constant(name: &str) -> f64 {
    pob_data::global().misc.get("gameConstants").map(|g| g.get(name)).and_then(Value::as_num).unwrap_or(0.0)
}

/// `data.<table>[level]` for the level-indexed tables of `Data/Misc.lua`
/// (`monsterLifeTable`, `monsterAilmentThresholdTable`, ...).
pub(crate) fn level_table(table: &str, level: f64) -> Option<f64> {
    pob_data::global().misc.get(table).map(|t| t.idx(level as usize)).and_then(Value::as_num)
}

/// `dmgTypeFlags.order` and `dmgTypeFlags.flags`.
const DMG_TYPE_FLAGS: [(&str, u32); 6] =
    [("Physical", 0x01), ("Lightning", 0x02), ("Cold", 0x04), ("Fire", 0x08), ("Elemental", 0x0E), ("Chaos", 0x10)];

/// `dmgTypeFlags.flags[damageType]`.
pub(crate) fn dmg_type_flag(damage_type: &str) -> u32 {
    DMG_TYPE_FLAGS.iter().find(|(t, _)| *t == damage_type).map_or(0, |(_, f)| *f)
}

/// `damageStatsForTypes[typeFlags]`: `"Damage"` plus `"<Type>Damage"` for each type the
/// flags include.
pub(crate) fn damage_stats_for_types(type_flags: u32) -> Vec<String> {
    let mut names = vec!["Damage".to_string()];
    for (ty, flag) in DMG_TYPE_FLAGS {
        if type_flags & flag != 0 {
            names.push(format!("{ty}Damage"));
        }
    }
    names
}

/// `processDamageConversion(skillModList, skillCfg, fromType, skill)`: the share of
/// `from_type` converted to each damage type (in [`DMG_TYPES`] order) and the total
/// percentage, scaled down to 100 when it exceeds it.
pub(crate) fn process_damage_conversion(skill_mod_list: &ModStore, cfg: &ModCfg, from_type: &str, skill: bool) -> ([f64; 5], f64) {
    let mut total = 0.0;
    let mut conv_list = [0.0; 5];
    for (i, to_type) in DMG_TYPES.iter().enumerate() {
        let conv = if skill {
            skill_mod_list.sum(
                ModType::Base,
                Some(cfg),
                &[&format!("SkillDamageConvertTo{to_type}"), &format!("Skill{from_type}DamageConvertTo{to_type}")],
            )
        } else {
            let mut names = vec![format!("DamageConvertTo{to_type}"), format!("{from_type}DamageConvertTo{to_type}")];
            if is_elemental(from_type) {
                names.push(format!("ElementalDamageConvertTo{to_type}"));
            }
            if from_type != "Chaos" {
                names.push(format!("NonChaosDamageConvertTo{to_type}"));
            }
            skill_mod_list.sum(ModType::Base, Some(cfg), &names.iter().map(String::as_str).collect::<Vec<_>>())
        }
        .max(0.0);
        conv_list[i] = conv / 100.0;
        total += conv;
    }
    if total > 100.0 {
        let factor = 100.0 / total;
        for v in &mut conv_list {
            *v *= factor;
        }
        total = 100.0;
    }
    (conv_list, total)
}

/// `calcConvertedDamage(activeSkill, output, cfg, damageType)`: damage converted into
/// `damage_type` from the `<Type>MinBase`/`<Type>MaxBase` outputs.
pub(crate) fn calc_converted_damage(ctx: &Ctx, output: &OutputRef, damage_type: &str) -> (f64, f64) {
    let to = dmg_index(damage_type);
    let output = output.borrow();
    let (mut min, mut max) = (0.0, 0.0);
    for (from, other) in DMG_TYPES.iter().enumerate() {
        let conv_mult = ctx.conversion_table[from].to[to];
        if conv_mult > 0.0 {
            min += output.num(&format!("{other}MinBase")) * conv_mult;
            max += output.num(&format!("{other}MaxBase")) * conv_mult;
        }
    }
    (min, max)
}

/// `calcGainedDamage(activeSkill, output, cfg, damageType)`: damage gained as
/// `damage_type` from the other types.
pub(crate) fn calc_gained_damage(ctx: &Ctx, output: &OutputRef, damage_type: &str) -> (f64, f64) {
    let to = dmg_index(damage_type);
    let (mut gained_min, mut gained_max) = (0.0, 0.0);
    for (from, other) in DMG_TYPES.iter().enumerate() {
        let (base_min, base_max) = {
            let output = output.borrow();
            let mult = ctx.conversion_table[from].mult;
            (output.num(&format!("{other}MinBase")) * mult, output.num(&format!("{other}MaxBase")) * mult)
        };
        let Some(gain_mult) = ctx.gain_table[from][to].filter(|g| *g > 0.0) else { continue };
        let (converted_min, converted_max) = calc_converted_damage(ctx, output, other);
        gained_min += (base_min + converted_min) * gain_mult;
        gained_max += (base_max + converted_max) * gain_mult;
    }
    (gained_min, gained_max)
}

/// `calcDamage(activeSkill, output, cfg, breakdown, damageType, typeFlags, convDst)`:
/// the modified min and max hit damage of one type, plus the `breakdown.damageTypes`
/// row when `want_row` is set.
pub(crate) fn calc_damage(
    ctx: &Ctx,
    output: &OutputRef,
    cfg: &ModCfg,
    want_row: bool,
    damage_type: &str,
    type_flags: u32,
    conv_dst: Option<&str>,
) -> (f64, f64, Option<Table>) {
    let type_flags = type_flags | dmg_type_flag(damage_type);
    let (summed_min, summed_max) = {
        let output = output.borrow();
        (output.num(&format!("{damage_type}SummedMinBase")), output.num(&format!("{damage_type}SummedMaxBase")))
    };
    // The Lua initialises `addMin`/`addMax` to 0 and never changes them.
    let (add_min, add_max) = (0.0, 0.0);
    if summed_min == 0.0 && summed_max == 0.0 {
        return (add_min, add_max, None);
    }
    let names = damage_stats_for_types(type_flags);
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let sml = &ctx.skill_mod_list;
    let inc = 1.0 + sml.sum(ModType::Inc, Some(cfg), &names) / 100.0;
    let more = sml.more(Some(cfg), &names);
    let more_min = sml.more(Some(cfg), &[&format!("Min{damage_type}Damage")]);
    let more_max = sml.more(Some(cfg), &[&format!("Max{damage_type}Damage")]);
    let row = want_row.then(|| {
        let mut row = Table::new();
        row.set("source", damage_type);
        row.set("base", format!("{} to {}", num_to_string(summed_min), num_to_string(summed_max)));
        row.set("inc", if inc != 1.0 { Value::Str(format!("x {}", num_to_string(inc))) } else { Value::Bool(false) });
        row.set("more", if more != 1.0 { Value::Str(format!("x {}", num_to_string(more))) } else { Value::Bool(false) });
        row.set("convSrc", Value::Bool(false));
        row.set(
            "total",
            format!(
                "{} to {}",
                num_to_string(round(summed_min * inc * more) + add_min),
                num_to_string(round(summed_max * inc * more) + add_max)
            ),
        );
        if let Some(dst) = conv_dst {
            let conv = ctx.conversion_table[dmg_index(damage_type)].to[dmg_index(dst)];
            row.set("convDst", if conv > 0.0 { Value::Str(fmt("%d%% to %s", &[(conv * 100.0).into(), dst.into()])) } else { Value::Bool(false) });
        }
        row
    });
    (round(summed_min * inc * more * more_min + add_min), round(summed_max * inc * more * more_max + add_max), row)
}

/// `calcAreaMod(incArea, moreArea)`: the area multiplier after the client's integer
/// rounding stages.
pub(crate) fn calc_area_mod(inc_area: f64, more_area: f64) -> f64 {
    let base_area_percent = round_symmetric(inc_area * 100.0);
    let final_area_percent = round_symmetric(more_area.max(0.0) * 100.0);
    let area_percent = base_area_percent * final_area_percent / 100.0;
    let area_percent = if area_percent >= 0.0 { area_percent.floor() } else { area_percent.ceil() };
    area_percent.max(0.0) / 100.0
}

/// `calcRadius(baseRadius, areaMod, radiusMod)`.
pub(crate) fn calc_radius(base_radius: f64, area_mod: f64, radius_mod: Option<f64>) -> f64 {
    let radius_percent = (100.0 * area_mod.sqrt()).floor();
    let radius_percent = (radius_percent * radius_mod.unwrap_or(1.0)).floor();
    (base_radius * radius_percent / 100.0).floor()
}

/// `calcMoltenStrikeTertiaryRadius(baseRadius, deadzoneRadius, areaMod, speedMod)`.
pub(crate) fn calc_molten_strike_tertiary_radius(base_radius: f64, deadzone_radius: f64, area_mod: f64, speed_mod: f64) -> f64 {
    let max_dist_ignoring_speed =
        (base_radius * base_radius * area_mod - deadzone_radius * deadzone_radius * (area_mod - 1.0)).sqrt();
    ((max_dist_ignoring_speed - deadzone_radius) * speed_mod + deadzone_radius).floor()
}

/// `calcRadiusBreakpoints(baseRadius, incArea, moreArea, radiusMod)`: the next
/// (increased, more) and previous (reduced, less) breakpoints, `None` when the radius
/// is 0.
pub(crate) fn calc_radius_breakpoints(base_radius: f64, inc_area: f64, more_area: f64, radius_mod: Option<f64>) -> Option<(f64, f64, f64, f64)> {
    let radius = calc_radius(base_radius, calc_area_mod(inc_area, more_area), radius_mod);
    if radius <= 0.0 {
        return None;
    }
    let search = |pred: &dyn Fn(f64) -> bool| {
        let mut step = 0.0;
        loop {
            step += 1.0;
            if pred(step) {
                return step;
            }
        }
    };
    let inc = search(&|s| calc_radius(base_radius, calc_area_mod(inc_area + s / 100.0, more_area), radius_mod) > radius);
    let red = search(&|s| calc_radius(base_radius, calc_area_mod(inc_area - s / 100.0, more_area), radius_mod) < radius);
    let more = search(&|s| calc_radius(base_radius, calc_area_mod(inc_area, more_area * (1.0 + s / 100.0)), radius_mod) > radius);
    let less = search(&|s| calc_radius(base_radius, calc_area_mod(inc_area, more_area * (1.0 - s / 100.0)), radius_mod) < radius);
    Some((inc, more, red, less))
}

/// `breakdown.area(...)` as a breakdown entry: the lines plus `radius`.
pub(crate) fn area_entry(lines: Vec<String>, radius: f64) -> Value {
    let mut t = Table::new();
    t.seq = lines.into_iter().map(Value::Str).collect();
    t.set("radius", radius);
    Value::table(t)
}

/// `setMoltenStrikeTertiaryRadiusBreakdown(breakdown, deadzoneRadius, baseRadius, label,
/// incArea, moreArea, incSpd, moreSpd)`.
#[allow(clippy::too_many_arguments)]
fn set_molten_strike_tertiary_radius_breakdown(
    ctx: &Ctx,
    deadzone_radius: f64,
    base_radius: f64,
    label: Option<&str>,
    inc_area: f64,
    more_area: f64,
    inc_spd: f64,
    more_spd: f64,
) {
    let Some(breakdown) = &ctx.breakdown else { return };
    let calc = |args: [f64; 4]| {
        let area_mod = round_to(round_to((inc_area + args[0] / 100.0) * more_area * (1.0 + args[1] / 100.0), 10), 2);
        let speed_mod = round_to(round_to((inc_spd + args[2] / 100.0) * more_spd * (1.0 + args[3] / 100.0), 10), 2);
        (calc_molten_strike_tertiary_radius(base_radius, deadzone_radius, area_mod, speed_mod), area_mod, speed_mod)
    };
    let (current_dist, current_area_mod, current_speed_mod) = calc([0.0; 4]);
    let mut b = breakdown.borrow_mut();
    let entry = b.entry("AreaOfEffectRadiusTertiary");
    // `t_insert(breakdownRadius, label)` with a nil label is a no-op.
    if let Some(label) = label {
        entry.push(label);
    }
    entry.push(" = (sqrt(R*R*a - r*r*(a-1)) - r) * s + r");
    entry.push(fmt(" = %d", &[current_dist.into()]));
    if current_dist > 0.0 {
        let find_breakpoint = |sign: f64, arg: usize| {
            let mut args = [0.0; 4];
            loop {
                args[arg] += sign;
                let (new_dist, _, _) = calc(args);
                if new_dist != current_dist || new_dist == 0.0 {
                    return args[arg] * sign;
                }
            }
        };
        entry.push(fmt(
            "^8Next AoE breakpoint: %d%% increased or %d%% more",
            &[find_breakpoint(1.0, 0).into(), find_breakpoint(1.0, 1).into()],
        ));
        entry.push(fmt(
            "^8Next Proj. Speed breakpoint: %d%% increased or %d%% more",
            &[find_breakpoint(1.0, 2).into(), find_breakpoint(1.0, 3).into()],
        ));
        entry.push(fmt(
            "^8Previous AoE breakpoint: %d%% increased or %d%% more",
            &[find_breakpoint(-1.0, 0).into(), find_breakpoint(-1.0, 1).into()],
        ));
        entry.push(fmt(
            "^8Previous Proj. Speed breakpoint: %d%% increased or %d%% more",
            &[find_breakpoint(-1.0, 2).into(), find_breakpoint(-1.0, 3).into()],
        ));
    }
    entry.set("label", "Inputs");
    let col = |label: &str, key: &str| Value::table(Table::new().with("label", label).with("key", key));
    entry.set("colList", Value::list([col("Variable", "name"), col("Value", "value"), col("Description", "description")]));
    let row = |name: &str, value: String, description: &str| {
        Value::table(Table::new().with("name", name).with("value", value).with("description", description))
    };
    entry.set(
        "rowList",
        Value::list([
            row("r", fmt("%d", &[deadzone_radius.into()]), "fixed deadzone radius"),
            row("R", fmt("%d", &[base_radius.into()]), "base outer radius"),
            row("a", fmt("%.2f", &[current_area_mod.into()]), "net AoE multiplier (scales area)"),
            row("s", fmt("%.2f", &[current_speed_mod.into()]), "net projectile speed multiplier (scales range)"),
        ]),
    );
    entry.set("radius", current_dist);
}

/// `calcCrossbowReloadTime(weaponData, boltSkill)`.
pub(crate) fn calc_crossbow_reload_time(weapon_data: &Table, bolt_skill: &ActiveSkill) -> Option<f64> {
    let base_reload_time = weapon_data.opt_num("ReloadTime")?;
    let cfg = bolt_skill.skill_cfg();
    Some(base_reload_time / mod_mult(&bolt_skill.skill_mod_list(), Some(&cfg), &["ReloadSpeed", "Speed"]))
}

/// The result of `calcCrossbowAmmoStats`.
pub(crate) struct AmmoStats {
    /// `grantedEffectLevel.cost` of the ammo skill.
    pub cost: Option<Value>,
    pub bolt_count: f64,
    pub reload_time: Option<f64>,
}

/// `calcCrossbowAmmoStats(actor, activeSkill)`: cost, bolt count and reload time from the
/// ammo skill of the same gem.
pub(crate) fn calc_crossbow_ammo_stats(actor: &ActorRef, skill: &SkillRef) -> AmmoStats {
    let skill_mod_list = skill.skill_mod_list();
    let weapon_data1 = actor.weapon_data1();
    let level_cost = |s: &ActiveSkill| s.active_effect.granted_effect_level.borrow().as_ref().and_then(|l| l.get("cost").cloned());
    let same_gem = |a: Option<&'static pob_data::Gem>, b: Option<&'static pob_data::Gem>| match (a, b) {
        (Some(a), Some(b)) => std::ptr::eq(a, b),
        (None, None) => true,
        _ => false,
    };
    let own_gem = skill.skill_cfg().skill_gem;
    for other in actor.active_skills() {
        if !other.has_type(SkillType::CrossbowAmmoSkill) || !same_gem(other.skill_cfg().skill_gem, own_gem) {
            continue;
        }
        if let Some(base) = other.base_skill_mod_list() {
            for m in base.mods() {
                if m.name == "CrossbowBoltCount" || m.name == "ReloadSpeed" {
                    let mut new_mod = Mod::new(m.name.clone(), m.ty, m.value.clone());
                    new_mod.source = m.source.clone();
                    skill_mod_list.replace_mod(new_mod);
                }
            }
        }
        let cfg = skill.skill_cfg().clone();
        return AmmoStats {
            cost: level_cost(&other),
            bolt_count: skill_mod_list.sum(ModType::Base, Some(&cfg), &["CrossbowBoltCount"]),
            reload_time: calc_crossbow_reload_time(&weapon_data1.borrow(), skill),
        };
    }
    skill_mod_list.replace_mod(Mod::new("CrossbowBoltCount", ModType::Base, 1.0).with_source(skill.granted_effect().name.clone()));
    let cfg = skill.skill_cfg().clone();
    AmmoStats {
        cost: level_cost(skill),
        bolt_count: skill_mod_list.sum(ModType::Base, Some(&cfg), &["CrossbowBoltCount"]).max(1.0),
        reload_time: calc_crossbow_reload_time(&weapon_data1.borrow(), skill),
    }
}

/// The results of `calcSkillCooldown`.
#[derive(Clone, Copy, Debug)]
pub struct SkillCooldown {
    pub cooldown: f64,
    pub rounded: bool,
    /// The third return value. The Lua's `skillData.cooldown and nil or addedCooldown`
    /// always yields `addedCooldown`.
    pub added_cooldown: f64,
    pub no_cooldown_chance: f64,
    pub unrounded_cooldown: f64,
}

/// `calcSkillCooldown(skillModList, skillCfg, skillData)` (a Lua global).
pub fn calc_skill_cooldown(skill_mod_list: &ModStore, skill_cfg: &ModCfg, skill_data: &Table) -> SkillCooldown {
    let cfg = Some(skill_cfg);
    let cooldown_override = skill_mod_list.override_num(cfg, &["CooldownRecovery"]);
    let added_cooldown = skill_mod_list.sum(ModType::Base, cfg, &["CooldownRecovery"]);
    let temporalis_cooldown = skill_mod_list.sum(ModType::Base, cfg, &["CooldownRecoveryFromTemporalis"]);
    let no_cooldown_chance = skill_mod_list.sum(ModType::Base, cfg, &["CooldownChanceNotConsume"]);
    let skill_cooldown = skill_data.opt_num("cooldown");
    let mut cooldown_base = skill_cooldown.unwrap_or(0.0) + added_cooldown;
    if skill_cooldown.is_some() {
        cooldown_base += temporalis_cooldown;
    }
    let mut cooldown = cooldown_override.unwrap_or_else(|| cooldown_base / mod_mult(skill_mod_list, cfg, &["CooldownRecovery"]).max(0.0));
    if skill_cooldown.is_some() && temporalis_cooldown != 0.0 {
        cooldown = cooldown.max(0.1);
    }
    let stores_uses = skill_data.opt_num("storedUses").is_some_and(|u| u > 1.0)
        || skill_data.opt_num("VaalStoredUses").is_some_and(|u| u > 1.0)
        || skill_mod_list.sum(ModType::Base, cfg, &["AdditionalCooldownUses"]) > 0.0;
    if stores_uses {
        return SkillCooldown {
            cooldown,
            rounded: false,
            added_cooldown,
            no_cooldown_chance,
            unrounded_cooldown: cooldown,
        };
    }
    let tick = pob_data::global().misc_num("ServerTickRate");
    SkillCooldown {
        cooldown: (cooldown * tick).ceil() / tick,
        rounded: true,
        added_cooldown,
        no_cooldown_chance,
        unrounded_cooldown: cooldown,
    }
}

/// `calcWarcryCastTime(skillModList, skillCfg, skillData, actor)`.
pub(crate) fn calc_warcry_cast_time(skill_mod_list: &ModStore, skill_cfg: &ModCfg, skill_data: &Table, actor: &ActorRef) -> f64 {
    let cfg = Some(skill_cfg);
    let base_speed = 1.0 / skill_mod_list.sum(ModType::Base, cfg, &["WarcryCastTime"]);
    let speed = base_speed * mod_mult(skill_mod_list, cfg, &["WarcrySpeed"]) * crate::perform::action_speed_mod(actor);
    let speed = speed.min(pob_data::global().misc_num("ServerTickRate"));
    if skill_mod_list.flag(cfg, &["InstantWarcry"]) || skill_data.flag("SupportedByAutoexertion") {
        return 0.0;
    }
    1.0 / speed
}

/// `calcBuffExpirationMult(actorDB, cfg)`.
pub(crate) fn calc_buff_expiration_mult(actor_db: &ModStore, cfg: Option<&ModCfg>) -> f64 {
    1.0 / pob_data::global().misc_num("BuffExpirationSlowCap").max(mod_mult(actor_db, cfg, &["BuffExpireFaster"]))
}

/// `calcSkillDuration(skillModList, skillCfg, skillData, env, enemyDB)` (a Lua global).
pub fn calc_skill_duration(skill_mod_list: &ModStore, skill_cfg: &ModCfg, skill_data: &Table, env: &Env, enemy_db: &ModStore) -> f64 {
    let cfg = Some(skill_cfg);
    let mut names = vec!["Duration", "PrimaryDuration", "DamagingAilmentDuration"];
    if skill_data.flag("mineDurationAppliesToSkill") {
        names.push("MineDuration");
    }
    let duration_mod = mod_mult(skill_mod_list, cfg, &names).max(0.0);
    let duration_base = skill_data.num("duration") + skill_mod_list.sum(ModType::Base, cfg, &["Duration", "PrimaryDuration"]);
    let mut duration = duration_base * duration_mod;
    let debuff_duration_mult = if env.mode_effective.get() { calc_buff_expiration_mult(enemy_db, cfg) } else { 1.0 };
    if skill_data.flag("debuff") {
        duration *= debuff_duration_mult;
    }
    duration
}

/// `calcPenResist(resist, minPen, pen)`.
pub(crate) fn calc_pen_resist(resist: f64, min_pen: f64, pen: f64) -> f64 {
    if resist > min_pen { (resist - pen).max(min_pen) } else { resist }
}

/// `calcHitResist(resist, minPen, pen, cannotElePenIgnore, ignoreNonNegativeEleRes)`.
pub(crate) fn calc_hit_resist(resist: f64, min_pen: f64, pen: f64, cannot_ele_pen_ignore: bool, ignore_non_negative_ele_res: bool) -> f64 {
    if !cannot_ele_pen_ignore && ignore_non_negative_ele_res && resist >= 0.0 {
        return 0.0;
    }
    if cannot_ele_pen_ignore { resist } else { calc_pen_resist(resist, min_pen, pen) }
}

/// `getDmgTypeLeechPercent(resource, dmgType, skillModList, cfg, enemyDB)`: the leech
/// percentage of one damage type. Converted leech (e.g. "leech based on elemental
/// damage") is added to the skill's mod list as copies of the physical leech mods.
pub(crate) fn get_dmg_type_leech_percent(resource: &str, dmg_type: &str, skill_mod_list: &StoreRef, cfg: &ModCfg, enemy_db: &ModStore) -> f64 {
    let c = Some(cfg);
    let no_leech_cond = format!("Condition:No{resource}LeechFrom{dmg_type}Damage");
    if !skill_mod_list.flag(c, &[&no_leech_cond])
        && !(is_elemental(dmg_type) && skill_mod_list.flag(c, &[&format!("No{resource}LeechFromElementalDamage")]))
    {
        let elemental_flag = format!("{resource}LeechBasedOnElementalDamage");
        let type_flag = format!("{resource}LeechBasedOn{dmg_type}Damage");
        let convert_mod_name = if is_elemental(dmg_type) && skill_mod_list.flag(c, &[&elemental_flag]) {
            Some(format!("ElementalDamage{resource}Leech"))
        } else if skill_mod_list.flag(c, &[&type_flag]) {
            Some(format!("{dmg_type}Damage{resource}Leech"))
        } else {
            None
        };
        if let Some(convert_mod_name) = convert_mod_name {
            let mut temp_cfg = cfg.clone();
            temp_cfg.override_cond = [(format!("No{resource}LeechFromPhysicalDamage"), false)].into_iter().collect();
            let phys_leech_mods = skill_mod_list.tabulate(Some(ModType::Base), Some(&temp_cfg), &[&format!("PhysicalDamage{resource}Leech")]);
            let no_phys_tag = ModTag::new(TagType::Condition)
                .with("var", format!("No{resource}LeechFromPhysicalDamage"))
                .with("neg", true);
            for entry in phys_leech_mods {
                let mut new_mod = (*entry.m).clone();
                new_mod.name = convert_mod_name.clone();
                if let Some(i) = new_mod.find_tag(&no_phys_tag) {
                    new_mod.tags.remove(i);
                }
                skill_mod_list.replace_mod(new_mod);
            }
        }
        let mut names = vec![format!("Damage{resource}Leech"), format!("{dmg_type}Damage{resource}Leech")];
        if is_elemental(dmg_type) {
            names.push(format!("ElementalDamage{resource}Leech"));
        }
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        return skill_mod_list.sum(ModType::Base, c, &names)
            + enemy_db.sum(ModType::Base, c, &[&format!("SelfDamage{resource}Leech")]) / 100.0;
    }
    if skill_mod_list.flag(c, &[&no_leech_cond]) {
        let no_leech_tag = ModTag::new(TagType::Condition)
            .with("var", format!("No{resource}LeechFrom{dmg_type}Damage"))
            .with("neg", true);
        for entry in skill_mod_list.tabulate(Some(ModType::Base), c, &[&format!("{dmg_type}Damage{resource}Leech")]) {
            if entry.m.find_tag(&no_leech_tag).is_none() {
                let mut tagged = (*entry.m).clone();
                tagged.tags.push(no_leech_tag.clone());
                skill_mod_list.replace_mod_ref(&entry.m, tagged);
            }
        }
    }
    0.0
}

/// `getSkillNameFromFlag(skillModList, flag)`: the name of the skill whose mod set `flag`.
pub(crate) fn get_skill_name_from_flag(skill_mod_list: &ModStore, flag: &str) -> Option<&'static str> {
    let source_mods = skill_mod_list.tabulate(Some(ModType::Flag), None, &[flag]);
    let source = source_mods.first()?.m.source.clone()?;
    pob_data::global().skills.get(&source.replace("Skill:", "")).map(|s| s.name.as_str())
}

/// `calcAreaOfEffect(skillModList, skillCfg, skillData, skillFlags, output, breakdown)`.
/// Every Lua call passes the skill's own lists and the main output and breakdown.
pub(crate) fn calc_area_of_effect(ctx: &Ctx) {
    let skill = ctx.skill;
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let (inc_area, more_area) = mods(sml, cfg, &["AreaOfEffect", "AreaOfEffectPrimary"]);
    let area_mod = calc_area_mod(inc_area, more_area);
    ctx.output.borrow_mut().set("AreaOfEffectMod", area_mod);
    let radius_mod = mod_mult(sml, cfg, &["AreaOfEffectRadius"]);
    if skill.data_flag("radiusIsWeaponRange") {
        let mut range: f64 = 0.0;
        let extra = ctx.actor.extra.borrow();
        if ctx.flag("weapon1Attack") {
            range = range.max(extra.num("weaponRange1"));
        }
        if ctx.flag("weapon2Attack") {
            range = range.max(extra.num("weaponRange2"));
        }
        skill.set_data("radius", range + 2.0);
    }
    let data = |key: &str| skill.data_num(key);
    let label = |key: &str| skill.skill_data.borrow().opt_str(key).map(str::to_string);
    if let Some(radius) = data("radius") {
        ctx.set_flag("area", true);
        let radius_extra = data("radiusExtra").unwrap_or(0.0);
        let base_radius = radius + radius_extra + sml.sum(ModType::Base, cfg, &["AreaOfEffect"]);
        let aoe_radius = calc_radius(base_radius, area_mod, Some(radius_mod));
        {
            let mut out = ctx.output.borrow_mut();
            out.set("AreaOfEffectRadius", aoe_radius);
            out.set("AreaOfEffectRadiusMetres", aoe_radius / 10.0);
        }
        if let Some(b) = &ctx.breakdown {
            let breakpoints = calc_radius_breakpoints(base_radius, inc_area, more_area, Some(radius_mod));
            let (lines, r) = breakdown::area(base_radius, area_mod, aoe_radius, breakpoints, label("radiusLabel").as_deref(), Some(radius_mod));
            b.borrow_mut().set("AreaOfEffectRadius", area_entry(lines, r));
        }
        if let Some(radius_secondary) = data("radiusSecondary") {
            let (inc2, more2) = mods(sml, cfg, &["AreaOfEffect", "AreaOfEffectSecondary"]);
            let area_mod2 = calc_area_mod(inc2, more2);
            let base_radius = radius_secondary + radius_extra;
            let radius2 = calc_radius(base_radius, area_mod2, Some(radius_mod));
            {
                let mut out = ctx.output.borrow_mut();
                out.set("AreaOfEffectModSecondary", area_mod2);
                out.set("AreaOfEffectRadiusSecondary", radius2);
                out.set("AreaOfEffectRadiusSecondaryMetres", radius2 / 10.0);
            }
            if let Some(b) = &ctx.breakdown {
                let breakpoints = if skill.data_flag("projectileSpeedAppliesToMSAreaOfEffect") {
                    None
                } else {
                    calc_radius_breakpoints(base_radius, inc2, more2, Some(radius_mod))
                };
                let (lines, r) = breakdown::area(base_radius, area_mod2, radius2, breakpoints, label("radiusSecondaryLabel").as_deref(), Some(radius_mod));
                b.borrow_mut().set("AreaOfEffectRadiusSecondary", area_entry(lines, r));
            }
        }
        if let Some(radius_tertiary) = data("radiusTertiary") {
            calc_tertiary_radius(ctx, radius_tertiary + radius_extra, radius_mod);
        }
    }
    if let Some(b) = &ctx.breakdown {
        let mut lines = Vec::new();
        if area_mod != 1.0 {
            breakdown::multi_chain(
                &mut lines,
                &Chain {
                    links: vec![
                        ChainLink::new("%.2f ^8(increased/reduced)", 1.0 + sml.sum(ModType::Inc, cfg, &["AreaOfEffect"]) / 100.0),
                        ChainLink::new("%.2f ^8(more/less)", sml.more(cfg, &["AreaOfEffect"])),
                    ],
                    total: Some(fmt("= %.2f", &[area_mod.into()])),
                    ..Default::default()
                },
            );
        }
        b.borrow_mut().set_lines("AreaOfEffectMod", lines);
    }
}

/// The `skillData.radiusTertiary` branch of `calcAreaOfEffect`.
fn calc_tertiary_radius(ctx: &Ctx, base_radius: f64, radius_mod: f64) {
    let skill = ctx.skill;
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let label = skill.skill_data.borrow().opt_str("radiusTertiaryLabel").map(str::to_string);
    let (inc3, more3) = mods(sml, cfg, &["AreaOfEffect", "AreaOfEffectTertiary"]);
    let area_mod3 = calc_area_mod(inc3, more3);
    ctx.output.borrow_mut().set("AreaOfEffectModTertiary", area_mod3);
    let radius3;
    if skill.data_flag("projectileSpeedAppliesToMSAreaOfEffect") {
        let (inc_speed, more_speed) = mods(sml, cfg, &["ProjectileSpeed"]);
        let speed_mod = round_to(round_to(inc_speed * more_speed, 10), 2);
        let deadzone = skill.data_num("radiusSecondary").unwrap_or(0.0);
        radius3 = calc_molten_strike_tertiary_radius(base_radius, deadzone, area_mod3, speed_mod);
        {
            let mut out = ctx.output.borrow_mut();
            out.set("SpeedModTertiary", speed_mod);
            out.set("AreaOfEffectRadiusTertiary", radius3);
        }
        set_molten_strike_tertiary_radius_breakdown(ctx, deadzone, base_radius, label.as_deref(), inc3, more3, inc_speed, more_speed);
    } else if let Some(base_margin) = skill.data_num("radiusTertiaryBaseMargin") {
        let margin = base_margin / 100.0;
        let margin_width = base_margin * 2.0 + 1.0;
        // `for deviation = 1 - margin, 1 + margin + 0.01, 0.01`: Lua numeric for with a
        // float step accumulates the step.
        let mut base_radii_occurrences: BTreeMap<i64, f64> = BTreeMap::new();
        let mut deviation = 1.0 - margin;
        let limit = 1.0 + margin + 0.01;
        while deviation <= limit {
            let r = (base_radius * deviation).floor() as i64;
            *base_radii_occurrences.entry(r).or_insert(0.0) += 1.0;
            deviation += 0.01;
        }
        let mut sum_of_random_radii = 0.0;
        let mut radius_for_base_radius = BTreeMap::new();
        let mut radii_occurrences: BTreeMap<i64, f64> = BTreeMap::new();
        for (&adjusted, &count) in &base_radii_occurrences {
            let r = calc_radius(adjusted as f64, area_mod3, Some(radius_mod));
            radius_for_base_radius.insert(adjusted, r);
            sum_of_random_radii += r * count;
            *radii_occurrences.entry(r as i64).or_insert(0.0) += count;
        }
        radius3 = sum_of_random_radii / margin_width;
        {
            let mut occ = Table::new();
            for (r, c) in &radii_occurrences {
                occ.set(r.to_string(), *c);
            }
            let mut out = ctx.output.borrow_mut();
            out.set("AreaOfEffectRadiusTertiary", radius3);
            out.set("AreaOfEffectRadiusTertiaryOccurrences", Value::table(occ));
        }
        if let Some(b) = &ctx.breakdown {
            let mut out = Vec::new();
            let (mut inc_bp, mut more_bp, mut red_bp, mut less_bp) = (f64::INFINITY, f64::INFINITY, f64::INFINITY, f64::INFINITY);
            if let Some(label) = &label {
                out.push(label.clone());
            }
            out.push(fmt(
                "R ^8(base radius)^7 x %.2f ^8(square root of area of effect modifier)",
                &[((100.0 * area_mod3.sqrt()).floor() / 100.0).into()],
            ));
            if radius_mod != 1.0 {
                out.push(fmt("x %.2f ^8(final radius modifier)", &[radius_mod.into()]));
            }
            for (&adjusted, &count) in &base_radii_occurrences {
                out.push(fmt(
                    "%.1f%% ^8chance of^7 %.1fm ^8base radius resulting in^7 %.1fm ^8final radius",
                    &[(count / margin_width * 100.0).into(), (adjusted as f64 / 10.0).into(), (radius_for_base_radius[&adjusted] / 10.0).into()],
                ));
                // `m_min(x, nil)` errors in Lua; a zero radius has no breakpoints.
                if let Some((i, m, r, l)) = calc_radius_breakpoints(adjusted as f64, inc3, more3, Some(radius_mod)) {
                    inc_bp = inc_bp.min(i);
                    more_bp = more_bp.min(m);
                    red_bp = red_bp.min(r);
                    less_bp = less_bp.min(l);
                }
            }
            out.push(fmt(
                "^8Next closest 0.1m breakpoint: %d%% increased AoE / a %d%% more AoE multiplier",
                &[inc_bp.into(), more_bp.into()],
            ));
            out.push(fmt(
                "^8Previous closest 0.1m breakpoint: %d%% reduced AoE / a %d%% less AoE multiplier",
                &[red_bp.into(), less_bp.into()],
            ));
            out.push(fmt("On average, the radius is %.2fm", &[(radius3 / 10.0).into()]));
            b.borrow_mut().set_lines("AreaOfEffectRadiusTertiary", out);
        }
    } else {
        radius3 = calc_radius(base_radius, area_mod3, Some(radius_mod));
        ctx.output.borrow_mut().set("AreaOfEffectRadiusTertiary", radius3);
        if let Some(b) = &ctx.breakdown {
            let breakpoints = calc_radius_breakpoints(base_radius, inc3, more3, Some(radius_mod));
            let (lines, r) = breakdown::area(base_radius, area_mod3, radius3, breakpoints, label.as_deref(), Some(radius_mod));
            b.borrow_mut().set("AreaOfEffectRadiusTertiary", area_entry(lines, r));
        }
    }
    ctx.output.borrow_mut().set("AreaOfEffectRadiusTertiaryMetres", radius3 / 10.0);
}

/// `calcResistForType(damageType, cfg)`: the enemy's resistance, clamped to its maximum
/// and the resistance floor.
pub(crate) fn calc_resist_for_type(ctx: &Ctx, damage_type: &str, cfg: Option<&ModCfg>) -> f64 {
    let data = pob_data::global();
    let enemy_db = &ctx.enemy_db;
    let env = ctx.env;
    let enemy_max_resist = data.misc_num("EnemyMaxResist");
    let max_resist = if enemy_db.flag(None, &["DoNotChangeMaxResFromConfig"]) {
        enemy_max_resist
    } else {
        let configured = env.config_input().opt_num(&format!("enemy{damage_type}Resist")).unwrap_or(enemy_max_resist);
        configured.max(enemy_max_resist).min(data.misc_num("MaxResistCap"))
    };
    let resist_name = format!("{damage_type}Resist");
    let resist = enemy_db.override_num(cfg, &[&resist_name]).unwrap_or_else(|| {
        let equal_flag = format!("Enemy{damage_type}ResistEqualToYours");
        if env.mod_db.flag(None, &[&equal_flag]) {
            return env.player.output().borrow().num(&resist_name);
        }
        if let Some(party) = env.player.party_members().filter(|p| p.mod_db().flag(None, &[&equal_flag])) {
            return party.output().borrow().num(&resist_name);
        }
        let mut names = vec![resist_name.as_str()];
        if is_elemental(damage_type) {
            names.push("ElementalResist");
        }
        enemy_db.sum(ModType::Base, cfg, &names) * mod_mult(enemy_db, cfg, &names).max(0.0)
    });
    resist.min(max_resist).max(data.misc_num("ResistFloor"))
}

/// `modHasSkillType(mod, skillType)`: whether a `SkillType` tag names the type.
pub(crate) fn mod_has_skill_type(m: &Mod, skill_type: SkillType) -> bool {
    m.tags.iter().filter(|t| t.ty == TagType::SkillType).any(|t| {
        let id = Some(f64::from(skill_type.0));
        t.num("skillType") == id || t.get("skillTypeList").as_table().is_some_and(|l| l.seq.iter().any(|v| v.as_num() == id))
    })
}
