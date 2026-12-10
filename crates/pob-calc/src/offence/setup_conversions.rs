//! Mods of one kind that apply as another (`CalcOffence.lua`, "Minion Damage conversion
//! from Spiritual Aid" to the Galvanic Arrow area conversion): each block copies the
//! matching mods under a new name or with new flags.

use pob_core::{KeywordFlag, Mod, ModFlag, ModType, SkillType, Value};

use super::Ctx;
use super::helpers::mod_has_skill_type;
use super::setup::derived_mod;
use crate::calc_tools::converted_mod_tags;
use crate::mod_store::ModCfg;

pub(super) fn run(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let has = |flag: &str| sml.flag(None, &[flag]);
    if has("MinionDamageAppliesToPlayer") || sml.flag(Some(&ctx.skill_cfg), &["MinionDamageAppliesToPlayer"]) {
        minion_damage_to_player(ctx);
    }
    if has("CompanionDamageAppliesToPlayer") {
        companion_damage_to_player(ctx);
    }
    if has("MinionAttackSpeedAppliesToPlayer") {
        minion_attack_speed_to_player(ctx);
    }
    if has("SpellDamageAppliesToAttacks") {
        spell_damage_to_attacks(ctx);
    }
    if has("ThornsDamageApplyToAttackDamage") {
        derive(ctx, ModType::Inc, &ModCfg::flags(ModFlag::Thorns), "Damage", |m| {
            Some(derived_mod(m, "Damage", ModType::Inc, m.value.clone()).with_flags((m.flags & !ModFlag::Thorns) | ModFlag::Attack))
        });
    }
    if has("CastSpeedAppliesToAttacks") {
        // Several sources are assumed not to stack, so only the largest applies.
        let multiplier = improved_multiplier(ctx, "ImprovedCastSpeedAppliesToAttacks");
        derive(ctx, ModType::Inc, &ModCfg::flags(ModFlag::Cast), "Speed", |m| {
            (m.flags & ModFlag::Cast != 0).then(|| {
                let flags = (m.flags & !ModFlag::Cast) | ModFlag::Attack;
                scaled(m, "Speed", ModType::Inc, multiplier, false).with_flags(flags)
            })
        });
    }
    if has("CastSpeedAppliesToProjectileSpeed") {
        let multiplier = improved_multiplier(ctx, "ImprovedCastSpeedAppliesToProjectileSpeed");
        derive(ctx, ModType::Inc, &ModCfg::flags(ModFlag::Cast), "Speed", |m| {
            Some(scaled(m, "ProjectileSpeed", m.ty, multiplier, false).with_flags(m.flags & !ModFlag::Cast))
        });
    }
    if has("ProjectileSpeedAppliesToBowDamage") {
        derive(ctx, ModType::Inc, &ModCfg::flags(ModFlag::Bow), "ProjectileSpeed", |m| {
            Some(derived_mod(m, "Damage", m.ty, m.value.clone()).with_flags(ModFlag::Bow | ModFlag::Hit))
        });
    }
    if has("WarcryDamageAppliesToSkill") {
        let warcry_cfg = ModCfg::keyword_flags(KeywordFlag::Warcry);
        for ty in [ModType::Inc, ModType::More] {
            derive(ctx, ty, &warcry_cfg, "Damage", |m| {
                (m.keyword_flags & KeywordFlag::Warcry != 0)
                    .then(|| derived_mod(m, "Damage", m.ty, m.value.clone()).with_keyword_flags(m.keyword_flags & !KeywordFlag::Warcry))
            });
        }
    }
    if has("PinBuildupInsteadOfHeavyStunBuildup") {
        rename_inc_and_more(ctx, "EnemyHeavyStunBuildup", "EnemyPinBuildup");
    }
    if has("FreezeBuildupInsteadOfStunBuildup") {
        rename_inc_and_more(ctx, "EnemyHeavyStunBuildup", "EnemyFreezeBuildup");
    }
    if has("ProjectileSpeedAppliesToProjectileDamage") {
        derive(ctx, ModType::Inc, &ModCfg::default(), "ProjectileSpeed", |m| {
            Some(derived_mod(m, "Damage", m.ty, m.value.clone()).with_flags(ModFlag::Projectile))
        });
    }
    claw_conversions(ctx);
    if has("CritChanceIncreasedByUncappedLightningRes") {
        crit_chance_from_output(ctx, "CritChanceIncreasedByUncappedLightningRes", "LightningResistTotal");
    }
    if has("CritChanceIncreasedByLightningRes") {
        crit_chance_from_output(ctx, "CritChanceIncreasedByLightningRes", "LightningResist");
    }
    if has("CritChanceIncreasedByOvercappedLightningRes") {
        crit_chance_from_output(ctx, "CritChanceIncreasedByOvercappedLightningRes", "LightningResistOverCap");
    }
    if has("CritChanceIncreasedBySpellSuppressChance") {
        crit_chance_from_output(ctx, "CritChanceIncreasedBySpellSuppressChance", "SpellSuppressionChance");
    }
    let empty = ModCfg::default();
    if has("LightRadiusAppliesToAccuracy") {
        derive(ctx, ModType::Inc, &empty, "LightRadius", |m| Some(derived_mod(m, "Accuracy", ModType::Inc, m.value.clone())));
    }
    if has("LightRadiusAppliesToAreaOfEffect") {
        derive(ctx, ModType::Inc, &empty, "LightRadius", |m| Some(derived_mod(m, "AreaOfEffect", ModType::Inc, (m.num() / 2.0).floor())));
    }
    if has("LightRadiusAppliesToDamage") {
        derive(ctx, ModType::Inc, &empty, "LightRadius", |m| Some(derived_mod(m, "Damage", ModType::Inc, m.value.clone())));
    }
    if has("CastSpeedAppliesToTrapThrowingSpeed") {
        derive(ctx, ModType::Inc, &ModCfg::flags(ModFlag::Cast), "Speed", |m| {
            (m.flags == 0 || m.flags & ModFlag::Cast != 0).then(|| {
                let flags = m.flags & !ModFlag::Cast & !ModFlag::Attack;
                derived_mod(m, "TrapThrowingSpeed", ModType::Inc, m.value.clone()).with_flags(flags)
            })
        });
    }
    if ctx.skill.data_flag("arrowSpeedAppliesToAreaOfEffect") {
        derive(ctx, ModType::Inc, &ModCfg::flags(ModFlag::Bow), "ProjectileSpeed", |m| {
            Some(derived_mod(m, "AreaOfEffect", ModType::Inc, m.value.clone()))
        });
    }
}

/// Adds the mod `derive` makes from each `ty` mod named `name` that `cfg` matches.
/// The mods are collected before any is added, as `Tabulate` returns a snapshot.
fn derive(ctx: &Ctx, ty: ModType, cfg: &ModCfg, name: &str, derive: impl Fn(&Mod) -> Option<Mod>) {
    for row in ctx.skill_mod_list.tabulate(Some(ty), Some(cfg), &[name]) {
        if let Some(m) = derive(&row.m) {
            ctx.skill_mod_list.add_mod(m);
        }
    }
}

/// `(skillModList:Max(skillCfg, name) or 100) / 100`.
fn improved_multiplier(ctx: &Ctx, name: &str) -> f64 {
    ctx.skill_mod_list.max(Some(&ctx.skill_cfg), &[name]).unwrap_or(100.0) / 100.0
}

/// A copy of `m` with its value scaled by `multiplier` and its tags converted by
/// `calcLib.getConvertedModTags`.
fn scaled(m: &Mod, name: &str, ty: ModType, multiplier: f64, minion_mods: bool) -> Mod {
    let mut copy = derived_mod(m, name, ty, m.num() * multiplier);
    copy.tags = converted_mod_tags(&m.tags, multiplier, minion_mods);
    copy
}

/// Spiritual Aid and The Scourge: increased minion damage applies to the player.
fn minion_damage_to_player(ctx: &Ctx) {
    let multiplier = improved_multiplier(ctx, "ImprovedMinionDamageAppliesToPlayer");
    for value in ctx.skill_mod_list.list(Some(&ctx.skill_cfg), &["MinionModifier"]) {
        let Some(m) = value.get("mod").as_mod() else { continue };
        if m.name == "Damage" && m.ty == ModType::Inc {
            ctx.skill_mod_list.add_mod(scaled(m, "Damage", ModType::Inc, multiplier, true));
        }
    }
}

/// Inspiring Ally: increased companion damage applies to the player.
fn companion_damage_to_player(ctx: &Ctx) {
    let temp_cfg = ctx.skill_cfg.clone();
    // `copyTable(skillCfg, true)` is shallow, so this adds the type to the skill's own
    // `skillTypes` for the rest of the calculation.
    if let Some(types) = &temp_cfg.skill_types {
        types.borrow_mut().insert(SkillType::CreatesCompanion);
    }
    for row in ctx.skill_mod_list.tabulate(Some(ModType::List), Some(&temp_cfg), &["MinionModifier"]) {
        let Some(m) = row.value.get("mod").as_mod() else { continue };
        if mod_has_skill_type(&row.m, SkillType::CreatesCompanion) && m.name == "Damage" && m.ty == ModType::Inc {
            ctx.skill_mod_list.add_mod(derived_mod(m, "Damage", ModType::Inc, m.value.clone()));
        }
    }
}

/// Spiritual Command: increased minion attack speed applies to the player's attacks.
fn minion_attack_speed_to_player(ctx: &Ctx) {
    let multiplier = improved_multiplier(ctx, "ImprovedMinionAttackSpeedAppliesToPlayer");
    for value in ctx.skill_mod_list.list(Some(&ctx.skill_cfg), &["MinionModifier"]) {
        let Some(m) = value.get("mod").as_mod() else { continue };
        if m.name == "Speed" && m.ty == ModType::Inc && (m.flags == 0 || m.flags & ModFlag::Attack != 0) {
            ctx.skill_mod_list.add_mod(scaled(m, "Speed", ModType::Inc, multiplier, true).with_flags(ModFlag::Attack));
        }
    }
}

/// Crown of Eyes, Kinetic Bolt and the Wandslinger notable: increased spell damage
/// applies to attacks.
fn spell_damage_to_attacks(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let multiplier = improved_multiplier(ctx, "ImprovedSpellDamageAppliesToAttacks");
    for row in sml.tabulate(Some(ModType::Inc), Some(&ModCfg::flags(ModFlag::Spell)), &["Damage"]) {
        let m = &row.m;
        if m.flags & ModFlag::Spell == 0 {
            continue;
        }
        let flags = (m.flags & !ModFlag::Spell) | ModFlag::Attack;
        sml.add_mod(scaled(m, "Damage", ModType::Inc, multiplier, false).with_flags(flags));
        // Converted strength damage would otherwise also keep strength's melee bonus.
        if m.source.as_deref() == Some("Strength") {
            for flags in [ModFlag::Melee, ModFlag::Attack | ModFlag::Projectile] {
                sml.replace_mod(Mod::new("PhysicalDamage", ModType::Inc, 0.0).with_source("Strength").with_flags(flags));
            }
        }
    }
}

/// `skillModList:Tabulate(type, { }, from)` copied as `to`, for INC then MORE mods.
fn rename_inc_and_more(ctx: &Ctx, from: &str, to: &str) {
    for ty in [ModType::Inc, ModType::More] {
        derive(ctx, ty, &ModCfg::default(), from, |m| Some(derived_mod(m, to, m.ty, m.value.clone())));
    }
}

/// Rigwald's Curse (claw stats apply to unarmed) and Law of the Wilds (claw critical
/// stats apply to minions).
fn claw_conversions(ctx: &Ctx) {
    let sml = &ctx.skill_mod_list;
    let has = |flag: &str| sml.flag(None, &[flag]);
    let is_claw = |m: &Mod| m.flags & ModFlag::Claw != 0;
    let claw_hit = ModCfg::flags(ModFlag::Claw | ModFlag::Hit);
    if has("ClawDamageAppliesToUnarmed") {
        let cfg = ModCfg::flags(ModFlag::Claw | ModFlag::Hit).with_keyword_flags(KeywordFlag::Hit);
        derive(ctx, ModType::Inc, &cfg, "Damage", |m| {
            is_claw(m).then(|| {
                let flags = (m.flags & !ModFlag::Claw) | ModFlag::Unarmed | ModFlag::Melee;
                derived_mod(m, "Damage", m.ty, m.value.clone()).with_flags(flags)
            })
        });
    }
    if has("ClawAttackSpeedAppliesToUnarmed") {
        let cfg = ModCfg::flags(ModFlag::Claw | ModFlag::Attack | ModFlag::Hit);
        derive(ctx, ModType::Inc, &cfg, "Speed", |m| {
            (is_claw(m) && m.flags & ModFlag::Attack != 0)
                .then(|| derived_mod(m, "Speed", m.ty, m.value.clone()).with_flags((m.flags & !ModFlag::Claw) | ModFlag::Unarmed))
        });
    }
    if has("ClawCritChanceAppliesToUnarmed") {
        derive(ctx, ModType::Inc, &claw_hit, "CritChance", |m| {
            is_claw(m).then(|| derived_mod(m, "CritChance", m.ty, m.value.clone()).with_flags((m.flags & !ModFlag::Claw) | ModFlag::Unarmed))
        });
    }
    let minion_db = ctx.env.minion().map(|minion| minion.mod_db());
    for (flag, ty, name) in [("ClawCritChanceAppliesToMinions", ModType::Inc, "CritChance"), ("ClawCritMultiplierAppliesToMinions", ModType::Base, "CritMultiplier")] {
        if !has(flag) {
            continue;
        }
        for row in sml.tabulate(Some(ty), Some(&claw_hit), &[name]) {
            let m = &row.m;
            if !is_claw(m) {
                continue;
            }
            if let Some(db) = &minion_db {
                let mut copy = Mod::new(name, m.ty, m.value.clone());
                copy.source = m.source.clone();
                db.add_mod(copy);
            }
        }
    }
}

/// Increased critical hit chance equal to an output stat, sourced from the first player
/// mod granting `flag`.
fn crit_chance_from_output(ctx: &Ctx, flag: &str, stat: &str) {
    let rows = ctx.mod_db.tabulate(Some(ModType::Flag), None, &[flag]);
    let Some(row) = rows.first() else { return };
    let value: Value = ctx.output.borrow().value(stat).clone();
    let mut m = Mod::new("CritChance", ModType::Inc, value);
    m.source = row.m.source.clone();
    ctx.skill_mod_list.add_mod(m);
}
