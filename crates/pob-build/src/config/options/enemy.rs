//! Config options: Enemy stats.

use std::sync::OnceLock;

use pob_core::common::round;
use pob_data::GameData;

use super::*;
use pob_core::ModType as T;
use pob_core::tag;

pub(super) fn rows(r: &mut Vec<ConfigOption>) {
    r.extend([
        section("Enemy Stats", 2),
        count("enemyLevel", "Enemy Level:")
            .tooltip("This overrides the default enemy level used to estimate your hit, ^x33FF77evade ^7chance, and damage reduction.\n\nThe maximum level for normal enemies and all bosses is 85.\n\nThe default level of normal enemies and bosses scales with player level unless manually set.\n\nThe default and minimum level for pinnacle bosses and uber pinnacle bosses is 82."),
        check("conditionEnemyRareOrUnique", "Is the enemy Rare?")
            .if_flag(["CanCull", "CritCanCull"])
            .tooltip("The enemy will automatically be considered to be Unique if they are a Boss.\nUsed to set base Culling Strike Threshold.")
            .apply(|_, a| {
                a.enemy("Condition:RareOrUnique", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        list("enemyIsBoss", "Is the enemy a Boss?", vec![ch("None", "No"), ch("Boss", "Standard Boss"), ch("Pinnacle", "Guardian/Pinnacle Boss"), ch("Uber", "Uber Pinnacle Boss")])
            .default_index(3)
            .tooltip(data().constant("enemyIsBossTooltip").as_str().unwrap_or_default())
            .apply(apply_enemy_is_boss),
        list("deliriousPercentage", "Delirious Effect:", vec![ch(0.0, "None"), ch("20Percent", "20% Delirious"), ch("40Percent", "40% Delirious"), ch("60Percent", "60% Delirious"), ch("80Percent", "80% Delirious"), ch("100Percent", "100% Delirious")])
            .tooltip("Delirium scales enemy 'less Damage Taken' as well as enemy 'increased Damage dealt'\nAt 100% effect:\nEnemies Deal 30% Increased Damage\nEnemies take 80% Less Damage")
            .apply(|v, a| {
                let val = v;
                if *val == "20Percent" {
                    a.enemy("DamageTaken", T::More, -16.0, "20% Delirious", []);
                    a.enemy("Damage", T::Inc, 6.0, "20% Delirious", []);
                }
                if *val == "40Percent" {
                    a.enemy("DamageTaken", T::More, -32.0, "40% Delirious", []);
                    a.enemy("Damage", T::Inc, 12.0, "40% Delirious", []);
                }
                if *val == "60Percent" {
                    a.enemy("DamageTaken", T::More, -48.0, "60% Delirious", []);
                    a.enemy("Damage", T::Inc, 18.0, "60% Delirious", []);
                }
                if *val == "80Percent" {
                    a.enemy("DamageTaken", T::More, -64.0, "80% Delirious", []);
                    a.enemy("Damage", T::Inc, 24.0, "80% Delirious", []);
                }
                if *val == "100Percent" {
                    a.enemy("DamageTaken", T::More, -80.0, "100% Delirious", []);
                    a.enemy("Damage", T::Inc, 30.0, "100% Delirious", []);
                }
            }),
        integer("enemyPhysicalReduction", "Enemy Phys. Damage Reduction:")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("PhysicalDamageReduction", T::Base, val, "EnemyConfig", []);
            }),
        count0("enemyLightningResist", "Enemy ^xADAA47Lightning Resistance:")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("LightningResist", T::Base, val, "EnemyConfig", []);
            }),
        count0("enemyColdResist", "Enemy ^x3F6DB3Cold Resistance:")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("ColdResist", T::Base, val, "EnemyConfig", []);
            }),
        count0("enemyFireResist", "Enemy ^xB97123Fire Resistance:")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("FireResist", T::Base, val, "EnemyConfig", []);
            }),
        count0("enemyChaosResist", "Enemy ^xD02090Chaos Resistance:")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("ChaosResist", T::Base, val, "EnemyConfig", []);
            }),
        check("enemyMaxResist", "Enemy Max Resistance is always 75%")
            .tooltip("Enemy Maximum resistance is increased by the resistance configurations \nThis locks it at the default value")
            .apply(|_, a| {
                a.enemy("DoNotChangeMaxResFromConfig", T::Flag, true, "EnemyConfig", []);
            }),
        count0("enemyBlockChance", "Enemy Block Chance:")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("BlockChance", T::Base, val, "Config", []);
            }),
        count0("enemyEvasion", "Enemy Base ^x33FF77Evasion:")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("Evasion", T::Base, val, "Config", []);
            }),
        count0("enemyArmour", "Enemy Base Armour:")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("Armour", T::Base, val, "Config", []);
            }),
        list("presetBossSkills", "Boss Skill Preset", boss_skill_choices())
            .default_index(1)
            .apply(apply_boss_skill_preset),
        count0("enemyDamageRollRange", "Enemy Skill Roll Range %:")
            .if_flag("BossSkillActive")
            .tooltip("The percentage of the roll range the enemy hits for \n eg at 100% the enemy deals its maximum damage")
            .placeholder(70.0)
            .hide_if_invalid(),
        list("enemyDamageType", "Enemy Damage Type:", vec![ch("Average", "Average"), ch("Untyped", "Untyped"), ch("DamageOverTime", "Damage Over Time"), ch("Melee", "Melee"), ch("Projectile", "Projectile"), ch("Spell", "Spell"), ch("SpellProjectile", "Projectile Spell")])
            .tooltip("Controls which types of damage the EHP calculation uses:\n\tAverage: uses the Average of all typed damage types (except Damage Over Time and Untyped)\n\nIf a specific damage type is selected, that will be the only type used."),
        count0("enemySpeed", "Enemy attack / cast time in ms:")
            .placeholder(700.0),
        count("enemyMultiplierPvpDamage", "Custom PvP Damage multiplier percent:")
            .if_flag("isPvP")
            .tooltip("This multiplies the damage of a given skill in pvp, for instance any with damage multiplier specific to pvp (from skill or support or item like sire of shards)")
            .apply(|v, a| {
                let val = v.num();
                a.enemy("MultiplierPvpDamage", T::Base, val, "Config", []);
            }),
        count0("enemyCritChance", "Enemy critical strike chance:")
            .placeholder(5.0),
        count0("enemyCritDamage", "Enemy critical strike multiplier:")
            .placeholder(monster_constant("base_critical_hit_damage_bonus")),
        count0("enemyPhysicalDamage", "Enemy Skill Physical Damage:")
            .tooltip("This overrides the default damage amount used to estimate your damage reduction from armour.\nThe default is 1.5 times the enemy's base damage, which is the same value\nused in-game to calculate the estimate shown on the character sheet.")
            .placeholder(7.0),
        count0("enemyPhysicalOverwhelm", "Enemy Skill Physical Overwhelm:"),
        count0("enemyLightningDamage", "Enemy Skill ^xADAA47Lightning Damage:"),
        count0("enemyLightningPen", "Enemy Skill ^xADAA47Lightning Pen:"),
        count0("enemyColdDamage", "Enemy Skill ^x3F6DB3Cold Damage:"),
        count0("enemyColdPen", "Enemy Skill ^x3F6DB3Cold Pen:"),
        count0("enemyFireDamage", "Enemy Skill ^xB97123Fire Damage:"),
        count0("enemyFirePen", "Enemy Skill ^xB97123Fire Pen:"),
        count0("enemyChaosDamage", "Enemy Skill ^xD02090Chaos Damage:"),
        section("Custom Modifiers", 1),
    ]);
}

const DAMAGE_PLACEHOLDERS: [&str; 5] =
    ["enemyPhysicalDamage", "enemyLightningDamage", "enemyColdDamage", "enemyFireDamage", "enemyChaosDamage"];
const PEN_PLACEHOLDERS: [&str; 4] = ["enemyPhysicalOverwhelm", "enemyLightningPen", "enemyColdPen", "enemyFirePen"];
const ELEMENTAL_RESISTS: [&str; 3] = ["enemyLightningResist", "enemyColdResist", "enemyFireResist"];

struct BossTier {
    ele_resist: Option<f64>,
    /// Pinnacle tiers fix the enemy level placeholder at 82 and never go below it.
    pinnacle_level: bool,
    dps_mult: &'static str,
    chaos_divisor: f64,
    pen: Option<&'static str>,
    armour_mean: Option<(&'static str, &'static str)>,
}

/// The "Is the enemy a Boss?" option: boss mods plus the enemy stat placeholders
/// matching the tier, which later options and the calculations read.
fn apply_enemy_is_boss(v: &ConfigValue, a: &mut ApplyCtx<'_>) {
    a.set_placeholder("enemySpeed", Some(700.0));
    a.set_placeholder("enemyCritChance", Some(5.0));
    a.set_placeholder("enemyCritDamage", Some(monster_constant("base_critical_hit_damage_bonus")));
    let tier = match v.str() {
        "None" => BossTier {
            ele_resist: None,
            pinnacle_level: false,
            dps_mult: "normalEnemyDPSMult",
            chaos_divisor: 2.5,
            pen: None,
            armour_mean: None,
        },
        "Boss" => {
            add_unique_boss_mods(a, false, false);
            a.enemy("PoiseThreshold", T::More, 213.0, "Map Boss", [tag!(Condition, var = "Effective")]);
            add_boss_player_mods(a);
            BossTier {
                ele_resist: Some(30.0),
                pinnacle_level: false,
                dps_mult: "stdBossDPSMult",
                chaos_divisor: 2.5,
                pen: None,
                armour_mean: None,
            }
        }
        "Pinnacle" => {
            add_unique_boss_mods(a, true, false);
            a.enemy("PoiseThreshold", T::More, 838.0, "Xesht", [tag!(Condition, var = "Effective")]);
            add_boss_player_mods(a);
            BossTier {
                ele_resist: Some(50.0),
                pinnacle_level: true,
                dps_mult: "pinnacleBossDPSMult",
                chaos_divisor: 2.5,
                pen: Some("pinnacleBossPen"),
                armour_mean: Some(("PinnacleArmourMean", "PinnacleEvasionMean")),
            }
        }
        "Uber" => {
            add_unique_boss_mods(a, true, true);
            a.enemy("PoiseThreshold", T::More, 838.0, "Xesht", [tag!(Condition, var = "Effective")]);
            add_boss_player_mods(a);
            BossTier {
                ele_resist: Some(50.0),
                pinnacle_level: true,
                dps_mult: "uberBossDPSMult",
                chaos_divisor: 4.0,
                pen: Some("uberBossPen"),
                armour_mean: Some(("UberArmourMean", "UberEvasionMean")),
            }
        }
        _ => return,
    };
    for var in ELEMENTAL_RESISTS {
        a.set_placeholder(var, tier.ele_resist);
    }
    a.set_placeholder("enemyChaosResist", tier.ele_resist.map(|_| 0.0));

    let default_level = if tier.pinnacle_level {
        a.set_placeholder("enemyLevel", Some(82.0));
        a.tab.update_level(a.env.character_level);
        f64::max(a.tab.enemy_level, 82.0)
    } else {
        a.set_placeholder("enemyLevel", Some(a.env.character_level));
        a.tab.update_level(a.env.character_level);
        a.tab.enemy_level
    };

    let damage = round(monster_table("monsterDamageTable", default_level) * 1.5 * data().misc_num(tier.dps_mult));
    for var in &DAMAGE_PLACEHOLDERS[..4] {
        a.set_placeholder(var, Some(damage));
    }
    a.set_placeholder("enemyChaosDamage", Some(round(damage / tier.chaos_divisor)));

    match tier.pen {
        None => {
            for var in PEN_PLACEHOLDERS {
                a.set_placeholder(var, None);
            }
        }
        Some(pen) => {
            for var in &PEN_PLACEHOLDERS[1..] {
                a.set_placeholder(var, Some(data().misc_num(pen)));
            }
        }
    }

    let armour = monster_table("monsterArmourTable", default_level);
    let evasion = monster_table("monsterEvasionTable", default_level);
    match tier.armour_mean {
        None => {
            a.set_placeholder("enemyArmour", Some(armour));
            a.set_placeholder("enemyEvasion", Some(evasion));
        }
        Some((armour_key, evasion_key)) => {
            a.set_placeholder("enemyArmour", Some(round(armour * (boss_stat(armour_key) / 100.0))));
            a.set_placeholder("enemyEvasion", Some(round(evasion * (boss_stat(evasion_key) / 100.0))));
        }
    }
}

/// The monster modifiers every unique boss has (MonsterUnique2/9/11-14).
fn add_unique_boss_mods(a: &ApplyCtx<'_>, pinnacle: bool, uber: bool) {
    let eff = || [tag!(Condition, var = "Effective")];
    a.enemy("Condition:Unique", T::Flag, true, "Config", eff());
    a.enemy("Condition:RareOrUnique", T::Flag, true, "Config", eff());
    if pinnacle {
        a.enemy("Condition:PinnacleBoss", T::Flag, true, "Config", eff());
    }
    a.enemy("CurseEffectOnSelf", T::More, -50.0, "Unique", eff());
    a.enemy("ExposureEffectOnSelf", T::More, -50.0, "Unique", eff());
    a.enemy("KnockbackDistanceOnSelf", T::More, -75.0, "Unique", eff());
    a.enemy("SlowEffectOnSelf", T::More, -50.0, "Unique", eff());
    a.enemy("MinimumMovementSpeed", T::Base, 20.0, "Unique", eff());
    if uber {
        a.enemy("DamageTaken", T::More, -70.0, "Boss", []);
    }
    a.enemy("PoiseThreshold", T::More, 500.0, "Unique", eff());
}

fn add_boss_player_mods(a: &ApplyCtx<'_>) {
    a.player("WarcryPower", T::Base, 20.0, "Boss", []);
    a.player("Multiplier:EnemyPower", T::Base, 20.0, "Boss", []);
}

/// The "Boss Skill Preset" option: fills the enemy damage, penetration, speed and
/// crit placeholders from `data.bossSkills`, and locks the damage type while a
/// preset is chosen.
fn apply_boss_skill_preset(v: &ConfigValue, a: &mut ApplyCtx<'_>) {
    let name = v.str();
    if name == "None" {
        if a.tab.enemy_damage_type_locked {
            a.tab.active_mut().input.insert("enemyDamageType".into(), "Average".into());
        }
        a.tab.enemy_damage_type_locked = false;
        return;
    }
    let boss = boss_skills().get(name);
    if boss.is_nil() {
        return;
    }
    let selected = a.selected("enemyIsBoss");
    let selected = selected.as_ref().map(ConfigValue::str).unwrap_or_default();
    let is_uber = selected == "Uber" || (boss.get("earlierUber").truthy() && selected == "Pinnacle");

    for var in DAMAGE_PLACEHOLDERS {
        a.set_placeholder(var, None);
    }
    let roll_range = a
        .tab
        .active()
        .input
        .get("enemyDamageRollRange")
        .or_else(|| a.tab.active().placeholder.get("enemyDamageRollRange"))
        .map_or(70.0, ConfigValue::num)
        .clamp(0.0, 100.0);
    let base_damage = monster_table("monsterDamageTable", a.tab.enemy_level);
    let uber_mult = boss.get("UberDamageMultiplier").as_num().filter(|_| is_uber);
    if let Some(mults) = boss.get("DamageMultipliers").as_table() {
        for (damage_type, mult) in &mults.map {
            let scaled = base_damage * (mult.idx(1).num_or(0.0) + roll_range * mult.idx(2).num_or(0.0));
            let value = round(uber_mult.map_or(scaled, |m| scaled * m));
            a.set_placeholder(&format!("enemy{damage_type}Damage"), Some(value));
        }
    }

    for var in PEN_PLACEHOLDERS {
        a.set_placeholder(var, None);
    }
    if let Some(pens) = boss.get("DamagePenetrations").as_table() {
        for (pen_type, pen) in &pens.map {
            let uber_pen = boss.get("UberDamagePenetrations").get(pen_type).as_num().filter(|_| is_uber);
            a.set_placeholder(&format!("enemy{pen_type}"), uber_pen.or(pen.as_num()));
        }
    }

    if let Some(damage_type) = boss.get("DamageType").as_str() {
        a.tab.active_mut().input.insert("enemyDamageType".into(), damage_type.into());
    }
    a.tab.enemy_damage_type_locked = true;

    let uber_speed = boss.get("UberSpeed").as_num().filter(|_| is_uber);
    if let Some(speed) = uber_speed.or(boss.get("speed").as_num()) {
        a.set_placeholder("enemySpeed", Some(speed));
    }
    if let Some(crit) = boss.get("critChance").as_num() {
        a.set_placeholder("enemyCritChance", Some(crit));
    }

    a.player("BossSkillActive", T::Flag, true, "Config", []);
    if name == "Atziri Flameblast" && is_uber {
        a.enemy("Damage", T::Inc, 60.0, "Alluring Abyss Map Mod", []);
    }
    let stats = boss.get("additionalStats");
    let tiered = if is_uber && stats.get("uber").truthy() { stats.get("uber") } else { stats.get("base") };
    if let Some(stats) = tiered.as_table() {
        for (stat, value) in &stats.map {
            if value.as_str() == Some("flag") {
                a.enemy(stat, T::Flag, true, "BossSkillAdditionalData", []);
            } else {
                a.enemy(stat, T::Base, value.clone(), "BossSkillAdditionalData", []);
            }
        }
    }
}

fn boss_skill_choices() -> Vec<ListChoice> {
    let list = data().constant("bossSkillsList");
    let Some(list) = list.as_table() else { return Vec::new() };
    list.seq
        .iter()
        .filter_map(|c| Some(ch(c.get("val").as_str()?, c.get("label").as_str().unwrap_or_default())))
        .collect()
}

/// `data.bossSkills`, keyed by skill name.
fn boss_skills() -> &'static Value {
    static SKILLS: OnceLock<Value> = OnceLock::new();
    SKILLS.get_or_init(|| {
        let path = data().dir.join("boss_skills.json");
        let all: Value = std::fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_else(|| panic!("reading {}", path.display()));
        all.get("bossSkills").clone()
    })
}

fn data() -> &'static GameData {
    pob_data::global()
}

/// `data.monsterXTable[level]`; levels outside the table count as 0.
fn monster_table(table: &str, level: f64) -> f64 {
    if level.fract() != 0.0 || level < 1.0 {
        return 0.0;
    }
    data().misc.get(table).map_or(0.0, |t| t.idx(level as usize).num_or(0.0))
}

fn monster_constant(key: &str) -> f64 {
    data().misc.get("monsterConstants").map_or(0.0, |t| t.get(key).num_or(0.0))
}

fn boss_stat(key: &str) -> f64 {
    data().constant("bossStats").get(key).num_or(0.0)
}
