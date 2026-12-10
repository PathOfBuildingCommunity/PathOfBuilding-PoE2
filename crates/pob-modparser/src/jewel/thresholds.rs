//! `jewelThresholdFuncs`: bonuses that apply with at least 40 of an attribute (or two
//! attributes combined) on the passives in radius.

use pob_core::flags::{KeywordFlag, ModFlag};
use pob_core::{SkillType, Value};

use super::funcs::{RadiusFunc, Threshold};
use crate::create::build_mod;
use crate::lua::{coerce_str, fl, list, md, st, str_to_number, tbl};

const STR: &[&str] = &["Str"];
const DEX: &[&str] = &["Dex"];
const INT: &[&str] = &["Int"];
const INT_DEX: &[&str] = &["Int", "Dex"];
const STR_INT: &[&str] = &["Str", "Int"];
const DEX_STR: &[&str] = &["Dex", "Str"];

/// `{ type = "SkillName", skillName = name }`.
fn skill(name: &str) -> Value {
    tbl! { type = "SkillName", skillName = name }
}

/// `{ type = "SkillName", skillName = name, includeTransfigured = true }`.
fn skill_t(name: &str) -> Value {
    tbl! { type = "SkillName", skillName = name, includeTransfigured = true }
}

fn cond(var: &str) -> Value {
    tbl! { type = "Condition", var = var }
}

fn part(n: f64) -> Value {
    tbl! { type = "SkillPart", skillPart = n }
}

fn per_chain() -> Value {
    tbl! { type = "PerStat", stat = "Chain" }
}

fn flags(f: u64) -> Value {
    Value::from(f as f64)
}

/// `{ mod = m }`.
fn wrap(m: Value) -> Value {
    tbl! { mod = m }
}

fn distance_ramp() -> Value {
    tbl! { type = "DistanceRamp", ramp = list![list![0.0, 0.0], list![50.0, 1.0]] }
}

/// The captured number. The Lua passes the capture string as the mod value; it only
/// ever reaches arithmetic, which coerces it.
fn num(args: &[Value]) -> f64 {
    args.first().and_then(|a| str_to_number(&coerce_str(a))).unwrap_or(0.0)
}

pub(super) fn resolve(key: &str, args: &[Value]) -> Option<RadiusFunc> {
    let (attributes, name, ty, value, rest): (&[&str], &str, &str, Value, Vec<Value>) = match key {
        "With at least 40 Dexterity in Radius, Frost Blades Melee Damage Penetrates 15% Cold Resistance"
        | "With at least 40 Dexterity in Radius, Melee Damage dealt by Frost Blades Penetrates 15% Cold Resistance" => {
            (DEX, "ColdPenetration", "BASE", 15.0.into(), vec![flags(ModFlag::Melee), skill_t("Frost Blades")])
        }
        "With at least 40 Dexterity in Radius, Frost Blades has 25% increased Projectile Speed" => {
            (DEX, "ProjectileSpeed", "INC", 25.0.into(), vec![skill_t("Frost Blades")])
        }
        "With at least 40 Dexterity in Radius, Ice Shot has 25% increased Area of Effect" => {
            (DEX, "AreaOfEffect", "INC", 25.0.into(), vec![skill("Ice Shot")])
        }
        "Ice Shot Pierces 5 additional Targets with 40 Dexterity in Radius"
        | "With at least 40 Dexterity in Radius, Ice Shot Pierces 5 additional Targets" => {
            (DEX, "PierceCount", "BASE", 5.0.into(), vec![skill("Ice Shot")])
        }
        "With at least 40 Dexterity in Radius, Ice Shot Pierces 3 additional Targets" => {
            (DEX, "PierceCount", "BASE", 3.0.into(), vec![skill("Ice Shot")])
        }
        "With at least 40 Intelligence in Radius, Frostbolt fires 2 additional Projectiles" => {
            (INT, "ProjectileCount", "BASE", 2.0.into(), vec![skill("Frostbolt")])
        }
        "With at least 40 Intelligence in Radius, Rolling Magma fires an additional Projectile" => {
            (INT, "ProjectileCount", "BASE", 1.0.into(), vec![skill("Rolling Magma")])
        }
        "With at least 40 Intelligence in Radius, Rolling Magma has 10% increased Area of Effect per Chain" => {
            (INT, "AreaOfEffect", "INC", 10.0.into(), vec![skill("Rolling Magma"), per_chain()])
        }
        "With at least 40 Intelligence in Radius, Rolling Magma deals 40% more damage per chain" => {
            (INT, "Damage", "MORE", 40.0.into(), vec![skill("Rolling Magma"), per_chain()])
        }
        "With at least 40 Intelligence in Radius, Rolling Magma deals 50% less damage" => {
            (INT, "Damage", "MORE", (-50.0).into(), vec![skill("Rolling Magma")])
        }
        "With at least 40 Dexterity in Radius, Shrapnel Shot has 25% increased Area of Effect" => {
            (DEX, "AreaOfEffect", "INC", 25.0.into(), vec![skill("Shrapnel Shot")])
        }
        "With at least 40 Dexterity in Radius, Shrapnel Shot's cone has a 50% chance to deal Double Damage" => {
            (DEX, "DoubleDamageChance", "BASE", 50.0.into(), vec![skill("Shrapnel Shot"), part(2.0)])
        }
        "With at least 40 Dexterity in Radius, Galvanic Arrow deals 50% increased Area Damage" => {
            (DEX, "Damage", "INC", 50.0.into(), vec![skill_t("Galvanic Arrow"), part(2.0)])
        }
        "With at least 40 Dexterity in Radius, Galvanic Arrow has 25% increased Area of Effect" => {
            (DEX, "AreaOfEffect", "INC", 25.0.into(), vec![skill_t("Galvanic Arrow")])
        }
        "With at least 40 Intelligence in Radius, Freezing Pulse fires 2 additional Projectiles" => {
            (INT, "ProjectileCount", "BASE", 2.0.into(), vec![skill("Freezing Pulse")])
        }
        "With at least 40 Intelligence in Radius, 25% increased Freezing Pulse Damage if you've Shattered an Enemy Recently" => {
            (INT, "Damage", "INC", 25.0.into(), vec![skill("Freezing Pulse"), cond("ShatteredEnemyRecently")])
        }
        "With at least 40 Dexterity in Radius, Ethereal Knives fires 10 additional Projectiles" => {
            (DEX, "ProjectileCount", "BASE", 10.0.into(), vec![skill_t("Ethereal Knives")])
        }
        "With at least 40 Dexterity in Radius, Ethereal Knives fires 5 additional Projectiles" => {
            (DEX, "ProjectileCount", "BASE", 5.0.into(), vec![skill_t("Ethereal Knives")])
        }
        "With at least 40 Strength in Radius, Molten Strike fires 2 additional Projectiles" => {
            (STR, "ProjectileCount", "BASE", 2.0.into(), vec![skill_t("Molten Strike")])
        }
        "With at least 40 Strength in Radius, Molten Strike has 25% increased Area of Effect" => {
            (STR, "AreaOfEffect", "INC", 25.0.into(), vec![skill_t("Molten Strike")])
        }
        "With at least 40 Strength in Radius, Molten Strike Projectiles Chain +1 time" => {
            (STR, "ChainCountMax", "BASE", 1.0.into(), vec![skill_t("Molten Strike")])
        }
        "With at least 40 Strength in Radius, Molten Strike fires 50% less Projectiles" => {
            (STR, "ProjectileCount", "MORE", (-50.0).into(), vec![skill_t("Molten Strike")])
        }
        "With at least 40 Strength in Radius, 25% of Glacial Hammer Physical Damage converted to Cold Damage" => {
            (STR, "SkillPhysicalDamageConvertToCold", "BASE", 25.0.into(), vec![skill_t("Glacial Hammer")])
        }
        "With at least 40 Strength in Radius, Heavy Strike has a 20% chance to deal Double Damage"
        | "With at least 40 Strength in Radius, Heavy Strike has a 20% chance to deal Double Damage." => {
            (STR, "DoubleDamageChance", "BASE", 20.0.into(), vec![skill("Heavy Strike")])
        }
        "With at least 40 Strength in Radius, Cleave has +1 to Radius per Nearby Enemy, up to +10"
        | "With at least 40 Strength in Radius, Cleave has +0.1 metres to Radius per Nearby Enemy, up to a maximum of +1 metre" => (
            STR,
            "AreaOfEffect",
            "BASE",
            1.0.into(),
            vec![tbl! { type = "Multiplier", var = "NearbyEnemies", limit = 10.0 }, skill_t("Cleave")],
        ),
        "With at least 40 Strength in Radius, Cleave grants Fortify on Hit"
        | "With at least 40 Strength in Radius, Hits with Cleave Fortify" => {
            (STR, "ExtraSkillMod", "LIST", wrap(fl!("Condition:Fortified")), vec![skill_t("Cleave")])
        }
        "With at least 40 Dexterity in Radius, Dual Strike has a 20% chance to deal Double Damage with the Main-Hand Weapon" => {
            (DEX, "DoubleDamageChance", "BASE", 20.0.into(), vec![skill_t("Dual Strike"), cond("MainHandAttack")])
        }
        "With at least 40 Dexterity in Radius, Dual Strike has (%d+)%% increased Attack Speed while wielding a Claw" => {
            (DEX, "Speed", "INC", num(args).into(), vec![skill_t("Dual Strike"), cond("UsingClaw")])
        }
        "With at least 40 Dexterity in Radius, Dual Strike has %+(%d+)%% to Critical Strike Multiplier while wielding a Dagger" => {
            (DEX, "CritMultiplier", "BASE", num(args).into(), vec![skill_t("Dual Strike"), cond("UsingDagger")])
        }
        "With at least 40 Dexterity in Radius, Dual Strike has (%d+)%% increased Accuracy Rating while wielding a Sword" => {
            (DEX, "Accuracy", "INC", num(args).into(), vec![skill_t("Dual Strike"), cond("UsingSword")])
        }
        "With at least 40 Dexterity in Radius, Dual Strike Hits Intimidate Enemies for 4 seconds while wielding an Axe" => {
            (DEX, "EnemyModifier", "LIST", wrap(fl!("Condition:Intimidated")), vec![cond("UsingAxe")])
        }
        "With at least 40 Intelligence in Radius, Raised Zombies' Slam Attack has 100% increased Cooldown Recovery Speed" => (
            INT,
            "MinionModifier",
            "LIST",
            wrap(md!("CooldownRecovery", "INC", 100.0, tbl! { type = "SkillId", skillId = "ZombieSlam" })),
            vec![],
        ),
        "With at least 40 Intelligence in Radius, Raised Zombies' Slam Attack deals 30% increased Damage" => (
            INT,
            "MinionModifier",
            "LIST",
            wrap(md!("Damage", "INC", 30.0, tbl! { type = "SkillId", skillId = "ZombieSlam" })),
            vec![],
        ),
        "With at least 40 Dexterity in Radius, Viper Strike deals 2% increased Attack Damage for each Poison on the Enemy" => (
            DEX,
            "Damage",
            "INC",
            2.0.into(),
            vec![flags(ModFlag::Attack), skill_t("Viper Strike"), poison_stacks()],
        ),
        "With at least 40 Dexterity in Radius, Viper Strike deals 2% increased Damage with Hits and Poison for each Poison on the Enemy" => (
            DEX,
            "Damage",
            "INC",
            2.0.into(),
            vec![flags(0), flags(KeywordFlag::Hit | KeywordFlag::Poison), skill_t("Viper Strike"), poison_stacks()],
        ),
        "With at least 40 Intelligence in Radius, Spark fires 2 additional Projectiles" => {
            (INT, "ProjectileCount", "BASE", 2.0.into(), vec![skill_t("Spark")])
        }
        "With at least 40 Intelligence in Radius, Blight has 50% increased Hinder Duration" => {
            (INT, "SecondaryDuration", "INC", 50.0.into(), vec![skill_t("Blight")])
        }
        "With at least 40 Intelligence in Radius, Enemies Hindered by Blight take 25% increased Chaos Damage" => (
            INT,
            "ExtraSkillMod",
            "LIST",
            wrap(md!("ChaosDamageTaken", "INC", 25.0, tbl! { type = "GlobalEffect", effectType = "Debuff", effectName = "Hinder" })),
            vec![skill_t("Blight"), tbl! { type = "ActorCondition", actor = "enemy", var = "Hindered" }],
        ),
        "With 40 Intelligence in Radius, 20% of Glacial Cascade Physical Damage Converted to Cold Damage"
        | "With at least 40 Intelligence in Radius, 20% of Glacial Cascade Physical Damage Converted to Cold Damage" => {
            (INT, "SkillPhysicalDamageConvertToCold", "BASE", 20.0.into(), vec![skill_t("Glacial Cascade")])
        }
        "With 40 total Intelligence and Dexterity in Radius, Elemental Hit and Wild Strike deal 50% less Fire Damage" => {
            (INT_DEX, "FireDamage", "MORE", (-50.0).into(), vec![elemental_hit_wild_strike()])
        }
        "With 40 total Strength and Intelligence in Radius, Elemental Hit and Wild Strike deal 50% less Cold Damage" => {
            (STR_INT, "ColdDamage", "MORE", (-50.0).into(), vec![elemental_hit_wild_strike()])
        }
        "With 40 total Dexterity and Strength in Radius, Elemental Hit and Wild Strike deal 50% less Lightning Damage" => {
            (DEX_STR, "LightningDamage", "MORE", (-50.0).into(), vec![elemental_hit_wild_strike()])
        }
        "With 40 total Intelligence and Dexterity in Radius, Prismatic Skills deal 50% less Fire Damage" => {
            (INT_DEX, "FireDamage", "MORE", (-50.0).into(), vec![prismatic()])
        }
        "With 40 total Strength and Intelligence in Radius, Prismatic Skills deal 50% less Cold Damage" => {
            (STR_INT, "ColdDamage", "MORE", (-50.0).into(), vec![prismatic()])
        }
        "With 40 total Dexterity and Strength in Radius, Prismatic Skills deal 50% less Lightning Damage" => {
            (DEX_STR, "LightningDamage", "MORE", (-50.0).into(), vec![prismatic()])
        }
        "With 40 total Dexterity and Strength in Radius, Spectral Shield Throw Chains +4 times" => {
            (DEX_STR, "ChainCountMax", "BASE", 4.0.into(), vec![skill_t("Spectral Shield Throw")])
        }
        "With 40 total Dexterity and Strength in Radius, Spectral Shield Throw fires 75% less Shard Projectiles" => {
            (DEX_STR, "ProjectileCount", "MORE", (-75.0).into(), vec![skill_t("Spectral Shield Throw")])
        }
        "With at least 40 Intelligence in Radius, Blight inflicts Withered for 2 seconds" => {
            (INT, "ExtraSkillMod", "LIST", wrap(md!("Condition:CanWither", "FLAG", true)), vec![skill_t("Blight")])
        }
        "With at least 40 Intelligence in Radius, Blight has 30% reduced Cast Speed" => {
            (INT, "Speed", "INC", (-30.0).into(), vec![skill_t("Blight")])
        }
        "With at least 40 Intelligence in Radius, Fireball cannot ignite" => {
            (INT, "ExtraSkillMod", "LIST", wrap(fl!("CannotIgnite")), vec![skill("Fireball")])
        }
        "With at least 40 Intelligence in Radius, Fireball has %+(%d+)%% chance to inflict scorch" => {
            (INT, "EnemyScorchChance", "BASE", num(args).into(), vec![skill("Fireball")])
        }
        "With at least 40 Intelligence in Radius, Discharge has 60% less Area of Effect" => {
            (INT, "AreaOfEffect", "MORE", (-60.0).into(), vec![skill_t("Discharge")])
        }
        "With at least 40 Intelligence in Radius, Discharge Cooldown is 250 ms" => {
            (INT, "CooldownRecovery", "OVERRIDE", 0.25.into(), vec![skill_t("Discharge")])
        }
        "With at least 40 Intelligence in Radius, Discharge deals 60% less Damage" => {
            (INT, "Damage", "MORE", (-60.0).into(), vec![skill_t("Discharge")])
        }
        "With at least 40 Intelligence in Radius, (%d+)%% of Damage taken Recouped as Mana if you've Warcried Recently" => {
            (INT, "ManaRecoup", "BASE", num(args).into(), vec![cond("UsedWarcryRecently")])
        }
        "With at least 40 Intelligence in Radius, Fireball Projectiles gain Radius as they travel farther, up to %+(%d+) Radius" => {
            (INT, "AreaOfEffect", "BASE", num(args).into(), vec![distance_ramp()])
        }
        "With at least 40 Intelligence in Radius, Projectiles gain radius as they travel farther, up to a maximum of %+([%d%.]+) metres? to radius" => {
            (INT, "AreaOfEffect", "BASE", (num(args) * 10.0).into(), vec![distance_ramp()])
        }
        _ => return None,
    };
    let mut mod_args = vec![Value::from("")];
    mod_args.extend(rest);
    Some(RadiusFunc::Threshold(Threshold {
        key: key.to_string(),
        attributes: attributes.to_vec(),
        base_mod: build_mod(name.into(), ty.into(), value, mod_args),
    }))
}

fn poison_stacks() -> Value {
    tbl! { type = "Multiplier", actor = "enemy", var = "PoisonStack" }
}

fn elemental_hit_wild_strike() -> Value {
    tbl! { type = "SkillName", skillNameList = list!["Elemental Hit", "Wild Strike"], includeTransfigured = true }
}

fn prismatic() -> Value {
    tbl! { type = "SkillType", skillType = st(SkillType::RandomElement) }
}
