//! `Modules/CalcSections.lua`: Hit damage, empowered (warcry) stats and damage over time.

use super::*;

pub(super) const HIT_DAMAGE: Section = sec(3, "HitDamage", 1, colour::OFFENCE, &[
    sub("Skill Hit Damage", &[
        row0(&[
            c("All Types:", &[]),
            c("Physical:", &[]),
            c("^xADAA47Lightning:", &[]),
            c("^x3F6DB3Cold:", &[]),
            c("^xB97123Fire:", &[]),
            c("^xD02090Chaos:", &[]),
        ]),
        row("Added Min", &[
            C0,
            c("{0:mod:1,2}", &[
                m("PhysicalMin").label("Player modifiers").base().cfg("skill"),
                m("SelfPhysicalMin").label("Enemy modifiers").base().cfg("skill").enemy(),
            ]),
            c("{0:mod:1,2}", &[
                m("LightningMin").label("Player modifiers").base().cfg("skill"),
                m("SelfLightningMin").label("Enemy modifiers").base().cfg("skill").enemy(),
            ]),
            c("{0:mod:1,2}", &[
                m("ColdMin").label("Player modifiers").base().cfg("skill"),
                m("SelfColdMin").label("Enemy modifiers").base().cfg("skill").enemy(),
            ]),
            c("{0:mod:1,2}", &[
                m("FireMin").label("Player modifiers").base().cfg("skill"),
                m("SelfFireMin").label("Enemy modifiers").base().cfg("skill").enemy(),
            ]),
            c("{0:mod:1,2}", &[
                m("ChaosMin").label("Player modifiers").base().cfg("skill"),
                m("SelfChaosMin").label("Enemy modifiers").base().cfg("skill").enemy(),
            ]),
        ]),
        row("Added Max", &[
            C0,
            c("{0:mod:1,2}", &[
                m("PhysicalMax").label("Player modifiers").base().cfg("skill"),
                m("SelfPhysicalMax").label("Enemy modifiers").base().cfg("skill").enemy(),
            ]),
            c("{0:mod:1,2}", &[
                m("LightningMax").label("Player modifiers").base().cfg("skill"),
                m("SelfLightningMax").label("Enemy modifiers").base().cfg("skill").enemy(),
            ]),
            c("{0:mod:1,2}", &[
                m("ColdMax").label("Player modifiers").base().cfg("skill"),
                m("SelfColdMax").label("Enemy modifiers").base().cfg("skill").enemy(),
            ]),
            c("{0:mod:1,2}", &[
                m("FireMax").label("Player modifiers").base().cfg("skill"),
                m("SelfFireMax").label("Enemy modifiers").base().cfg("skill").enemy(),
            ]),
            c("{0:mod:1,2}", &[
                m("ChaosMax").label("Player modifiers").base().cfg("skill"),
                m("SelfChaosMax").label("Enemy modifiers").base().cfg("skill").enemy(),
            ]),
        ]),
        row("Total Increased", &[
            c("{0:mod:1}%", &[m("Damage").inc().cfg("skill")]),
            c("{0:mod:1}%", &[m("PhysicalDamage").inc().cfg("skill")]),
            c("{0:mod:1}%", &[ml(&["LightningDamage", "ElementalDamage"]).inc().cfg("skill")]),
            c("{0:mod:1}%", &[ml(&["ColdDamage", "ElementalDamage"]).inc().cfg("skill")]),
            c("{0:mod:1}%", &[ml(&["FireDamage", "ElementalDamage"]).inc().cfg("skill")]),
            c("{0:mod:1}%", &[m("ChaosDamage").inc().cfg("skill")]),
        ]).not_flag("attack"),
        row("Total More", &[
            c("{0:mod:1}%", &[m("Damage").more().cfg("skill")]),
            c("{0:mod:1}%", &[m("PhysicalDamage").more().cfg("skill")]),
            c("{0:mod:1}%", &[ml(&["LightningDamage", "ElementalDamage"]).more().cfg("skill")]),
            c("{0:mod:1}%", &[ml(&["ColdDamage", "ElementalDamage"]).more().cfg("skill")]),
            c("{0:mod:1}%", &[ml(&["FireDamage", "ElementalDamage"]).more().cfg("skill")]),
            c("{0:mod:1}%", &[m("ChaosDamage").more().cfg("skill")]),
        ]).not_flag("attack"),
        row("Effective DPS Mod", &[
            C0,
            c("x {3:output:PhysicalEffMult}", &[bd("PhysicalEffMult"), ml(PHYSICAL_HIT_TAKEN).label("Enemy modifiers").cfg("skill").enemy()]),
            c("x {3:output:LightningEffMult}", &[
                bd("LightningEffMult"),
                ml(&["LightningPenetration", "ElementalPenetration", "IgnoreLightningResistance", "IgnoreNonNegativeEleRes", "IgnoreElementalResistances"]).label("Player modifiers").cfg("skill"),
                ml(LIGHTNING_HIT_TAKEN).label("Enemy modifiers").cfg("skill").enemy(),
            ]),
            c("x {3:output:ColdEffMult}", &[
                bd("ColdEffMult"),
                ml(&["ColdPenetration", "ElementalPenetration", "IgnoreColdResistance", "IgnoreNonNegativeEleRes", "IgnoreElementalResistances"]).label("Player modifiers").cfg("skill"),
                ml(COLD_HIT_TAKEN).label("Enemy modifiers").cfg("skill").enemy(),
            ]),
            c("x {3:output:FireEffMult}", &[
                bd("FireEffMult"),
                ml(&["FirePenetration", "ElementalPenetration", "IgnoreFireResistance", "IgnoreNonNegativeEleRes", "IgnoreElementalResistances"]).label("Player modifiers").cfg("skill"),
                ml(FIRE_HIT_TAKEN).label("Enemy modifiers").cfg("skill").enemy(),
            ]),
            c("x {3:output:ChaosEffMult}", &[
                bd("ChaosEffMult"),
                ml(&["ChaosPenetration", "IgnoreChaosResistance"]).label("Player modifiers").cfg("skill"),
                ml(CHAOS_HIT_TAKEN).label("Enemy modifiers").cfg("skill").enemy(),
            ]),
        ]).flag("effective").not_flag("attack"),
        row("Skill Hit Damage", &[
            c("{0:output:TotalMin} to {0:output:TotalMax}", &[]),
            c("{0:output:PhysicalMin} to {0:output:PhysicalMax}", &[bd("Physical"), ml(PHYSICAL_CONVERT).label("Conversions").cfg("skill")]),
            c("{0:output:LightningMin} to {0:output:LightningMax}", &[bd("Lightning"), ml(LIGHTNING_CONVERT).label("Conversions").cfg("skill")]),
            c("{0:output:ColdMin} to {0:output:ColdMax}", &[bd("Cold"), ml(COLD_CONVERT).label("Conversions").cfg("skill")]),
            c("{0:output:FireMin} to {0:output:FireMax}", &[bd("Fire"), ml(FIRE_CONVERT).label("Conversions").cfg("skill")]),
            c("{0:output:ChaosMin} to {0:output:ChaosMax}", &[bd("Chaos"), ml(CHAOS_CONVERT).label("Conversions").cfg("skill")]),
        ]).not_flag("attack").text_size(12),
        row("Skill Average Hit", &[c("{1:output:AverageHit}", &[bd("AverageHit")])]).not_flag("attack"),
        row("Skill PvP Average Hit", &[
            c("{1:output:PvpAverageHit}", &[
                bd("PvpAverageHit"),
                m("MultiplierPvpTvalueOverride").label("Tvalue Override (ms)"),
                m("PvpDamageMultiplier").label("PvP Multiplier").cfg("skill"),
            ]),
        ]).flag("notAttackPvP"),
        row("MH Total Increased", &[
            c("{0:mod:1}%", &[m("Damage").inc().cfg("weapon1")]),
            c("{0:mod:1}%", &[m("PhysicalDamage").inc().cfg("weapon1")]),
            c("{0:mod:1}%", &[ml(&["LightningDamage", "ElementalDamage"]).inc().cfg("weapon1")]),
            c("{0:mod:1}%", &[ml(&["ColdDamage", "ElementalDamage"]).inc().cfg("weapon1")]),
            c("{0:mod:1}%", &[ml(&["FireDamage", "ElementalDamage"]).inc().cfg("weapon1")]),
            c("{0:mod:1}%", &[m("ChaosDamage").inc().cfg("weapon1")]),
        ]).flag("weapon1Attack").bg(colour::MAINHANDBG),
        row("MH Total More", &[
            c("{0:mod:1}%", &[m("Damage").more().cfg("weapon1")]),
            c("{0:mod:1}%", &[m("PhysicalDamage").more().cfg("weapon1")]),
            c("{0:mod:1}%", &[ml(&["LightningDamage", "ElementalDamage"]).more().cfg("weapon1")]),
            c("{0:mod:1}%", &[ml(&["ColdDamage", "ElementalDamage"]).more().cfg("weapon1")]),
            c("{0:mod:1}%", &[ml(&["FireDamage", "ElementalDamage"]).more().cfg("weapon1")]),
            c("{0:mod:1}%", &[m("ChaosDamage").more().cfg("weapon1")]),
        ]).flag("weapon1Attack").bg(colour::MAINHANDBG),
        row("MH Eff. DPS Mod", &[
            C0,
            c("x {3:output:MainHand.PhysicalEffMult}", &[
                bd("MainHand.PhysicalEffMult"),
                ml(PHYSICAL_HIT_TAKEN).label("Enemy modifiers").cfg("weapon1").enemy(),
            ]),
            c("x {3:output:MainHand.LightningEffMult}", &[
                bd("MainHand.LightningEffMult"),
                ml(&["LightningPenetration", "ElementalPenetration"]).label("Player modifiers").cfg("weapon1"),
                ml(LIGHTNING_HIT_TAKEN).label("Enemy modifiers").cfg("weapon1").enemy(),
            ]),
            c("x {3:output:MainHand.ColdEffMult}", &[
                bd("MainHand.ColdEffMult"),
                ml(&["ColdPenetration", "ElementalPenetration"]).label("Player modifiers").cfg("weapon1"),
                ml(COLD_HIT_TAKEN).label("Enemy modifiers").cfg("weapon1").enemy(),
            ]),
            c("x {3:output:MainHand.FireEffMult}", &[
                bd("MainHand.FireEffMult"),
                ml(&["FirePenetration", "ElementalPenetration"]).label("Player modifiers").cfg("weapon1"),
                ml(FIRE_HIT_TAKEN).label("Enemy modifiers").cfg("weapon1").enemy(),
            ]),
            c("x {3:output:MainHand.ChaosEffMult}", &[
                bd("MainHand.ChaosEffMult"),
                m("ChaosPenetration").label("Player modifiers").cfg("weapon1"),
                ml(CHAOS_HIT_TAKEN).label("Enemy modifiers").cfg("weapon1").enemy(),
            ]),
        ]).flag_list(&["weapon1Attack", "effective"]).bg(colour::MAINHANDBG),
        row("MH Hit Damage", &[
            c("{0:output:MainHand.TotalMin} to {0:output:MainHand.TotalMax}", &[]),
            c("{0:output:MainHand.PhysicalMin} to {0:output:MainHand.PhysicalMax}", &[
                bd("MainHand.Physical"),
                ml(PHYSICAL_CONVERT).label("Conversions").cfg("weapon1"),
            ]),
            c("{0:output:MainHand.LightningMin} to {0:output:MainHand.LightningMax}", &[
                bd("MainHand.Lightning"),
                ml(LIGHTNING_CONVERT).label("Conversions").cfg("weapon1"),
            ]),
            c("{0:output:MainHand.ColdMin} to {0:output:MainHand.ColdMax}", &[
                bd("MainHand.Cold"),
                ml(COLD_CONVERT).label("Conversions").cfg("weapon1"),
            ]),
            c("{0:output:MainHand.FireMin} to {0:output:MainHand.FireMax}", &[
                bd("MainHand.Fire"),
                ml(FIRE_CONVERT).label("Conversions").cfg("weapon1"),
            ]),
            c("{0:output:MainHand.ChaosMin} to {0:output:MainHand.ChaosMax}", &[
                bd("MainHand.Chaos"),
                ml(CHAOS_CONVERT).label("Conversions").cfg("weapon1"),
            ]),
        ]).flag("weapon1Attack").bg(colour::MAINHANDBG).text_size(12),
        row("MH Average Hit", &[c("{1:output:MainHand.AverageHit}", &[bd("MainHand.AverageHit")])]).flag("weapon1Attack").bg(colour::MAINHANDBG),
        row("MH PvP Average Hit", &[
            c("{1:output:MainHand.PvpAverageHit}", &[
                bd("MainHand.PvpAverageHit"),
                m("MultiplierPvpTvalueOverride").label("Tvalue Override (ms)"),
                m("PvpDamageMultiplier").label("PvP Multiplier").cfg("skill"),
            ]),
        ]).flag("weapon1AttackPvP").bg(colour::MAINHANDBG),
        row("OH Total Increased", &[
            c("{0:mod:1}%", &[m("Damage").inc().cfg("weapon2")]),
            c("{0:mod:1}%", &[m("PhysicalDamage").inc().cfg("weapon2")]),
            c("{0:mod:1}%", &[ml(&["LightningDamage", "ElementalDamage"]).inc().cfg("weapon2")]),
            c("{0:mod:1}%", &[ml(&["ColdDamage", "ElementalDamage"]).inc().cfg("weapon2")]),
            c("{0:mod:1}%", &[ml(&["FireDamage", "ElementalDamage"]).inc().cfg("weapon2")]),
            c("{0:mod:1}%", &[m("ChaosDamage").inc().cfg("weapon2")]),
        ]).flag("weapon2Attack").bg(colour::OFFHANDBG),
        row("OH Total More", &[
            c("{0:mod:1}%", &[m("Damage").more().cfg("weapon2")]),
            c("{0:mod:1}%", &[m("PhysicalDamage").more().cfg("weapon2")]),
            c("{0:mod:1}%", &[ml(&["LightningDamage", "ElementalDamage"]).more().cfg("weapon2")]),
            c("{0:mod:1}%", &[ml(&["ColdDamage", "ElementalDamage"]).more().cfg("weapon2")]),
            c("{0:mod:1}%", &[ml(&["FireDamage", "ElementalDamage"]).more().cfg("weapon2")]),
            c("{0:mod:1}%", &[m("ChaosDamage").more().cfg("weapon2")]),
        ]).flag("weapon2Attack").bg(colour::OFFHANDBG),
        row("OH Eff. DPS Mod", &[
            C0,
            c("x {3:output:OffHand.PhysicalEffMult}", &[
                bd("OffHand.PhysicalEffMult"),
                ml(PHYSICAL_HIT_TAKEN).label("Enemy modifiers").cfg("weapon2").enemy(),
            ]),
            c("x {3:output:OffHand.LightningEffMult}", &[
                bd("OffHand.LightningEffMult"),
                ml(&["LightningPenetration", "ElementalPenetration"]).label("Player modifiers").cfg("weapon2"),
                ml(LIGHTNING_HIT_TAKEN).label("Enemy modifiers").cfg("weapon2").enemy(),
            ]),
            c("x {3:output:OffHand.ColdEffMult}", &[
                bd("OffHand.ColdEffMult"),
                ml(&["ColdPenetration", "ElementalPenetration"]).label("Player modifiers").cfg("weapon2"),
                ml(COLD_HIT_TAKEN).label("Enemy modifiers").cfg("weapon2").enemy(),
            ]),
            c("x {3:output:OffHand.FireEffMult}", &[
                bd("OffHand.FireEffMult"),
                ml(&["FirePenetration", "ElementalPenetration"]).label("Player modifiers").cfg("weapon2"),
                ml(FIRE_HIT_TAKEN).label("Enemy modifiers").cfg("weapon2").enemy(),
            ]),
            c("x {3:output:OffHand.ChaosEffMult}", &[
                bd("OffHand.ChaosEffMult"),
                m("ChaosPenetration").label("Player modifiers").cfg("weapon2"),
                ml(CHAOS_HIT_TAKEN).label("Enemy modifiers").cfg("weapon2").enemy(),
            ]),
        ]).flag_list(&["weapon2Attack", "effective"]).bg(colour::OFFHANDBG),
        row("OH Hit Damage", &[
            c("{0:output:OffHand.TotalMin} to {0:output:OffHand.TotalMax}", &[]),
            c("{0:output:OffHand.PhysicalMin} to {0:output:OffHand.PhysicalMax}", &[
                bd("OffHand.Physical"),
                ml(PHYSICAL_CONVERT).label("Conversions").cfg("weapon2"),
            ]),
            c("{0:output:OffHand.LightningMin} to {0:output:OffHand.LightningMax}", &[
                bd("OffHand.Lightning"),
                ml(LIGHTNING_CONVERT).label("Conversions").cfg("weapon2"),
            ]),
            c("{0:output:OffHand.ColdMin} to {0:output:OffHand.ColdMax}", &[
                bd("OffHand.Cold"),
                ml(COLD_CONVERT).label("Conversions").cfg("weapon2"),
            ]),
            c("{0:output:OffHand.FireMin} to {0:output:OffHand.FireMax}", &[
                bd("OffHand.Fire"),
                ml(FIRE_CONVERT).label("Conversions").cfg("weapon2"),
            ]),
            c("{0:output:OffHand.ChaosMin} to {0:output:OffHand.ChaosMax}", &[
                bd("OffHand.Chaos"),
                ml(CHAOS_CONVERT).label("Conversions").cfg("weapon2"),
            ]),
        ]).flag("weapon2Attack").bg(colour::OFFHANDBG).text_size(12),
        row("OH Average Hit", &[c("{1:output:OffHand.AverageHit}", &[bd("OffHand.AverageHit")])]).flag("weapon2Attack").bg(colour::OFFHANDBG),
        row("OH PvP Average Hit", &[
            c("{1:output:OffHand.PvpAverageHit}", &[
                bd("OffHand.PvpAverageHit"),
                m("MultiplierPvpTvalueOverride").label("Tvalue Override (ms)"),
                m("PvpDamageMultiplier").label("PvP Multiplier").cfg("skill"),
            ]),
        ]).flag("weapon2AttackPvP").bg(colour::OFFHANDBG),
        row("Average Damage", &[
            c("{1:output:AverageDamage}", &[bd("MainHand.AverageDamage"), bd("OffHand.AverageDamage"), bd("AverageDamage")]),
        ]).flag("attack"),
        row("Chance to Hit", &[
            c("{0:output:HitChance}%", &[
                bd("HitChance"),
                ml(&["BlockChance"]).label("Enemy Block").enemy(),
                ml(&["reduceEnemyBlock"]).label("Block Chance Reduction").cfg("skill"),
            ]),
        ]).have("enemyHasSpellBlock"),
        row("Average Damage", &[c("{1:output:AverageDamage}", &[bd("AverageDamage")])]).have("enemyHasSpellBlock"),
        row("Chance to Explode", &[c("{0:output:ExplodeChance}%", &[])]).have("ExplodeChance"),
        row("Average Damage", &[c("{1:output:AverageDamage}", &[bd("AverageDamage")])]).have("ExplodeChance"),
        row("PvP Average Dmg", &[
            c("{1:output:PvpAverageDamage}", &[
                bd("MainHand.PvpAverageDamage"),
                bd("OffHand.PvpAverageDamage"),
                bd("PvpAverageDamage"),
                m("MultiplierPvpTvalueOverride").label("Tvalue Override (ms)"),
                m("PvpDamageMultiplier").label("PvP Multiplier").cfg("skill"),
            ]),
        ]).flag("attackPvP"),
        row("Skill DPS", &[
            c("{1:output:TotalDPS}", &[bd("TotalDPS"), m("DPS").label("DPS Multiplier").cfg("skill")]),
        ]).flag("notAverage").not_flag("triggered"),
        row("Skill PvP DPS", &[
            c("{1:output:PvpTotalDPS}", &[
                bd("PvpTotalDPS"),
                m("MultiplierPvpTvalueOverride").label("Tvalue Override (ms)"),
                m("PvpDamageMultiplier").label("PvP Multiplier").cfg("skill"),
                m("DPS").label("DPS Multiplier"),
            ]),
        ]).flag("notAveragePvP"),
        row("Skill DPS", &[c("{1:output:TotalDPS}", &[bd("TotalDPS"), m("DPS").label("DPS Multiplier").cfg("skill")])]).flag("triggered"),
    ]).extra("{output:DisplayDamage}").col_width(95).flag("hit"),
]);

pub(super) const WARCRIES: Section = sec(3, "Warcries", 1, colour::OFFENCE, &[
    sub("Empowered Stats", &[
        row0(&[
            c("Effective Impact", &[]),
            c("Avg Dmg Effect", &[]),
            c("Uptime", &[]),
            c("# of Empowered", &[]),
            c("Max 1-Hit Impact", &[]),
        ]).have("CreateWarcryOffensiveCalcSection"),
        row("Seismic Cry", &[
            c("{2:output:SeismicHitEffect}", &[bd("SeismicHitEffect")]),
            c("{2:output:SeismicAvgDmg}", &[bd("SeismicAvgDmg")]),
            c("{0:output:SeismicUpTimeRatio}%", &[bd("SeismicUpTimeRatio")]),
            c("{0:output:SeismicExertsCount}", &[]),
            c("{2:output:SeismicMaxHitEffect}", &[]),
        ]).have("SeismicUpTimeRatio"),
        row("Intimidating Cry", &[
            c("{2:output:IntimidatingHitEffect}", &[bd("IntimidatingHitEffect")]),
            c("{2:output:IntimidatingAvgDmg}", &[bd("IntimidatingAvgDmg")]),
            c("{0:output:IntimidatingUpTimeRatio}%", &[bd("IntimidatingUpTimeRatio")]),
            c("{0:output:IntimidatingExertsCount}", &[]),
            c("{2:output:IntimidatingMaxHitEffect}", &[]),
        ]).have("IntimidatingUpTimeRatio"),
        row("Rallying Cry", &[
            c("{2:output:RallyingHitEffect}", &[bd("RallyingHitEffect")]),
            c("{2:output:RallyingAvgDmg}", &[bd("RallyingAvgDmg")]),
            c("{0:output:RallyingUpTimeRatio}%", &[bd("RallyingUpTimeRatio")]),
            c("{0:output:RallyingExertsCount}", &[]),
            c("{2:output:RallyingMaxHitEffect}", &[]),
        ]).have("RallyingUpTimeRatio"),
        row("Infernal Cry", &[
            c("", &[]),
            c("", &[]),
            c("{0:output:InfernalCryUptimeRatio}%", &[bd("InfernalCryUptimeRatio")]),
            c("{2:output:InfernalEmpoweredCount}", &[bd("InfernalEmpoweringWarcryCount")]),
            c("", &[]),
        ]).have("InfernalCryUptimeRatio"),
        row("Battlemage's Cry", &[
            c("", &[]),
            c("", &[]),
            c("{0:output:BattlemageUpTimeRatio}%", &[bd("BattlemageUpTimeRatio")]),
            c("{0:output:BattleCryExertsCount}", &[]),
            c("", &[]),
        ]).have("BattlemageUpTimeRatio"),
        row("Ancestral Cry", &[
            c("", &[]),
            c("", &[]),
            c("{0:output:AncestralUpTimeRatio}%", &[bd("AncestralUpTimeRatio")]),
            c("{0:output:AncestralExertsCount}", &[]),
            c("", &[]),
        ]).have("AncestralUpTimeRatio"),
        row("Empowered Attacks", &[
            c("{2:output:ExertedAttackHitEffect}", &[bd("ExertedAttackHitEffect")]),
            c("{2:output:ExertedAttackAvgDmg}", &[m("EmpoweredIncrease").cfg("skill")]),
            c("{0:output:ExertedAttackUptimeRatio}%", &[bd("ExertedAttackUptimeRatio")]),
            c("", &[]),
            c("{2:output:ExertedAttackMaxHitEffect}", &[m("ExertIncrease").cfg("skill"), m("ExertAttackIncrease").cfg("skill")]),
        ]).have("ExertedAttackUptimeRatio"),
        row("Boosted Attacks", &[
            c("{2:output:BoostedAttackHitEffect}", &[bd("BoostedAttackHitEffect")]),
            c("{2:output:BoostedAttackAvgDmg}", &[m("AncestralBoostDamage").cfg("skill"), m("EmpoweredIncrease").cfg("skill")]),
            c("{0:output:BoostedAttackUptimeRatio}%", &[bd("BoostedAttackUptimeRatio")]),
            c("", &[]),
            c("{2:output:BoostedAttackMaxHitEffect}", &[m("ExertIncrease").cfg("skill"), m("ExertAttackIncrease").cfg("skill")]),
        ]).have("BoostedAttackUptimeRatio").bg(colour::MAINHANDBG),
        row("AncestralEmpower+", &[
            c("{2:output:AvgAncestralEmpowermentCombinedDamageEffect}", &[bd("AvgAncestralEmpowermentCombinedDamageEffect")]),
            c("{2:output:AvgAncestralEmpowermentCombinedDamage}", &[
                ml(&["AncestralEmpowermentDamageMultiplier", "FistOfWarDamageMultiplier"]).cfg("skill"),
                m("AncestralBoostMoreDamage").cfg("skill"),
            ]),
            c("{0:output:AncestralEmpowermentCombinedUptimeRatio}%", &[bd("AncestralEmpowermentCombinedUptimeRatio")]),
            c("", &[]),
            c("{2:output:MaxAncestralEmpowermentCombinedDamageEffect}", &[]),
        ]).have("AncestralEmpowermentCombinedUptimeRatio").bg(colour::MAINHANDBG),
        row("Anc. Empowerment", &[
            c("{2:output:AvgAncestralEmpowermentDamageEffect}", &[bd("AvgAncestralEmpowermentDamageEffect")]),
            c("{2:output:AvgAncestralEmpowermentDamage}", &[
                m("AncestralEmpowermentDamageMultiplier").cfg("skill"),
                m("AncestralBoostMoreDamage").cfg("skill"),
            ]),
            c("{0:output:AncestralEmpowermentUptimeRatio}%", &[bd("AncestralEmpowermentUptimeRatio")]),
            c("", &[]),
            c("{2:output:MaxAncestralEmpowermentDamageEffect}", &[]),
        ]).have("AncestralEmpowermentUptimeRatio").bg(colour::MAINHANDBG),
        row("Fist of War", &[
            c("{2:output:AvgFistOfWarDamageEffect}", &[bd("AvgFistOfWarDamageEffect")]),
            c("{2:output:AvgFistOfWarDamage}", &[m("FistOfWarDamageMultiplier").cfg("skill"), m("AncestralBoostMoreDamage").cfg("skill")]),
            c("{0:output:FistOfWarUptimeRatio}%", &[bd("FistOfWarUptimeRatio")]),
            c("", &[]),
            c("{2:output:MaxFistOfWarDamageEffect}", &[]),
        ]).have("FistOfWarUptimeRatio").bg(colour::MAINHANDBG),
        row("Ancestral Call", &[
            c("{2:output:AvgAncestralCallDamageEffect}", &[bd("AvgAncestralCallDamageEffect")]),
            c("{2:output:AvgAncestralCallDamage}", &[m("AncestralCallDamageMultiplier").cfg("skill")]),
            c("{0:output:AncestralCallUptimeRatio}%", &[bd("AncestralCallUptimeRatio")]),
            c("", &[]),
            c("{2:output:MaxAncestralCallDamageEffect}", &[]),
        ]).have("AncestralCallUptimeRatio").bg(colour::MAINHANDBG),
    ]).extra("{2:output:TheoreticalOffensiveWarcryEffect} Avg Combined Impact  |  {2:output:TheoreticalMaxOffensiveWarcryEffect} Max Combined Impact").col_width(114),
]);

pub(super) const DOT: Section = sec(3, "Dot", 1, colour::OFFENCE, &[
    sub("Skill Damage over Time", &[
        row0(&[
            c("All Types:", &[]),
            c("Physical:", &[]),
            c("^xADAA47Lightning:", &[]),
            c("^x3F6DB3Cold:", &[]),
            c("^xB97123Fire:", &[]),
            c("^xD02090Chaos:", &[]),
        ]),
        row("Total Increased", &[
            c("{0:mod:1}%", &[m("Damage").inc().cfg("dot")]),
            c("{0:mod:1}%", &[m("PhysicalDamage").inc().cfg("dotPhysical")]),
            c("{0:mod:1}%", &[ml(&["LightningDamage", "ElementalDamage"]).inc().cfg("dotLightning")]),
            c("{0:mod:1}%", &[ml(&["ColdDamage", "ElementalDamage"]).inc().cfg("dotCold")]),
            c("{0:mod:1}%", &[ml(&["FireDamage", "ElementalDamage"]).inc().cfg("dotFire")]),
            c("{0:mod:1}%", &[m("ChaosDamage").inc().cfg("dotChaos")]),
        ]),
        row("Total More", &[
            c("{0:mod:1}%", &[m("Damage").more().cfg("dot")]),
            c("{0:mod:1}%", &[m("PhysicalDamage").more().cfg("dotPhysical")]),
            c("{0:mod:1}%", &[ml(&["LightningDamage", "ElementalDamage"]).more().cfg("dotLightning")]),
            c("{0:mod:1}%", &[ml(&["ColdDamage", "ElementalDamage"]).more().cfg("dotCold")]),
            c("{0:mod:1}%", &[ml(&["FireDamage", "ElementalDamage"]).more().cfg("dotFire")]),
            c("{0:mod:1}%", &[m("ChaosDamage").more().cfg("dotChaos")]),
        ]),
        row("Total Multiplier", &[
            c("{0:mod:1}%", &[m("DotMultiplier").base().cfg("dot")]),
            c("{0:mod:1}%", &[m("PhysicalDotMultiplier").base().cfg("dotPhysical")]),
            c("{0:mod:1}%", &[m("LightningDotMultiplier").base().cfg("dotLightning")]),
            c("{0:mod:1}%", &[m("ColdDotMultiplier").base().cfg("dotCold")]),
            c("{0:mod:1}%", &[m("FireDotMultiplier").base().cfg("dotFire")]),
            c("{0:mod:1}%", &[m("ChaosDotMultiplier").base().cfg("dotChaos")]),
        ]),
        row("Effective DPS Mod", &[
            C0,
            c("x {3:output:PhysicalDotEffMult}", &[
                bd("PhysicalDotEffMult"),
                ml(&["DamageTaken", "DamageTakenOverTime", "PhysicalDamageTaken", "PhysicalDamageTakenOverTime", "PhysicalDamageReduction"]).label("Enemy modifiers").enemy(),
            ]),
            c("x {3:output:LightningDotEffMult}", &[
                bd("LightningDotEffMult"),
                ml(&["DamageTaken", "DamageTakenOverTime", "LightningDamageTaken", "LightningDamageTakenOverTime", "ElementalDamageTaken", "LightningResist", "ElementalResist"]).label("Enemy modifiers").enemy(),
            ]),
            c("x {3:output:ColdDotEffMult}", &[
                bd("ColdDotEffMult"),
                ml(&["DamageTaken", "DamageTakenOverTime", "ColdDamageTaken", "ColdDamageTakenOverTime", "ElementalDamageTaken", "ColdResist", "ElementalResist"]).label("Enemy modifiers").enemy(),
            ]),
            c("x {3:output:FireDotEffMult}", &[
                bd("FireDotEffMult"),
                ml(&["DamageTaken", "DamageTakenOverTime", "FireDamageTaken", "FireDamageTakenOverTime", "ElementalDamageTaken", "FireResist", "ElementalResist"]).label("Enemy modifiers").enemy(),
            ]),
            c("x {3:output:ChaosDotEffMult}", &[
                bd("ChaosDotEffMult"),
                ml(&["DamageTaken", "DamageTakenOverTime", "ChaosDamageTaken", "ChaosDamageTakenOverTime", "ChaosResist"]).label("Enemy modifiers").enemy(),
            ]),
        ]).flag("effective"),
        row("Damage over Time", &[
            c("{1:output:TotalDotInstance}", &[]),
            c("{1:output:PhysicalDot}", &[bd("PhysicalDot")]),
            c("{1:output:LightningDot}", &[bd("LightningDot")]),
            c("{1:output:ColdDot}", &[bd("ColdDot")]),
            c("{1:output:FireDot}", &[bd("FireDot")]),
            c("{1:output:ChaosDot}", &[bd("ChaosDot")]),
        ]),
        row("Skill DoT DPS", &[c("{1:output:TotalDotCalcSection}", &[bd("TotalDot")])]),
    ]).extra("{1:output:TotalDotCalcSection} total DoT").col_width(95).flag("dot"),
]);
