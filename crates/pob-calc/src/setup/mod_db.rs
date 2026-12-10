//! `calcs.initModDB` and the base player/enemy modifiers of `calcs.initEnv`.

use pob_core::{KeywordFlag, Mod, ModFlag, ModType, SkillType, Value, tag};

use crate::model::{Env, TableExt};
use crate::mod_store::StoreRef;

/// `data.characterConstants[key]`.
pub fn character_constant(key: &str) -> f64 {
    misc_table_num("characterConstants", key)
}

/// `data.gameConstants[key]`.
pub fn game_constant(key: &str) -> f64 {
    misc_table_num("gameConstants", key)
}

fn misc_table_num(table: &str, key: &str) -> f64 {
    pob_data::global().misc.get(table).map(|t| t.get(key)).and_then(Value::as_num).unwrap_or(0.0)
}

fn base(name: &str, ty: ModType, value: impl Into<Value>) -> Mod {
    Mod::new(name, ty, value).with_source("Base")
}

/// `calcs.initModDB(env, modDB)`: stats and conditions common to all actors.
pub fn init_mod_db(env: &Env, db: &StoreRef) {
    use ModType::{Base, Flag, Inc, More};
    let cc = character_constant;
    let max_res = cc("base_maximum_all_resistances_%");
    let mods = vec![
        base("FireResistMax", Base, max_res),
        base("ColdResistMax", Base, max_res),
        base("LightningResistMax", Base, max_res),
        base("ChaosResistMax", Base, max_res),
        base("TotemFireResistMax", Base, 75.0),
        base("TotemColdResistMax", Base, 75.0),
        base("TotemLightningResistMax", Base, 75.0),
        base("TotemChaosResistMax", Base, 75.0),
        base("BaseBlockChanceMax", Base, cc("object_inherent_base_maximum_block_%_from_ot")),
        base("BaseSpellBlockChanceMax", Base, cc("object_inherent_base_maximum_block_%_from_ot")),
        base("SpellDodgeChanceMax", Base, 75.0),
        base("ChargeDuration", Base, 15.0),
        base("PowerChargesMax", Base, cc("max_power_charges")),
        base("FrenzyChargesMax", Base, cc("max_frenzy_charges")),
        base("EnduranceChargesMax", Base, cc("max_endurance_charges")),
        base("MaximumRage", Base, game_constant("BaseMaximumRage")),
        base("SiphoningChargesMax", Base, 0.0),
        base("ChallengerChargesMax", Base, 0.0),
        base("BlitzChargesMax", Base, 0.0),
        base("InspirationChargesMax", Base, 5.0),
        base("CrabBarriersMax", Base, 0.0),
        base("BrutalChargesMax", Base, 0.0),
        base("AbsorptionChargesMax", Base, 0.0),
        base("AfflictionChargesMax", Base, 0.0),
        base("BloodChargesMax", Base, 5.0),
        base("ImpaleStacksMax", Base, 5.0),
        base("IgniteStacksMax", Base, 1.0),
        base("BleedStacksMax", Base, 1.0),
        base("PoisonStacksMax", Base, 1.0),
        base("DodgeRollDistance", Base, 4.6),
        base("DodgeRollTime", Base, 1.0),
        base("MonsterPower", Base, 20.0),
        base("TrapThrowingTime", Base, 0.6),
        base("MineLayingTime", Base, 0.3),
        base("WarcryCastTime", Base, 0.8),
        base("TotemPlacementTime", Base, 0.6),
        base("BallistaPlacementTime", Base, 0.35),
        base("ShockStacksMax", Base, 1.0),
        base("ChillStacksMax", Base, 1.0),
        base("ScorchStacksMax", Base, 1.0),
        base("MovementSpeed", Inc, -30.0).with_tag(tag!(Condition, var = "Maimed")),
        base("Evasion", Inc, -15.0).with_tag(tag!(Condition, var = "Maimed")),
        base("MovementSpeed", Inc, -30.0).with_tag(tag!(Condition, var = "Hindered")),
        base("AilmentThreshold", Base, 50.0).with_tag(tag!(PercentStat, stat = "Life", percent = 1.0)),
        base("PoiseThreshold", Base, 50.0).with_tag(tag!(PercentStat, stat = "Life", percent = 1.0)),
        base("DamageTaken", Inc, 10.0).with_tag(tag!(Condition, var = "Intimidated")),
        base("DamageTaken", Inc, 10.0)
            .with_tags([tag!(Condition, var = "Intimidated", neg = true), tag!(Condition, var = "Party:Intimidated")]),
        base("Damage", Inc, -10.0).with_tag(tag!(Condition, var = "Intimidated")),
        base("Damage", Inc, -10.0)
            .with_tags([tag!(Condition, var = "Intimidated", neg = true), tag!(Condition, var = "Party:Intimidated")]),
        base("DamageTaken", Inc, 10.0).with_flags(ModFlag::Spell).with_tag(tag!(Condition, var = "Unnerved")),
        base("DamageTaken", Inc, 10.0)
            .with_flags(ModFlag::Spell)
            .with_tags([tag!(Condition, var = "Unnerved", neg = true), tag!(Condition, var = "Party:Unnerved")]),
        base("Damage", More, -10.0).with_tag(tag!(Condition, var = "Debilitated")),
        Mod::new("DamageGainAsRandom", Base, 2.0)
            .with_source("Faerie Fire")
            .with_tag(tag!(Multiplier, var = "FaerieFireStack", limit = 10.0, actor = "enemy")),
        base("Condition:Burning", Flag, true).with_tags([tag!(IgnoreCond), tag!(Condition, var = "Ignited")]),
        base("Condition:Poisoned", Flag, true)
            .with_tags([tag!(IgnoreCond), tag!(MultiplierThreshold, var = "PoisonStack", threshold = 1.0)]),
        base("ShockBase", Base, game_constant("BaseShockMagnitude")).with_tag(tag!(ActorCondition, actor = "enemy", var = "Shocked")),
        base("ChillBase", Base, 30.0).with_tag(tag!(ActorCondition, actor = "enemy", var = "Chilled")),
        base("Blind", Flag, true).with_tag(tag!(Condition, var = "Blinded")),
        base("Chill", Flag, true).with_tag(tag!(Condition, var = "Chilled")),
        base("Freeze", Flag, true).with_tag(tag!(Condition, var = "Frozen")),
        base("Fortify", Flag, true).with_tag(tag!(Condition, var = "Fortify")),
        base("Fortified", Flag, true).with_tag(tag!(Condition, var = "Fortified")),
        base("Fanaticism", Flag, true).with_tag(tag!(Condition, var = "Fanaticism")),
        base("Onslaught", Flag, true).with_tag(tag!(Condition, var = "Onslaught")),
        base("UnholyMight", Flag, true).with_tag(tag!(Condition, var = "UnholyMight")),
        base("ChaoticMight", Flag, true).with_tag(tag!(Condition, var = "ChaoticMight")),
        base("Adrenaline", Flag, true).with_tag(tag!(Condition, var = "Adrenaline")),
        base("LesserMassiveShrine", Flag, true).with_tag(tag!(Condition, var = "LesserMassiveShrine")),
        base("LesserBrutalShrine", Flag, true).with_tag(tag!(Condition, var = "LesserBrutalShrine")),
        base("DiamondShrine", Flag, true).with_tag(tag!(Condition, var = "DiamondShrine")),
        base("MassiveShrine", Flag, true).with_tag(tag!(Condition, var = "MassiveShrine")),
        base("AlchemistsGenius", Flag, true).with_tag(tag!(Condition, var = "AlchemistsGenius")),
        base("LuckyHits", Flag, true).with_tag(tag!(Condition, var = "LuckyHits")),
        base("HeavyStunBuildup", More, 50.0).with_tag(tag!(Condition, var = "Dazed")),
        Mod::new("ColdCannotHeavyStun", Flag, true),
        base("Convergence", Flag, true).with_tag(tag!(Condition, var = "Convergence")),
        base("PhysicalDamageReduction", Base, -15.0).with_tag(tag!(Condition, var = "Crushed")),
        base("CritChanceCap", Base, 100.0),
        base("PresenceRadius", Base, cc("base_presence_radius")),
        base("SurroundedRadius", Base, pob_data::global().misc_num("SurroundedRadiusBase")),
        base("SurroundedMinimum", Base, game_constant("BaseRequiredEnemiesToBeConsideredSurrounded")),
    ];
    db.add_mods(mods);
    db.set_condition("Buffed", env.mode_buffs.get());
    db.set_condition("Combat", env.mode_combat.get());
    db.set_condition("Effective", env.mode_effective.get());
}

/// The player's base modifiers added by `calcs.initEnv` when no cached database exists.
pub fn add_player_base_mods(env: &Env, db: &StoreRef, class_attributes: (f64, f64, f64)) {
    use ModType::{Base, Flag, Inc, More};
    let cc = character_constant;
    let (str_base, dex_base, int_base) = class_attributes;
    db.add_mods([base("Str", Base, str_base), base("Dex", Base, dex_base), base("Int", Base, int_base)]);
    db.set_multiplier("Level", env.build.character_level.clamp(1.0, 100.0));
    init_mod_db(env, db);
    let resistance_penalty = env.config_input().opt_num("resistancePenalty").unwrap_or(-60.0);
    let rampage = |name: &str, constant: &str| {
        base(name, Inc, cc(constant))
            .with_tag(tag!(Multiplier, var = "Rampage", limit = cc("max_rampage_stacks") / 20.0, div = 20.0))
    };
    let tailwind = || tag!(Multiplier, var = "Tailwind", limit = 10.0);
    let boosted = || tag!(Condition, var = "AncestrallyBoosted");
    let boost_effect = || tag!(Multiplier, var = "AncestralBoostEffect");
    let mods = vec![
        base("Life", Base, cc("life_per_level")).with_tag(tag!(Multiplier, var = "Level", base = 16.0)),
        base("Mana", Base, cc("mana_per_level")).with_tag(tag!(Multiplier, var = "Level", base = 30.0)),
        base("ManaRegen", Base, pob_data::global().misc_num("ManaRegenBase"))
            .with_tags([tag!(PerStat, stat = "Mana", div = 1.0), tag!(Condition, var = "NoInherentManaRegen", neg = true)]),
        base("WardRegenPercent", Base, game_constant("BaseWardRegenerationPercentPerMinute") / 60.0),
        base("Spirit", Base, 0.0),
        base("Devotion", Base, 0.0),
        base("Tribute", Base, 0.0),
        base("Evasion", Base, cc("base_evasion_rating")),
        base("Accuracy", Base, cc("accuracy_rating_per_level"))
            .with_tag(tag!(Multiplier, var = "Level", base = -cc("accuracy_rating_per_level"))),
        base("CritMultiplier", Base, cc("base_critical_hit_damage_bonus")),
        base("DotMultiplier", Base, 50.0).with_tag(tag!(Condition, var = "CriticalStrike")),
        base("FireResist", Base, resistance_penalty),
        base("ColdResist", Base, resistance_penalty),
        base("LightningResist", Base, resistance_penalty),
        base("ChaosResist", Base, 0.0),
        base("TotemFireResist", Base, 40.0),
        base("TotemColdResist", Base, 40.0),
        base("TotemLightningResist", Base, 40.0),
        base("TotemChaosResist", Base, 20.0),
        base("MaximumFortification", Base, cc("base_max_fortification")),
        base("MaximumValour", Base, 50.0),
        base("SoulEaterMax", Base, 45.0),
        base("Multiplier:IntensityLimit", Base, 3.0),
        base("Multiplier:DemonFlameMaximum", Base, 10.0),
        rampage("Damage", "damage_+%_per_10_rampage_stacks"),
        rampage("MovementSpeed", "movement_velocity_+%_per_10_rampage_stacks"),
        base("Speed", Inc, 5.0).with_flags(ModFlag::Attack).with_tag(tag!(Multiplier, var = "SoulEater")),
        base("Speed", Inc, 5.0).with_flags(ModFlag::Cast).with_tag(tag!(Multiplier, var = "SoulEater")),
        base("ActiveTrapLimit", Base, cc("base_number_of_traps_allowed")),
        base("ActiveMineLimit", Base, cc("base_number_of_remote_mines_allowed")),
        base("MineThrowCount", Base, 1.0),
        base("TrapThrowCount", Base, 1.0),
        base("ActiveBrandLimit", Base, 3.0),
        base("EnemyCurseLimit", Base, 1.0),
        base("EnemyMarkLimit", Base, 1.0),
        base("SocketedCursesHexLimitValue", Base, 1.0),
        base("ProjectileCount", Base, 1.0),
        Mod::new("PhysicalHeavyStunBuildup", More, cc("physical_hit_damage_stun_multiplier_+%_final_from_ot")).with_source("Physical Damage"),
        Mod::new("EnemyHeavyStunBuildup", More, cc("melee_hit_damage_stun_multiplier_+%_final_from_ot"))
            .with_source("Melee Damage")
            .with_flags(ModFlag::Melee),
        base("AilmentMagnitude", More, 100.0).with_keyword_flags(KeywordFlag::Bleed).with_tags([
            tag!(ActorCondition, actor = "enemy", varList = Value::list(["Moving", "BleedAggravated"])),
            tag!(Condition, var = "NoExtraBleedDamageToMovingEnemy", neg = true),
        ]),
        base("Condition:BloodStance", Flag, true).with_tag(tag!(Condition, var = "SandStance", neg = true)),
        base("Condition:PrideMinEffect", Flag, true).with_tag(tag!(Condition, var = "PrideMaxEffect", neg = true)),
        base("MovementSpeed", Inc, 50.0).with_tag(tag!(Condition, var = "Sprinting")),
        base("Condition:CanSprint", Flag, true).with_tag(tag!(Condition, var = "CannotSprint", neg = true)),
        base("PerBrutalTripleDamageChance", Base, cc("chance_to_deal_triple_damage_%_per_brutal_charge")),
        base("PerAfflictionAilmentDamage", Base, 8.0),
        base("PerAfflictionNonDamageEffect", Base, 8.0),
        base(
            "PerAbsorptionElementalEnergyShieldRecoup",
            Base,
            cc("elemental_damage_taken_goes_to_energy_shield_over_4_seconds_%_per_absorption_charge"),
        ),
        base("CharmLimit", Base, 0.0),
        base("ManaDegenPercent", Base, 1.0).with_tag(tag!(Multiplier, var = "EffectiveManaBurnStacks")),
        base("LifeDegenPercent", Base, 1.0).with_tag(tag!(Multiplier, var = "WeepingWoundsStacks")),
        base("WeaponSwapSpeed", Base, cc("base_weapon_swap_duration_ms")),
        base("Speed", Inc, 2.0).with_flags(ModFlag::Attack).with_tag(tailwind()),
        base("Speed", Inc, 2.0).with_flags(ModFlag::Cast).with_tag(tailwind()),
        base("MovementSpeed", Inc, 1.0).with_tag(tailwind()),
        base("DeflectEffect", Inc, 1.0).with_tag(tailwind()),
        base("Evasion", Inc, 10.0).with_tag(tailwind()),
        base("SkillSlots", Base, 9.0),
        base("MaxLineageCount", Base, 1.0),
        base("Multiplier:AncestralBoostEffect", Base, 1.0).with_tag(boosted()),
        base("AncestralBoostMoreDamage", Base, 30.0)
            .with_tags([boost_effect(), tag!(SkillType, skillType = f64::from(SkillType::Slam.0)), boosted()]),
        base("AncestralBoostAreaOfEffect", Inc, 25.0)
            .with_tags([boost_effect(), tag!(SkillType, skillType = f64::from(SkillType::Slam.0)), boosted()]),
        base("AdditionalStrikeTarget", Base, 2.0)
            .with_tags([boost_effect(), tag!(SkillType, skillType = f64::from(SkillType::Slam.0), neg = true), boosted()]),
        // The Lua gives this FLAG mod the value 1 rather than true.
        base("Condition:Empowered", Flag, 1.0).with_tag(boosted()),
    ];
    db.add_mods(mods);
}

/// The enemy's base modifiers.
pub fn add_enemy_base_mods(env: &Env, db: &StoreRef) {
    init_mod_db(env, db);
    let accuracy = pob_data::global()
        .misc
        .get("monsterAccuracyTable")
        .map(|t| t.idx(env.enemy_level as usize).clone())
        .unwrap_or_default();
    db.add_mods([
        base("Accuracy", ModType::Base, accuracy),
        base("Condition:AgainstDamageOverTime", ModType::Flag, true)
            .with_flags(ModFlag::Dot)
            .with_tag(tag!(ActorCondition, actor = "player", var = "Combat")),
    ]);
}
