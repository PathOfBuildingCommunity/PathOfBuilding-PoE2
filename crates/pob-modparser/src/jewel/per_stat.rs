//! `jewelSelfFuncs` and `jewelSelfUnallocFuncs`: jewels that grant a bonus per point of
//! an attribute on the passives in their radius.

use pob_core::ModType::{self, Base, Inc};
use pob_core::flags::ModFlag;

use super::funcs::{PerStat, RadiusFunc};

/// `(key, dst, modType, flags, stat, factor)`; the factors are the Lua expressions.
const PER_STAT: &[(&str, &str, ModType, u64, &str, f64)] = &[
    ("Adds 1 to maximum Life per 3 Intelligence in Radius", "Life", Base, 0, "Int", 1.0 / 3.0),
    ("Adds 1 to Maximum Life per 3 Intelligence Allocated in Radius", "Life", Base, 0, "Int", 1.0 / 3.0),
    ("1% increased Evasion Rating per 3 Dexterity Allocated in Radius", "Evasion", Inc, 0, "Dex", 1.0 / 3.0),
    ("1% increased Claw Physical Damage per 3 Dexterity Allocated in Radius", "PhysicalDamage", Inc, ModFlag::Claw, "Dex", 1.0 / 3.0),
    ("1% increased Melee Physical Damage while Unarmed per 3 Dexterity Allocated in Radius", "PhysicalDamage", Inc, ModFlag::Unarmed, "Dex", 1.0 / 3.0),
    ("3% increased Totem Life per 10 Strength in Radius", "TotemLife", Inc, 0, "Str", 3.0 / 10.0),
    ("3% increased Totem Life per 10 Strength Allocated in Radius", "TotemLife", Inc, 0, "Str", 3.0 / 10.0),
    ("Adds 1 maximum Lightning Damage to Attacks per 1 Dexterity Allocated in Radius", "LightningMax", Base, ModFlag::Attack, "Dex", 1.0),
    ("5% increased Chaos damage per 10 Intelligence from Allocated Passives in Radius", "ChaosDamage", Inc, 0, "Int", 5.0 / 10.0),
    ("-1 Strength per 1 Strength on Allocated Passives in Radius", "Str", Base, 0, "Str", -1.0),
    ("1% additional Physical Damage Reduction per 10 Strength on Allocated Passives in Radius", "PhysicalDamageReduction", Base, 0, "Str", 1.0 / 10.0),
    ("2% increased Life Recovery Rate per 10 Strength on Allocated Passives in Radius", "LifeRecoveryRate", Inc, 0, "Str", 2.0 / 10.0),
    ("3% increased Life Recovery Rate per 10 Strength on Allocated Passives in Radius", "LifeRecoveryRate", Inc, 0, "Str", 3.0 / 10.0),
    ("-1 Intelligence per 1 Intelligence on Allocated Passives in Radius", "Int", Base, 0, "Int", -1.0),
    ("0.4% of Energy Shield Regenerated per Second for every 10 Intelligence on Allocated Passives in Radius", "EnergyShieldRegenPercent", Base, 0, "Int", 0.4 / 10.0),
    ("regenerate 0.4% of energy shield per second for every 10 Intelligence on Allocated Passives in Radius", "EnergyShieldRegenPercent", Base, 0, "Int", 0.4 / 10.0),
    ("2% increased Mana Recovery Rate per 10 Intelligence on Allocated Passives in Radius", "ManaRecoveryRate", Inc, 0, "Int", 2.0 / 10.0),
    ("3% increased Mana Recovery Rate per 10 Intelligence on Allocated Passives in Radius", "ManaRecoveryRate", Inc, 0, "Int", 3.0 / 10.0),
    ("-1 Dexterity per 1 Dexterity on Allocated Passives in Radius", "Dex", Base, 0, "Dex", -1.0),
    ("2% increased Movement Speed per 10 Dexterity on Allocated Passives in Radius", "MovementSpeed", Inc, 0, "Dex", 2.0 / 10.0),
    ("3% increased Movement Speed per 10 Dexterity on Allocated Passives in Radius", "MovementSpeed", Inc, 0, "Dex", 3.0 / 10.0),
    ("+5% to Critical Strike Multiplier per 10 Strength on Unallocated Passives in Radius", "CritMultiplier", Base, 0, "Str", 5.0 / 10.0),
    ("+7% to Critical Strike Multiplier per 10 Strength on Unallocated Passives in Radius", "CritMultiplier", Base, 0, "Str", 7.0 / 10.0),
    ("2% reduced Life Recovery Rate per 10 Strength on Unallocated Passives in Radius", "LifeRecoveryRate", Inc, 0, "Str", -2.0 / 10.0),
    ("+15 to maximum Mana per 10 Dexterity on Unallocated Passives in Radius", "Mana", Base, 0, "Dex", 15.0 / 10.0),
    ("+100 to Accuracy Rating per 10 Intelligence on Unallocated Passives in Radius", "Accuracy", Base, 0, "Int", 100.0 / 10.0),
    ("+125 to Accuracy Rating per 10 Intelligence on Unallocated Passives in Radius", "Accuracy", Base, 0, "Int", 125.0 / 10.0),
    ("2% reduced Mana Recovery Rate per 10 Intelligence on Unallocated Passives in Radius", "ManaRecoveryRate", Inc, 0, "Int", -2.0 / 10.0),
    ("+3% to Damage over Time Multiplier per 10 Intelligence on Unallocated Passives in Radius", "DotMultiplier", Base, 0, "Int", 3.0 / 10.0),
    ("2% reduced Movement Speed per 10 Dexterity on Unallocated Passives in Radius", "MovementSpeed", Inc, 0, "Dex", -2.0 / 10.0),
    ("+125 to Accuracy Rating per 10 Dexterity on Unallocated Passives in Radius", "Accuracy", Base, 0, "Dex", 125.0 / 10.0),
];

pub(super) fn resolve(key: &str) -> Option<RadiusFunc> {
    if key == "Grants all bonuses of Unallocated Small Passive Skills in Radius" {
        return Some(RadiusFunc::GrantUnallocatedSmall);
    }
    let &(_, dest, ty, flags, stat, factor) = PER_STAT.iter().find(|e| e.0 == key)?;
    Some(RadiusFunc::PerStat(PerStat { dest, ty, flags, stat, factor }))
}
