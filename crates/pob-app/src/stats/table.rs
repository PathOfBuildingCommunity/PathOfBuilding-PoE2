//! `displayStats`, `minionDisplayStats` and `extraSaveStats` from `Modules/BuildDisplayStats.lua`.
//!
//! Where the Lua table constructor repeats a key (`flag = "impale", flag = "showAverage"`)
//! the last value wins, as it does in Lua.

use pob_core::{Table, Value};

use super::lua_ops::{le, lt, ne, num, num0, truthy};
use crate::format::ColorCode;

/// `data.misc.DotDpsCap`: `(2 ^ 31 - 1) / 60`, truncated.
const DOT_DPS_CAP: f64 = 35791394.0;

/// Receives the stat value (NaN when it isn't a number) and the actor output.
pub type CondFn = fn(f64, &Table) -> bool;
pub type WarnFn = fn(f64, &Table) -> Option<String>;

/// One side bar row; [`DisplayStat::SEPARATOR`] is the Lua `{ }`.
#[derive(Clone, Copy, Debug)]
pub struct DisplayStat {
    pub stat: Option<&'static str>,
    pub child_stat: Option<&'static str>,
    pub label: Option<&'static str>,
    pub fmt: &'static str,
    pub color: Option<ColorCode>,
    pub flag: Option<&'static str>,
    pub cond: Option<CondFn>,
    pub warn: Option<WarnFn>,
    pub warn_color: bool,
    pub over_cap_stat: Option<&'static str>,
    pub comp_percent: bool,
    pub lower_is_better: bool,
    pub pc: bool,
    pub is_mod: bool,
    pub hide_stat: bool,
    /// Label-only rows: the output value shown inline and the note after it.
    pub label_stat: Option<&'static str>,
    pub val: Option<&'static str>,
    /// The side bar breakdown key, when it isn't the stat's own name.
    pub breakdown: Option<&'static str>,
    /// Modifier names listed in the side bar breakdown when the breakdown itself doesn't.
    pub mod_names: Option<&'static [&'static str]>,
    /// Breakdown sections (by label) the side bar popup leaves out.
    pub ignored_sections: &'static [&'static str],
}

impl DisplayStat {
    pub const SEPARATOR: Self = Self {
        stat: None,
        child_stat: None,
        label: None,
        fmt: "",
        color: None,
        flag: None,
        cond: None,
        warn: None,
        warn_color: false,
        over_cap_stat: None,
        comp_percent: false,
        lower_is_better: false,
        pc: false,
        is_mod: false,
        hide_stat: false,
        label_stat: None,
        val: None,
        breakdown: None,
        mod_names: None,
        ignored_sections: &[],
    };

    const fn new(stat: &'static str, label: &'static str, fmt: &'static str) -> Self {
        Self { stat: Some(stat), label: Some(label), fmt, ..Self::SEPARATOR }
    }
    const fn child(mut self, child: &'static str) -> Self {
        self.child_stat = Some(child);
        self
    }
    const fn color(mut self, color: ColorCode) -> Self {
        self.color = Some(color);
        self
    }
    const fn flag(mut self, flag: &'static str) -> Self {
        self.flag = Some(flag);
        self
    }
    const fn cond(mut self, cond: CondFn) -> Self {
        self.cond = Some(cond);
        self
    }
    const fn warn(mut self, warn: WarnFn) -> Self {
        self.warn = Some(warn);
        self
    }
    const fn warn_color(mut self) -> Self {
        self.warn_color = true;
        self
    }
    const fn over_cap(mut self, stat: &'static str) -> Self {
        self.over_cap_stat = Some(stat);
        self
    }
    const fn comp(mut self) -> Self {
        self.comp_percent = true;
        self
    }
    const fn lower(mut self) -> Self {
        self.lower_is_better = true;
        self
    }
    const fn pc(mut self) -> Self {
        self.pc = true;
        self
    }
    const fn is_mod(mut self) -> Self {
        self.is_mod = true;
        self
    }
    const fn hide(mut self) -> Self {
        self.hide_stat = true;
        self
    }
    const fn breakdown(mut self, key: &'static str) -> Self {
        self.breakdown = Some(key);
        self
    }
    const fn mods(mut self, names: &'static [&'static str]) -> Self {
        self.mod_names = Some(names);
        self
    }
    const fn ignored(mut self, labels: &'static [&'static str]) -> Self {
        self.ignored_sections = labels;
        self
    }
}

/// `defenseIgnoredSections`.
const DEFENCE_IGNORED: &[&str] = &["Base from Gear", "Inc. from Tree"];

const SEP: DisplayStat = DisplayStat::SEPARATOR;

type S = DisplayStat;

pub static DISPLAY_STATS: &[DisplayStat] = &[
    S::new("ActiveMinionLimit", "Active Minion Limit", "d"),
    S::new("AverageHit", "Average Hit", ".1f").comp(),
    S::new("PvpAverageHit", "PvP Average Hit", ".1f").comp().flag("isPvP"),
    S::new("AverageDamage", "Average Damage", ".1f").comp().flag("attack"),
    S::new("AverageDamage", "Average Damage", ".1f").comp().flag("monsterExplode").cond(|_, o| ne(num(o, "HitChance"), Some(100.0))),
    S::new("AverageBurstDamage", "Average Burst Damage", ".1f").comp().cond(|v, o| lt(Some(1.0), num(o, "AverageBurstHits")) && v > 0.0),
    S::new("PvpAverageDamage", "PvP Average Damage", ".1f").comp().flag("attackPvP"),
    S::new("Speed", "Attack Rate", ".2f").comp().flag("attack").cond(|v, o| v > 0.0 && !truthy(o, "ChannelTime") && untriggered(o)).breakdown("Speed").mods(&["Speed"]).ignored(&["Inc. Cast Speed", "More Cast Speed"]),
    S::new("Speed", "Cast Rate", ".2f").comp().flag("spell").cond(|v, o| v > 0.0 && !truthy(o, "ChannelTime") && untriggered(o)).mods(&["Speed"]),
    S::new("Speed", "Effective Trigger Rate", ".2f").comp().cond(|_, o| !untriggered(o)),
    S::new("WarcryCastTime", "Cast Time", ".2fs").comp().lower().flag("warcry"),
    S::new("ChannelTime", "Channel Time", ".2fs").comp().flag("channelRelease").lower().cond(|_, o| !truthy(o, "TriggerTime")),
    S::new("HitSpeed", "Hit Rate", ".2f").comp().cond(|_, o| !truthy(o, "TriggerTime")),
    S::new("ChannelTimeToTrigger", "Channel Time", ".2fs").comp().lower(),
    S::new("TrapThrowingTime", "Trap Throwing Time", ".2fs").comp().lower(),
    S::new("TrapCooldown", "Trap Cooldown", ".3fs").lower(),
    S::new("MineLayingTime", "Mine Throwing Time", ".2fs").comp().lower(),
    S::new("TrapThrowCount", "Avg. Traps per Throw", ".2f"),
    S::new("MineThrowCount", "Avg. Mines per Throw", ".2f"),
    S::new("TotemPlacementTime", "Totem Placement Time", ".2fs").comp().lower().cond(|_, o| !truthy(o, "TriggerTime")),
    S::new("FiringRate", "Firing Rate", ".2f").comp().cond(|_, o| truthy(o, "FiringRate")),
    S::new("ReloadTime", "Reload Time", ".2fs").comp().lower().cond(|_, o| truthy(o, "ReloadTime")),
    S::new("PreEffectiveCritChance", "Crit Chance", ".2f%%").flag("hit").breakdown("PreEffectiveCritChance"),
    S::new("CritChance", "Effective Crit Chance", ".2f%%").flag("hit").cond(|v, o| ne(Some(v), num(o, "PreEffectiveCritChance"))).breakdown("CritChance"),
    S::new("CritBifurcates", "Crit Bifurcate Chance", ".2f%%").flag("hit").cond(|_, o| num0(o, "CritForks") > 0.0),
    S::new("CritMultiplier", "Crit Multiplier", "d%%").pc().cond(|_, o| num0(o, "CritChance") > 0.0).breakdown("CritMultiplier"),
    S::new("HitChance", "Hit Chance", ".0f%%").flag("attack").breakdown("HitChance"),
    S::new("HitChance", "Hit Chance", ".0f%%").cond(|_, o| truthy(o, "enemyHasSpellBlock")),
    S::new("AccuracyHitChanceUncapped", "Uncap. Hit Chance", ".0f%%").flag("attack").cond(|_, o| lt(Some(100.0), num(o, "AccuracyHitChanceUncapped"))),
    S::new("TotalDPS", "Hit DPS", ".1f").comp().flag("notAverage"),
    S::new("PvpTotalDPS", "PvP Hit DPS", ".1f").comp().flag("notAveragePvP"),
    S::new("TotalDPS", "Hit DPS", ".1f").comp().flag("showAverage").cond(|_, o| !untriggered(o)),
    S::new("TotalDot", "DoT DPS", ".1f").comp(),
    S::new("WithDotDPS", "Total DPS inc. DoT", ".1f").comp().flag("notAverage").cond(|v, o| differs_from_total(v, o, &["PoisonDPS", "IgniteDPS", "ImpaleDPS", "BleedDPS"])),
    S::new("BleedDPS", "Bleed DPS", ".1f").comp().warn(|v, _| dot_cap_warn(v, "Bleed DPS exceeds in game limit")),
    S::new("CorruptingBloodDPS", "Corrupting Blood DPS", ".1f").comp().warn(|v, _| dot_cap_warn(v, "Corrupting Blood DPS exceeds in game limit")),
    S::new("BleedDamage", "Total Damage per Bleed", ".1f").comp().flag("showAverage"),
    S::new("WithBleedDPS", "Total DPS inc. Bleed", ".1f").comp().flag("notAverage").cond(|v, o| differs_from_total(v, o, &["TotalDot", "PoisonDPS", "ImpaleDPS", "IgniteDPS"])),
    S::new("IgniteDPS", "Ignite DPS", ".1f").comp().warn(|v, _| dot_cap_warn(v, "Ignite DPS exceeds in game limit")),
    S::new("IgniteDamage", "Total Damage per Ignite", ".1f").comp().flag("showAverage"),
    S::new("BurningGroundDPS", "Burning Ground DPS", ".1f").comp().warn(|v, _| dot_cap_warn(v, "Burning Ground DPS exceeds in game limit")),
    S::new("WithIgniteDPS", "Total DPS inc. Ignite", ".1f").comp().flag("notAverage").cond(|v, o| differs_from_total(v, o, &["TotalDot", "PoisonDPS", "ImpaleDPS", "BleedDPS"])),
    S::new("PoisonDPS", "Poison DPS", ".1f").comp().warn(|v, _| dot_cap_warn(v, "Poison DPS exceeds in game limit")),
    S::new("CausticGroundDPS", "Caustic Ground DPS", ".1f").comp().warn(|v, _| dot_cap_warn(v, "Caustic Ground DPS exceeds in game limit")),
    S::new("PoisonDamage", "Total Damage per Poison", ".1f").comp().flag("showAverage"),
    S::new("WithPoisonDPS", "Total DPS inc. Poison", ".1f").comp().flag("notAverage").cond(|v, o| differs_from_total(v, o, &["TotalDot", "IgniteDPS", "ImpaleDPS", "BleedDPS"])),
    S::new("DecayDPS", "Decay DPS", ".1f").comp(),
    S::new("TotalDotDPS", "Total DoT DPS", ".1f")
        .comp()
        .cond(|v, o| {
            truthy(o, "showTotalDotDPS")
                || (ne(Some(v), num(o, "TotalDot"))
                    && ne(Some(v), num(o, "TotalPoisonDPS"))
                    && ne(Some(v), num(o, "CausticGroundDPS"))
                    && ne(Some(v), num(o, "TotalIgniteDPS").or_else(|| num(o, "IgniteDPS")))
                    && ne(Some(v), num(o, "BurningGroundDPS"))
                    && ne(Some(v), num(o, "BleedDPS"))
                    && ne(Some(v), num(o, "CorruptingBloodDPS")))
        })
        .warn(|v, _| dot_cap_warn(v, "DoT DPS exceeds in game limit")),
    S::new("ImpaleDPS", "Impale Damage", ".1f").comp().flag("showAverage"),
    S::new("WithImpaleDPS", "Damage inc. Impale", ".1f").comp().flag("showAverage").cond(|v, o| differs_from_total(v, o, &["TotalDot", "IgniteDPS", "PoisonDPS", "BleedDPS"])),
    S::new("ImpaleDPS", "Impale DPS", ".1f").comp().flag("notAverage"),
    S::new("WithImpaleDPS", "Total DPS inc. Impale", ".1f").comp().flag("notAverage").cond(|v, o| differs_from_total(v, o, &["TotalDot", "IgniteDPS", "PoisonDPS", "BleedDPS"])),
    S::new("CullingDPS", "Culling DPS", ".1f").comp().cond(|_, o| num0(o, "CullingDPS") > 0.0),
    S::new("ReservationDPS", "Reservation DPS", ".1f").comp().cond(|_, o| num0(o, "ReservationDPS") > 0.0),
    S::new("CombinedDPS", "Combined DPS", ".1f").comp().flag("notAverage").cond(|v, o| {
        ne(Some(v), Some(num0(o, "TotalDPS") + num0(o, "TotalDot")))
            && ne(Some(v), num(o, "WithImpaleDPS"))
            && (truthy(o, "showTotalDotDPS")
                || (ne(Some(v), num(o, "WithPoisonDPS")) && ne(Some(v), num(o, "WithIgniteDPS")) && ne(Some(v), num(o, "WithBleedDPS"))))
    }),
    S::new("CombinedAvg", "Combined Total Damage", ".1f").comp().flag("showAverage").cond(|v, o| {
        (ne(Some(v), num(o, "AverageDamage")) && num0(o, "TotalDot") == 0.0)
            && (ne(Some(v), num(o, "WithPoisonDPS")) || ne(Some(v), num(o, "WithIgniteDPS")) || ne(Some(v), num(o, "WithBleedDPS")))
    }),
    S::new("ExplodeChance", "Total Explode Chance", ".0f%%"),
    S::new("CombinedAvgToMonsterLife", "Enemy Life Equivalent", ".1f%%"),
    S::new("Cooldown", "Skill Cooldown", ".3fs").lower(),
    S::new("SealCooldown", "Seal Gain Frequency", ".2fs").lower(),
    S::new("SealMax", "Max Number of Seals", "d"),
    S::new("TimeMaxSeals", "Time to Gain Max Seals", ".2fs").lower(),
    S::new("AreaOfEffectRadiusMetres", "AoE Radius", ".1fm").breakdown("AreaOfEffectRadius").mods(&["AreaOfEffect"]),
    S::new("BrandAttachmentRangeMetre", "Attachment Range", ".1fm").flag("brand"),
    S::new("BrandTicks", "Activations per Brand", "d").flag("brand"),
    S::new("ManaCost", "Mana Cost", "d").color(ColorCode::Mana).comp().lower().cond(|_, o| truthy(o, "ManaHasCost")),
    S::new("ManaPercentCost", "Mana Cost", "d%%").color(ColorCode::Mana).comp().lower().cond(|_, o| truthy(o, "ManaPercentHasCost")),
    S::new("ManaPerSecondCost", "Mana Cost per second", ".2f").color(ColorCode::Mana).comp().lower().cond(|_, o| truthy(o, "ManaPerSecondHasCost")),
    S::new("ManaPercentPerSecondCost", "Mana Cost per second", ".2f%%").color(ColorCode::Mana).comp().lower().cond(|_, o| truthy(o, "ManaPercentPerSecondHasCost")),
    S::new("LifeCost", "Life Cost", "d").color(ColorCode::Life).comp().lower().cond(|_, o| truthy(o, "LifeHasCost")),
    S::new("LifePercentCost", "Life Cost", "d%%").color(ColorCode::Life).comp().lower().cond(|_, o| truthy(o, "LifePercentHasCost")),
    S::new("LifePerSecondCost", "Life Cost per second", ".2f").color(ColorCode::Life).comp().lower().cond(|_, o| truthy(o, "LifePerSecondHasCost")),
    S::new("LifePercentPerSecondCost", "Life Cost per second", ".2f%%").color(ColorCode::Life).comp().lower().cond(|_, o| truthy(o, "LifePercentPerSecondHasCost")),
    S::new("ESCost", "Energy Shield Cost", "d").color(ColorCode::Es).comp().lower().cond(|_, o| truthy(o, "ESHasCost")),
    S::new("ESPerSecondCost", "ES Cost per second", ".2f").color(ColorCode::Es).comp().lower().cond(|_, o| truthy(o, "ESPerSecondHasCost")),
    S::new("ESPercentPerSecondCost", "ES Cost per second", ".2f%%").color(ColorCode::Es).comp().lower().cond(|_, o| truthy(o, "ESPercentPerSecondHasCost")),
    S::new("WardCost", "Runic Ward Cost", "d").color(ColorCode::Ward).comp().lower().cond(|_, o| truthy(o, "WardHasCost")),
    S::new("WardPercentCost", "Runic Ward Cost", "d%%").color(ColorCode::Ward).comp().lower().cond(|_, o| truthy(o, "WardPercentHasCost")),
    S::new("WardPerSecondCost", "Runic Ward Cost / s", ".2f").color(ColorCode::Ward).comp().lower().cond(|_, o| truthy(o, "WardPerSecondHasCost")),
    S::new("RageCost", "Rage Cost", "d").color(ColorCode::Rage).comp().lower().cond(|_, o| truthy(o, "RageHasCost")),
    S::new("RagePerSecondCost", "Rage Cost per second", ".2f").color(ColorCode::Rage).comp().lower().cond(|_, o| truthy(o, "RagePerSecondHasCost")),
    S::new("SoulCost", "Soul Cost", "d").color(ColorCode::Rage).comp().lower().cond(|_, o| truthy(o, "SoulHasCost")),
    SEP,
    S::new("Str", "Strength", "d").color(ColorCode::Strength).breakdown("Str").mods(&[""]),
    S::new("ReqStr", "Strength Required", "d").color(ColorCode::Strength).lower().cond(|v, o| lt(num(o, "Str"), Some(v))).warn(|_, o| requirement_warn(o, "ReqStrItem", "Strength")),
    S::new("Dex", "Dexterity", "d").color(ColorCode::Dexterity).breakdown("Dex").mods(&[""]),
    S::new("ReqDex", "Dexterity Required", "d").color(ColorCode::Dexterity).lower().cond(|v, o| lt(num(o, "Dex"), Some(v))).warn(|_, o| requirement_warn(o, "ReqDexItem", "Dexterity")),
    S::new("Int", "Intelligence", "d").color(ColorCode::Intelligence).breakdown("Int").mods(&[""]),
    S::new("ReqInt", "Intelligence Required", "d").color(ColorCode::Intelligence).lower().cond(|v, o| lt(num(o, "Int"), Some(v))).warn(|_, o| requirement_warn(o, "ReqIntItem", "Intelligence")),
    SEP,
    S::new("Devotion", "Devotion", "d").color(ColorCode::Rare),
    S::new("Tribute", "Tribute", "d").color(ColorCode::Rare),
    SEP,
    S::new("TotalEHP", "Effective Hit Pool", ".0f").comp(),
    S::new("PvPTotalTakenHit", "PvP Hit Taken", ".1f").flag("isPvP").lower(),
    S::new("PhysicalMaximumHitTaken", "Phys Max Hit", ".0f").color(ColorCode::Phys).comp(),
    S::new("LightningMaximumHitTaken", "Elemental Max Hit", ".0f").color(ColorCode::Lightning).comp().cond(|_, o| !elemental_max_hits_differ(o)),
    S::new("FireMaximumHitTaken", "Fire Max Hit", ".0f").color(ColorCode::Fire).comp().cond(|_, o| elemental_max_hits_differ(o)),
    S::new("ColdMaximumHitTaken", "Cold Max Hit", ".0f").color(ColorCode::Cold).comp().cond(|_, o| elemental_max_hits_differ(o)),
    S::new("LightningMaximumHitTaken", "Lightning Max Hit", ".0f").color(ColorCode::Lightning).comp().cond(|_, o| elemental_max_hits_differ(o)),
    S::new("ChaosMaximumHitTaken", "Chaos Max Hit", ".0f").color(ColorCode::Chaos).comp(),
    SEP,
    S::new("MainHand", "MH Accuracy", "d").child("Accuracy").cond(|_, o| truthy(o, "PreciseTechnique")).warn(precise_technique_warn).warn_color(),
    S::new("OffHand", "OH Accuracy", "d").child("Accuracy").cond(|_, o| truthy(o, "PreciseTechnique")).warn(precise_technique_warn).warn_color(),
    SEP,
    S::new("Darkness", "Total Darkness", "d").color(ColorCode::Chaos),
    S::new("ReservedDarkness", "Reserved Darkness", "d").color(ColorCode::Chaos),
    SEP,
    S::new("Spirit", "Total Spirit", "d").color(ColorCode::Spirit).comp().ignored(DEFENCE_IGNORED).mods(&["Spirit"]),
    S::new("SpiritUnreserved", "Unreserved Spirit", "d").color(ColorCode::Spirit).cond(|v, o| lt(Some(v), num(o, "Spirit"))).comp().warn(|v, _| (v < 0.0).then(|| "Your unreserved Spirit is negative".into())).breakdown("SpiritReserved"),
    S::new("SpiritUnreservedPercent", "Unreserved Spirit", "d%%").color(ColorCode::Spirit).cond(|v, _| v < 100.0).breakdown("SpiritReserved"),
    SEP,
    S::new("Life", "Total Life", "d").color(ColorCode::Life).comp().mods(&["Life"]).ignored(DEFENCE_IGNORED),
    S::new("Spec:LifeInc", "%Inc Life", "d%%").color(ColorCode::Life).cond(|v, o| v > 0.0 && lt(Some(1.0), num(o, "Life"))),
    S::new("LifeUnreserved", "Unreserved Life", "d").color(ColorCode::Life).cond(|v, o| lt(Some(v), num(o, "Life"))).comp().warn(|v, _| (v <= 0.0).then(|| "Your unreserved Life is below 1".into())).breakdown("LifeReserved").mods(&[""]),
    S::new("LifeRecoverable", "Life Recoverable", "d").color(ColorCode::Life).cond(|v, o| lt(Some(v), num(o, "LifeUnreserved"))),
    S::new("LifeUnreservedPercent", "Unreserved Life", "d%%").color(ColorCode::Life).cond(|v, _| v < 100.0).breakdown("LifeReserved").mods(&[""]),
    S::new("LifeRegenRecovery", "Life Regen", ".1f").color(ColorCode::Life).cond(|_, o| regen_only(o, "LifeRecovery", "LifeRegenRecovery")).breakdown("LifeRegenRecovery"),
    S::new("LifeRegenRecovery", "Life Recovery", ".1f").color(ColorCode::Life).cond(|_, o| regen_with_recovery(o, "LifeRecovery", "LifeRegenRecovery")).breakdown("LifeRegenRecovery"),
    S::new("LifeLeechGainRate", "Life Leech/On Hit Rate", ".1f").color(ColorCode::Life).comp().breakdown("LifeLeechGain"),
    S::new("LifeLeechGainPerHit", "Life Leech/Gain per Hit", ".1f").color(ColorCode::Life).comp().breakdown("LifeLeechGain"),
    S::new("LifeLeechAmountTotal", "Life Leech Amount", ".1f").color(ColorCode::Life).comp().hide(),
    S::new("LifeLeechDuration", "Life Leech Duration", ".2fs").color(ColorCode::Life).hide().cond(|_, o| leech_active(o, "Life")),
    SEP,
    S::new("Mana", "Total Mana", "d").color(ColorCode::Mana).comp().mods(&["Mana"]).ignored(DEFENCE_IGNORED),
    S::new("Spec:ManaInc", "%Inc Mana from Tree", "d%%").color(ColorCode::Mana),
    S::new("ManaUnreserved", "Unreserved Mana", "d").color(ColorCode::Mana).cond(|v, o| lt(Some(v), num(o, "Mana"))).comp().warn(|v, _| (v < 0.0).then(|| "Your unreserved Mana is negative".into())).breakdown("ManaReserved"),
    S::new("ManaUnreservedPercent", "Unreserved Mana", "d%%").color(ColorCode::Mana).cond(|v, _| v < 100.0).breakdown("ManaReserved"),
    S::new("ManaRegenRecovery", "Mana Regen", ".1f").color(ColorCode::Mana).cond(|_, o| regen_only(o, "ManaRecovery", "ManaRegenRecovery")),
    S::new("ManaRegenRecovery", "Mana Recovery", ".1f").color(ColorCode::Mana).cond(|_, o| regen_with_recovery(o, "ManaRecovery", "ManaRegenRecovery")),
    S::new("ManaLeechGainRate", "Mana Leech/On Hit Rate", ".1f").color(ColorCode::Mana).comp().breakdown("ManaLeechGain"),
    S::new("ManaLeechGainPerHit", "Mana Leech/Gain per Hit", ".1f").color(ColorCode::Mana).comp().breakdown("ManaLeechGain"),
    S::new("ManaLeechAmountTotal", "Mana Leech Amount", ".1f").color(ColorCode::Mana).comp().hide(),
    S::new("ManaLeechDuration", "Mana Leech Duration", ".2fs").color(ColorCode::Mana).hide().cond(|_, o| leech_active(o, "Mana")),
    SEP,
    S::new("EnergyShield", "Energy Shield", "d").color(ColorCode::Es).comp().mods(&["EnergyShield", "Defences"]).ignored(DEFENCE_IGNORED),
    S::new("EnergyShieldRecoveryCap", "Recoverable ES", "d").color(ColorCode::Es).cond(|_, o| truthy(o, "CappingES")),
    S::new("Spec:EnergyShieldInc", "%Inc ES from Tree", "d%%").color(ColorCode::Es),
    S::new("EnergyShieldRegenRecovery", "ES Regen", ".1f").color(ColorCode::Es).cond(|_, o| regen_only(o, "EnergyShieldRecovery", "EnergyShieldRegenRecovery")),
    S::new("EnergyShieldRegenRecovery", "ES Recovery", ".1f").color(ColorCode::Es).cond(|_, o| regen_with_recovery(o, "EnergyShieldRecovery", "EnergyShieldRegenRecovery")),
    S::new("EnergyShieldLeechGainRate", "ES Leech/On Hit Rate", ".1f").color(ColorCode::Es).comp().breakdown("EnergyShieldLeechGain"),
    S::new("EnergyShieldLeechGainPerHit", "ES Leech/Gain per Hit", ".1f").color(ColorCode::Es).comp().breakdown("EnergyShieldLeechGain"),
    S::new("EnergyShieldLeechAmountTotal", "ES Leech Amount", ".1f").color(ColorCode::Es).comp().hide(),
    S::new("EnergyShieldLeechDuration", "ES Leech Duration", ".2fs").color(ColorCode::Es).hide().cond(|_, o| leech_active(o, "EnergyShield")),
    SEP,
    S::new("Ward", "Runic Ward", "d").color(ColorCode::Ward).comp(),
    S::new("WardRegenRecovery", "Runic Ward Regen", ".1f").color(ColorCode::Ward).cond(|_, o| regen_only(o, "WardRecovery", "WardRegenRecovery")),
    S::new("WardRegenRecovery", "Runic Ward Recovery", ".1f").color(ColorCode::Ward).cond(|_, o| regen_with_recovery(o, "WardRecovery", "WardRegenRecovery")),
    SEP,
    S::new("Rage", "Rage", "d").color(ColorCode::Rage).comp(),
    S::new("RageRegenRecovery", "Rage Regen", ".1f").color(ColorCode::Rage).comp(),
    SEP,
    S::new("TotalBuildDegen", "Total Degen", ".1f").lower(),
    S::new("TotalNetRegen", "Total Net Recovery", "+.1f"),
    S::new("NetLifeRegen", "Net Life Recovery", "+.1f").color(ColorCode::Life),
    S::new("NetManaRegen", "Net Mana Recovery", "+.1f").color(ColorCode::Mana),
    S::new("NetWardRegen", "Net Runic Ward Recovery", "+.1f").color(ColorCode::Ward),
    S::new("NetEnergyShieldRegen", "Net ES Recovery", "+.1f").color(ColorCode::Es),
    SEP,
    S::new("Evasion", "Evasion rating", "d").color(ColorCode::Evasion).comp().mods(&["Evasion", "ArmourAndEvasion", "Defences"]).ignored(DEFENCE_IGNORED),
    S::new("Spec:EvasionInc", "%Inc Evasion from Tree", "d%%").color(ColorCode::Evasion),
    S::new("EvadeChance", "Evade Chance", "d%%").color(ColorCode::Evasion).cond(|v, o| v > 0.0 && truthy(o, "noSplitEvade")),
    S::new("MeleeEvadeChance", "Melee Evade Chance", "d%%").color(ColorCode::Evasion).cond(|v, o| v > 0.0 && truthy(o, "splitEvade")),
    S::new("ProjectileEvadeChance", "Projectile Evade Chance", "d%%").color(ColorCode::Evasion).cond(|v, o| v > 0.0 && truthy(o, "splitEvade")),
    S::new("SpellEvadeChance", "Spell Evade Chance", "d%%").color(ColorCode::Evasion).cond(|v, o| v > 0.0 && truthy(o, "splitEvade")),
    S::new("SpellProjectileEvadeChance", "Spell Proj. Evade Chance", "d%%").color(ColorCode::Evasion).cond(|v, o| v > 0.0 && truthy(o, "splitEvade")),
    S::new("DeflectionRating", "Deflection Rating", "d").color(ColorCode::Evasion).comp().mods(&["EvasionGainAsDeflection", "ArmourGainAsDeflection", "DeflectionRating"]).breakdown(""),
    S::new("DeflectChance", "Deflect Chance", "d%%").color(ColorCode::Evasion).comp(),
    SEP,
    S::new("Armour", "Armour", "d").comp().mods(&["Armour", "ArmourAndEvasion", "Defences", "ArmourDefense"]).ignored(DEFENCE_IGNORED),
    S::new("Spec:ArmourInc", "%Inc Armour from Tree", "d%%"),
    S::new("PhysicalDamageReduction", "Phys. Damage Reduction", "d%%").cond(always),
    SEP,
    S::new("EffectiveBlockChance", "Block Chance", ".3f%%").over_cap("BlockChanceOverCap").breakdown("BlockChance"),
    S::new("EffectiveSpellBlockChance", "Spell Block Chance", ".3f%%").over_cap("SpellBlockChanceOverCap").breakdown("SpellBlockChance"),
    S::new("AttackDodgeChance", "Attack Dodge Chance", "d%%").over_cap("AttackDodgeChanceOverCap"),
    S::new("SpellDodgeChance", "Spell Dodge Chance", "d%%").over_cap("SpellDodgeChanceOverCap"),
    S::new("EffectiveSpellSuppressionChance", "Spell Suppression Chance", ".2f%%").over_cap("SpellSuppressionChanceOverCap").breakdown("").mods(&["SpellSuppressionChance"]),
    SEP,
    S::new("FireResist", "Fire Resistance", "d%%").color(ColorCode::Fire).cond(always).over_cap("FireResistOverCap"),
    S::new("FireResistOverCap", "Fire Res. Over Max", "d%%").hide(),
    S::new("ColdResist", "Cold Resistance", "d%%").color(ColorCode::Cold).cond(always).over_cap("ColdResistOverCap"),
    S::new("ColdResistOverCap", "Cold Res. Over Max", "d%%").hide(),
    S::new("LightningResist", "Lightning Resistance", "d%%").color(ColorCode::Lightning).cond(always).over_cap("LightningResistOverCap"),
    S::new("LightningResistOverCap", "Lightning Res. Over Max", "d%%").hide(),
    S::new("ChaosResist", "Chaos Resistance", "d%%").color(ColorCode::Chaos).cond(|_, o| !truthy(o, "ChaosInoculation")).over_cap("ChaosResistOverCap"),
    S::new("ChaosResistOverCap", "Chaos Res. Over Max", "d%%").hide(),
    DisplayStat {
        label: Some("Chaos Resistance"),
        val: Some("Immune"),
        label_stat: Some("ChaosResist"),
        color: Some(ColorCode::Chaos),
        cond: Some(|_, o| truthy(o, "ChaosInoculation")),
        ..SEP
    },
    SEP,
    S::new("EffectiveMovementSpeedMod", "Movement Speed Modifier", "+.1f%%").is_mod().cond(always),
    S::new("MovementSpeedWhileUsingSkill", "Skill Movement Speed", "+.1f%%").is_mod().cond(always),
    SEP,
    S::new("PresenceRadiusMetres", "Presence Radius", ".1fm").comp(),
    SEP,
    S::new("FullDPS", "Full DPS", ".1f").color(ColorCode::Currency).comp(),
    S::new("FullDotDPS", "Full Dot DPS", ".1f").color(ColorCode::Currency).comp().cond(|v, _| v >= DOT_DPS_CAP).warn(|_, _| Some("Full Dot DPS exceeds in game limit".into())),
    SEP,
    S::new("SkillDPS", "Skill DPS", "").cond(always),
];

pub static MINION_DISPLAY_STATS: &[DisplayStat] = &[
    S::new("AverageDamage", "Average Damage", ".1f").comp(),
    S::new("Speed", "Attack/Cast Rate", ".2f").comp().cond(|v, o| v > 0.0 && untriggered(o)),
    S::new("HitSpeed", "Hit Rate", ".2f"),
    S::new("Speed", "Effective Trigger Rate", ".2f").comp().cond(|_, o| !untriggered(o)),
    S::new("TotalDPS", "Hit DPS", ".1f").comp(),
    S::new("TotalDot", "DoT DPS", ".1f").comp(),
    S::new("WithDotDPS", "Total DPS inc. DoT", ".1f").comp().cond(|v, o| differs_from_total(v, o, &["PoisonDPS", "IgniteDPS", "ImpaleDPS", "BleedDPS"])),
    S::new("BleedDPS", "Bleed DPS", ".1f").comp().warn(|v, _| dot_cap_warn(v, "Minion Bleed DPS exceeds in game limit")),
    S::new("WithBleedDPS", "Total DPS inc. Bleed", ".1f").comp().cond(|v, o| differs_from_total(v, o, &["TotalDot", "PoisonDPS", "ImpaleDPS", "IgniteDPS"])),
    S::new("IgniteDPS", "Ignite DPS", ".1f").comp().warn(|v, _| dot_cap_warn(v, "Minion Ignite DPS exceeds in game limit")),
    S::new("WithIgniteDPS", "Total DPS inc. Ignite", ".1f").comp().cond(|v, o| differs_from_total(v, o, &["TotalDot", "PoisonDPS", "ImpaleDPS", "BleedDPS"])),
    S::new("PoisonDPS", "Poison DPS", ".1f").comp().warn(|v, _| dot_cap_warn(v, "Minion Poison dps exceeds in game limit")),
    S::new("PoisonDamage", "Total Damage per Poison", ".1f").comp(),
    S::new("WithPoisonDPS", "Total DPS inc. Poison", ".1f").comp().cond(|v, o| differs_from_total(v, o, &["TotalDot", "IgniteDPS", "ImpaleDPS", "BleedDPS"])),
    S::new("DecayDPS", "Decay DPS", ".1f").comp(),
    S::new("TotalDotDPS", "Total DoT DPS", ".1f")
        .comp()
        .cond(|v, o| {
            ne(Some(v), num(o, "TotalDot"))
                && ne(Some(v), num(o, "ImpaleDPS"))
                && ne(Some(v), num(o, "TotalPoisonDPS"))
                && ne(Some(v), num(o, "TotalIgniteDPS").or_else(|| num(o, "IgniteDPS")))
                && ne(Some(v), num(o, "BleedDPS"))
        })
        .warn(|v, _| dot_cap_warn(v, "Minion DoT DPS exceeds in game limit")),
    S::new("ImpaleDPS", "Impale DPS", ".1f").comp().flag("impale"),
    S::new("WithImpaleDPS", "Total DPS inc. Impale", ".1f").comp().flag("impale").cond(|v, o| differs_from_total(v, o, &["TotalDot", "IgniteDPS", "PoisonDPS", "BleedDPS"])),
    S::new("CullingDPS", "Culling DPS", ".1f").comp().cond(|_, o| num0(o, "CullingDPS") > 0.0),
    S::new("ReservationDPS", "Reservation DPS", ".1f").comp().cond(|_, o| num0(o, "ReservationDPS") > 0.0),
    S::new("CombinedDPS", "Combined DPS", ".1f").comp().cond(|v, o| {
        ne(Some(v), Some(num0(o, "TotalDPS") + num0(o, "TotalDot")))
            && ne(Some(v), num(o, "WithImpaleDPS"))
            && ne(Some(v), num(o, "WithPoisonDPS"))
            && ne(Some(v), num(o, "WithIgniteDPS"))
            && ne(Some(v), num(o, "WithBleedDPS"))
    }),
    S::new("Cooldown", "Skill Cooldown", ".3fs").lower(),
    S::new("Life", "Total Life", ".1f").color(ColorCode::Life).comp().mods(&["Life"]).ignored(DEFENCE_IGNORED),
    S::new("LifeRegenRecovery", "Life Recovery", ".1f").color(ColorCode::Life),
    S::new("LifeLeechGainRate", "Life Leech/On Hit Rate", ".1f").color(ColorCode::Life).comp(),
    S::new("EnergyShield", "Energy Shield", "d").color(ColorCode::Es).comp().mods(&["EnergyShield", "Defences"]).ignored(DEFENCE_IGNORED),
    S::new("EnergyShieldRegenRecovery", "ES Recovery", ".1f").color(ColorCode::Es),
    S::new("EnergyShieldLeechGainRate", "ES Leech/On Hit Rate", ".1f").color(ColorCode::Es).comp(),
];

/// Stats saved to the build file for third-party tools when not already shown.
pub static EXTRA_SAVE_STATS: &[&str] = &[
    "PowerCharges",
    "PowerChargesMax",
    "FrenzyCharges",
    "FrenzyChargesMax",
    "EnduranceCharges",
    "EnduranceChargesMax",
    "ActiveTotemLimit",
    "ActiveMinionLimit",
];

fn always(_: f64, _: &Table) -> bool {
    true
}

/// `(o.TriggerTime or 0) == 0`.
fn untriggered(o: &Table) -> bool {
    num0(o, "TriggerTime") == 0.0
}

/// `v ~= o.TotalDPS` and every listed `o[k] or 0` is zero.
fn differs_from_total(v: f64, o: &Table, zero: &[&str]) -> bool {
    ne(Some(v), num(o, "TotalDPS")) && zero.iter().all(|k| num0(o, k) == 0.0)
}

fn dot_cap_warn(v: f64, msg: &str) -> Option<String> {
    (v >= DOT_DPS_CAP).then(|| msg.to_string())
}

/// `o.<Pool>Recovery <= 0 and o.<Pool>RegenRecovery ~= 0`.
fn regen_only(o: &Table, recovery: &str, regen: &str) -> bool {
    le(num(o, recovery), Some(0.0)) && ne(num(o, regen), Some(0.0))
}

/// `o.<Pool>Recovery > 0 and o.<Pool>RegenRecovery ~= 0`.
fn regen_with_recovery(o: &Table, recovery: &str, regen: &str) -> bool {
    lt(Some(0.0), num(o, recovery)) && ne(num(o, regen), Some(0.0))
}

/// `(o.<Res>LeechRateTotal or 0) > 0 or (o.<Res>LeechAmountPerHit or 0) > 0`.
fn leech_active(o: &Table, res: &str) -> bool {
    num0(o, &format!("{res}LeechRateTotal")) > 0.0 || num0(o, &format!("{res}LeechAmountPerHit")) > 0.0
}

fn requirement_warn(o: &Table, item_key: &str, attribute: &str) -> Option<String> {
    let req = o.get(item_key).and_then(Value::as_table);
    let field = |table: &str, key: &str| {
        let inner = req?.get(table)?.as_table()?;
        inner.get(key)?.as_str().map(str::to_string)
    };
    let what = match req.and_then(|r| r.get("source")).and_then(Value::as_str) {
        Some("Item") => field("sourceItem", "name"),
        Some("Gem") => field("sourceGem", "nameSpec"),
        Some("Support Gems") => Some(format!("your total {attribute} support gems.")),
        _ => None,
    };
    Some(format!("You do not meet the {attribute} requirement of {}", what.unwrap_or_default()))
}

fn elemental_max_hits_differ(o: &Table) -> bool {
    let lightning = num(o, "LightningMaximumHitTaken");
    lightning != num(o, "ColdMaximumHitTaken") || lightning != num(o, "FireMaximumHitTaken")
}

fn precise_technique_warn(v: f64, o: &Table) -> Option<String> {
    lt(Some(v), num(o, "Life")).then(|| "You do not have enough Accuracy for Precise Technique".into())
}
