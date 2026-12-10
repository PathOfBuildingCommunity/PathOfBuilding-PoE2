//! The start of `calcs.perform`: keystones, minion skills, fresh outputs, banners, enemy
//! modifiers, the per-skill pass over the player's skills and the breakdown modules.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use pob_core::{ModFlag, ModTag, ModType, SkillType, TagType};

use super::actor::{apply_enemy_modifiers, init_minion_mod_db, merge_keystones};
use super::{Ctx, FlaskEffects, cond_tag, global_effect, src_mod};
use crate::active_skill::create_minion_skills;
use crate::breakdown::Breakdown;
use crate::calc_tools::{mod_mult, val};
use crate::defence::get_active_skill_count;
use crate::mod_store::ModStore;
use crate::model::{Actor, ActorKind, ActorRef, BuffExports, Env, Mode, Output, PartyMembers};

/// `calcs.perform` up to the main skill's minion database and the enemy modifiers.
pub(super) fn start(env: &Rc<Env>, skip_ehp: bool) -> Ctx<'_> {
    let mod_db = env.mod_db.clone();
    let enemy_db = env.enemy_db.clone();

    env.perform.borrow_mut().keystones_added.clear();
    merge_keystones(env);

    for skill in env.player.active_skills() {
        *skill.skill_mod_list.borrow_mut() = Some(ModStore::new_list(skill.base_skill_mod_list()));
        if let Some(minion) = skill.minion() {
            minion.set_mod_db(ModStore::new_db(None));
            create_minion_skills(env, &skill);
            let name = minion.main_skill().map(|m| m.active_effect.granted_effect.name.clone());
            *skill.skill_part_name.borrow_mut() = name;
        }
    }

    *env.player.output.borrow_mut() = Some(Output::new_ref());
    *env.enemy.output.borrow_mut() = Some(Output::new_ref());
    let output = env.player.output();

    let party_buffs = env.build.party.borrow().buffs.clone();
    let party = party_actor(&env.build.party.borrow());
    env.player.set_party_members(&party);
    *env.party_members.borrow_mut() = Some(party);

    let main_skill = env.player.main_skill().expect("calcs.perform needs a main skill");
    let minion = main_skill.minion();
    *env.minion.borrow_mut() = minion.clone();
    if let Some(minion) = &minion {
        let minion_output = Output::new_ref();
        output.borrow_mut().set_child("Minion", minion_output.clone());
        *minion.output.borrow_mut() = Some(minion_output);
        init_minion_mod_db(env, &main_skill);
    }
    if env.talisman_mod_list.borrow().is_some() {
        env.player.item_list.borrow_mut().remove("Amulet");
    }
    if mod_db.flag(None, &["AlchemistsGenius"]) {
        let effect_mod = 1.0 + mod_db.sum(ModType::Inc, None, &["BuffEffectOnSelf"]) / 100.0;
        mod_db.add_mod(src_mod("FlaskEffect", ModType::Inc, (10.0 * effect_mod).floor(), "Alchemist's Genius"));
        mod_db.add_mod(src_mod("FlaskChargesGained", ModType::Inc, (20.0 * effect_mod).floor(), "Alchemist's Genius"));
    }

    if mod_db.flag(None, &["Condition:BannerPlanted"]) {
        let max = mod_db.sum(ModType::Base, None, &["MaximumValour"]);
        let stacks = mod_db.sum(ModType::Base, None, &["Multiplier:ValourStacks"]);
        mod_db.add_mod(src_mod("Multiplier:BannerValour", ModType::Base, stacks.min(max), "Base"));
    }

    if mod_db.flag(None, &["CryWolfMinimumPower"]) && mod_db.sum(ModType::Base, None, &["WarcryPower"]) < 10.0 {
        mod_db.add_mod(src_mod("WarcryPower", ModType::Override, 10.0, "Minimum Warcry Power from CryWolf"));
    }
    if mod_db.flag(None, &["WarcryInfinitePower"]) {
        mod_db.add_mod(src_mod("WarcryPower", ModType::Override, 999999.0, "Warcries have infinite power"));
    }
    let warcry_power = mod_db.override_num(None, &["WarcryPower"]).unwrap_or_else(|| mod_db.sum(ModType::Base, None, &["WarcryPower"]));
    output.borrow_mut().set("WarcryPower", warcry_power);
    mod_db.set_multiplier("WarcryPower", warcry_power);

    apply_enemy_modifiers(&env.player, true);
    if let Some(minion) = &minion {
        apply_enemy_modifiers(minion, true);
    }
    apply_enemy_modifiers(&env.enemy, true);

    let main_cfg = main_skill.skill_cfg().clone();
    if enemy_db.flag(Some(&main_cfg), &["AbyssalWasted"]) {
        for v in mod_db.list(None, &["AbyssalWastingImpliesCondition"]) {
            let condition = v.get("condition").to_lua_string();
            let condition_name = format!("Condition:{condition}");
            let db = if v.get("applyToEnemy").truthy() { &enemy_db } else { &mod_db };
            db.add_mod(pob_core::Mod::flag(condition));
            db.add_mod(pob_core::Mod::flag(condition_name));
        }
    }

    Ctx {
        env,
        skip_ehp,
        calcs: env.is_calcs(),
        mod_db,
        enemy_db,
        output,
        breakdown: None,
        main_skill,
        party: party_buffs,
        has_guaranteed_bonechill: false,
        non_unique_flasks_apply_to_minion: false,
        flask: FlaskEffects::default(),
        buffs: BTreeMap::new(),
        not_buff: BTreeSet::new(),
        guards: BTreeMap::new(),
        minion_buffs: BTreeMap::new(),
        debuffs: BTreeMap::new(),
        curses: Vec::new(),
        minion_curses: Vec::new(),
        link_skills: Vec::new(),
        curse_slots: Vec::new(),
        exports: (env.build.party_export_buffs.get() && env.mode != Mode::Calculator).then(BuffExports::default),
    }
}

/// The pass over the player's skills: brands, totems, hex doom, chilling and shocking
/// areas, minion limits, Umbral Well, skill type counts and the loot/spirit outputs.
pub(super) fn skill_pass(ctx: &mut Ctx) {
    let env = ctx.env;
    let mod_db = ctx.mod_db.clone();
    let enemy_db = ctx.enemy_db.clone();
    let output = ctx.output.clone();
    let main = ctx.main_skill.clone();
    let main_cfg = ctx.main_cfg();
    let data = pob_data::global();
    let ailment_default = |name: &str| data.constant("nonDamagingAilment").get(name).get("default").num_or(0.0);

    let (mut minion_type_count, mut ammo_type_count, mut grenade_type_count) = (0.0, 0.0, 0.0);
    let mut minion_count: Vec<String> = Vec::new();
    let (mut minion_type, mut ammo_type, mut grenade_type) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    let mut max_purple_flame_chaos_gain: f64 = 0.0;
    for skill in env.player.active_skills() {
        let skill_list = skill.skill_mod_list();
        let skill_cfg = skill.skill_cfg().clone();
        let effect = skill.granted_effect();
        let name = effect.name.as_str();
        if ctx.skill_flag(&skill, "brand") {
            let attach_limit = skill_list.sum(ModType::Base, Some(&skill_cfg), &["BrandsAttachedLimit"]);
            let attached = mod_db.sum(ModType::Base, None, &["Multiplier:ConfigBrandsAttachedToEnemy"]);
            let active_brands = mod_db.sum(ModType::Base, None, &["Multiplier:ConfigActiveBrands"]);
            let actual = attach_limit.min(attached);
            mod_db.set_multiplier("ActiveBrand", active_brands.min(mod_db.sum(ModType::Base, None, &["ActiveBrandLimit"])));
            mod_db.set_multiplier("BrandsAttachedToEnemy", actual.max(mod_db.multiplier("BrandsAttachedToEnemy")));
            enemy_db.set_multiplier("BrandsAttached", actual.max(enemy_db.multiplier("BrandsAttached")));
        }
        if ctx.skill_flag(&skill, "totem") {
            // The Lua reads the totem limit from the main skill for every totem skill.
            let main_list = main.skill_mod_list();
            let names = ["ActiveTotemLimit", "ActiveBallistaLimit"];
            let limit = main_list.override_num(Some(&main_cfg), &names).unwrap_or_else(|| {
                main_list.sum(ModType::Base, Some(&main_cfg), &names) * mod_mult(&main_list, Some(&main_cfg), &["ActiveTotemLimit"])
            });
            let mut out = output.borrow_mut();
            let active_limit = limit.max(out.num("ActiveTotemLimit"));
            out.set("ActiveTotemLimit", active_limit);
            let summoned = mod_db.override_num(None, &["TotemsSummoned"]).unwrap_or(active_limit);
            out.set("TotemsSummoned", summoned);
            enemy_db.set_multiplier("TotemsSummoned", summoned.max(enemy_db.multiplier("TotemsSummoned")));
        }
        // `skillModList:Sum(...)` is always truthy, so only the flags and type matter.
        if ctx.skill_flag(&skill, "hex") && ctx.skill_flag(&skill, "curse") && !skill.has_type(SkillType::TotemCastsWhenNotDetached) {
            let hex_doom = mod_db.sum(ModType::Base, None, &["Multiplier:HexDoomStack"]);
            let max_doom = skill_list.sum(ModType::Base, None, &["MaxDoom"]);
            let doom_effect = skill_list.more(None, &["DoomEffect"]);
            let limit = max_doom.max(output.borrow().num("HexDoomLimit"));
            output.borrow_mut().set("HexDoomLimit", limit);
            skill_list.add_mod(src_mod("CurseEffect", ModType::Inc, hex_doom.min(max_doom) * doom_effect, "Doom"));
            mod_db.set_multiplier("HexDoom", hex_doom.max(mod_db.multiplier("HexDoom")).min(limit));
        }
        if name == "Vaal Lightning Trap" || name == "Shock Ground" {
            let effect = skill_list.sum(ModType::Base, None, &["ShockedGroundEffect"])
                * (1.0 + skill_list.sum(ModType::Inc, None, &["EnemyShockMagnitude"]) / 100.0);
            let tag = ModTag::new(TagType::ActorCondition).with("actor", "enemy").with("var", "OnShockedGround");
            mod_db.add_mod(src_mod("ShockOverride", ModType::Base, effect, "Shocked Ground").with_tag(tag));
        }
        let bonechill = skill.data_flag("supportBonechill");
        if bonechill
            && (skill.has_type(SkillType::ChillingArea) || skill.has_type(SkillType::NonHitChill) || !skill_list.flag(None, &["CannotChill"]))
        {
            output.borrow_mut().set("HasBonechill", true);
        }
        if name == "Summon Skitterbots" {
            let skill_source = crate::mod_store::ModCfg::source("Skill");
            if !skill_list.flag(None, &["SkitterbotsCannotShock"]) {
                let effect = ailment_default("Shock") * (1.0 + skill_list.sum(ModType::Inc, Some(&skill_source), &["EnemyShockMagnitude"]) / 100.0);
                mod_db.add_mod(src_mod("ShockOverride", ModType::Base, effect, name));
                enemy_db.add_mod(src_mod("Condition:Shocked", ModType::Flag, true, name));
            }
            if !skill_list.flag(None, &["SkitterbotsCannotChill"]) {
                let effect = ailment_default("Chill") * (1.0 + skill_list.sum(ModType::Inc, Some(&skill_source), &["EnemyChillMagnitude"]) / 100.0);
                mod_db.add_mod(src_mod("ChillOverride", ModType::Base, effect, name));
                enemy_db.add_mod(src_mod("Condition:Chilled", ModType::Flag, true, name));
                if bonechill {
                    ctx.has_guaranteed_bonechill = true;
                }
            }
        } else if skill.has_type(SkillType::ChillingArea) || (skill.has_type(SkillType::NonHitChill) && !skill_list.flag(None, &["CannotChill"])) {
            let effect = ailment_default("Chill") * mod_mult(&skill_list, Some(&skill_cfg), &["EnemyChillMagnitude"]);
            mod_db.add_mod(src_mod("ChillOverride", ModType::Base, effect, name));
            enemy_db.add_mod(src_mod("Condition:Chilled", ModType::Flag, true, name));
            if bonechill {
                ctx.has_guaranteed_bonechill = true;
            }
        }
        let minion_limit = skill.minion().and_then(|m| m.minion_data()).and_then(|d| d.limit.clone());
        if let Some(limit_name) = &minion_limit {
            let limit = skill_list.sum(ModType::Base, None, &[limit_name]);
            let current = output.borrow().num(limit_name);
            output.borrow_mut().set(limit_name.clone(), limit.max(current));
        }
        if let (Some(limit_name), Some(minion)) = (&minion_limit, skill.minion()) {
            let limit = mod_db
                .override_num(None, &[limit_name])
                .unwrap_or_else(|| val(&skill_list, limit_name, None) * skill_list.more(Some(&skill_cfg), &["ActiveMinionLimit"]))
                .floor();
            let current = output.borrow().num(limit_name);
            let limit_value = limit.max(current);
            output.borrow_mut().set(limit_name.clone(), limit_value);
            if !minion_count.contains(limit_name) {
                let combat = cond_tag("Combat");
                env.player.mod_db().add_mod(src_mod("Multiplier:SummonedMinion", ModType::Base, limit_value, "Config").with_tag(combat.clone()));
                env.player.mod_db().add_mod(src_mod("Multiplier:MinionPresenceCount", ModType::Base, limit_value, "Config").with_tag(combat));
                minion_count.push(limit_name.clone());
            }
            if mod_db.flag(None, &["UmbralWell"]) {
                umbral_well(ctx, &skill, &minion, &main_cfg);
            }
        }
        if skill.has_type(SkillType::Minion) && skill.has_type(SkillType::Persistent) && minion_type.insert(effect.id.clone()) {
            minion_type_count += 1.0;
        }
        env.mod_db.set_multiplier("PersistentMinionTypes", minion_type_count);
        if skill.has_type(SkillType::CrossbowAmmoSkill) && ammo_type.insert(effect.id.clone()) {
            ammo_type_count += 1.0;
        }
        env.mod_db.set_multiplier("AmmoTypes", ammo_type_count);
        if skill.has_type(SkillType::Grenade) && grenade_type.insert(effect.id.clone()) {
            grenade_type_count += 1.0;
        }
        env.mod_db.set_multiplier("GrenadeTypes", grenade_type_count);
        if skill.has_type(SkillType::CreatesCompanion) {
            mod_db.add_mod(src_mod("Condition:HaveCompanion", ModType::Flag, true, name));
        }
        if env.mode_buffs.get() && ctx.skill_flag(&skill, "warcry") && name == "Infernal Cry" && !mod_db.flag(None, &["InfernalActive"]) {
            let extra = skill_list.sum(ModType::Base, Some(&main_cfg), &["InfernalExtraFireDamageMultiplier"]);
            env.player.mod_db().add_mod(pob_core::Mod::new("InfernalExtraFireDamage", ModType::Base, extra));
            mod_db.add_mod(pob_core::Mod::flag("InfernalActive"));
        }
        if skill.data_flag("triggeredOnDeath") && !ctx.skill_flag(&skill, "minion") {
            skill.set_data("triggered", true);
            skill.set_data("triggerTime", 60.0 * 1000.0);
        }
        if name == "Into the Breach" && !mod_db.flag(None, &["BreachFlameOnlyRed"]) && !mod_db.flag(None, &["BreachFlameOnlyBlue"]) {
            let base_chaos_gain = skill_list.sum(ModType::Base, None, &["BreachFlameChaosGain"]);
            if base_chaos_gain > 0.0 {
                let remnant_effect_mod = mod_mult(&skill_list, None, &["RemnantEffect"]);
                let doubled = if mod_db.flag(None, &["BreachFlameEffectDoubled"]) { 2.0 } else { 1.0 };
                let per_flame = (base_chaos_gain * remnant_effect_mod * doubled).floor();
                max_purple_flame_chaos_gain = max_purple_flame_chaos_gain.max(per_flame);
            }
        }
        if name == "Reflection" || skill.data_flag("triggeredBySaviour") {
            *skill.info_message.borrow_mut() = Some("Triggered by a Crit from The Saviour".into());
            *skill.info_trigger.borrow_mut() = Some("Saviour".into());
        }
    }
    let purple_flame_count = mod_db.sum(ModType::Base, None, &["Multiplier:PurpleFlamesCount"]);
    if purple_flame_count > 0.0 && max_purple_flame_chaos_gain > 0.0 {
        let tag = global_effect("Buff").with("effectName", "Into the Breach");
        mod_db.add_mod(
            src_mod("DamageGainAsChaos", ModType::Base, max_purple_flame_chaos_gain * purple_flame_count, "Into the Breach").with_tag(tag),
        );
    }

    let mut out = output.borrow_mut();
    out.set("EffectiveLootRarityMod", mod_mult(&mod_db, None, &["LootRarity"]));
    // `calcLib.val(modDB, nil, "Spirit")` passes "Spirit" as the cfg and no stat name, so
    // the sum is over no names and the result is always 0.
    out.set("Spirit", 0.0);
    drop(out);

    if minion_count.len() == 1 {
        mod_db.set_condition("OnlyMinion", true);
    }

    let loot_quantity_normal = mod_db.sum(ModType::Inc, None, &["LootQuantityNormalEnemies"]);
    let loot_rarity_magic = mod_db.sum(ModType::Inc, None, &["LootRarityMagicEnemies"]);
    let mut out = output.borrow_mut();
    out.set(
        "LootQuantityNormalEnemies",
        if loot_quantity_normal > 0.0 { loot_quantity_normal + mod_db.sum(ModType::Inc, None, &["LootQuantity"]) } else { 0.0 },
    );
    out.set(
        "LootRarityMagicEnemies",
        if loot_rarity_magic > 0.0 { loot_rarity_magic + mod_db.sum(ModType::Inc, None, &["LootRarity"]) } else { 0.0 },
    );
}

/// The Umbral Well buffs granted per disabled skeleton.
fn umbral_well(ctx: &Ctx, skill: &crate::model::SkillRef, minion: &crate::model::ActorRef, main_cfg: &crate::mod_store::ModCfg) {
    let mod_db = &ctx.mod_db;
    let gem = skill.active_effect.gem_data;
    let variant_id = gem.map(|g| g.variant_id.as_str()).unwrap_or("");
    let buff_value = skill.skill_mod_list().sum(ModType::Base, Some(main_cfg), &["UmbralWellBuffValue"]);
    if buff_value <= 0.0 {
        return;
    }
    *skill.info_message.borrow_mut() = Some("Disabled by Umbral Well".into());
    minion.mod_db().add_mod(src_mod("DealNoDamage", ModType::Flag, 1.0, "Umbral Well"));

    let (count, _) = get_active_skill_count(skill);
    let minion_name = gem.map(|g| g.name.as_str()).unwrap_or("");
    let source = format!("Umbral Well - {}% per {minion_name}", pob_core::lua_fmt::num_to_string(buff_value));
    let value = buff_value * count;
    let buff = || global_effect("Buff");
    let add = |name: &str, flags: u64| {
        mod_db.add_mod(src_mod(name, ModType::Inc, value, &source).with_flags(flags).with_tag(buff()));
    };
    match variant_id {
        "SkeletalWarrior" => add("Damage", ModFlag::Attack),
        "SkeletalSniper" => add("ProjectileSpeed", 0),
        "SkeletalCleric" => add("EnergyShieldRecharge", 0),
        "SkeletalArsonist" => add("AreaOfEffect", 0),
        "SkeletalStormMage" => add("Damage", ModFlag::Spell),
        "SkeletalFrostMage" => add("EnergyShield", 0),
        "SkeletalBrute" => add("EnemyHeavyStunBuildup", 0),
        "SkeletalReaver" => {
            for name in ["Speed", "WarcrySpeed", "TotemPlacementSpeed", "ReloadSpeed"] {
                add(name, 0);
            }
        }
        _ => {}
    }
}

/// `env.buildBreakdown`: the breakdown modules of the player and the minion.
pub(super) fn init_breakdown(ctx: &mut Ctx) {
    let env = ctx.env;
    if !env.build_breakdown.get() {
        return;
    }
    let breakdown = Breakdown::new_ref(ctx.mod_db.clone(), Some(&env.player));
    *env.player.breakdown.borrow_mut() = Some(breakdown.clone());
    ctx.breakdown = Some(breakdown);
    if let Some(minion) = ctx.minion() {
        *minion.breakdown.borrow_mut() = Some(Breakdown::new_ref(minion.mod_db(), Some(&minion)));
    }
}

/// `env.partyMembers = env.build.partyTab.actor`: the party tab's stats as an actor.
fn party_actor(members: &PartyMembers) -> ActorRef {
    let party = Actor::new(ActorKind::Party, ModStore::new_db(None), 0.0);
    party.mod_db().add_list(&members.mods);
    let output = party.output();
    let mut output = output.borrow_mut();
    for (key, value) in &members.output.map {
        let Some(table) = value.as_table() else {
            output.set(key.as_str(), value.clone());
            continue;
        };
        let child = Output::new_ref();
        for (k, v) in &table.map {
            child.borrow_mut().set(k.as_str(), v.clone());
        }
        output.set_child(key.as_str(), child);
    }
    drop(output);
    party
}
