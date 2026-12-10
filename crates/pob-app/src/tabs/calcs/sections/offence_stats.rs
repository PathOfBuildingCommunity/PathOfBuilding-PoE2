//! `Modules/CalcSections.lua`: Speed, crits, impale, skill type stats and accuracy.

use super::*;

pub(super) const SPEED: Section = sec(1, "Speed", 1, colour::OFFENCE, &[
    sub("Attack/Cast Rate", &[
        row("MH Inc. Att. Speed", &[
            c("{0:mod:1}%", &[m("Speed").inc().cfg("weapon1")]),
        ]).flag("weapon1Attack").not_flag("triggered").bg(colour::MAINHANDBG),
        row("MH More Att. Speed", &[
            c("{0:mod:1}%", &[m("Speed").more().cfg("weapon1")]),
        ]).flag("weapon1Attack").not_flag("triggered").bg(colour::MAINHANDBG),
        row("MH Att. per second", &[
            c("{2:output:MainHand.Speed}", &[bd("MainHand.Speed")]),
        ]).flag("weapon1Attack").not_flag("triggered").bg(colour::MAINHANDBG),
        row("OH Inc. Att. Speed", &[
            c("{0:mod:1}%", &[m("Speed").inc().cfg("weapon2")]),
        ]).flag("weapon2Attack").not_flag("triggered").bg(colour::OFFHANDBG),
        row("OH More Att. Speed", &[
            c("{0:mod:1}%", &[m("Speed").more().cfg("weapon2")]),
        ]).flag("weapon2Attack").not_flag("triggered").bg(colour::OFFHANDBG),
        row("OH Att. per second", &[
            c("{2:output:OffHand.Speed}", &[bd("OffHand.Speed")]),
        ]).flag("weapon2Attack").not_flag("triggered").bg(colour::OFFHANDBG),
        row("Firing Rate", &[c("{2:output:FiringRate}", &[bd("FiringRate")])]).not_flag("triggered").have("FiringRate"),
        row("Total Firing Time", &[c("{2:output:TotalFiringTime}s", &[bd("TotalFiringTime")])]).not_flag("triggered").have("TotalFiringTime"),
        row("Inc. Reload Speed", &[c("{0:mod:1}%", &[m("ReloadSpeed").inc().cfg("skill")])]).not_flag("triggered").have("ReloadTime"),
        row("More Reload Speed", &[c("{0:mod:1}%", &[m("ReloadSpeed").more().cfg("skill")])]).not_flag("triggered").have("ReloadTime"),
        row("Reload Time", &[c("{2:output:ReloadTime}s", &[bd("ReloadTime")])]).not_flag("triggered").have("ReloadTime"),
        row("Eff. Reload Time", &[c("{2:output:EffectiveReloadTime}", &[bd("EffectiveReloadTime")])]).have("ChanceToReloadInstantly"),
        row("Attacks per second", &[c("{2:output:Speed}", &[bd("Speed")])]).flag("bothWeaponAttack").not_flag("triggered"),
        row("Attack time", &[c("{2:output:Time}s", &[bd("MainHand.Time")])]).flag("attack").not_flag("triggered"),
        row("Inc. Cast Speed", &[c("{0:mod:1}%", &[m("Speed").inc().cfg("skill")])]).flag("spell").not_flag("triggered"),
        row("More Cast Speed", &[c("{0:mod:1}%", &[m("Speed").more().cfg("skill")])]).flag("spell").not_flag("triggered"),
        row("Casts per second", &[c("{2:output:Speed}", &[bd("Speed")])]).flag("spell").not_flag("triggered"),
        row("Trigger Rate Cap", &[
            c("{2:output:TriggerRateCap}", &[bd("TriggerRateCap"), m("CooldownRecovery").inc().cfg("skill")]),
        ]).flag("triggered").have("TriggerRateCap"),
        row("Maximum Energy", &[c("{0:output:MaxEnergy}", &[bd("MaxEnergy")])]).have("MaxEnergy"),
        row("Energy per second", &[c("{2:output:EnergyPerSecond}", &[bd("EnergyPerSecond")])]).have("EnergyPerSecond"),
        row("Eff. Source Rate", &[c("{2:output:EffectiveSourceRate}", &[bd("EffectiveSourceRate")])]).flag("triggered").have("EffectiveSourceRate"),
        row("Skill Trigger Rate", &[c("{2:output:SkillTriggerRate}", &[bd("SkillTriggerRate")])]).flag("triggered"),
        row("Avg. Overlapping", &[c("{2:output:TriggerOverlaps}", &[bd("TriggerOverlaps")])]).flag("triggered").have("TriggerOverlaps"),
        row("Cast time", &[c("{2:output:Time}s", &[])]).flag("spell").not_flag("triggered"),
        row("Channel time", &[c("{2:output:ChannelTime}s", &[bd("ChannelTime")])]).flag("channelRelease").have("ChannelTime"),
        row("Hit Rate", &[c("{2:output:HitSpeed}", &[bd("HitSpeed")])]).have("HitSpeed"),
    ]).extra("{2:output:Speed}/s"),
]);

pub(super) const CRIT: Section = sec(1, "Crit", 1, colour::OFFENCE, &[
    sub("Crits", &[
        row("Inc. Crit Chance", &[
            c("{0:mod:1,2}%", &[
                m("CritChance").label("Player modifiers").inc().cfg("skill"),
                m("SelfCritChance").label("Enemy modifiers").inc().enemy(),
            ]),
        ]).not_flag("attack"),
        row("Crit Chance", &[
            c("{2:output:CritChance}%", &[
                bd("CritChance"),
                ml(&["CritChance", "SpellSkillsCannotDealCriticalStrikesExceptOnFinalRepeat", "SpellSkillsAlwaysDealCriticalStrikesOnFinalRepeat", "InevitableCriticalHits"]).label("Player modifiers").cfg("skill"),
                m("SelfCritChance").label("Enemy modifiers").enemy(),
            ]),
        ]).not_flag("attack"),
        row("Crit Multiplier", &[
            c("x {2:output:CritMultiplier}", &[
                bd("CritMultiplier"),
                m("CritMultiplier").label("Player modifiers").cfg("skill"),
                m("SelfCritMultiplier").label("Enemy modifiers").enemy(),
            ]),
        ]).not_flag("attack"),
        row("Crit Effect Mod", &[c("x {3:output:CritEffect}", &[bd("CritEffect")])]).not_flag("attack"),
        row("MH Inc. Crit Chance", &[
            c("{0:mod:1,2}%", &[
                m("CritChance").label("Player modifiers").inc().cfg("weapon1"),
                m("SelfCritChance").label("Enemy modifiers").inc().enemy(),
            ]),
        ]).flag("weapon1Attack").bg(colour::MAINHANDBG),
        row("MH Crit Chance", &[
            c("{2:output:MainHand.CritChance}%", &[
                bd("MainHand.CritChance"),
                ml(&["CritChance", "WeaponBaseCritChance", "MainHandCritIsEqualToParent", "MainHandCritIsEqualToPartyMember", "AttackCritIsEqualToParentMainHand", "InevitableCriticalHits"]).label("Player modifiers").cfg("weapon1"),
                m("SelfCritChance").label("Enemy modifiers").enemy(),
            ]),
        ]).flag("weapon1Attack").bg(colour::MAINHANDBG),
        row("MH Crit Bifurcates", &[
            c("x {2:output:MainHand.CritBifurcates}", &[bd("MainHand.CritBifurcates"), m("BifurcateCrit").label("Player modifiers").cfg("weapon1")]),
        ]).flag("weapon1Attack").have("MainHand.CritBifurcates").bg(colour::MAINHANDBG),
        row("MH Crit Multiplier", &[
            c("x {2:output:MainHand.CritMultiplier}", &[
                bd("MainHand.CritMultiplier"),
                m("CritMultiplier").label("Player modifiers").cfg("weapon1"),
                m("SelfCritMultiplier").label("Enemy modifiers").enemy(),
            ]),
        ]).flag("weapon1Attack").bg(colour::MAINHANDBG),
        row("MH Crit Effect Mod", &[
            c("x {3:output:MainHand.CritEffect}", &[bd("MainHand.CritEffect")]),
        ]).flag("weapon1Attack").bg(colour::MAINHANDBG),
        row("OH Inc. Crit Chance", &[
            c("{0:mod:1,2}%", &[
                m("CritChance").label("Player modifiers").inc().cfg("weapon2"),
                m("SelfCritChance").label("Enemy modifiers").inc().enemy(),
            ]),
        ]).flag("weapon2Attack").bg(colour::OFFHANDBG),
        row("OH Crit Chance", &[
            c("{2:output:OffHand.CritChance}%", &[
                bd("OffHand.CritChance"),
                ml(&["CritChance", "WeaponBaseCritChance", "AttackCritIsEqualToParentMainHand", "InevitableCriticalHits"]).label("Player modifiers").cfg("weapon2"),
                m("SelfCritChance").label("Enemy modifiers").enemy(),
            ]),
        ]).flag("weapon2Attack").bg(colour::OFFHANDBG),
        row("OH Crit Bifurcates", &[
            c("x {2:output:OffHand.CritBifurcates}", &[bd("OffHand.CritBifurcates"), m("BifurcateCrit").label("Player modifiers").cfg("weapon2")]),
        ]).flag("weapon2Attack").have("OffHand.CritBifurcates").bg(colour::OFFHANDBG),
        row("OH Crit Multiplier", &[
            c("x {2:output:OffHand.CritMultiplier}", &[
                bd("OffHand.CritMultiplier"),
                m("CritMultiplier").label("Player modifiers").cfg("weapon2"),
                m("SelfCritMultiplier").label("Enemy modifiers").enemy(),
            ]),
        ]).flag("weapon2Attack").bg(colour::OFFHANDBG),
        row("OH Crit Effect Mod", &[c("x {3:output:OffHand.CritEffect}", &[bd("OffHand.CritEffect")])]).flag("weapon2Attack").bg(colour::OFFHANDBG),
    ]).extra("{2:output:CritChance}% x{2:output:CritMultiplier}").flag("hit"),
]);

pub(super) const IMPALE: Section = sec(1, "Impale", 1, colour::OFFENCE, &[
    sub("Impale", &[
        row("Max Impale Stacks", &[c("{1:output:ImpaleStacksMax}", &[ml(&["ImpaleStacksMax", "ImpaleAdditionalDurationChance"])])]),
        row("Stacks on Enemy", &[c("{1:output:ImpaleStacks}", &[])]),
        row("Impale Chance", &[
            c("{0:output:ImpaleChance}%", &[m("ImpaleChance").base().cfg("skill").flag("impale")]),
        ]).flag("spell").have("ImpaleChance").bg(colour::MAINHANDBG),
        row("Crit Impale Chance", &[
            c("{0:output:ImpaleChanceOnCrit}%", &[m("ImpaleChanceOnCrit").base().cfg("skill").flag("impale")]),
        ]).flag("spell").have("ImpaleChanceOnCrit").bg(colour::MAINHANDBG),
        row("Stored Damage", &[
            c("{1:output:ImpaleStoredDamage}%", &[bd("ImpaleStoredDamage"), m("ImpaleEffect").cfg("skill").flag("spell")]),
        ]).flag("spell").have("ImpaleStoredDamage").bg(colour::MAINHANDBG),
        row("Damage Mod.", &[c("{3:output:ImpaleModifier}", &[bd("ImpaleModifier")])]).flag("spell").have("ImpaleModifier").bg(colour::MAINHANDBG),
        row("MH Impale Chance", &[
            c("{0:output:MainHand.ImpaleChance}%", &[m("ImpaleChance").base().cfg("weapon1").flag("weapon1Attack")]),
        ]).flag("weapon1Attack").have("MainHand.ImpaleChance").bg(colour::MAINHANDBG),
        row("MH Stored Damage", &[
            c("{1:output:MainHand.ImpaleStoredDamage}%", &[
                bd("MainHand.ImpaleStoredDamage"),
                m("ImpaleEffect").cfg("weapon1").flag("weapon1Attack"),
            ]),
        ]).flag("weapon1Attack").have("MainHand.ImpaleStoredDamage").bg(colour::MAINHANDBG),
        row("MH DMG Mod.", &[
            c("{3:output:MainHand.ImpaleModifier}", &[bd("MainHand.ImpaleModifier")]),
        ]).flag("weapon1Attack").have("MainHand.ImpaleModifier").bg(colour::MAINHANDBG),
        row("OH Impale Chance", &[
            c("{0:output:OffHand.ImpaleChance}%", &[m("ImpaleChance").base().cfg("weapon2").flag("weapon2Attack")]),
        ]).flag("weapon2Attack").have("OffHand.ImpaleChance").bg(colour::OFFHANDBG),
        row("OH Stored Damage", &[
            c("{1:output:OffHand.ImpaleStoredDamage}%", &[bd("OffHand.ImpaleStoredDamage"), m("ImpaleEffect").cfg("weapon2").flag("weapon2Attack")]),
        ]).flag("weapon2Attack").have("OffHand.ImpaleStoredDamage").bg(colour::OFFHANDBG),
        row("OH DMG Mod.", &[
            c("{3:output:OffHand.ImpaleModifier}", &[bd("OffHand.ImpaleModifier")]),
        ]).flag("weapon2Attack").have("OffHand.ImpaleModifier").bg(colour::OFFHANDBG),
        row("Impale DPS", &[c("{1:output:ImpaleDPS}", &[bd("ImpaleDPS")])]).flag("notAverage"),
        row("Impale Damage", &[c("{1:output:ImpaleDPS}", &[bd("ImpaleDPS")])]).flag("showAverage"),
    ]).extra("{0:output:ImpaleChance}%").flag("impale"),
]);

pub(super) const SKILL_TYPE_STATS: Section = sec(1, "SkillTypeStats", 1, colour::OFFENCE, &[
    sub("Skill type-specific Stats", &[
        row("Gem Level", &[
            c("{0:output:GemLevel}", &[
                bd("GemLevel"),
                ml(&["GemLevel"]).cfg("skill"),
                ml(&["GemSupportLevel"]).cfg("skill").not_skill_data("inheritsGemLevel"),
                ml(&["GemGlobalLevel"]).cfg("skill").not_skill_data("inheritsGemLevel"),
                ml(&["GemCorruptionLevel"]).cfg("skill").not_skill_data("inheritsGemLevel"),
            ]),
        ]).not_flag("thorns").have("GemHasLevel"),
        row("Gem Quality", &[
            c("{0:output:GemQuality}%", &[
                bd("GemQuality"),
                ml(&["GemQuality"]).cfg("skill"),
                ml(&["GemSupportQuality"]).cfg("skill"),
                ml(&["GemGlobalQuality"]).cfg("skill"),
            ]),
        ]).not_flag("thorns").have("GemQuality"),
        row("Spirit Cost", &[
            c("{0:output:SpiritCost}", &[bd("SpiritCost"), ml(&["SpiritCost", "Cost", "SpiritCostNoMult"]).cfg("skill")]),
        ]).have("SpiritHasCost").color("^xF5D076"),
        row("Spirit % Cost", &[
            c("{0:output:SpiritPercentCost}", &[bd("SpiritPercentCost"), ml(&["SpiritCost", "Cost", "SpiritCostNoMult"]).cfg("skill")]),
        ]).have("SpiritPercentHasCost").color("^xF5D076"),
        row("Mana Cost", &[
            c("{0:output:ManaCost}", &[bd("ManaCost"), ml(&["ManaCost", "Cost", "ManaCostNoMult"]).cfg("skill")]),
        ]).have("ManaHasCost").color("^x7070FF"),
        row("Mana % Cost", &[
            c("{0:output:ManaPercentCost}", &[bd("ManaPercentCost"), ml(&["ManaCost", "Cost", "ManaCostNoMult"]).cfg("skill")]),
        ]).have("ManaPercentHasCost").color("^x7070FF"),
        row("Mana per second", &[
            c("{2:output:ManaPerSecondCost}", &[bd("ManaPerSecondCost"), ml(&["ManaCost", "Cost", "ManaCostNoMult"]).cfg("skill")]),
        ]).have("ManaPerSecondHasCost").color("^x7070FF"),
        row("Mana % per second", &[
            c("{2:output:ManaPercentPerSecondCost}", &[bd("ManaPercentPerSecondCost"), ml(&["ManaCost", "Cost", "ManaCostNoMult"]).cfg("skill")]),
        ]).have("ManaPercentPerSecondHasCost").color("^x7070FF"),
        row("Life Cost", &[
            c("{0:output:LifeCost}", &[bd("LifeCost"), ml(&["LifeCost", "Cost", "LifeCostNoMult"]).cfg("skill")]),
        ]).have("LifeHasCost").color("^xE05030"),
        row("Life % Cost", &[
            c("{0:output:LifePercentCost}", &[bd("LifePercentCost"), ml(&["LifeCost", "Cost", "LifeCostNoMult"]).cfg("skill")]),
        ]).have("LifePercentHasCost").color("^xE05030"),
        row("Life per second", &[
            c("{2:output:LifePerSecondCost}", &[bd("LifePerSecondCost"), ml(&["LifeCost", "Cost", "LifeCostNoMult"]).cfg("skill")]),
        ]).have("LifePerSecondHasCost").color("^xE05030"),
        row("Life % per second", &[
            c("{2:output:LifePercentPerSecondCost}", &[bd("LifePercentPerSecondCost"), ml(&["LifeCost", "Cost", "LifeCostNoMult"]).cfg("skill")]),
        ]).have("LifePercentPerSecondHasCost").color("^xE05030"),
        row("ES Cost", &[
            c("{0:output:ESCost}", &[bd("ESCost"), ml(&["ESCost", "Cost", "ESCostNoMult"]).cfg("skill")]),
        ]).have("ESHasCost").color("^x88FFFF"),
        row("ES per second", &[
            c("{2:output:ESPerSecondCost}", &[bd("ESPerSecondCost"), ml(&["ESCost", "Cost", "ESCostNoMult"]).cfg("skill")]),
        ]).have("ESPerSecondHasCost").color("^x88FFFF"),
        row("ES % per second", &[
            c("{2:output:ESPercentPerSecondCost}", &[bd("ESPercentPerSecondCost"), ml(&["ESCost", "Cost", "ESCostNoMult"]).cfg("skill")]),
        ]).have("ESPercentPerSecondHasCost").color("^x88FFFF"),
        row("Runic Ward Cost", &[
            c("{0:output:WardCost}", &[bd("WardCost"), ml(&["WardCost", "Cost", "WardCostNoMult"]).cfg("skill")]),
        ]).have("WardHasCost").color("^xFFFF77"),
        row("Runic Ward % Cost", &[
            c("{0:output:WardPercentCost}", &[bd("WardPercentCost"), ml(&["WardCost", "Cost", "WardCostNoMult"]).cfg("skill")]),
        ]).have("WardPercentHasCost").color("^xFFFF77"),
        row("Runic Ward / s", &[
            c("{2:output:WardPerSecondCost}", &[bd("WardPerSecondCost"), ml(&["WardCost", "Cost", "WardCostNoMult"]).cfg("skill")]),
        ]).have("WardPerSecondHasCost").color("^xFFFF77"),
        row("Rage Cost", &[
            c("{0:output:RageCost}", &[bd("RageCost"), ml(&["RageCost", "Cost", "RageNoMult"]).cfg("skill")]),
        ]).have("RageHasCost").color("^xFF9922"),
        row("Rage per second", &[
            c("{2:output:RagePerSecondCost}", &[bd("RagePerSecondCost"), ml(&["RageCost", "Cost", "RageNoMult"]).cfg("skill")]),
        ]).have("RagePerSecondHasCost").color("^xFF9922"),
        row("Armour Break / hit", &[c("{0:output:ArmourBreakPerHit}", &[m("ArmourBreakPerHit").base()])]).have("ArmourBreakPerHit"),
        row("Soul Cost", &[c("{0:output:SoulCost}", &[bd("SoulCost"), ml(&["SoulCost"]).cfg("skill")])]).have("SoulHasCost").color("^xFF9922"),
        row("Active Minion Limit", &[
            c("{0:output:ActiveMinionLimit}", &[bd("ActiveMinionLimit"), ml(&["ActiveMinionLimit"]).cfg("skill")]),
        ]).have("ActiveMinionLimit"),
        row("Minion Revival Time", &[
            c("{2:output:MinionRevivalSpeed}s", &[bd("MinionRevivalSpeed"), ml(&["MinionRevivalSpeed"])]),
        ]).have("MinionRevivalSpeed"),
        row("Quantity Multiplier", &[
            c("{0:output:QuantityMultiplier}", &[bd("QuantityMultiplier"), ml(&["QuantityMultiplier"]).cfg("skill")]),
        ]).have("QuantityMultiplier"),
        row("Skill Cooldown", &[
            c("{3:output:EffectiveCooldown}s", &[
                bd("Cooldown"),
                bd("EffectiveCooldown"),
                ml(&["CooldownRecovery", "CooldownRecoveryFromTemporalis", "CooldownChanceNotConsume"]).cfg("skill"),
            ]),
        ]).have("Cooldown"),
        row("Stored Uses", &[c("{output:StoredUses}", &[bd("StoredUses"), m("AdditionalCooldownUses").cfg("skill")])]).have("StoredUses"),
        row("Duration Mod", &[
            c("x {4:output:DurationMod}", &[
                bd("DurationMod"),
                bd("SecondaryDurationMod"),
                bd("TertiaryDurationMod"),
                ml(&["Duration", "PrimaryDuration", "SecondaryDuration", "TertiaryDuration", "DamagingAilmentDuration"]).cfg("skill"),
            ]),
        ]).flag("duration"),
        row("Skill Duration", &[c("{3:output:Duration}s", &[bd("Duration")])]).flag("duration").have("Duration"),
        row("Secondary Duration", &[c("{3:output:DurationSecondary}s", &[bd("DurationSecondary")])]).flag("duration").have("DurationSecondary"),
        row("Tertiary Duration", &[c("{3:output:DurationTertiary}s", &[bd("DurationTertiary")])]).flag("duration").have("DurationTertiary"),
        row("Perfect Timing", &[c("{3:output:PerfectTiming}s", &[bd("PerfectTiming"), m("PerfectTiming").cfg("skill")])]).have("PerfectTiming"),
        row("Aura Duration", &[c("{3:output:AuraDuration}s", &[bd("AuraDuration")])]).have("AuraDuration"),
        row("Reserve Duration", &[c("{3:output:ReserveDuration}s", &[bd("ReserveDuration")])]).have("ReserveDuration"),
        row("Soul Gain Prevent.", &[
            c("{3:output:SoulGainPreventionDuration}s", &[bd("SoulGainPreventionDuration")]),
        ]).have("SoulGainPreventionDuration"),
        row("Uptime", &[c("{2:output:DurationUptime}%", &[bd("DurationUptime")])]).have("DurationUptime"),
        row("Secondary Uptime", &[c("{2:output:DurationSecondaryUptime}%", &[bd("DurationSecondaryUptime")])]).have("DurationSecondaryUptime"),
        row("Tertiary Uptime", &[c("{2:output:DurationTertiaryUptime}%", &[bd("DurationTertiaryUptime")])]).have("DurationTertiaryUptime"),
        row("Aura Uptime", &[c("{2:output:AuraDurationUptime}%", &[bd("AuraDurationUptime")])]).have("AuraDurationUptime"),
        row("Reserve Uptime", &[c("{2:output:ReserveDurationUptime}%", &[bd("ReserveDurationUptime")])]).have("ReserveDurationUptime"),
        row("Sustainable Trauma", &[
            c("{0:output:SustainableTrauma}", &[
                bd("SustainableTrauma"),
                ml(&["ExtraTrauma", "RepeatCount", "Duration", "PrimaryDuration", "SecondaryDuration", "DamagingAilmentDuration"]).cfg("skill"),
            ]),
        ]).have("SustainableTrauma"),
        row("Detonation Time", &[
            c("{3:output:DetonationTime}s", &[bd("DetonationTime"), ml(&["DetonationTime"]).cfg("skill")]),
        ]).have("DetonationTime"),
        row("Repeat Count", &[c("{output:Repeats}", &[ml(&["RepeatCount"]).cfg("skill")])]).have("RepeatCount"),
        row("Projectile Count", &[
            c("{output:ProjectileCount}", &[
                ml(&["NoAdditionalProjectiles", "ProjectileCount", "SurpassingProjectileChance", "TwoAdditionalProjectilesChance"]).cfg("skill"),
            ]),
        ]).flag("projectile"),
        row("2 Add. Proj. Chance", &[
            c("{output:TwoAdditionalProjectiles}%", &[ml(&["TwoAdditionalProjectilesChance", "NoAdditionalProjectiles"]).cfg("skill")]),
        ]).have("TwoAdditionalProjectiles"),
        row("Pierce Count", &[
            c("{output:PierceCountString}", &[ml(&["CannotPierce", "PierceCount", "PierceChance", "PierceAllTargets"]).cfg("skill")]),
        ]).have("PierceCount"),
        row("Fork Count", &[c("{output:ForkCountString}", &[ml(&["CannotFork", "ForkCountMax"]).cfg("skill")])]).have("ForkCountMax"),
        row("Max Chain Count", &[
            c("{output:ChainMaxString}", &[ml(&["CannotChain", "ChainCountMax", "ChainChance", "NoAdditionalChains"]).cfg("skill")]),
        ]).have("ChainMax"),
        row("Terrain Chain", &[c("{output:TerrainChain}%", &[ml(&["TerrainChainChance", "NoAdditionalChains"]).cfg("skill")])]).have("TerrainChain"),
        row("Split Count", &[
            c("{output:SplitCountString}", &[
                ml(&["CannotSplit", "SplitCount", "AdditionalProjectilesAddSplitsInstead", "AdditionalChainsAddSplitsInstead"]).label("Player modifiers").cfg("skill"),
                ml(&["SelfSplitCount"]).label("Enemy modifiers").cfg("skill").enemy(),
            ]),
        ]).have("SplitCountString"),
        row("Proj. Speed Mod", &[
            c("x {2:output:ProjectileSpeedMod}", &[bd("ProjectileSpeedMod"), m("ProjectileSpeed").cfg("skill")]),
        ]).flag("projectile"),
        row("Bolt Count", &[c("{0:output:BoltCount}", &[ml(&["CrossbowBoltCount"]).cfg("skill")])]).have("ReloadTime"),
        row("No Ammo Consume", &[
            c("{0:output:ChanceToNotConsumeAmmo}%", &[ml(&["ChanceToNotConsumeAmmo"]).cfg("skill")]),
        ]).have("ChanceToNotConsumeAmmo"),
        row("Eff. Bolt Count", &[c("{2:output:EffectiveBoltCount}", &[bd("EffectiveBoltCount")])]).have("ChanceToNotConsumeAmmo"),
        row("Self hit Damage", &[c("{0:output:SelfHitDamage}", &[bd("SelfHitDamage")])]).have("SelfHitDamage"),
        row("Bounces Count", &[
            c("{output:BounceCount}", &[
                ml(&["BounceCount", "ProjectileCount", "SurpassingProjectileChance", "TwoAdditionalProjectilesChance"]).cfg("skill"),
            ]),
        ]).flag("bounce"),
        row("Aura Effect Mod", &[
            c("x {2:output:AuraEffectMod}", &[bd("AuraEffectMod"), ml(&["AuraEffect", "SkillAuraEffectOnSelf", "Magnitude"]).cfg("skill")]),
        ]).have("AuraEffectMod"),
        row("Mana Reserve Mod", &[
            c("x {2:output:ManaReservedMod}", &[
                bd("ManaReservedMod"),
                ml(&["ManaReserved", "Reserved", "ReservationMultiplier", "ManaReservationEfficiency", "ReservationEfficiency"]).cfg("skill"),
            ]),
        ]).have("ManaReservedMod"),
        row("Life Reserve Mod", &[
            c("x {2:output:LifeReservedMod}", &[
                bd("LifeReservedMod"),
                ml(&["LifeReserved", "Reserved", "ReservationMultiplier", "LifeReservationEfficiency", "ReservationEfficiency"]).cfg("skill"),
            ]),
        ]).have("LifeReservedMod"),
        row("Spirit Reserve Mod", &[
            c("x {2:output:SpiritReservedMod}", &[
                bd("SpiritReservedMod"),
                ml(&["SpiritReserved", "Reserved", "ReservationMultiplier", "SpiritReservationEfficiency", "ReservationEfficiency", "ExtraSpirit"]).cfg("skill"),
            ]),
        ]).have("SpiritReservedMod"),
        row("Curse Effect Mod", &[c("x {2:output:CurseEffectMod}", &[bd("CurseEffectMod"), m("CurseEffect").cfg("skill")])]).have("CurseEffectMod"),
        row("Curse Delay", &[
            c("{3:output:CurseDelay}s", &[bd("CurseDelay"), ml(&["CurseDelay"]).cfg("skill"), ml(&["CurseActivation"]).cfg("skill")]),
        ]).have("CurseDelayBase"),
        row("Curse Limit", &[
            c("{0:output:EnemyCurseLimit}", &[bd("EnemyCurseLimit"), ml(&["CurseLimitIsMaximumPowerCharges", "EnemyCurseLimit"])]),
        ]).not_flag("thorns").have("EnemyCurseLimit"),
        row("Ice Crystal Life", &[
            c("{0:output:IceCrystalLife}", &[bd("IceCrystalLife"), ml(&["IceCrystalLife"]).cfg("skill")]),
        ]).have("IceCrystalLife"),
        row("Mark Effect Mod", &[c("x {2:output:MarkEffectMod}", &[bd("MarkEffectMod"), m("MarkEffect").cfg("skill")])]).have("MarkEffectMod"),
        row("Mark Limit", &[c("{0:output:EnemyMarkLimit}", &[bd("EnemyMarkLimit"), ml(&["EnemyMarkLimit"])])]).have("MarkEffectMod"),
        row("Warcry Effect Mod", &[
            c("x {2:output:WarcryEffectMod}", &[bd("WarcryEffectMod"), ml(&["WarcryEffect", "BuffEffect"]).cfg("skill")]),
        ]).have("WarcryEffectMod"),
        row("Link Effect Mod", &[
            c("x {2:output:LinkEffectMod}", &[bd("LinkEffectMod"), ml(&["LinkEffect", "BuffEffect"]).cfg("skill")]),
        ]).have("LinkEffectMod"),
        row("Remnant Effect Mod", &[
            c("x {2:output:RemnantEffectMod}", &[bd("RemnantEffectMod"), m("RemnantEffect").cfg("skill")]),
        ]).have("RemnantEffectMod"),
        row("Life per Remnant", &[c("{0:output:LifeGainPerRemnant}", &[bd("LifeGainPerRemnant")])]).have("LifeGainPerRemnant"),
        row("Mana per Remnant", &[c("{0:output:ManaGainPerRemnant}", &[bd("ManaGainPerRemnant")])]).have("ManaGainPerRemnant"),
        row("Chaos Gain/Flame", &[c("{0:output:ChaosGainPerFlame}%", &[bd("ChaosGainPerFlame")])]).have("ChaosGainPerFlame"),
        row("Life Leech/Flame", &[c("{0:output:BreachFlameLifeLeech}%", &[bd("BreachFlameLifeLeech")])]).have("BreachFlameLifeLeech"),
        row("Mana Leech/Flame", &[c("{0:output:BreachFlameManaLeech}%", &[bd("BreachFlameManaLeech")])]).have("BreachFlameManaLeech"),
        row("Area of Effect Mod", &[
            c("x {2:output:AreaOfEffectMod}", &[bd("AreaOfEffectMod"), m("AreaOfEffect").cfg("skill")]),
        ]).have("AreaOfEffectMod"),
        row("Radius", &[c("{1:output:AreaOfEffectRadiusMetres}m", &[bd("AreaOfEffectRadius")])]).have("AreaOfEffectRadius"),
        row("Secondary Radius", &[
            c("{1:output:AreaOfEffectRadiusSecondaryMetres}m", &[
                bd("AreaOfEffectRadiusSecondary"),
                m("AreaOfEffectSecondary").label("Area of Effect modifiers").cfg("skill"),
            ]),
        ]).have("AreaOfEffectRadiusSecondary"),
        row("Tertiary Radius", &[
            c("{1:output:AreaOfEffectRadiusTertiaryMetres}m", &[
                bd("AreaOfEffectRadiusTertiary"),
                m("AreaOfEffectTertiary").label("Area of Effect modifiers").cfg("skill"),
            ]),
        ]).have("AreaOfEffectRadiusTertiary"),
        row("Weapon Range", &[c("{1:output:WeaponRangeMetre}m", &[bd("WeaponRange")])]).have("WeaponRange"),
        row("Strike Targets", &[
            c("{1:output:StrikeTargets}", &[bd("StrikeTargets"), m("AdditionalStrikeTarget").cfg("skill")]),
        ]).have("StrikeTargets"),
        row("Attachment Range", &[
            c("{1:output:BrandAttachmentRangeMetre}m", &[bd("BrandAttachmentRange"), m("BrandAttachmentRange").cfg("skill")]),
        ]).flag("brand"),
        row("Max Sust. Fuses", &[
            c("{0:output:MaxExplosiveArrowFuseCalculated} Fuses", &[bd("MaxExplosiveArrowFuseCalculated")]),
        ]).have("MaxExplosiveArrowFuseCalculated"),
        row("Explosions /s", &[c("{2:output:HitSpeed}", &[bd("ExplosionsPerSecond")])]).have("MaxExplosiveArrowFuseCalculated"),
        row("Overlap Chance", &[c("{2:output:OverlapChance}%", &[bd("OverlapChance")])]).have("OverlapChance"),
        row("Trap Cooldown", &[
            c("{3:output:TrapCooldown}s", &[bd("TrapCooldown"), ml(&["CooldownRecovery", "CooldownRecoveryFromTemporalis"]).cfg("skill")]),
        ]).have("TrapCooldown"),
        row("Wave Pulse Rate", &[
            c("{2:output:WavePulseRate}/s", &[bd("WavePulseRate"), ml(&["TrapThrowingSpeed", "SeismicPulseFrequency"]).cfg("skill")]),
        ]).have("WavePulseRate"),
        row("Pulses Per Trap", &[c("{0:output:PulsesPerTrap}", &[bd("PulsesPerTrap")])]).have("PulsesPerTrap"),
        row("Small Explosions", &[
            c("{0:output:SmallExplosionsPerTrap}", &[m("SmallExplosions").label("Small Explosions").cfg("skill")]),
        ]).have("SmallExplosionsPerTrap"),
        row("Normal Hits/Cast", &[c("{3:output:NormalHitsPerCast}", &[bd("NormalHitsPerCast")])]).have("NormalHitsPerCast"),
        row("Super Hits/Cast", &[c("{3:output:SuperchargedHitsPerCast}", &[bd("SuperchargedHitsPerCast")])]).have("SuperchargedHitsPerCast"),
        row("DPS Multiplier", &[c("{3:output:SkillDPSMultiplier}", &[bd("SkillDPSMultiplier")])]).have("SkillDPSMultiplier"),
        row("Avg. Active Traps", &[c("{2:output:AverageActiveTraps}", &[bd("AverageActiveTraps")])]).have("AverageActiveTraps"),
        row("Active Trap Limit", &[c("{0:output:ActiveTrapLimit}", &[m("ActiveTrapLimit").cfg("skill")])]).flag("trap"),
        row("Trap Throw Rate", &[c("{2:output:TrapThrowingSpeed}", &[bd("TrapThrowingSpeed"), m("TrapThrowingSpeed").cfg("skill")])]).flag("trap"),
        row("Trap Throw Time", &[c("{2:output:TrapThrowingTime}s", &[bd("TrapThrowingTime")])]).flag("trap"),
        row("Avg. Traps per Throw", &[c("{2:output:TrapThrowCount}", &[m("TrapThrowCount").cfg("skill")])]).flag("trap"),
        row("Trap Trigg. Radius", &[
            c("{1:output:TrapTriggerRadiusMetre}m", &[
                bd("TrapTriggerRadius"),
                m("TrapTriggerAreaOfEffect").label("Area of Effect modifiers").cfg("skill"),
            ]),
        ]).flag("trap"),
        row("Seal Gain Rate", &[c("{2:output:SealCooldown}s", &[bd("SealGainTime"), m("SealGainFrequency").cfg("skill")])]).have("SealMax"),
        row("Parry Effect Mod", &[
            c("x {2:output:ParryDebuffMagnitudeMod}", &[
                bd("ParryDebuffMagnitudeMod"),
                m("ParryDebuffMagnitude").label("Parry Magnitude").cfg("skill"),
                m("DebuffEffect").label("Debuff Effect").cfg("skill"),
            ]),
        ]).have("ParryDebuffMagnitudeMod"),
        row("Parry Duration", &[
            c("{2:output:ParryDebuffDuration}s", &[
                bd("ParryDebuffDuration"),
                m("ParryDebuffDuration").label("Player modifiers").cfg("skill"),
                m("BuffExpireFaster").label("Enemy modifiers").enemy(),
            ]),
        ]).have("ParryDebuffDuration"),
        row("Parry Range", &[
            c("{1:output:ParryRangeNonProj}m", &[bd("ParryRangeNonProj"), m("ParryRangeNonProj").label("Range modifiers").cfg("skill")]),
        ]).have("ParryRangeNonProj"),
        row("Parry Range Proj", &[
            c("{1:output:ParryRangeProj}m", &[bd("ParryRangeProj"), m("ParryRangeProj").label("Range modifiers").cfg("skill")]),
        ]).have("ParryRangeProj"),
        row("Active Mine Limit", &[c("{0:output:ActiveMineLimit}", &[m("ActiveMineLimit").cfg("skill")])]).flag("mine"),
        row("Mine Throw Rate", &[c("{2:output:MineLayingSpeed}", &[bd("MineLayingTime"), m("MineLayingSpeed").cfg("skill")])]).flag("mine"),
        row("Mine Throw Time", &[c("{2:output:MineLayingTime}s", &[bd("MineThrowingTime")])]).flag("mine"),
        row("Avg. Mines per Throw", &[c("{2:output:MineThrowCount}", &[m("MineThrowCount").cfg("skill")])]).flag("mine"),
        row("Mine Deton. Radius", &[
            c("{1:output:MineDetonationRadiusMetre}m", &[
                bd("MineDetonationRadius"),
                m("MineDetonationAreaOfEffect").label("Area of Effect modifiers").cfg("skill"),
            ]),
        ]).flag("mine"),
        row("Mine Aura Radius", &[c("{1:output:MineAuraRadiusMetre}m", &[bd("MineAuraRadius")])]).have("MineAuraRadius"),
        row("Totem Place Time", &[
            c("{2:output:TotemPlacementTime}s", &[bd("TotemPlacementTime"), m("TotemPlacementSpeed").cfg("skill")]),
        ]).flag("totem").not_flag("triggered"),
        row("Active Totem Limit", &[
            c("{0:output:ActiveTotemLimit}", &[bd("ActiveTotemLimit"), ml(&["ActiveTotemLimit", "ActiveBallistaLimit"]).cfg("skill")]),
        ]).flag("totem").not_flag("triggered"),
        row("Totem Dur. Mod", &[
            c("x {4:output:TotemDurationMod}", &[bd("TotemDurationMod"), ml(&["Duration", "PrimaryDuration", "TotemDuration"]).cfg("skill")]),
        ]).flag_list(&["duration", "totem"]),
        row("Totem Duration", &[c("{3:output:TotemDuration}s", &[bd("TotemDuration")])]).flag_list(&["duration", "totem"]),
        row("Totem Life Mod", &[
            c("x {2:output:TotemLifeMod}", &[bd("TotemLifeMod"), m("TotemLife").cfg("skill")]),
        ]).flag("totem").not_flag("triggered"),
        row("Totem Life", &[c("{0:output:TotemLife}", &[bd("TotemLife")])]).flag("totem").not_flag("triggered"),
        row("Totem ES", &[
            c("{0:output:TotemEnergyShield}", &[bd("TotemEnergyShield"), m("TotemEnergyShield").cfg("skill")]),
        ]).have("TotemEnergyShield"),
        row("Totem Block Chance", &[
            c("{0:output:TotemBlockChance}%", &[bd("TotemBlockChance"), m("TotemBlockChance").cfg("skill")]),
        ]).have("TotemBlockChance"),
        row("Totem Armour", &[c("{0:output:TotemArmour}", &[bd("TotemArmour"), m("TotemArmour").cfg("skill")])]).have("TotemArmour"),
        row("Active Brand Limit", &[c("{0:output:ActiveBrandLimit}", &[m("ActiveBrandLimit").cfg("skill")])]).flag("brand"),
        row("Totem Fire Res", &[
            c("{0:output:TotemFireResist}% (+{0:output:TotemFireResistOverCap}%)", &[
                bd("TotemFireResist"),
                ml(&["TotemFireResistMax", "TotemElementalResistMax", "TotemFireResist", "TotemElementalResist"]),
            ]),
        ]).flag("totem").not_flag("triggered"),
        row("Totem Cold Res", &[
            c("{0:output:TotemColdResist}% (+{0:output:TotemColdResistOverCap}%)", &[
                bd("TotemColdResist"),
                ml(&["TotemColdResistMax", "TotemElementalResistMax", "TotemColdResist", "TotemElementalResist"]),
            ]),
        ]).flag("totem").not_flag("triggered"),
        row("Totem Light. Res", &[
            c("{0:output:TotemLightningResist}% (+{0:output:TotemLightningResistOverCap}%)", &[
                bd("TotemLightningResist"),
                ml(&["TotemLightningResistMax", "TotemElementalResistMax", "TotemLightningResist", "TotemElementalResist"]),
            ]),
        ]).flag("totem").not_flag("triggered"),
        row("Totem Chaos Res", &[
            c("{0:output:TotemChaosResist}% (+{0:output:TotemChaosResistOverCap}%)", &[
                bd("TotemChaosResist"),
                ml(&["TotemChaosResistMax", "TotemChaosResist"]),
            ]),
        ]).flag("totem").not_flag("triggered"),
        row("Corpse Level", &[c("{0:output:CorpseLevel}", &[bd("CorpseLevel"), m("CorpseLevel").cfg("skill")])]).have("CorpseLevel"),
        row("Corpse Life", &[c("{0:output:CorpseLife}", &[bd("CorpseLife"), m("CorpseLife").cfg("skill")])]).have("CorpseLife"),
        row("Burst Damage", &[c("{1:output:AverageBurstDamage}", &[bd("AverageBurstDamage")])]).have("ShowBurst"),
    ]),
]);

pub(super) const HIT_CHANCE: Section = sec(1, "HitChance", 1, colour::OFFENCE, &[
    sub("Accuracy", &[
        row("MH Accuracy", &[
            c("{0:output:MainHand.Accuracy}", &[bd("MainHand.Accuracy"), m("Accuracy").cfg("weapon1")]),
        ]).flag("weapon1Attack").bg(colour::MAINHANDBG),
        row("MH Chance to Hit", &[
            c("{0:output:MainHand.AccuracyHitChance}%", &[
                bd("MainHand.AccuracyHitChance"),
                ml(&["Evasion", "CannotEvade"]).label("Enemy Evasion modifiers").enemy(),
                ml(&["HitChance", "CannotBeEvaded", "IgnoreBlindHitChance"]).label("Player modifiers"),
            ]),
        ]).flag("weapon1Attack").bg(colour::MAINHANDBG),
        row("MH Chance to Hit", &[
            c("{0:output:MainHand.HitChance}%", &[
                bd("MainHand.HitChance"),
                ml(&["Evasion", "CannotEvade"]).label("Enemy Evasion modifiers").enemy(),
                ml(&["BlockChance"]).label("Enemy Block").enemy(),
                ml(&["reduceEnemyBlock"]).label("Block Chance Reduction").cfg("skill"),
                ml(&["HitChance", "CannotBeEvaded", "IgnoreBlindHitChance"]).label("Player modifiers"),
            ]),
        ]).flag("weapon1Attack").have("MainHand.enemyBlockChance").bg(colour::MAINHANDBG),
        row("OH Accuracy", &[
            c("{0:output:OffHand.Accuracy}", &[bd("OffHand.Accuracy"), m("Accuracy").cfg("weapon2")]),
        ]).flag("weapon2Attack").bg(colour::OFFHANDBG),
        row("OH Chance to Hit", &[
            c("{0:output:OffHand.AccuracyHitChance}%", &[
                bd("OffHand.AccuracyHitChance"),
                ml(&["Evasion", "CannotEvade"]).label("Enemy Evasion modifiers").enemy(),
                ml(&["HitChance", "CannotBeEvaded", "IgnoreBlindHitChance"]).label("Player modifiers"),
            ]),
        ]).flag("weapon2Attack").bg(colour::OFFHANDBG),
        row("OH Chance to Hit", &[
            c("{0:output:OffHand.HitChance}%", &[
                bd("OffHand.HitChance"),
                ml(&["Evasion", "CannotEvade"]).label("Enemy Evasion modifiers").enemy(),
                ml(&["BlockChance"]).label("Enemy Block").enemy(),
                ml(&["reduceEnemyBlock"]).label("Block Chance Reduction").cfg("skill"),
                ml(&["HitChance", "CannotBeEvaded", "IgnoreBlindHitChance"]).label("Player modifiers"),
            ]),
        ]).flag("weapon2Attack").have("OffHand.enemyBlockChance").bg(colour::OFFHANDBG),
        row("Effect of Blind", &[
            c("{0:output:BlindEffectMod}%", &[bd("BlindEffectMod"), ml(&["BlindEffect", "BuffEffectOnSelf"])]),
        ]).have("BlindEffectMod"),
    ]).extra("{0:output:HitChance}%").flag("attack"),
]);
