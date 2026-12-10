//! The radius jewel functions behind each `jewelFuncList` key and the `ExtraJewelFunc`
//! closures, as data. `pob-calc` runs them against passive nodes.

use pob_core::{Mod, ModType, Value};

use super::{per_stat, thresholds};
use crate::lua::{coerce_str, first_to_upper, str_to_number};
use crate::parser::parse_line;

/// What a radius jewel function does when run on a node (`node` set) or when the jewel
/// is finalised (`node` nil).
#[derive(Clone, Debug)]
pub enum RadiusFunc {
    /// `getSimpleConv(srcList, dst, type, remove, factor)`.
    Convert(Conversion),
    /// Melee and melee weapon type modifiers on the node become bow modifiers.
    MeleeToBow,
    /// `JewelSmallPassiveSkillEffect` on small, non-attribute passives. `num` is the
    /// captured text, which also forms the `parsedLine`.
    SmallPassiveEffect { num: String },
    /// `JewelNotablePassiveSkillEffect` on notables.
    NotablePassiveEffect { num: String },
    /// `<type> Passive Skills in Radius also grant <line>` and its `conquered` form.
    AlsoGrant(AlsoGrant),
    /// `PassiveSkillEffect` on every node but keystones and class starts.
    NonKeystoneEffect(f64),
    /// `PassiveSkillHasNoEffect` on notables.
    NotablesGrantNothing,
    /// `AllocatedPassiveSkillHasNoEffect` on small passives.
    AllocatedSmallGrantNothing,
    /// Notables grant `num1`% increased mana cost and `num2`% increased spell damage instead.
    NotablesToManaCostAndSpellDamage(f64, f64),
    /// Notables grant "Minions take `num`% increased Damage" instead.
    NotablesToMinionDamageTaken(f64),
    /// Notables grant "Minions have `num`% reduced Movement Speed" instead.
    NotablesToMinionMovementSpeed(f64),
    /// `getPerStat(dst, modType, flags, stat, factor)`.
    PerStat(PerStat),
    /// Grants the bonuses of unallocated small passives in radius.
    GrantUnallocatedSmall,
    /// `getThreshold(attrib, name, modType, value, ...)`.
    Threshold(Threshold),
    /// Non-unique jewels convert other damage types on unconquered nodes in radius.
    ConvertUnconqueredDamage(Conversion),
    /// Non-unique jewels make unconquered small passives and notables grant an attribute.
    UnconqueredAttribute { stat: String, value: f64 },
}

#[derive(Clone, Debug)]
pub struct Conversion {
    pub sources: Vec<&'static str>,
    pub dest: String,
    pub ty: ModType,
    pub remove: bool,
    pub factor: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct AlsoGrant {
    /// `firstToUpper(passiveType)`, compared with the node type.
    pub passive_type: String,
    /// The `conquered` form, which also matches attribute passives.
    pub conquered: bool,
    /// `parseMod(line)` when it parsed fully into at least one mod.
    pub mods: Option<Vec<Mod>>,
    /// `capitalizeWordsInString(line)`.
    pub parsed_line: String,
}

#[derive(Clone, Debug)]
pub struct PerStat {
    pub dest: &'static str,
    pub ty: ModType,
    pub flags: u64,
    pub stat: &'static str,
    pub factor: f64,
}

#[derive(Clone, Debug)]
pub struct Threshold {
    /// The jewel func key, which identifies the closure whose `value` table the Lua
    /// shares between calls.
    pub key: String,
    pub attributes: Vec<&'static str>,
    pub base_mod: Mod,
}

/// Every key of `jewelFuncList` as `(type, key)`, in source order.
pub fn jewel_func_keys() -> impl Iterator<Item = (&'static str, &'static str)> {
    crate::tables::jewel_keys::JEWEL_FUNCS.iter().copied()
}

/// The closure keys of the `ExtraJewelFunc` special mods.
pub const EXTRA_JEWEL_FUNC_KEYS: [&str; 2] = [
    "non%-unique jewels cause increases and reductions to other damage types in a (%a+) radius to be transformed to apply to (%a+) damage",
    "non%-unique jewels cause small and notable passive skills in a (%a+) radius to also grant %+(%d+) to (%a+)",
];

/// The function a `{ jewelFunc = key, args = captures }` descriptor stands for.
pub fn resolve_radius_func(descriptor: &Value) -> Result<RadiusFunc, String> {
    let key = descriptor.get("jewelFunc").as_str().ok_or("descriptor without a jewelFunc key")?;
    let args: Vec<Value> = descriptor.get("args").as_table().map(|t| t.seq.clone()).unwrap_or_default();
    resolve(key, &args).ok_or_else(|| format!("no radius jewel function for `{key}`"))
}

/// The function for `key` called with the line's captures.
pub fn resolve(key: &str, args: &[Value]) -> Option<RadiusFunc> {
    other(key, args)
        .or_else(|| per_stat::resolve(key))
        .or_else(|| thresholds::resolve(key, args))
        .or_else(|| extra(key, args))
}

fn cap(args: &[Value], i: usize) -> String {
    args.get(i).map(coerce_str).unwrap_or_default()
}

/// `tonumber(capture)`; the captures are digit runs, so this always yields a number.
fn cap_num(args: &[Value], i: usize) -> f64 {
    str_to_number(&cap(args, i)).unwrap_or(0.0)
}

fn conv(sources: &[&'static str], dest: &str, ty: ModType, remove: bool, factor: Option<f64>) -> RadiusFunc {
    RadiusFunc::Convert(Conversion { sources: sources.to_vec(), dest: dest.to_string(), ty, remove, factor })
}

const ALL_DAMAGE_TYPES: [&str; 6] = ["PhysicalDamage", "FireDamage", "ColdDamage", "LightningDamage", "ChaosDamage", "ElementalDamage"];

/// `jewelOtherFuncs`.
fn other(key: &str, args: &[Value]) -> Option<RadiusFunc> {
    use ModType::{Base, Inc};
    let pct = || Some(cap_num(args, 0) / 100.0);
    let func = match key {
        "Strength from Passives in Radius is Transformed to Dexterity" => conv(&["Str"], "Dex", Base, true, None),
        "Dexterity from Passives in Radius is Transformed to Strength" => conv(&["Dex"], "Str", Base, true, None),
        "Strength from Passives in Radius is Transformed to Intelligence" => conv(&["Str"], "Int", Base, true, None),
        "Intelligence from Passives in Radius is Transformed to Strength" => conv(&["Int"], "Str", Base, true, None),
        "Dexterity from Passives in Radius is Transformed to Intelligence" => conv(&["Dex"], "Int", Base, true, None),
        "Intelligence from Passives in Radius is Transformed to Dexterity" => conv(&["Int"], "Dex", Base, true, None),
        "Increases and Reductions to Life in Radius are Transformed to apply to Energy Shield" => {
            conv(&["Life"], "EnergyShield", Inc, true, None)
        }
        "Increases and Reductions to Energy Shield in Radius are Transformed to apply to Armour at (%d+)%% of their value" => {
            conv(&["EnergyShield"], "Armour", Inc, true, pct())
        }
        "Increases and Reductions to Life in Radius are Transformed to apply to Mana at (%d+)%% of their value" => {
            conv(&["Life"], "Mana", Inc, true, pct())
        }
        "Increases and Reductions to Physical Damage in Radius are Transformed to apply to Cold Damage" => {
            conv(&["PhysicalDamage"], "ColdDamage", Inc, true, None)
        }
        "Increases and Reductions to Cold Damage in Radius are Transformed to apply to Physical Damage" => {
            conv(&["ColdDamage"], "PhysicalDamage", Inc, true, None)
        }
        "Increases and Reductions to other Damage Types in Radius are Transformed to apply to Fire Damage" => conv(
            &["PhysicalDamage", "ColdDamage", "LightningDamage", "ChaosDamage", "ElementalDamage"],
            "FireDamage",
            Inc,
            true,
            None,
        ),
        "Passives granting Lightning Resistance or all Elemental Resistances in Radius also grant Chance to Block Spells at (%d+)%% of its value"
        | "Passives granting Lightning Resistance or all Elemental Resistances in Radius also grant Chance to Block Spell Damage at (%d+)%% of its value" => {
            conv(&["LightningResist", "ElementalResist"], "SpellBlockChance", Base, false, pct())
        }
        "Passives granting Cold Resistance or all Elemental Resistances in Radius also grant Chance to Dodge Attacks at (%d+)%% of its value"
        | "Passives granting Cold Resistance or all Elemental Resistances in Radius also grant Chance to Dodge Attack Hits at (%d+)%% of its value" => {
            conv(&["ColdResist", "ElementalResist"], "AttackDodgeChance", Base, false, pct())
        }
        "Passives granting Cold Resistance or all Elemental Resistances in Radius also grant Chance to Suppress Spell Damage at (%d+)%% of its value" => {
            conv(&["ColdResist", "ElementalResist"], "SpellSuppressionChance", Base, false, pct())
        }
        "Passives granting Fire Resistance or all Elemental Resistances in Radius also grant Chance to Block Attack Damage at (%d+)%% of its value"
        | "Passives granting Fire Resistance or all Elemental Resistances in Radius also grant Chance to Block at (%d+)%% of its value" => {
            conv(&["FireResist", "ElementalResist"], "BlockChance", Base, false, pct())
        }
        "Melee and Melee Weapon Type modifiers in Radius are Transformed to Bow Modifiers" => RadiusFunc::MeleeToBow,
        "(%d+)%% increased Effect of Small Passive Skills in Radius$" => RadiusFunc::SmallPassiveEffect { num: cap(args, 0) },
        "(%d+)%% increased Effect of Notable Passive Skills in Radius$" => RadiusFunc::NotablePassiveEffect { num: cap(args, 0) },
        "^(%w+) Passive Skills in Radius also grant (.*)$" => also_grant(args, false),
        "conquered (%w+) Passive Skills also grant (.*)$" => also_grant(args, true),
        "(%d+)%% increased Effect of non%-Keystone Passive Skills in Radius" => RadiusFunc::NonKeystoneEffect(cap_num(args, 0)),
        "Notable Passive Skills in Radius grant nothing" => RadiusFunc::NotablesGrantNothing,
        "Allocated Small Passive Skills in Radius grant nothing" => RadiusFunc::AllocatedSmallGrantNothing,
        "Notable Passive Skills in Radius are Transformed to instead grant: (%d+)%% increased Mana Cost of Skills and (%d+)%% increased Spell Damage" => {
            RadiusFunc::NotablesToManaCostAndSpellDamage(cap_num(args, 0), cap_num(args, 1))
        }
        "Notable Passive Skills in Radius are Transformed to instead grant: Minions take (%d+)%% increased Damage" => {
            RadiusFunc::NotablesToMinionDamageTaken(cap_num(args, 0))
        }
        "Notable Passive Skills in Radius are Transformed to instead grant: Minions have (%d+)%% reduced Movement Speed" => {
            RadiusFunc::NotablesToMinionMovementSpeed(cap_num(args, 0))
        }
        _ => return None,
    };
    Some(func)
}

/// The Lua calls the local `parseMod(line)` with no order, so neither ordering pass runs.
fn also_grant(args: &[Value], conquered: bool) -> RadiusFunc {
    let line = cap(args, 1);
    let (mods, extra) = parse_line(&line, 0);
    let mods: Option<Vec<Mod>> = match (extra, mods.as_table()) {
        (None, Some(t)) if !t.seq.is_empty() => Some(t.seq.iter().filter_map(|m| m.as_mod().cloned()).collect()),
        _ => None,
    };
    RadiusFunc::AlsoGrant(AlsoGrant {
        passive_type: coerce_str(&first_to_upper(cap(args, 0))),
        conquered,
        mods,
        parsed_line: capitalize_words(&line),
    })
}

/// `capitalizeWordsInString`: every word but a few short ones gets an upper-case first letter.
fn capitalize_words(text: &str) -> String {
    const IGNORED: [&str; 17] = [
        "increased", "with", "to", "when", "by", "if", "you", "haven't", "been", "deal", "reduced", "of", "on", "from", "your",
        "chance", "inflict",
    ];
    text.split_ascii_whitespace()
        .map(|word| if IGNORED.contains(&word) { word.to_string() } else { coerce_str(&first_to_upper(word)) })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The `ExtraJewelFunc` closures; `args` are the special mod's arguments (`num`, then the captures).
fn extra(key: &str, args: &[Value]) -> Option<RadiusFunc> {
    if key == EXTRA_JEWEL_FUNC_KEYS[0] {
        let dest = format!("{}Damage", coerce_str(&first_to_upper(cap(args, 2))));
        return Some(RadiusFunc::ConvertUnconqueredDamage(Conversion {
            sources: ALL_DAMAGE_TYPES.to_vec(),
            dest,
            ty: ModType::Inc,
            remove: true,
            factor: None,
        }));
    }
    if key == EXTRA_JEWEL_FUNC_KEYS[1] {
        let attr = coerce_str(&first_to_upper(cap(args, 3)));
        let stat = pob_lua_pattern::matches(&attr, "^%a%l%l")?.str(0).into_owned();
        return Some(RadiusFunc::UnconqueredAttribute { stat, value: cap_num(args, 2) });
    }
    None
}
