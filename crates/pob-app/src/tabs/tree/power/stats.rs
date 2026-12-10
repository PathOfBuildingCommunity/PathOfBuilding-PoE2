//! `data.powerStatList` (`Modules/Data.lua`) and the power arithmetic of `CalcsTab`:
//! `GetFromOutput`, `CalculatePowerStat` and `CalculateCombinedOffDefStat`.

use std::sync::OnceLock;

use pob_core::{Table, Value};

/// One entry of `data.powerStatList`.
#[derive(Clone, Debug, PartialEq)]
pub struct PowerStat {
    /// `nil` for "Offence/Defence" and "Name".
    pub stat: Option<String>,
    pub label: String,
    pub combined_off_def: bool,
    pub ignore_for_items: bool,
    pub ignore_for_nodes: bool,
    pub item_field: Option<&'static str>,
    pub reverse_sort: bool,
    /// The "Taken ... dmg" entries: `transform = function(value) return -value end`.
    pub negate: bool,
    /// `requiresEHP`: node power runs the calculator without the EHP estimations unless set.
    pub requires_ehp: bool,
}

impl PowerStat {
    fn new(stat: &str, label: &str) -> Self {
        Self {
            stat: Some(stat.to_string()),
            label: label.to_string(),
            combined_off_def: false,
            ignore_for_items: false,
            ignore_for_nodes: false,
            item_field: None,
            reverse_sort: false,
            negate: false,
            requires_ehp: false,
        }
    }

    pub fn stat(&self) -> Option<&str> {
        self.stat.as_deref()
    }
}

const BASE_STATS: [(&str, &str); 55] = [
    ("FullDPS", "Full DPS"),
    ("CombinedDPS", "Combined DPS"),
    ("TotalDPS", "Hit DPS"),
    ("WithImpaleDPS", "Impale + Hit DPS"),
    ("AverageDamage", "Average Hit"),
    ("Speed", "Attack/Cast Speed"),
    ("TotalDot", "DoT DPS"),
    ("BleedDPS", "Bleed DPS"),
    ("IgniteDPS", "Ignite DPS"),
    ("PoisonDPS", "Poison DPS"),
    ("Life", "Life"),
    ("LifeRegen", "Life regen"),
    ("LifeLeechRateTotal", "Life leech"),
    ("Armour", "Armour"),
    ("Evasion", "Evasion"),
    ("EnergyShield", "Energy Shield"),
    ("EnergyShieldRecoveryCap", "Recoverable ES"),
    ("EnergyShieldRegen", "Energy Shield regen"),
    ("EnergyShieldLeechRateTotal", "Energy Shield leech"),
    ("Mana", "Mana"),
    ("ManaRegen", "Mana regen"),
    ("ManaLeechRateTotal", "Mana leech"),
    ("Ward", "Runic Ward"),
    ("Spirit", "Spirit"),
    ("Str", "Strength"),
    ("Dex", "Dexterity"),
    ("Int", "Intelligence"),
    ("TotalAttr", "Total Attributes"),
    ("MeleeAvoidChance", "Melee avoid chance"),
    ("SpellAvoidChance", "Spell avoid chance"),
    ("ProjectileAvoidChance", "Projectile avoid chance"),
    ("TotalEHP", "Effective Hit Pool"),
    ("SecondMinimalMaximumHitTaken", "Eff. Maximum Hit Taken"),
    ("PhysicalMaximumHitTaken", "Physical Max Hit"),
    ("LightningMaximumHitTaken", "Lightning Max Hit"),
    ("ColdMaximumHitTaken", "Cold Max Hit"),
    ("FireMaximumHitTaken", "Fire Max Hit"),
    ("ChaosMaximumHitTaken", "Chaos Max Hit"),
    ("PhysicalTakenHit", "Taken Phys dmg"),
    ("LightningTakenHit", "Taken Lightning dmg"),
    ("ColdTakenHit", "Taken Cold dmg"),
    ("FireTakenHit", "Taken Fire dmg"),
    ("ChaosTakenHit", "Taken Chaos dmg"),
    ("CritChance", "Crit Chance"),
    ("CritMultiplier", "Crit Multiplier"),
    ("BleedChance", "Bleed Chance"),
    ("FreezeChance", "Freeze Chance"),
    ("IgniteChance", "Ignite Chance"),
    ("ShockChance", "Shock Chance"),
    ("EffectiveMovementSpeedMod", "Move speed"),
    ("LightRadiusMod", "Light Radius"),
    ("BlockChance", "Block Chance"),
    ("SpellBlockChance", "Spell Block Chance"),
    ("SpellSuppressionChance", "Spell Suppression Chance"),
    ("EffectiveLootRarityMod", "Rarity of Items found"),
];

/// Stats with no minion copy: they don't exist on minions or not on both actors.
const MINION_NON_APPLICABLE: [&str; 8] = ["AverageDamage", "TotalDot", "Str", "Dex", "Int", "Spirit", "EffectiveLootRarityMod", "LightRadiusMod"];

/// `data.powerStatList`, minion copies appended as `Data.lua` does.
pub fn power_stats() -> &'static [PowerStat] {
    static LIST: OnceLock<Vec<PowerStat>> = OnceLock::new();
    LIST.get_or_init(|| {
        let mut list = vec![
            PowerStat { stat: None, combined_off_def: true, ignore_for_items: true, ..PowerStat::new("", "Offence/Defence") },
            PowerStat { stat: None, item_field: Some("Name"), ignore_for_nodes: true, reverse_sort: true, ..PowerStat::new("", "Name") },
        ];
        for (stat, label) in BASE_STATS {
            let requires_ehp = stat.ends_with("TakenHit") || stat == "TotalEHP" || stat == "SecondMinimalMaximumHitTaken";
            list.push(PowerStat { negate: stat.ends_with("TakenHit"), requires_ehp, ..PowerStat::new(stat, label) });
        }
        let minions: Vec<PowerStat> = list
            .iter()
            .filter(|s| s.stat().is_some_and(|stat| !stat.contains("DPS") && !MINION_NON_APPLICABLE.contains(&stat)))
            .map(|s| PowerStat { stat: s.stat.as_ref().map(|stat| format!("Minion{stat}")), label: format!("Minion {}", s.label), ..s.clone() })
            .collect();
        list.extend(minions);
        list
    })
}

/// The entries the tree's heat map offers (`not stat.ignoreForNodes`).
pub fn node_power_stats() -> impl Iterator<Item = &'static PowerStat> {
    power_stats().iter().filter(|s| !s.ignore_for_nodes)
}

/// `data.powerStatList.GetFromOutput(output, statTable, skipTransform)`.
pub fn get_from_output(output: &Table, stat: &PowerStat, skip_transform: bool) -> f64 {
    let Some(name) = stat.stat() else { return 0.0 };
    let value = entry(output, name);
    if stat.negate && !skip_transform { -value } else { value }
}

fn entry(output: &Table, name: &str) -> f64 {
    let minion = || output.get("Minion").and_then(Value::as_table);
    let minion_num = |key: &str| minion().and_then(|m| m.get(key)).and_then(Value::as_num);
    if name == "FullDPS" {
        if output.get(name).is_some() {
            return num(output, name);
        }
        return num(output, "CombinedDPS") + minion_num("CombinedDPS").unwrap_or(0.0);
    }
    if let Some(minion_stat) = name.strip_prefix("Minion").filter(|s| !s.is_empty()) {
        return minion_num(minion_stat).unwrap_or(0.0);
    }
    if name == "AverageDamage" || name == "TotalDot" || name.contains("DPS") {
        return num(output, name) + minion_num(name).unwrap_or(0.0);
    }
    num(output, name)
}

/// `CalcsTab:CalculatePowerStat(selection, original, modified)`: how much `original` gains
/// over `modified` (the calculator calls it with the changed output first).
pub fn calculate_power_stat(stat: &PowerStat, original: &Table, modified: &Table) -> f64 {
    get_from_output(original, stat, false) - get_from_output(modified, stat, false)
}

/// `CalcsTab:CalculateCombinedOffDefStat(original, modified)`: the relative DPS gain and a
/// weighted sum of defensive gains.
pub fn combined_off_def(original: &Table, modified: &Table) -> (f64, f64) {
    let es = |o: &Table| o.get("EnergyShieldRecoveryCap").and_then(Value::as_num).unwrap_or_else(|| num(o, "EnergyShield"));
    let defence = (num(original, "LifeUnreserved") - num(modified, "LifeUnreserved")) / lua_max(3000.0, num(modified, "Life"))
        + (num(original, "Armour") - num(modified, "Armour")) / lua_max(10000.0, num(modified, "Armour"))
        + (es(original) - es(modified)) / lua_max(3000.0, es(modified))
        + (num(original, "Evasion") - num(modified, "Evasion")) / lua_max(10000.0, num(modified, "Evasion"))
        + (num(original, "LifeRegenRecovery") - num(modified, "LifeRegenRecovery")) / 500.0
        + (num(original, "EnergyShieldRegenRecovery") - num(modified, "EnergyShieldRegenRecovery")) / 1000.0;
    let dps = |o: &Table| num(o, "CombinedDPS") + o.get("Minion").and_then(Value::as_table).map_or(0.0, |m| num(m, "CombinedDPS"));
    let modified_dps = dps(modified);
    ((dps(original) - modified_dps) / modified_dps, defence)
}

/// Lua's `math.max(a, b)`: keeps `a` unless `b` is greater, so a NaN first argument sticks.
pub fn lua_max(a: f64, b: f64) -> f64 {
    if b > a { b } else { a }
}

fn num(o: &Table, key: &str) -> f64 {
    o.get(key).and_then(Value::as_num).unwrap_or(0.0)
}
