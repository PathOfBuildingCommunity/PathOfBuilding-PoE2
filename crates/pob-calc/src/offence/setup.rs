//! Skill setup before the skill type stats (`CalcOffence.lua`, "Calculate armour break" up
//! to `local isAttack`): skill conditions and data, weapon damage granted to spells, the
//! mod conversions, repeats, crossbow ammo, seals, random physical damage and momentum.

use pob_core::common::round_to;
use pob_core::{Mod, ModFlag, ModTag, ModType, SkillType, TagType, Value};

use super::helpers::{calc_crossbow_ammo_stats, get_skill_name_from_flag};
use super::{Ctx, DMG_TYPES, setup_conversions, setup_repeats};
use crate::breakdown::{Chain, ChainLink, fmt, multi_chain};
use crate::calc_tools::{mod_mult, val};
use crate::mod_store::ModCfg;
use crate::model::{Actor, TableExt, TableRef};

pub(super) fn run(ctx: &mut Ctx) {
    let armour_break = val(&ctx.skill_mod_list, "ArmourBreakPerHit", Some(&ctx.skill_cfg));
    ctx.output.borrow_mut().set("ArmourBreakPerHit", armour_break);

    // `runSkillFunc("initialFunc")` is left out: no PoE2 skill defines an `initialFunc`.

    set_skill_conditions(ctx);
    apply_skill_data_mods(ctx);
    add_transfiguration(ctx);
    add_nightblade(ctx);
    set_limits_and_flasks(ctx);
    apply_energy_blade(ctx);
    apply_battlemage(ctx);
    apply_spellblade(ctx);
    apply_parent_main_hand_damage(ctx);
    apply_integrated_efficiency(ctx);
    setup_conversions::run(ctx);
    setup_repeats::barrage(ctx);
    setup_repeats::repeats(ctx);
    add_weapon_type_damage_to_spells(ctx, "gainPercentBaseWandDamageToSpells", "Wand", "Spellslinger");
    add_weapon_type_damage_to_spells(ctx, "gainPercentBaseDaggerDamageToSpells", "Dagger", "Blade Blast of Dagger Detonation");
    apply_crossbow_ammo(ctx);
    if ctx.skill.has_type(SkillType::Grenade) {
        let detonate_twice = ctx.skill_mod_list.sum(ModType::Base, Some(&ctx.skill_cfg), &["GrenadeActivateTwice"]).min(100.0);
        ctx.mod_db.add_mod(Mod::new("DPS", ModType::More, detonate_twice).with_source("Grenade Activate Twice"));
    }
    if ctx.flag("bothWeaponAttack") && ctx.skill.data_flag("doubleHitsWhenDualWielding") {
        ctx.skill_mod_list.add_mod(Mod::new("DPS", ModType::More, 100.0).with_source("Hits with both weapons"));
    }
    apply_seals(ctx);
    apply_random_phys(ctx);
    apply_momentum(ctx);
}

/// `modLib.createMod(name, type, value, mod.source, mod.flags, mod.keywordFlags, unpack(mod))`:
/// a copy of `m` under a new name, type and value.
pub(super) fn derived_mod(m: &Mod, name: &str, ty: ModType, value: impl Into<Value>) -> Mod {
    Mod { name: name.to_string(), ty, value: value.into(), ..m.clone() }
}

fn set_skill_conditions(ctx: &Ctx) {
    let skill_cond = &ctx.skill_cfg.skill_cond;
    for (cond, data_key, flag) in [("SkillIsTriggered", "triggered", "triggered"), ("SkillIsFocused", "chanceToTriggerOnFocus", "focused")] {
        let value = ctx.skill.skill_data.borrow().value(data_key).clone();
        // Assigning nil removes the entry, so the condition table's fallbacks apply again.
        if value.is_nil() {
            skill_cond.remove(cond);
        } else {
            skill_cond.set(cond, value.truthy());
        }
        if skill_cond.get(cond) {
            ctx.set_flag(flag, true);
        }
    }
}

fn apply_skill_data_mods(ctx: &Ctx) {
    for value in ctx.skill_mod_list.list(Some(&ctx.skill_cfg), &["SkillData"]) {
        let Some(key) = value.get("key").as_str() else { continue };
        let new_value = value.get("value");
        if value.get("merge").as_str() == Some("MAX") {
            let current = ctx.skill.data_num(key).unwrap_or(0.0);
            ctx.skill.set_data(key, new_value.num_or(f64::NAN).max(current));
        } else {
            ctx.skill.set_data(key, new_value.clone());
        }
    }
}

fn add_transfiguration(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let scale = pob_data::global().misc_num("Transfiguration");
    let kinds = [
        ("TransfigurationOfBody", "Life", "Transfiguration of Body", ModFlag::Attack),
        ("TransfigurationOfMind", "Mana", "Transfiguration of Mind", 0),
        ("TransfigurationOfSoul", "EnergyShield", "Transfiguration of Soul", ModFlag::Spell),
    ];
    for (flag, stat, source, flags) in kinds {
        if !sml.flag(None, &[flag]) {
            continue;
        }
        let inc = (sml.sum(ModType::Inc, None, &[stat]) * scale).floor();
        sml.add_mod(Mod::new("Damage", ModType::Inc, inc).with_source(source).with_flags(flags));
    }
}

fn add_nightblade(ctx: &Ctx) {
    if !ctx.mod_db.flag(None, &["Elusive"]) || !ctx.skill_mod_list.flag(None, &["SupportedByNightblade"]) {
        return;
    }
    let elusive_effect = ctx.output.borrow().get("ElusiveEffectMod").unwrap_or(f64::NAN) / 100.0;
    let nightblade_multi = ctx.skill_mod_list.sum(ModType::Base, None, &["NightbladeElusiveCritMultiplier"]);
    ctx.skill_mod_list.add_mod(Mod::new("CritMultiplier", ModType::Base, (nightblade_multi * elusive_effect).floor()).with_source("Nightblade"));
}

fn set_limits_and_flasks(ctx: &Ctx) {
    let cfg = Some(&ctx.skill_cfg);
    let trap_limit = ctx.skill_mod_list.sum(ModType::Base, cfg, &["ActiveTrapLimit"]);
    let mine_limit = ctx.skill_mod_list.sum(ModType::Base, cfg, &["ActiveMineLimit"]);
    let multipliers = ctx.env.item_mod_db.multipliers.borrow();
    let mut output = ctx.output.borrow_mut();
    output.set("ActiveTrapLimit", trap_limit);
    output.set("ActiveMineLimit", mine_limit);
    for key in ["LifeFlaskRecovery", "LifeFlask1MaxCharges", "LifeFlask2MaxCharges", "ManaFlask1MaxCharges", "ManaFlask2MaxCharges"] {
        output.set(key, multipliers.get(key).map_or(Value::Nil, |v| Value::Num(*v)));
    }
}

/// `actor.itemList[slot] and actor.itemList[slot].weaponData and actor.itemList[slot].weaponData[1]`.
fn has_weapon(actor: &Actor, slot: &str) -> bool {
    actor.item(slot).is_some_and(|item| item.weapon(1).is_some())
}

fn apply_energy_blade(ctx: &Ctx) {
    if !ctx.mod_db.condition("AffectedByEnergyBlade") {
        return;
    }
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let dmg_mod = mod_mult(sml, cfg, &["EnergyBladeDamage"]);
    let speed_mod = mod_mult(sml, cfg, &["EnergyBladeAttackSpeed"]);
    // The Lua walks the two slots with `pairs`; each slot only writes its own weapon data.
    for (slot, weapon_data) in [("Weapon 1", ctx.actor.weapon_data1()), ("Weapon 2", ctx.actor.weapon_data2())] {
        if !has_weapon(ctx.actor, slot) {
            continue;
        }
        let name = weapon_data.borrow().opt_str("name").map(str::to_string);
        let Some(base) = name.and_then(|n| pob_data::global().get_item_base(&n)) else { continue };
        let Some(weapon_base) = &base.weapon else { continue };
        let base_stat = |key: &str| weapon_base.get(key).copied();
        let mut damage = Vec::new();
        for damage_type in DMG_TYPES {
            for bound in ["Min", "Max"] {
                let added = sml.sum(ModType::Base, cfg, &[&format!("EnergyBlade{bound}{damage_type}")]);
                let stat = format!("{damage_type}{bound}");
                damage.push((base_stat(&stat).unwrap_or(0.0) + (added * dmg_mod).floor(), stat));
            }
        }
        let mut weapon = weapon_data.borrow_mut();
        weapon.set("CritChance", base_stat("CritChanceBase").map_or(Value::Nil, Value::Num));
        weapon.set("AttackRate", base_stat("AttackRateBase").unwrap_or(f64::NAN) * speed_mod);
        weapon.set("Range", base_stat("Range").map_or(Value::Nil, Value::Num));
        for (value, stat) in damage {
            weapon.set(stat, value);
        }
    }
}

/// Adds `floor(base(stat) * mult)` spell damage for each `<Type>Min` and `<Type>Max` stat.
fn add_spell_base_damage(ctx: &Ctx, source: &str, mult: f64, base: impl Fn(&str) -> f64) {
    for damage_type in DMG_TYPES {
        for bound in ["Min", "Max"] {
            let stat = format!("{damage_type}{bound}");
            let value = (base(&stat) * mult).floor();
            ctx.skill_mod_list.add_mod(Mod::new(stat, ModType::Base, value).with_source(source).with_flags(ModFlag::Spell));
        }
    }
}

fn apply_battlemage(ctx: &Ctx) {
    // The main hand is checked through `itemList` because `weaponData1` holds unarmed
    // values when no weapon is equipped.
    if !ctx.skill_mod_list.flag(None, &["Battlemage"]) || !has_weapon(ctx.actor, "Weapon 1") {
        return;
    }
    let multiplier = ctx.skill_mod_list.max(Some(&ctx.skill_cfg), &["MainHandWeaponDamageAppliesToSpells"]).unwrap_or(100.0) / 100.0;
    let weapon = ctx.actor.weapon_data1();
    add_spell_base_damage(ctx, "Battlemage", multiplier, |stat| weapon.borrow().num(stat));
}

fn apply_spellblade(ctx: &Ctx) {
    let constants = pob_data::global().constant("weaponTypeInfo");
    let weapon1 = ctx.actor.weapon_data1();
    let weapon2 = ctx.actor.weapon_data2();
    let type_info = |weapon: &TableRef| weapon.borrow().opt_str("type").map(|t| constants.get(t).clone()).unwrap_or_default();
    let weapon1_info = type_info(&weapon1);
    let weapon2_info = type_info(&weapon2);
    let Some(spellblade_multi) = ctx.skill_mod_list.max(Some(&ctx.skill_cfg), &["OneHandWeaponDamageAppliesToSpells"]) else { return };
    if !has_weapon(ctx.actor, "Weapon 1") || !weapon1_info.get("melee").truthy() || !weapon1_info.get("oneHand").truthy() {
        return;
    }
    let dual = weapon2_info.truthy();
    let multiplier = spellblade_multi / 100.0 * if dual { 0.6 } else { 1.0 };
    add_spell_base_damage(ctx, "Spellblade Main Hand", multiplier, |stat| weapon1.borrow().num(stat));
    if dual {
        add_spell_base_damage(ctx, "Spellblade Off Hand", multiplier, |stat| weapon2.borrow().num(stat));
    }
}

/// Tactician's "Watch How I Do It": minions gain a share of the parent's main hand damage.
fn apply_parent_main_hand_damage(ctx: &Ctx) {
    let Some(parent) = ctx.actor.parent() else { return };
    if !ctx.mod_db.flag(None, &["GainMainHandDmgFromParent"]) || parent.item("Weapon 1").is_none() {
        return;
    }
    let mut mod_source = Some(String::new());
    for row in ctx.mod_db.tabulate(Some(ModType::Flag), None, &["GainMainHandDmgFromParent"]) {
        mod_source = row.m.source.clone();
    }
    let source_cfg = ModCfg { source: mod_source.clone(), ..Default::default() };
    let mod_value = parent.mod_db().sum(ModType::Base, Some(&source_cfg), &["Multiplier:MainHandDamageToAllies"]);
    let parent_weapon = parent.weapon_data1();
    for damage_type in DMG_TYPES {
        for bound in ["Min", "Max"] {
            let stat = format!("{damage_type}{bound}");
            if !parent_weapon.borrow().has(&stat) {
                continue;
            }
            let percent_stat = ModTag::new(TagType::PercentStat)
                .with("stat", format!("{stat}OnWeapon 1"))
                .with("percent", mod_value)
                .with("actor", "parent");
            let attack = ModTag::new(TagType::SkillType).with("skillType", f64::from(SkillType::Attack.0));
            let mut m = Mod::new(stat, ModType::Base, 1.0).with_tag(percent_stat).with_tag(attack);
            m.source = mod_source.clone();
            ctx.skill_mod_list.add_mod(m);
        }
    }
}

/// Gemling's "Integrated Efficiency": bonuses per supporting gem of each colour.
fn apply_integrated_efficiency(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let flags = ["SkillDamageIncreasedPerRedSupport", "SkillSpeedIncreasedPerGreenSupport", "SkillCritChanceIncreasedPerBlueSupport"];
    if !flags.iter().any(|f| sml.flag(None, &[f])) {
        return;
    }
    let data = pob_data::global();
    let mut counts = [0.0; 3];
    for support in &ctx.skill.support_list {
        let color = support.gem_data.and_then(|g| data.gem_effect(g)).and_then(|e| e.color);
        if let Some(color @ 1..=3) = color {
            counts[usize::from(color) - 1] += 1.0;
        }
    }
    let lookup_mod_data = |flag: &str| {
        let rows = ctx.actor.mod_db().tabulate(Some(ModType::Flag), None, &[flag]);
        rows.first().map(|row| (row.m.source.clone(), row.m.num()))
    };
    let add = |name: &str, value: f64, source: &Option<String>| {
        let mut m = Mod::new(name, ModType::Inc, value);
        m.source = source.clone();
        sml.add_mod(m);
    };
    if sml.flag(None, &[flags[0]])
        && let Some((source, value)) = lookup_mod_data(flags[0])
    {
        add("Damage", counts[0] * value, &source);
    }
    if sml.flag(None, &[flags[1]])
        && let Some((source, value)) = lookup_mod_data(flags[1])
    {
        for name in ["Speed", "WarcrySpeed", "TotemPlacementSpeed"] {
            add(name, counts[1] * value, &source);
        }
    }
    if sml.flag(None, &[flags[2]])
        && let Some((source, value)) = lookup_mod_data(flags[2])
    {
        add("CritChance", counts[2] * value, &source);
    }
}

/// Spellslinger and Blade Blast: a share of the wand or dagger base damage, averaged over
/// both hands when both hold one.
fn add_weapon_type_damage_to_spells(ctx: &Ctx, data_key: &str, weapon_type: &str, source: &str) {
    let Some(percent) = ctx.skill.data_num(data_key) else { return };
    let mult = percent / 100.0;
    let weapon1 = ctx.actor.weapon_data1();
    let weapon2 = ctx.actor.weapon_data2();
    let is_type = |w: &TableRef| w.borrow().opt_str("type") == Some(weapon_type);
    match (is_type(&weapon1), is_type(&weapon2)) {
        (true, true) => add_spell_base_damage(ctx, source, mult, |stat| (weapon1.borrow().num(stat) + weapon2.borrow().num(stat)) / 2.0),
        (true, false) => add_spell_base_damage(ctx, source, mult, |stat| weapon1.borrow().num(stat)),
        (false, true) => add_spell_base_damage(ctx, source, mult, |stat| weapon2.borrow().num(stat)),
        (false, false) => {}
    }
}

/// Bolt skills take their cost, bolt count and reload time from their ammo skill.
fn apply_crossbow_ammo(ctx: &Ctx) {
    let skill = ctx.skill;
    if !skill.has_type(SkillType::CrossbowSkill) || skill.has_type(SkillType::Grenade) || skill.has_type(SkillType::CrossbowAmmoSkill) {
        return;
    }
    let ammo = calc_crossbow_ammo_stats(ctx.actor, skill);
    if let Some(level) = skill.active_effect.granted_effect_level.borrow_mut().as_mut() {
        level.set("cost", ammo.cost.unwrap_or(Value::Nil));
    }
    skill.set_data("boltCount", ammo.bolt_count);
    skill.set_data("reloadTime", ammo.reload_time.map_or(Value::Nil, Value::Num));
}

fn apply_seals(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    if !sml.flag(None, &["HasSeals"]) || sml.flag(None, &["NoRepeatBonuses"]) {
        return;
    }
    let cfg = Some(&ctx.skill_cfg);
    let cast_time = ctx.skill.granted_effect().cast_time.unwrap_or(f64::NAN);
    let total_cast_speed = 1.0 / cast_time * mod_mult(sml, cfg, &["Speed"]);
    let seal_cooldown = cast_time * sml.sum(ModType::Base, cfg, &["SealGainFrequency"]) / mod_mult(sml, cfg, &["SealGainFrequency"]) / 100.0;
    let seal_max = sml.sum(ModType::Base, cfg, &["SealCount"]);
    let time_max_seals = seal_cooldown * seal_max;
    {
        let mut output = ctx.output.borrow_mut();
        output.set("SealCooldown", seal_cooldown);
        output.set("SealMax", seal_max);
        output.set("TimeMaxSeals", time_max_seals);
    }
    let damage_seal = sml.flag(None, &["DamageSeal"]);
    if damage_seal {
        ctx.output.borrow_mut().set("AverageBurstHits", seal_max);
    }
    let use_max_unleash = || sml.flag(None, &["UseMaxUnleash"]);
    let main_skill = ctx.env.player.main_skill();
    if damage_seal && !ctx.skill.data_flag("hitTimeOverride") {
        let skill_name = get_skill_name_from_flag(sml, "DamageSeal").unwrap_or("Support");
        if use_max_unleash() {
            for row in sml.tabulate(Some(ModType::Inc), Some(&ModCfg::default()), &["MaxSealCrit"]) {
                sml.add_mod(derived_mod(&row.m, "CritChance", ModType::Inc, row.m.value.clone()));
            }
            let dps = seal_max * mod_mult(sml, cfg, &["SealRepeatPenalty"]) * 100.0;
            if let Some(main) = &main_skill {
                main.skill_mod_list().add_mod(Mod::new("DPS", ModType::More, dps).with_source(skill_name));
                main.set_data("hitTimeOverride", time_max_seals.max(total_cast_speed * 1.1));
            }
        } else {
            let dps = round_to(1.0 / seal_cooldown / (total_cast_speed * 1.1) * mod_mult(sml, cfg, &["SealRepeatPenalty"]) * 100.0, 2);
            if let Some(main) = &main_skill {
                main.skill_mod_list().add_mod(Mod::new("DPS", ModType::More, dps).with_source(skill_name));
            }
        }
    }
    if sml.flag(None, &["AreaSeal"]) {
        let skill_name = get_skill_name_from_flag(sml, "AreaSeal").unwrap_or("Support");
        let seal_area = (mod_mult(sml, cfg, &["SealRepeatPenalty"]) - 1.0) * 100.0;
        if use_max_unleash() {
            if let Some(main) = &main_skill {
                main.skill_mod_list().add_mod(Mod::new("AreaOfEffect", ModType::Inc, seal_max * seal_area).with_source(skill_name));
                main.set_data("hitTimeOverride", time_max_seals.max(total_cast_speed * 1.1));
            }
        } else if let Some(main) = &main_skill {
            let area = round_to(1.0 / seal_cooldown / total_cast_speed * seal_area, 2);
            main.skill_mod_list().add_mod(Mod::new("AreaOfEffect", ModType::Inc, area).with_source(skill_name));
        }
    }

    let Some(b) = &ctx.breakdown else { return };
    let mut lines = Vec::new();
    multi_chain(&mut lines, &Chain {
        label: Some("Gain frequency:".into()),
        base: Some(ChainLink::new("%.2fs ^8(base cast time)", cast_time)),
        links: vec![
            ChainLink::new("%.2f ^8(increased/reduced gain frequency)", 1.0 + sml.sum(ModType::Inc, cfg, &["SealGainFrequency"]) / 100.0),
            ChainLink::new("%d%% ^8(of cast time)", sml.sum(ModType::Base, cfg, &["SealGainFrequency"])),
            ChainLink::new("%.2f ^8(increased/reduced cast speed)", 1.0 / mod_mult(sml, cfg, &["Speed"])),
        ],
        total: Some(fmt("= %.2fs ^8per Seal", &[seal_cooldown.into()])),
        ..Default::default()
    });
    b.borrow_mut().set_lines("SealGainTime", lines);
}

/// Splits "random element" damage gains and conversions by the configured element mode.
fn apply_random_phys(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let cfg = Some(&ctx.skill_cfg);
    let random_stats = ["PhysicalDamageGainAsRandom", "PhysicalDamageConvertToRandom", "PhysicalDamageGainAsColdOrLightning", "DamageGainAsRandom"];
    if sml.sum(ModType::Base, cfg, &random_stats) <= 0.0 {
        return;
    }
    ctx.set_flag("randomPhys", true);
    let phys_mode = ctx.env.config_input().opt_str("physMode").unwrap_or("AVERAGE").to_string();
    let any_element: &[&str] = match phys_mode.as_str() {
        "AVERAGE" => &["Fire", "Cold", "Lightning"],
        "FIRE" => &["Fire"],
        "COLD" => &["Cold"],
        "LIGHTNING" => &["Lightning"],
        _ => &[],
    };
    split_random_mods(ctx, "DamageGainAsRandom", "DamageGainAs", any_element);
    split_random_mods(ctx, "PhysicalDamageGainAsRandom", "PhysicalDamageGainAs", any_element);
    split_random_mods(ctx, "PhysicalDamageConvertToRandom", "PhysicalDamageConvertTo", any_element);
    let cold_or_lightning: &[&str] = match phys_mode.as_str() {
        "AVERAGE" | "FIRE" => &["Cold", "Lightning"],
        "COLD" => &["Cold"],
        "LIGHTNING" => &["Lightning"],
        _ => &[],
    };
    split_random_mods(ctx, "PhysicalDamageGainAsColdOrLightning", "PhysicalDamageGainAs", cold_or_lightning);
}

/// Adds a `<prefix><element>` copy of each `from` mod per element, splitting the value
/// evenly between them.
fn split_random_mods(ctx: &Ctx, from: &str, prefix: &str, elements: &[&str]) {
    let sml = &ctx.skill_mod_list;
    for row in sml.tabulate(Some(ModType::Base), Some(&ctx.skill_cfg), &[from]) {
        let value = row.m.num() / elements.len() as f64;
        for element in elements {
            sml.add_mod(derived_mod(&row.m, &format!("{prefix}{element}"), ModType::Base, value));
        }
    }
}

fn apply_momentum(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    if !sml.flag(None, &["SupportedByMomentum"]) {
        return;
    }
    let cfg = Some(&ctx.skill_cfg);
    let max_stacks = sml.sum(ModType::Base, cfg, &["MomentumStacksMax"]);
    let extra_stacks = sml.sum(ModType::Base, cfg, &["MomentumStacksExtra"]);
    let name = "Multiplier:MomentumStacks";
    let has_stacks = ctx.mod_db.has_mod(ModType::Base, None, &[name]);
    let combat = || ModTag::new(TagType::Condition).with("var", "Combat");
    if max_stacks > 0.0 {
        if !has_stacks {
            let stacks = ((max_stacks + extra_stacks) / 2.0).min(max_stacks);
            ctx.mod_db.add_mod(Mod::new(name, ModType::Base, stacks).with_source("Config").with_tag(combat()));
        } else if ctx.mod_db.sum(ModType::Base, None, &[name]) > max_stacks {
            ctx.mod_db.replace_mod(Mod::new(name, ModType::Base, max_stacks).with_source("Config").with_tag(combat()));
        }
    } else if has_stacks {
        ctx.mod_db.replace_mod(Mod::new(name, ModType::Base, 0.0).with_source("Config"));
    }
}
