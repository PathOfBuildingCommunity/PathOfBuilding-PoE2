//! Skill type stats, second part (`CalcOffence.lua`, trap/mine averaging to corpse life):
//! traps, cooldowns, stored uses, mines, totems, brands, warcry cast time and corpses.

use pob_core::common::round;
use pob_core::lua_fmt::num_to_string;
use pob_core::{ModType, SkillType, Table, Value};

use super::Ctx;
use super::helpers::{
    area_entry, calc_area_mod, calc_radius, calc_radius_breakpoints, calc_skill_cooldown, calc_warcry_cast_time, level_table,
};
use crate::breakdown::{self, Chain, ChainLink, fmt, mod_breakdown, multi_chain};
use crate::calc_tools::{mod_mult, mods, val};
use crate::model::TableExt;

pub(super) fn run(ctx: &Ctx) {
    let skill = ctx.skill;
    let has_cooldown = skill.data_flag("trapCooldown") || skill.data_flag("cooldown");
    if (ctx.flag("trap") || ctx.flag("mine")) && !has_cooldown {
        ctx.set_flag("notAverage", true);
        ctx.set_flag("showAverage", false);
        skill.set_data("showAverage", false);
    }
    if ctx.flag("trap") {
        trap_stats(ctx, has_cooldown);
    } else if skill.data_flag("cooldown") || ctx.skill_mod_list.sum(ModType::Base, Some(&ctx.skill_cfg), &["CooldownRecovery"]) > 0.0 {
        cooldown_stats(ctx);
    }
    if let Some(base_uses) = skill.data_num("storedUses") {
        stored_uses(ctx, base_uses);
    }
    if ctx.flag("mine") {
        mine_stats(ctx, has_cooldown);
    }
    if ctx.flag("totem") {
        totem_stats(ctx);
    }
    if ctx.flag("brand") {
        brand_stats(ctx);
    }
    if ctx.flag("warcry") {
        let cast_time =
            calc_warcry_cast_time(&ctx.skill_mod_list, &ctx.skill_cfg, &skill.skill_data.borrow(), ctx.actor);
        ctx.output.borrow_mut().set("WarcryCastTime", cast_time);
    }
    if ctx.flag("corpse") {
        corpse_life(ctx);
    }
}

fn trap_stats(ctx: &Ctx, has_cooldown: bool) {
    let skill = ctx.skill;
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let tick = pob_data::global().misc_num("ServerTickRate");
    let mut base_speed = 1.0 / sml.sum(ModType::Base, cfg, &["TrapThrowingTime"]);
    let time_mod = mod_mult(sml, cfg, &["SkillTrapThrowingTime"]);
    if time_mod > 0.0 {
        base_speed *= 1.0 / time_mod;
    }
    let action_speed = ctx.output.borrow().num("ActionSpeedMod");
    let speed = base_speed * mod_mult(sml, cfg, &["TrapThrowingSpeed"]) * action_speed;
    let mut throw_count = val(sml, "TrapThrowCount", cfg);
    if has_cooldown {
        throw_count = 1.0;
    }
    let throw_count = ctx.env.mod_db.override_num(None, &["TrapThrowCount"]).unwrap_or(throw_count);
    let speed = speed.min(tick);
    let time = 1.0 / speed;
    {
        let mut out = ctx.output.borrow_mut();
        out.set("TrapThrowingSpeed", speed);
        out.set("TrapThrowCount", throw_count);
        out.set("TrapThrowingTime", time);
    }
    skill.set_data("timeOverride", time / throw_count);
    if let Some(b) = &ctx.breakdown {
        let base = ChainLink::new("%.2f ^8(base throwing rate)", base_speed);
        let lines = speed_chain(ctx, "Throwing rate:", base, "TrapThrowingSpeed", "throwing", None, speed);
        b.borrow_mut().set_lines("TrapThrowingSpeed", lines);
        if time_mod > 0.0 {
            b.borrow_mut().set_lines("TrapThrowingTime", throwing_time_chain(speed, time_mod, time));
        }
    }

    let base_cooldown = skill.data_num("trapCooldown").or_else(|| skill.data_num("cooldown"));
    if base_cooldown.is_some() || sml.sum(ModType::Base, cfg, &["CooldownRecovery"]) > 0.0 {
        let cooldown = match base_cooldown {
            Some(base) => {
                let temporalis = sml.sum(ModType::Base, cfg, &["CooldownRecoveryFromTemporalis"]);
                let mut cooldown = (base + temporalis) / mod_mult(sml, cfg, &["CooldownRecovery"]);
                if temporalis != 0.0 {
                    cooldown = cooldown.max(0.1);
                }
                (cooldown * tick).ceil() / tick
            }
            None => calc_skill_cooldown(sml, &ctx.skill_cfg, &skill.skill_data.borrow()).cooldown,
        };
        ctx.output.borrow_mut().set("TrapCooldown", cooldown);
        if let Some(b) = &ctx.breakdown {
            let lines = vec![
                fmt("%.2fs ^8(base)", &[base_cooldown.unwrap_or(4.0).into()]),
                fmt("/ %.2f ^8(increased/reduced cooldown recovery)", &[(1.0 + sml.sum(ModType::Inc, cfg, &["CooldownRecovery"]) / 100.0).into()]),
                "rounded up to nearest server tick".into(),
                fmt("= %.3fs", &[cooldown.into()]),
            ];
            b.borrow_mut().set_lines("TrapCooldown", lines);
        }
    }
    let base_radius = pob_data::global().misc_num("TrapTriggerRadiusBase");
    let (inc_area, more_area) = mods(sml, cfg, &["TrapTriggerAreaOfEffect"]);
    set_radius(ctx, "TrapTriggerRadius", base_radius, calc_area_mod(inc_area, more_area), inc_area, more_area);
}

/// The `multiChain` of a throwing or placement rate: base, increased, more and action speed,
/// plus any `extra` link.
fn speed_chain(ctx: &Ctx, label: &str, base: ChainLink, stat: &str, noun: &str, extra: Option<ChainLink>, total: f64) -> Vec<String> {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let action_speed = ctx.output.borrow().num("ActionSpeedMod");
    let mut links = vec![
        ChainLink::new(format!("%.2f ^8(increased/reduced {noun} speed)"), 1.0 + sml.sum(ModType::Inc, cfg, &[stat]) / 100.0),
        ChainLink::new(format!("%.2f ^8(more/less {noun} speed)"), sml.more(cfg, &[stat])),
        ChainLink::new("%.2f ^8(action speed modifier)", action_speed),
    ];
    links.extend(extra);
    let mut lines = Vec::new();
    multi_chain(
        &mut lines,
        &Chain {
            label: Some(label.into()),
            base: Some(base),
            links,
            total: Some(fmt("= %.2f ^8per second", &[total.into()])),
            ..Default::default()
        },
    );
    lines
}

/// The "Throwing time:" `multiChain` of traps and mines.
fn throwing_time_chain(speed: f64, time_mod: f64, time: f64) -> Vec<String> {
    let mut lines = Vec::new();
    multi_chain(
        &mut lines,
        &Chain {
            label: Some("Throwing time:".into()),
            base: Some(ChainLink::new("%.2f ^8(base throwing time)", 1.0 / (speed * time_mod))),
            links: vec![ChainLink::new("%.2f ^8(total modifier)", time_mod)],
            total: Some(fmt("= %.2f ^8seconds per throw", &[time.into()])),
            ..Default::default()
        },
    );
    lines
}

/// `output[key]` and `output[key .. "Metre"]` for a radius, with its `breakdown.area`.
fn set_radius(ctx: &Ctx, key: &str, base_radius: f64, area_mod: f64, inc_area: f64, more_area: f64) {
    let radius = calc_radius(base_radius, area_mod, None);
    {
        let mut out = ctx.output.borrow_mut();
        out.set(key, radius);
        out.set(format!("{key}Metre"), radius / 10.0);
    }
    if let Some(b) = &ctx.breakdown {
        let breakpoints = calc_radius_breakpoints(base_radius, inc_area, more_area, None);
        let (lines, r) = breakdown::area(base_radius, area_mod, radius, breakpoints, None, None);
        b.borrow_mut().set(key, area_entry(lines, r));
    }
}

fn cooldown_stats(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let average_mode = ctx.env.config_input().opt_str("cooldownMode").unwrap_or("BASE") == "AVERAGE";
    let cd = calc_skill_cooldown(sml, &ctx.skill_cfg, &ctx.skill.skill_data.borrow());
    let effective_mult = 1.0 - cd.no_cooldown_chance;
    let average = average_mode && cd.no_cooldown_chance > 0.0;
    let effective_cooldown = if average { cd.cooldown * effective_mult } else { cd.cooldown };
    {
        let mut out = ctx.output.borrow_mut();
        out.set("Cooldown", cd.cooldown);
        out.set("EffectiveCooldown", effective_cooldown);
    }
    let Some(b) = &ctx.breakdown else { return };
    let base = ctx.skill.data_num("cooldown").unwrap_or(0.0) + sml.sum(ModType::Base, cfg, &["CooldownRecovery"]);
    let mut lines = vec![
        fmt("%.2fs ^8(base)", &[base.into()]),
        fmt("/ %.2f ^8(increased/reduced cooldown recovery)", &[(1.0 + sml.sum(ModType::Inc, cfg, &["CooldownRecovery"]) / 100.0).into()]),
    ];
    if average {
        let mut effective = vec!["Effective Cooldown:".to_string()];
        effective.extend(lines.iter().cloned());
        effective.push(fmt(
            "* %.2f ^8(effect of %d%% chance to not consume cooldown)",
            &[effective_mult.into(), (cd.no_cooldown_chance * 100.0).into()],
        ));
        effective.push(fmt("= %.3fs", &[effective_cooldown.into()]));
        b.borrow_mut().set_lines("EffectiveCooldown", effective);
    }
    if cd.rounded {
        lines.push("rounded up to nearest server tick".into());
    }
    lines.push(fmt("= %.3fs", &[cd.cooldown.into()]));
    b.borrow_mut().set_lines("Cooldown", lines);
}

fn stored_uses(ctx: &Ctx, base_uses: f64) {
    let additional = ctx.skill_mod_list.sum(ModType::Base, Some(&ctx.skill_cfg), &["AdditionalCooldownUses"]);
    let total = base_uses + additional;
    ctx.output.borrow_mut().set("StoredUses", total);
    let Some(b) = &ctx.breakdown else { return };
    let plural = |n: f64| if n == 1.0 { "" } else { "s" };
    let mut lines = vec![fmt("%d ^8(skill use%s)", &[base_uses.into(), plural(base_uses).into()])];
    if additional != 0.0 {
        lines.push(fmt("+ %d ^8(additional use%s)", &[additional.into(), plural(additional).into()]));
        lines.push(fmt("= %d ^8(total use%s)", &[total.into(), plural(total).into()]));
    }
    b.borrow_mut().set_lines("StoredUses", lines);
}

fn mine_stats(ctx: &Ctx, has_cooldown: bool) {
    let skill = ctx.skill;
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let data = pob_data::global();
    let mut base_speed = 1.0 / sml.sum(ModType::Base, cfg, &["MineLayingTime"]);
    let time_mod = mod_mult(sml, cfg, &["SkillMineThrowingTime"]);
    if time_mod > 0.0 {
        base_speed *= 1.0 / time_mod;
    }
    let action_speed = ctx.output.borrow().num("ActionSpeedMod");
    let mut speed = base_speed * mod_mult(sml, cfg, &["MineLayingSpeed"]) * action_speed;
    let mut throw_count = val(sml, "MineThrowCount", cfg);
    if has_cooldown {
        throw_count = 1.0;
    }
    let throw_count = ctx.env.mod_db.override_num(None, &["MineThrowCount"]).unwrap_or(throw_count);
    // Each additional mine thrown takes 10% more time.
    if throw_count >= 1.0 {
        speed /= 1.0 + (throw_count - 1.0) * 0.1;
    }
    let speed = speed.min(data.misc_num("ServerTickRate"));
    let time = 1.0 / speed;
    {
        let mut out = ctx.output.borrow_mut();
        out.set("MineThrowCount", throw_count);
        out.set("MineLayingSpeed", speed);
        out.set("MineLayingTime", time);
    }
    // The character throws mines and each mine throws traps.
    let time_override = if ctx.flag("trap") {
        time / throw_count / ctx.output.borrow().num("TrapThrowCount")
    } else {
        time / throw_count
    };
    skill.set_data("timeOverride", time_override);
    if let Some(b) = &ctx.breakdown {
        let extra = ChainLink::new("%.2f ^8(additional mine thrown)", 1.0 / (1.0 + (throw_count - 1.0) * 0.1));
        let base = ChainLink::new("%.2f ^8(base throwing rate)", base_speed);
        let lines = speed_chain(ctx, "Throwing rate:", base, "MineLayingSpeed", "throwing", Some(extra), speed);
        b.borrow_mut().set_lines("MineLayingTime", lines);
        if time_mod > 0.0 {
            b.borrow_mut().set_lines("MineThrowingTime", throwing_time_chain(speed, time_mod, time));
        }
    }
    let base_radius = data.misc_num("MineDetonationRadiusBase");
    let (inc_area, more_area) = mods(sml, cfg, &["MineDetonationAreaOfEffect"]);
    set_radius(ctx, "MineDetonationRadius", base_radius, calc_area_mod(inc_area, more_area), inc_area, more_area);
    if skill.has_type(SkillType::Aura) {
        let area_mod = ctx.output.borrow().num("AreaOfEffectMod");
        let (inc_area, more_area) = mods(sml, cfg, &["AreaOfEffect"]);
        set_radius(ctx, "MineAuraRadius", data.misc_num("MineAuraRadiusBase"), area_mod, inc_area, more_area);
    }
}

fn totem_stats(ctx: &Ctx) {
    let skill = ctx.skill;
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let placement_time = if ctx.flag("ballista") { "BallistaPlacementTime" } else { "TotemPlacementTime" };
    let base_speed = 1.0 / sml.sum(ModType::Base, cfg, &[placement_time]);
    let action_speed = ctx.output.borrow().num("ActionSpeedMod");
    let speed = base_speed * mod_mult(sml, cfg, &["TotemPlacementSpeed"]) * action_speed;
    {
        let mut out = ctx.output.borrow_mut();
        out.set("TotemPlacementSpeed", speed);
        out.set("TotemPlacementTime", 1.0 / speed);
    }
    if let Some(b) = &ctx.breakdown {
        let base = ChainLink::new("%.2f ^8(base placement speed)", base_speed);
        let lines = speed_chain(ctx, "Placement speed:", base, "TotemPlacementSpeed", "placement", None, speed);
        b.borrow_mut().set_lines("TotemPlacementTime", lines);
    }
    let limit_names = ["ActiveTotemLimit", "ActiveBallistaLimit"];
    let active_limit = sml
        .override_num(cfg, &limit_names)
        .unwrap_or_else(|| sml.sum(ModType::Base, cfg, &limit_names) * mod_mult(sml, cfg, &["ActiveTotemLimit"]));
    let summoned = ctx.env.mod_db.override_num(None, &["TotemsSummoned"]).unwrap_or(active_limit);
    {
        let mut out = ctx.output.borrow_mut();
        out.set("ActiveTotemLimit", active_limit);
        out.set("TotemsSummoned", summoned);
    }
    if let Some(b) = &ctx.breakdown {
        let note = if ctx.env.config_input().flag("TotemsSummoned") {
            " ^8(overridden from the Configuration tab)"
        } else {
            " ^8(can be overridden in the Configuration tab)"
        };
        b.borrow_mut().set_lines("ActiveTotemLimit", vec![format!("Totems Summoned: {}{note}", num_to_string(summoned))]);
    }
    let life_mod = mod_mult(sml, cfg, &["TotemLife"]);
    // Missing table entries are an arithmetic error on nil in the Lua.
    let totem_level = skill.data_num("totemLevel");
    let base_life = totem_level.and_then(|l| level_table("monsterAllyLifeTable", l)).unwrap_or(f64::NAN);
    let life_mult = skill.skill_totem_id.get().and_then(|id| misc_by_number("totemLifeMult", id)).unwrap_or(f64::NAN);
    let life = round((base_life * life_mult).floor() * life_mod);
    let energy_shield = sml.sum(ModType::Base, cfg, &["TotemEnergyShield"]);
    let block_chance = sml.sum(ModType::Base, cfg, &["TotemBlockChance"]);
    let armour = sml.sum(ModType::Base, cfg, &["TotemArmour"]);
    {
        let mut out = ctx.output.borrow_mut();
        out.set("TotemLifeMod", life_mod);
        out.set("TotemLife", life);
        out.set("TotemEnergyShield", energy_shield);
        out.set("TotemBlockChance", block_chance);
        out.set("TotemArmour", armour);
    }
    let Some(b) = &ctx.breakdown else { return };
    let level = num_to_string(totem_level.unwrap_or(f64::NAN));
    let life_lines = vec![
        format!("Totem level: {level}"),
        format!("{} ^8(base life for a level {level} monster)", num_to_string(base_life)),
        format!("x {} ^8(life multiplier for this totem type)", num_to_string(life_mult)),
        format!("x {} ^8(totem life modifier)", num_to_string(life_mod)),
        format!("= {}", num_to_string(life)),
    ];
    let mut b = b.borrow_mut();
    b.set("TotemLifeMod", mod_breakdown(sml, cfg, &["TotemLife"]));
    b.set_lines("TotemLife", life_lines);
    b.set("TotemEnergyShield", mod_breakdown(sml, cfg, &["TotemEnergyShield"]));
    b.set("TotemBlockChance", mod_breakdown(sml, cfg, &["TotemBlockChance"]));
    b.set("TotemArmour", mod_breakdown(sml, cfg, &["TotemArmour"]));
}

/// `data[table][key]` for a `Data/Misc.lua` table with numeric keys, which the data dump
/// splits between the sequence part and string keys.
fn misc_by_number(table: &str, key: f64) -> Option<f64> {
    let t = pob_data::global().misc.get(table)?;
    t.idx(key as usize).as_num().or_else(|| t.get(&num_to_string(key)).as_num())
}

fn brand_stats(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let range = pob_data::global().misc_num("BrandAttachmentRangeBase") * mod_mult(sml, cfg, &["BrandAttachmentRange"]);
    let limit = sml.sum(ModType::Base, cfg, &["ActiveBrandLimit"]);
    {
        let mut out = ctx.output.borrow_mut();
        out.set("BrandAttachmentRange", range);
        out.set("BrandAttachmentRangeMetre", range / 10.0);
        out.set("ActiveBrandLimit", limit);
    }
    if let Some(b) = &ctx.breakdown {
        b.borrow_mut().set("BrandAttachmentRange", Table::new().with("radius", range));
    }
}

fn corpse_life(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let data = pob_data::global();
    // `output.CorpseLevel or 1`: the sum is never nil.
    let level = sml.sum(ModType::Base, cfg, &["CorpseLevel"]);
    let level_life = level_table("monsterLifeTable", level).unwrap_or(f64::NAN);
    let variety = ctx.skill.skill_data.borrow().value("corpseMonsterVariety").clone();
    let variety_mult = variety
        .as_str()
        .and_then(|v| data.misc.get("monsterVarietyLifeMult").and_then(|t| t.get(v).as_num()))
        .unwrap_or(1.0);
    let map_mult = misc_by_number("mapLevelLifeMult", ctx.env.enemy_level).unwrap_or(1.0);
    let base_life = level_life * variety_mult * map_mult;
    let life_inc = 1.0 + sml.sum(ModType::Inc, cfg, &["CorpseLife"]) / 100.0;
    let life = base_life * life_inc;
    {
        let mut out = ctx.output.borrow_mut();
        out.set("CorpseLevel", level);
        out.set("BaseCorpseLife", base_life);
        out.set("CorpseLifeInc", life_inc);
        out.set("CorpseLife", life);
    }
    let Some(b) = &ctx.breakdown else { return };
    let lines = vec![
        fmt("%d ^8(base life of a level %d monster)", &[level_life.into(), level.into()]),
        fmt("x %.2f ^8(%s variety multiplier)", &[variety_mult.into(), variety]),
        fmt("x %.2f ^8(map level %d monster life multiplier from config)", &[map_mult.into(), Value::Num(ctx.env.enemy_level)]),
        fmt(" = %d ^8(base corpse life)", &[base_life.into()]),
        String::new(),
        fmt("x %.2f ^8(corpse maximum life increases)", &[life_inc.into()]),
        fmt(" = %d", &[life.into()]),
    ];
    b.borrow_mut().set_lines("CorpseLife", lines);
}
