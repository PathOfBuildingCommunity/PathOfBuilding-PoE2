//! `Modules/CalcSections.lua`: Attributes, pools and defences.

use super::*;

pub(super) const ATTRIBUTES: Section = sec(1, "Attributes", 2, colour::NORMAL, &[
    sub("Attributes", &[
        row("Strength", &[c("{0:output:Str}", &[bd("Str"), m("Str")])]),
        row("Dexterity", &[c("{0:output:Dex}", &[bd("Dex"), m("Dex")])]),
        row("Intelligence", &[c("{0:output:Int}", &[bd("Int"), m("Int")])]),
        row("Gem Req Mod", &[
            c("{2:output:GlobalGemAttributeRequirements}", &[ml(&["GlobalGemAttributeRequirements", "GlobalAttributeRequirements"])]),
        ]),
        row("Item Req Mod", &[
            c("{2:output:GlobalItemAttributeRequirements}", &[ml(&["GlobalItemAttributeRequirements", "GlobalAttributeRequirements"])]),
        ]),
        row("Weapon Req Mod", &[
            c("{2:output:GlobalWeaponAttributeRequirements}", &[
                ml(&["GlobalWeaponAttributeRequirements", "GlobalItemAttributeRequirements", "GlobalAttributeRequirements"]),
            ]),
        ]),
        row("Str. Required", &[c("{output:ReqStrString}", &[bd("ReqStr")])]).not_flag("minionSkill"),
        row("Dex. Required", &[c("{output:ReqDexString}", &[bd("ReqDex")])]).not_flag("minionSkill"),
        row("Int. Required", &[c("{output:ReqIntString}", &[bd("ReqInt")])]).not_flag("minionSkill"),
    ]).extra("^xE05030{0:output:Str}^7, ^x70FF70{0:output:Dex}^7, ^x7070FF{0:output:Int}^7"),
]);

pub(super) const LIFE: Section = sec(1, "Life", 2, colour::LIFE, &[
    sub("Life", &[
        row("Base from Gear", &[c("{0:mod:1}", &[m("Life").base().source("Item")])]),
        row("Inc. from Tree", &[c("{0:mod:1}%", &[m("Life").inc().source("Tree")])]),
        row("Total Base", &[c("{0:mod:1}", &[m("Life").base()])]),
        row("Total Increased", &[c("{0:mod:1}%", &[m("Life").inc()])]),
        row("Total More", &[c("{0:mod:1}%", &[m("Life").more()])]),
        row("Total", &[c("{0:output:Life}", &[bd("Life")])]),
        row("Reserved", &[c("{0:output:LifeReserved} ({0:output:LifeReservedPercent}%)", &[bd("LifeReserved"), m("ExtraLifeReserved")])]),
        row("Unreserved", &[c("{0:output:LifeUnreserved} ({0:output:LifeUnreservedPercent}%)", &[])]),
        row("Total Recoverable", &[c("{0:output:LifeRecoverable}", &[bd("LifeUnreserved")])]).have("CappingLife"),
        row("Recharge Rate", &[
            c("{1:output:LifeRecharge}", &[
                bd("LifeRecharge"),
                ml(&["EnergyShieldRecharge", "LifeRecoveryRate", "EnergyShieldRechargeAppliesToLife"]),
            ]),
        ]).have("EnergyShieldRechargeAppliesToLife"),
        row("Recharge Delay", &[
            c("{2:output:EnergyShieldRechargeDelay}s", &[bd("EnergyShieldRechargeDelay"), m("EnergyShieldRechargeFaster")]),
        ]).have("EnergyShieldRechargeAppliesToLife"),
        row("Recovery", &[
            c("{1:output:LifeRegenRecovery} ({1:output:LifeRegenPercent}%)", &[
                bd("LifeRegenRecovery"),
                ml(&["LifeRegen", "LifeRegenPercent", "LifeDegen", "LifeDegenPercent", "LifeRecovery"]).label("Sources").base(),
                ml(&["LifeRegen", "LifeRecoveryRate"]).label("Increased Life Recovery").inc(),
                ml(&["LifeRegen", "LifeRecoveryRate"]).label("More Life Recovery").more(),
            ]),
        ]),
        row("Recoup", &[
            c("{1:output:LifeRecoup}%", &[
                bd("LifeRecoup"),
                m("LifeRecoup").label("Sources"),
                m("LifeRecoveryRate").label("Recovery modifiers"),
                ml(&["3SecondRecoup", "3SecondLifeRecoup"]).label("FasterRecoup"),
            ]),
        ]).have("LifeRecoup"),
        row("Phys Recoup", &[
            c("{1:output:PhysicalLifeRecoup}%", &[
                bd("PhysicalLifeRecoup"),
                m("PhysicalLifeRecoup").label("Sources"),
                m("LifeRecoveryRate").label("Recovery modifiers"),
                ml(&["3SecondRecoup", "3SecondLifeRecoup"]).label("FasterRecoup"),
            ]),
        ]).have("PhysicalLifeRecoup"),
        row("Light Recoup", &[
            c("{1:output:LightningLifeRecoup}%", &[
                bd("LightningLifeRecoup"),
                m("LightningLifeRecoup").label("Sources"),
                m("LifeRecoveryRate").label("Recovery modifiers"),
                ml(&["3SecondRecoup", "3SecondLifeRecoup"]).label("FasterRecoup"),
            ]),
        ]).have("LightningLifeRecoup"),
        row("Cold Recoup", &[
            c("{1:output:ColdLifeRecoup}%", &[
                bd("ColdLifeRecoup"),
                m("ColdLifeRecoup").label("Sources"),
                m("LifeRecoveryRate").label("Recovery modifiers"),
                ml(&["3SecondRecoup", "3SecondLifeRecoup"]).label("FasterRecoup"),
            ]),
        ]).have("ColdLifeRecoup"),
        row("Fire Recoup", &[
            c("{1:output:FireLifeRecoup}%", &[
                bd("FireLifeRecoup"),
                m("FireLifeRecoup").label("Sources"),
                m("LifeRecoveryRate").label("Recovery modifiers"),
                ml(&["3SecondRecoup", "3SecondLifeRecoup"]).label("FasterRecoup"),
            ]),
        ]).have("FireLifeRecoup"),
        row("Chaos Recoup", &[
            c("{1:output:ChaosLifeRecoup}%", &[
                bd("ChaosLifeRecoup"),
                m("ChaosLifeRecoup").label("Sources"),
                m("LifeRecoveryRate").label("Recovery modifiers"),
                ml(&["3SecondRecoup", "3SecondLifeRecoup"]).label("FasterRecoup"),
            ]),
        ]).have("ChaosLifeRecoup"),
        row("Dmg. Mit. Regen", &[
            c("{1:output:PhysicalDamageMitigatedLifePseudoRecoup}%", &[
                bd("PhysicalDamageMitigatedLifePseudoRecoup"),
                m("PhysicalDamageMitigatedLifePseudoRecoup").label("Sources"),
                ml(&["LifeRegen"]).label("Increased Life Regeneration Rate").inc(),
                ml(&["LifeRegen"]).label("More Life Regeneration Rate").more(),
                m("LifeRecoveryRate").label("Recovery modifiers"),
            ]),
        ]).have("PhysicalDamageMitigatedLifePseudoRecoup"),
    ]).extra("{0:output:LifeUnreserved}/{0:output:Life}"),
]);

pub(super) const MANA: Section = sec(1, "Mana", 2, colour::MANA, &[
    sub("Mana", &[
        row("Base from Gear", &[c("{0:mod:1}", &[m("Mana").base().source("Item")])]),
        row("Inc. from Tree", &[c("{0:mod:1}%", &[m("Mana").inc().source("Tree")])]),
        row("Total Base", &[c("{0:mod:1}", &[m("Mana").base()])]),
        row("Total Increased", &[c("{0:mod:1}%", &[m("Mana").inc()])]),
        row("Total", &[c("{0:output:Mana}", &[bd("Mana")])]),
        row("Reserved", &[c("{0:output:ManaReserved} ({0:output:ManaReservedPercent}%)", &[bd("ManaReserved")])]),
        row("Unreserved", &[c("{0:output:ManaUnreserved} ({0:output:ManaUnreservedPercent}%)", &[])]),
        row("Recovery", &[
            c("{1:output:ManaRegenRecovery} ({1:output:ManaRegenPercent}%)", &[
                bd("ManaRegenRecovery"),
                ml(&["ManaRegen", "ManaRegenPercent", "ManaDegen", "ManaDegenPercent", "ManaRecovery"]).label("Sources").base(),
                ml(&["ManaRegen", "ManaRecoveryRate"]).label("Increased Mana Recovery").inc(),
                ml(&["ManaRegen", "ManaRecoveryRate"]).label("More Mana Recovery").more(),
            ]),
        ]),
        row("Recoup", &[
            c("{1:output:ManaRecoup}%", &[
                bd("ManaRecoup"),
                m("ManaRecoup").label("Sources"),
                m("ManaRecoveryRate").label("Recovery modifiers"),
                m("3SecondRecoup").label("FasterRecoup"),
            ]),
        ]).have("ManaRecoup"),
    ]).extra("{0:output:ManaUnreserved}/{0:output:Mana}").not_flag("minionSkill"),
]);

pub(super) const SPIRIT: Section = sec(1, "Spirit", 2, colour::SPIRIT, &[
    sub("Spirit", &[
        row("Base from Gear", &[c("{0:mod:1}", &[m("Spirit").base().source("Item")])]),
        row("Inc. from Tree", &[c("{0:mod:1}%", &[m("Spirit").inc().source("Tree")])]),
        row("Total Base", &[c("{0:mod:1}", &[m("Spirit").base()])]),
        row("Total Increased", &[c("{0:mod:1}%", &[m("Spirit").inc()])]),
        row("Override", &[c("{0:mod:1}", &[m("Spirit").overrides()])]).have("SpiritHasOverride"),
        row("Total", &[c("{0:output:Spirit}", &[bd("Spirit")])]),
        row("Reserved", &[c("{0:output:SpiritReserved} ({0:output:SpiritReservedPercent}%)", &[bd("SpiritReserved")])]),
        row("Unreserved", &[c("{0:output:SpiritUnreserved} ({0:output:SpiritUnreservedPercent}%)", &[])]),
    ]).extra("{0:output:SpiritUnreserved}/{0:output:Spirit}").not_flag("minionSkill"),
]);

pub(super) const ENERGY_SHIELD: Section = sec(1, "EnergyShield", 2, colour::ES, &[
    sub("Energy Shield", &[
        row("Base from Armours", &[c("{0:output:Gear:EnergyShield}", &[bd("EnergyShield").gear_only().skip_sidebar_index()])]),
        row("Global Base", &[c("{0:mod:1}", &[ml(&["EnergyShield", "EnergyShieldTotal"]).base()])]),
        row("Inc. from Tree", &[c("{0:mod:1}%", &[m("EnergyShield").inc().source("Tree")])]),
        row("Total Increased", &[c("{0:mod:1}%", &[ml(&["EnergyShield", "Defences"]).inc()])]),
        row("Total More", &[c("{0:mod:1}%", &[ml(&["EnergyShield", "Defences"]).more()])]),
        row("Total", &[c("{0:output:EnergyShield}", &[bd("EnergyShield")])]),
        row("Total Recoverable", &[c("{0:output:EnergyShieldRecoveryCap}", &[bd("EnergyShield")])]).have("CappingES"),
        row("Recharge Rate", &[
            c("{1:output:EnergyShieldRecharge}", &[
                bd("EnergyShieldRecharge"),
                ml(&["EnergyShieldRecharge", "EnergyShieldRecoveryRate", "NoEnergyShieldRecharge", "CannotGainEnergyShield"]),
            ]),
        ]).have("EnergyShieldRechargeAppliesToEnergyShield"),
        row("Recharge Delay", &[
            c("{2:output:EnergyShieldRechargeDelay}s", &[bd("EnergyShieldRechargeDelay"), m("EnergyShieldRechargeFaster")]),
        ]).have("EnergyShieldRechargeAppliesToEnergyShield"),
        row("Recovery", &[
            c("{1:output:EnergyShieldRegenRecovery} ({1:output:EnergyShieldRegenPercent}%)", &[
                bd("EnergyShieldRegenRecovery"),
                ml(&["EnergyShieldRegen", "EnergyShieldRegenPercent", "EnergyShieldDegen", "EnergyShieldDegenPercent", "EnergyShieldRecovery"]).label("Sources").base(),
                ml(&["EnergyShieldRegen", "EnergyShieldRecoveryRate"]).label("Increased Energy Shield Recovery").inc(),
                ml(&["EnergyShieldRegen", "EnergyShieldRecoveryRate"]).label("More Energy Shield Recovery").more(),
            ]),
        ]),
        row("Recoup", &[
            c("{1:output:EnergyShieldRecoup}%", &[
                bd("EnergyShieldRecoup"),
                m("EnergyShieldRecoup").label("Sources"),
                m("EnergyShieldRecoveryRate").label("Recovery modifiers"),
                m("3SecondRecoup").label("FasterRecoup"),
            ]),
        ]).have("EnergyShieldRecoup"),
        row("Phys Recoup", &[
            c("{1:output:PhysicalEnergyShieldRecoup}%", &[
                bd("PhysicalEnergyShieldRecoup"),
                m("PhysicalEnergyShieldRecoup").label("Sources"),
                m("EnergyShieldRecoveryRate").label("Recovery modifiers"),
                ml(&["3SecondRecoup", "3SecondEnergyShieldRecoup"]).label("FasterRecoup"),
            ]),
        ]).have("PhysicalEnergyShieldRecoup"),
        row("Ele Recoup", &[
            c("{1:output:ElementalEnergyShieldRecoup}%", &[
                bd("ElementalEnergyShieldRecoup"),
                m("ElementalEnergyShieldRecoup").label("Sources"),
                m("EnergyShieldRecoveryRate").label("Recovery modifiers"),
                m("3SecondRecoup").label("FasterRecoup"),
            ]),
        ]).have("ElementalEnergyShieldRecoup"),
        row("Light Recoup", &[
            c("{1:output:LightningEnergyShieldRecoup}%", &[
                bd("LightningEnergyShieldRecoup"),
                m("LightningEnergyShieldRecoup").label("Sources"),
                m("EnergyShieldRecoveryRate").label("Recovery modifiers"),
                ml(&["3SecondRecoup", "3SecondEnergyShieldRecoup"]).label("FasterRecoup"),
            ]),
        ]).have("LightningEnergyShieldRecoup"),
        row("Cold Recoup", &[
            c("{1:output:ColdEnergyShieldRecoup}%", &[
                bd("ColdEnergyShieldRecoup"),
                m("ColdEnergyShieldRecoup").label("Sources"),
                m("EnergyShieldRecoveryRate").label("Recovery modifiers"),
                ml(&["3SecondRecoup", "3SecondEnergyShieldRecoup"]).label("FasterRecoup"),
            ]),
        ]).have("ColdEnergyShieldRecoup"),
        row("Fire Recoup", &[
            c("{1:output:FireEnergyShieldRecoup}%", &[
                bd("FireEnergyShieldRecoup"),
                m("FireEnergyShieldRecoup").label("Sources"),
                m("EnergyShieldRecoveryRate").label("Recovery modifiers"),
                ml(&["3SecondRecoup", "3SecondEnergyShieldRecoup"]).label("FasterRecoup"),
            ]),
        ]).have("FireEnergyShieldRecoup"),
        row("Chaos Recoup", &[
            c("{1:output:ChaosEnergyShieldRecoup}%", &[
                bd("ChaosEnergyShieldRecoup"),
                m("ChaosEnergyShieldRecoup").label("Sources"),
                m("EnergyShieldRecoveryRate").label("Recovery modifiers"),
                ml(&["3SecondRecoup", "3SecondEnergyShieldRecoup"]).label("FasterRecoup"),
            ]),
        ]).have("ChaosEnergyShieldRecoup"),
        row("Dmg. Mit. Regen", &[
            c("{1:output:PhysicalDamageMitigatedEnergyShieldPseudoRecoup}%", &[
                bd("PhysicalDamageMitigatedEnergyShieldPseudoRecoup"),
                m("PhysicalDamageMitigatedEnergyShieldPseudoRecoup").label("Sources"),
                ml(&["EnergyShieldRegen"]).label("Increased Energy Shield Regeneration Rate").inc(),
                ml(&["EnergyShieldRegen"]).label("More Energy Shield Regeneration Rate").more(),
                m("EnergyShieldRecoveryRate").label("Recovery modifiers"),
            ]),
        ]).have("PhysicalDamageMitigatedEnergyShieldPseudoRecoup"),
    ]).extra("{0:output:EnergyShield}"),
]);

pub(super) const WARD: Section = sec(1, "Ward", 2, colour::WARD, &[
    sub("Runic Ward", &[
        row("Base from Armours", &[c("{0:output:Gear:Ward}", &[bd("Ward").gear_only()])]),
        row("Global Base", &[c("{0:mod:1}", &[m("Ward").base()])]),
        row("Inc. from Tree", &[c("{0:mod:1}%", &[m("Ward").inc().source("Tree")])]),
        row("Total Increased", &[c("{0:mod:1}%", &[ml(&["Ward", "Defences"]).inc()])]),
        row("Total More", &[c("{0:mod:1}%", &[ml(&["Ward", "Defences"]).more()])]),
        row("Total", &[c("{0:output:Ward}", &[bd("Ward")])]),
        row("Recovery", &[
            c("{1:output:WardRegenRecovery} ({1:output:WardRegenPercent}%)", &[
                bd("WardRegenRecovery"),
                ml(&["WardRegen", "WardRegenPercent", "WardDegen", "WardDegenPercent", "WardRecovery"]).label("Sources").base(),
                ml(&["WardRegen", "WardRecoveryRate"]).label("Increased Runic Ward Recovery").inc(),
                ml(&["WardRegen", "WardRecoveryRate"]).label("More Runic Ward Recovery").more(),
            ]),
        ]),
    ]).extra("{0:output:Ward}"),
]);

pub(super) const RESIST: Section = sec(1, "Resist", 3, colour::DEFENCE, &[
    sub("Resists", &[
        row("Fire Resist", &[
            c("{0:output:FireResist}% (+{0:output:FireResistOverCap}%)", &[
                bd("FireResist"),
                ml(&["FireResistMax", "ElementalResistMax", "FireResist", "ElementalResist"]),
            ]),
        ]),
        row("Cold Resist", &[
            c("{0:output:ColdResist}% (+{0:output:ColdResistOverCap}%)", &[
                bd("ColdResist"),
                ml(&["ColdResistMax", "ElementalResistMax", "ColdResist", "ElementalResist"]),
            ]),
        ]),
        row("Lightning Resist", &[
            c("{0:output:LightningResist}% (+{0:output:LightningResistOverCap}%)", &[
                bd("LightningResist"),
                ml(&["LightningResistMax", "ElementalResistMax", "LightningResist", "ElementalResist"]),
            ]),
        ]),
        row("Chaos Resist", &[
            c("{0:output:ChaosResist}% (+{0:output:ChaosResistOverCap}%)", &[bd("ChaosResist"), ml(&["ChaosResistMax", "ChaosResist"])]),
        ]),
    ]).extra("^xB97123{0:output:FireResist}+{0:output:FireResistOverCap}^7/^x3F6DB3{0:output:ColdResist}+{0:output:ColdResistOverCap}^7/^xADAA47{0:output:LightningResist}+{0:output:LightningResistOverCap}"),
]);

pub(super) const ARMOUR: Section = sec(1, "Armour", 3, colour::ARMOUR, &[
    sub("Armour", &[
        row("Base from Armours", &[c("{0:output:Gear:Armour}", &[bd("Armour").gear_only().skip_sidebar_index()])]),
        row("Global Base", &[c("{0:mod:1}", &[ml(&["Armour", "ArmourAndEvasion", "ArmourTotal"]).base()])]),
        row("Inc. from Tree", &[c("{0:mod:1}%", &[ml(&["Armour", "ArmourAndEvasion"]).inc().source("Tree")])]),
        row("Total Increased", &[c("{0:mod:1}%", &[ml(&["Armour", "ArmourAndEvasion", "Defences"]).inc()])]),
        row("Total More", &[c("{0:mod:1}%", &[ml(&["Armour", "ArmourAndEvasion", "Defences"]).more()])]),
        row("Total", &[c("{0:output:Armour}", &[bd("Armour")])]),
        row("Armour Defense", &[c("{0:output:RawArmourDefense}%", &[m("ArmourDefense")])]).have("RawArmourDefense"),
        row("Phys. Dmg. Reduct", &[
            c("{0:output:PhysicalDamageReduction}%", &[
                bd("PhysicalDamageReduction"),
                ml(&["PhysicalDamageReduction", "PhysicalDamageReductionWhenHit", "ArmourDoesNotApplyToPhysicalDamageTaken", "DamageReductionMax", "PhysicalDamageReductionMax"]),
            ]),
        ]),
        row("^xB97123Fire Dmg. Reduct", &[
            c("{0:output:FireDamageReduction}%", &[
                bd("FireDamageReduction"),
                ml(&["FireDamageReduction", "ElementalDamageReduction", "ArmourAppliesToFireDamageTaken", "SelfIgnoreFireResistance", "DamageReductionMax"]),
            ]),
        ]).have("FireDamageReduction"),
        row("^x3F6DB3Cold Dmg. Reduct", &[
            c("{0:output:ColdDamageReduction}%", &[
                bd("ColdDamageReduction"),
                ml(&["ColdDamageReduction", "ElementalDamageReduction", "ArmourAppliesToColdDamageTaken", "SelfIgnoreColdResistance", "DamageReductionMax"]),
            ]),
        ]).have("ColdDamageReduction"),
        row("^xADAA47Light. Dmg. Reduct", &[
            c("{0:output:LightningDamageReduction}%", &[
                bd("LightningDamageReduction"),
                ml(&["LightningDamageReduction", "ElementalDamageReduction", "ArmourAppliesToLightningDamageTaken", "SelfIgnoreLightningResistance", "DamageReductionMax"]),
            ]),
        ]).have("LightningDamageReduction"),
        row("^xD02090Chaos Dmg. Reduct", &[
            c("{0:output:ChaosDamageReduction}%", &[
                bd("ChaosDamageReduction"),
                ml(&["ChaosDamageReduction", "ArmourAppliesToChaosDamageTaken", "SelfIgnoreChaosResistance", "DamageReductionMax"]),
            ]),
        ]).have("ChaosDamageReduction"),
    ]).extra("{0:output:Armour}"),
]);

pub(super) const EVASION: Section = sec(1, "Evasion", 3, colour::EVASION, &[
    sub("Evasion", &[
        row("Base from Armours", &[c("{0:output:Gear:Evasion}", &[bd("Evasion").gear_only().skip_sidebar_index()])]),
        row("Global Base", &[c("{0:mod:1}", &[ml(&["Evasion", "ArmourAndEvasion", "EvasionTotal"]).base()])]),
        row("Inc. from Tree", &[c("{0:mod:1}%", &[ml(&["Evasion", "ArmourAndEvasion"]).inc().source("Tree")])]),
        row("Total Increased", &[c("{0:mod:1}%", &[ml(&["Evasion", "ArmourAndEvasion", "Defences"]).inc()])]),
        row("Total More", &[c("{0:mod:1}%", &[ml(&["Evasion", "ArmourAndEvasion", "Defences"]).more()])]),
        row("Total", &[c("{0:output:Evasion}", &[bd("Evasion")])]),
        row("Evade Chance", &[
            c("{0:output:EvadeChance}%", &[
                bd("EvadeChance"),
                ml(&["CannotEvade", "EvadeChance", "MeleeEvadeChance", "ProjectileEvadeChance", "SpellEvadeChance", "SpellProjectileEvadeChance"]).label("Player modifiers"),
                ml(&["Accuracy", "HitChance"]).label("Enemy modifiers").enemy(),
            ]),
        ]).have("noSplitEvade"),
        row("Melee Evade Ch.", &[
            c("{0:output:MeleeEvadeChance}%", &[
                bd("MeleeEvadeChance"),
                ml(&["CannotEvade", "EvadeChance", "MeleeEvadeChance"]).label("Player modifiers"),
                ml(&["Accuracy", "HitChance"]).label("Enemy modifiers").enemy(),
            ]),
        ]).have("splitEvade"),
        row("Proj. Evade Ch.", &[
            c("{0:output:ProjectileEvadeChance}%", &[
                bd("ProjectileEvadeChance"),
                ml(&["CannotEvade", "EvadeChance", "ProjectileEvadeChance"]).label("Player modifiers"),
                ml(&["Accuracy", "HitChance"]).label("Enemy modifiers").enemy(),
            ]),
        ]).have("splitEvade"),
        row("Spell Evade Ch.", &[
            c("{0:output:SpellEvadeChance}%", &[
                bd("SpellEvadeChance"),
                ml(&["CannotEvade", "EvadeChance", "SpellEvadeChance"]).label("Player modifiers"),
                ml(&["Accuracy", "HitChance"]).label("Enemy modifiers").enemy(),
            ]),
        ]).have("splitEvade"),
        row("Spell Proj. Evade Ch.", &[
            c("{0:output:SpellProjectileEvadeChance}%", &[
                bd("SpellProjectileEvadeChance"),
                ml(&["CannotEvade", "EvadeChance", "ProjectileEvadeChance", "SpellProjectileEvadeChance"]).label("Player modifiers"),
                ml(&["Accuracy", "HitChance"]).label("Enemy modifiers").enemy(),
            ]),
        ]).have("splitEvade"),
        row("Effect of Blind", &[
            c("{0:output:BlindEffectMod}%", &[bd("BlindEffectMod"), ml(&["BlindEffect", "BuffEffectOnSelf"])]),
        ]).have("BlindEffectMod"),
    ]).extra("{0:output:Evasion}"),
]);

pub(super) const DAMAGE_AVOIDANCE: Section = sec(1, "DamageAvoidance", 3, colour::DEFENCE, &[
    sub("Damage Avoidance", &[
        row("Avoid All Dmg Ch.", &[
            c("{0:output:AvoidAllDamageFromHitsChance}%", &[m("AvoidAllDamageFromHitsChance")]),
        ]).have("AvoidAllDamageFromHitsChance"),
        row("Avoid Physical Ch.", &[c("{0:output:AvoidPhysicalDamageChance}%", &[m("AvoidPhysicalDamageChance")])]).have("AvoidPhysicalDamageChance"),
        row("Avoid Lightning Ch.", &[
            c("{0:output:AvoidLightningDamageChance}%", &[m("AvoidLightningDamageChance")]),
        ]).have("AvoidLightningDamageChance"),
        row("Avoid Cold Chance", &[c("{0:output:AvoidColdDamageChance}%", &[m("AvoidColdDamageChance")])]).have("AvoidColdDamageChance"),
        row("Avoid Fire Chance", &[c("{0:output:AvoidFireDamageChance}%", &[m("AvoidFireDamageChance")])]).have("AvoidFireDamageChance"),
        row("Avoid Chaos Chance", &[c("{0:output:AvoidChaosDamageChance}%", &[m("AvoidChaosDamageChance")])]).have("AvoidChaosDamageChance"),
        row("Avoid Proj Ch.", &[c("{0:output:AvoidProjectilesChance}%", &[m("AvoidProjectilesChance")])]).have("AvoidProjectilesChance"),
    ]),
    sub("Block", &[
        row("Block Chance", &[
            c("{0:output:BlockChance}% (+{0:output:BlockChanceOverCap}%)", &[
                bd("BlockChance"),
                ml(&["BlockChance", "ReplaceShieldBlock", "BlockChanceMax"]),
            ]),
        ]),
        row("Taken From Block", &[c("{0:output:DamageTakenOnBlock}%", &[bd("BlockEffect"), ml(&["BlockEffect"])])]).have("ShowBlockEffect"),
        row("Life on Block", &[c("{0:output:LifeOnBlock}", &[m("LifeOnBlock")])]).have("LifeOnBlock"),
        row("Mana on Block", &[c("{0:output:ManaOnBlock}", &[m("ManaOnBlock")])]).have("ManaOnBlock"),
        row("Runic Ward on Block", &[c("{0:output:WardOnBlock}", &[m("WardOnBlock")])]).have("WardOnBlock"),
        row("ES on Block", &[c("{0:output:EnergyShieldOnBlock}", &[m("EnergyShieldOnBlock")])]).have("EnergyShieldOnBlock"),
        row("ES on Spell Block", &[c("{0:output:EnergyShieldOnSpellBlock}", &[m("EnergyShieldOnSpellBlock")])]).have("EnergyShieldOnSpellBlock"),
    ]).extra("{0:output:EffectiveBlockChance}%"),
    sub("Dodge", &[
        row("Dodge Chance", &[
            c("{0:output:AttackDodgeChance}% (+{0:output:AttackDodgeChanceOverCap}%)", &[bd("AttackDodgeChance"), m("AttackDodgeChance")]),
        ]),
        row("Spell Ddg. Chance", &[
            c("{0:output:SpellDodgeChance}% (+{0:output:SpellDodgeChanceOverCap}%)", &[
                bd("SpellDodgeChance"),
                ml(&["SpellDodgeChanceMax", "SpellDodgeChance"]),
            ]),
        ]),
    ]).extra("{0:output:AttackDodgeChance}%/{0:output:SpellDodgeChance}%"),
    sub("Deflection", &[
        row("Eva. as Deflection", &[c("{0:mod:1}%", &[m("EvasionGainAsDeflection").base()])]),
        row("Arm. as Deflection", &[c("{0:mod:1}%", &[m("ArmourGainAsDeflection").base()])]),
        row("Deflection Rating", &[c("{0:output:DeflectionRating}", &[m("DeflectionRating")])]),
        row("Deflect Effect", &[c("{0:output:DeflectEffect}%", &[m("DeflectEffect")])]),
        row("Deflect Chance", &[
            c("{0:output:DeflectChance}%", &[
                bd("DeflectChance"),
                ml(&["DeflectChance"]).label("Player modifiers"),
                ml(&["Accuracy"]).label("Enemy modifiers").enemy(),
            ]),
        ]),
    ]).extra("{0:output:DeflectChance}%"),
]);

pub(super) const FLASKS: Section = sec(1, "Flasks", 3, colour::ENCHANTED, &[
    sub("Flasks", &[
        row("Inc. Effect", &[c("{0:mod:1}%", &[m("FlaskEffect").inc().actor("player")])]),
        row("Inc. Duration", &[c("{0:mod:1}%", &[m("FlaskDuration").inc()])]),
        row("Inc. Charges Gain", &[c("{0:mod:1}%", &[m("FlaskChargesGained").inc()])]),
        row("Inc. Charges Used", &[c("{0:mod:1}%", &[m("FlaskChargesUsed").inc()])]),
        row("% to not Consume", &[c("{0:mod:1}%", &[m("FlaskChanceNotConsumeCharges").base()])]),
        row("Charge on crit %", &[c("{0:mod:1}%", &[m("FlaskChargeOnCritChance").base()])]),
        row("Charges/s", &[c("{2:mod:1}", &[m("FlaskChargesGenerated").base()])]),
    ]).extra("+{0:output:FlaskEffect}%, {2:output:FlaskChargeGen}/s"),
    sub("Utility Flasks", &[
        row("Inc. Magic Effect", &[
            c("{0:mod:1,2}%", &[
                m("MagicUtilityFlaskEffect").label("Magic Utility Flask Effect").inc().actor("player"),
                m("FlaskEffect").label("Generic Flask Effect").inc().actor("player"),
            ]),
        ]),
        row("Charges/s", &[
            c("{2:mod:1,2}", &[
                m("UtilityFlaskChargesGenerated").label("Utility Flask Charges/s").base(),
                m("FlaskChargesGenerated").label("Generic Flask Charges/s").base(),
            ]),
        ]),
    ]).collapsed().extra("{2:output:UtilityFlaskChargeGen}/s"),
    sub("Life Flasks", &[
        row("Inc. Recovery", &[c("{0:mod:1}%", &[m("FlaskLifeRecovery").inc()])]),
        row("More Recovery", &[c("{0:mod:1}%", &[m("FlaskLifeRecovery").more()])]),
        row("Inc. Recovery Rate", &[
            c("{0:mod:1,2}%", &[
                m("FlaskLifeRecoveryRate").label("Life Flask Recovery Rate").inc(),
                m("FlaskRecoveryRate").label("Generic Flask Recovery Rate").inc(),
            ]),
        ]),
        row("Inc. Charges Gain", &[c("{0:mod:1}%", &[ml(&["FlaskChargesGained", "LifeFlaskChargesGained"]).inc()])]),
        row("Inc. Charges Used", &[c("{0:mod:1}%", &[ml(&["FlaskChargesUsed", "LifeFlaskChargesUsed"]).inc()])]),
        row("Charges/s", &[
            c("{2:mod:1,2}", &[
                m("LifeFlaskChargesGenerated").label("Life Flask Charges/s").base(),
                m("FlaskChargesGenerated").label("Generic Flask Charges/s").base(),
            ]),
        ]),
    ]).collapsed().extra("{2:output:LifeFlaskChargeGen}/s"),
    sub("Mana Flasks", &[
        row("Inc. Recovery", &[c("{0:mod:1}%", &[m("FlaskManaRecovery").inc()])]),
        row("More Recovery", &[c("{0:mod:1}%", &[m("FlaskManaRecovery").more()])]),
        row("Inc. Recovery Rate", &[
            c("{0:mod:1,2}%", &[
                m("FlaskManaRecoveryRate").label("Mana Flask Recovery Rate").inc(),
                m("FlaskRecoveryRate").label("Generic Flask Recovery Rate").inc(),
            ]),
        ]),
        row("Inc. Charges Gain", &[c("{0:mod:1}%", &[ml(&["FlaskChargesGained", "ManaFlaskChargesGained"]).inc()])]),
        row("Inc. Charges Used", &[c("{0:mod:1}%", &[ml(&["FlaskChargesUsed", "ManaFlaskChargesUsed"]).inc()])]),
        row("Charges/s", &[
            c("{2:mod:1,2}", &[
                m("ManaFlaskChargesGenerated").label("Mana Flask Charges/s").base(),
                m("FlaskChargesGenerated").label("Generic Flask Charges/s").base(),
            ]),
        ]),
    ]).collapsed().extra("{2:output:ManaFlaskChargeGen}/s"),
    sub("Charms", &[
        row("Charm Limit", &[c("{0:mod:1}", &[m("CharmLimit").base()])]),
        row("Inc. Effect", &[c("{0:mod:1}%", &[m("CharmEffect").inc().actor("player")])]),
        row("Inc. Duration", &[c("{0:mod:1}%", &[m("CharmDuration").inc()])]),
        row("Inc. Charges Gain", &[c("{0:mod:1}%", &[m("CharmChargesGained").inc()])]),
        row("Inc. Charges Used", &[c("{0:mod:1}%", &[m("CharmChargesUsed").inc()])]),
        row("Charges/s", &[c("{2:mod:1}", &[m("CharmChargesGenerated").base()])]),
    ]).collapsed().extra("+{0:output:CharmEffect}%, {0:output:CharmLimit}"),
]);

pub(super) const RAGE: Section = sec(1, "Rage", 3, colour::RAGE, &[
    sub("Rage", &[
        row("Total", &[c("{0:output:Rage}", &[])]),
        row("Rage Effect", &[c("{1:output:RageEffect}", &[m("RageEffect")])]),
        row("Maximum Rage", &[c("{0:output:MaximumRage}", &[m("MaximumRage")])]),
        row("Recovery", &[
            c("{1:output:RageRegenRecovery} ({1:output:RageRegenPercent}%)", &[
                bd("RageRegenRecovery"),
                ml(&["RageRegen", "RageRegenPercent", "RageDegen", "RageDegenPercent", "RageRecovery"]).label("Sources").base(),
                ml(&["RageRegen"]).label("Increased Rage Regeneration Rate").inc(),
                ml(&["RageRegen"]).label("More Rage Regeneration Rate").more(),
                m("RageRecoveryRate").label("Recovery modifiers"),
            ]),
        ]),
        row("Rage Loss Delay", &[c("{1:output:InherentRageLossDelay}s", &[m("InherentRageLossDelay")])]),
        row("Inherent Rage Loss", &[c("{1:output:InherentRageLoss} /s", &[m("InherentRageLoss"), ml(&["InherentRageLossIsPrevented"])])]),
    ]).collapsed().extra("{0:output:Rage} ({1:output:RageEffect})"),
]);

pub(super) const CHARGES: Section = sec(1, "Charges", 3, colour::NORMAL, &[
    sub("Charges", &[]).collapsed().extra("^xFF9922{0:output:EnduranceCharges}^7, ^x33FF77{0:output:FrenzyCharges}^7, ^x7070FF{0:output:PowerCharges}"),
    sub("Endurance", &[
        row("Max", &[c("{0:output:EnduranceChargesMax}", &[ml(&["EnduranceChargesMax", "PartyMemberMaximumEnduranceChargesEqualToYours"])])]),
        row("Current", &[c("{0:output:EnduranceCharges}", &[ml(&["EnduranceChargesMin", "HaveMaximumEnduranceCharges"])])]),
        row("Spendable", &[c("{0:output:RemovableEnduranceCharges}", &[])]),
        row("Duration", &[c("{0:output:EnduranceChargesDuration}s", &[ml(&["EnduranceChargesDuration", "ChargeDuration"])])]),
    ]).collapsed().extra("^xFF9922{0:output:EnduranceCharges} ^7/ ^xFF9922{0:output:EnduranceChargesMax}"),
    sub("Frenzy", &[
        row("Max", &[c("{0:output:FrenzyChargesMax}", &[ml(&["FrenzyChargesMax"])])]),
        row("Current", &[c("{0:output:FrenzyCharges}", &[ml(&["FrenzyChargesMin", "HaveMaximumFrenzyCharges"])])]),
        row("Spendable", &[c("{0:output:RemovableFrenzyCharges}", &[])]),
        row("Duration", &[c("{0:output:FrenzyChargesDuration}s", &[ml(&["FrenzyChargesDuration", "ChargeDuration"])])]),
    ]).collapsed().extra("^x33FF77{0:output:FrenzyCharges} ^7/ ^x33FF77{0:output:FrenzyChargesMax}"),
    sub("Power", &[
        row("Max", &[c("{0:output:PowerChargesMax}", &[ml(&["PowerChargesMax"])])]),
        row("Current", &[c("{0:output:PowerCharges}", &[ml(&["PowerChargesMin", "HaveMaximumPowerCharges"])])]),
        row("Spendable", &[c("{0:output:RemovablePowerCharges}", &[])]),
        row("Duration", &[c("{0:output:PowerChargesDuration}s", &[ml(&["PowerChargesDuration", "ChargeDuration"])])]),
    ]).collapsed().extra("^x7070FF{0:output:PowerCharges} ^7/ ^x7070FF{0:output:PowerChargesMax}"),
]);

pub(super) const MISC_DEFENCES: Section = sec(1, "MiscDefences", 3, colour::DEFENCE, &[
    sub("Other Defences", &[
        row("Movement Speed", &[
            c("x {3:output:EffectiveMovementSpeedMod}", &[
                bd("EffectiveMovementSpeedMod"),
                ml(&["MovementSpeed", "MovementSpeedEqualHighestLinkedPlayers"]),
            ]),
        ]),
        row("Effect of Elusive", &[
            c("{0:output:ElusiveEffectMod}%", &[
                bd("ElusiveEffectMod"),
                ml(&["ElusiveEffect", "BuffEffectOnSelf", "NightbladeSupportedElusiveEffect"]),
            ]),
        ]).have("ElusiveEffectMod"),
        row("Light Radius Mod", &[c("x {2:output:LightRadiusMod}", &[bd("LightRadiusMod"), m("LightRadius")])]),
        row("Curse Effect on You", &[c("{1:output:CurseEffectOnSelf}%", &[m("CurseEffectOnSelf")])]),
        row("Exposure Effect", &[c("{1:output:ExposureEffectOnSelf}%", &[m("ExposureEffectOnSelf")])]),
        row("Wither Effect", &[c("{1:output:WitherEffectOnSelf}%", &[m("WitherEffectOnSelf")])]),
        row("Debuff Dur. Mult.", &[c("{1:output:DebuffExpirationModifier}%", &[m("SelfDebuffExpirationRate")])]).have("showDebuffExpirationModifier"),
        row("Weap. Swap Speed", &[c("{0:output:WeaponSwapSpeed} ms", &[bd("WeaponSwapSpeedMod"), ml(&["WeaponSwapSpeed"])])]),
    ]),
    sub("Stun Duration", &[
        row("Stun Avoid Chance", &[c("{0:output:StunAvoidChance}%", &[bd("StunAvoidChance"), m("AvoidStun")])]).have("StunAvoidChance"),
        row("Stun Threshold", &[
            c("{0:output:StunThreshold}", &[
                bd("StunThreshold"),
                ml(&["StunThreshold", "StunThresholdManaPercent", "StunThresholdEnergyShieldPercent"]),
            ]),
        ]),
        row("Stun Chance", &[c("{0:output:SelfStunChance}%", &[bd("SelfStunChance")])]),
        row("Interrupt Avoid Ch.", &[c("{0:output:InterruptStunAvoidChance}%", &[m("AvoidInterruptStun")])]).have("InterruptStunAvoidChance"),
        row("Stun Duration", &[c("{2:output:StunDuration}s", &[bd("StunDuration"), ml(&["StunDuration", "StunRecovery"])])]),
        row("Block Stun Duration", &[c("{2:output:BlockDuration}s", &[bd("BlockDuration"), ml(&["StunDuration", "StunRecovery", "BlockRecovery"])])]),
    ]),
    sub("Other Avoidance", &[
        row("Blind Avoid Ch.", &[c("{0:output:BlindAvoidChance}%", &[ml(&["AvoidBlind", "BlindImmune"])])]).have("BlindAvoidChance"),
        row("Shock Avoid Ch.", &[
            c("{0:output:ShockAvoidChance}%", &[
                ml(&["AvoidShock", "AvoidElementalAilments", "AvoidAilments", "ShockImmune", "ElementalAilmentImmune"]),
            ]),
        ]).have("ShockAvoidChance"),
        row("Freeze Avoid Ch.", &[
            c("{0:output:FreezeAvoidChance}%", &[
                ml(&["AvoidFreeze", "AvoidElementalAilments", "AvoidAilments", "AvoidShockAppliesToElementalAilments", "FreezeImmune", "ElementalAilmentImmune"]),
            ]),
        ]).have("FreezeAvoidChance"),
        row("Chill Avoid Ch.", &[
            c("{0:output:ChillAvoidChance}%", &[
                ml(&["AvoidChill", "AvoidElementalAilments", "AvoidAilments", "AvoidShockAppliesToElementalAilments", "ChillImmune", "ElementalAilmentImmune"]),
            ]),
        ]).have("ChillAvoidChance"),
        row("Ignite Avoid Ch.", &[
            c("{0:output:IgniteAvoidChance}%", &[
                ml(&["AvoidIgnite", "AvoidElementalAilments", "AvoidAilments", "AvoidShockAppliesToElementalAilments", "IgniteImmune", "ElementalAilmentImmune"]),
            ]),
        ]).have("IgniteAvoidChance"),
        row("Sap Avoid Ch.", &[
            c("{0:output:SapAvoidChance}%", &[
                ml(&["AvoidSap", "AvoidElementalAilments", "AvoidAilments", "AvoidShockAppliesToElementalAilments", "SapImmune", "ElementalAilmentImmune"]),
            ]),
        ]).have("SapAvoidChance"),
        row("Brittle Avoid Ch.", &[
            c("{0:output:BrittleAvoidChance}%", &[
                ml(&["AvoidBrittle", "AvoidElementalAilments", "AvoidAilments", "AvoidShockAppliesToElementalAilments", "BrittleImmune", "ElementalAilmentImmune"]),
            ]),
        ]).have("BrittleAvoidChance"),
        row("Scorch Avoid Ch.", &[
            c("{0:output:ScorchAvoidChance}%", &[
                ml(&["AvoidScorch", "AvoidElementalAilments", "AvoidAilments", "AvoidShockAppliesToElementalAilments", "ScorchImmune", "ElementalAilmentImmune"]),
            ]),
        ]).have("ScorchAvoidChance"),
        row("Bleed Avoid Ch.", &[c("{0:output:BleedAvoidChance}%", &[ml(&["AvoidBleed", "AvoidAilments", "BleedImmune"])])]).have("BleedAvoidChance"),
        row("Poison Avoid Ch.", &[
            c("{0:output:PoisonAvoidChance}%", &[ml(&["AvoidPoison", "AvoidAilments", "PoisonImmune"])]),
        ]).have("PoisonAvoidChance"),
        row("Impale Avoid Ch.", &[c("{0:output:ImpaleAvoidChance}%", &[ml(&["AvoidImpale", "ImpaleImmune"])])]).have("ImpaleAvoidChance"),
        row("Curse Avoid Ch.", &[c("{0:output:CurseAvoidChance}%", &[ml(&["AvoidCurse", "CurseImmune"])])]).have("CurseAvoidChance"),
        row("Silence Avoid Ch.", &[
            c("{0:output:SilenceAvoidChance}%", &[ml(&["SilenceImmune", "AvoidCurse", "CurseImmune"])]),
        ]).have("SilenceAvoidChance"),
        row("Crit Reduction", &[c("{0:output:CritExtraDamageReduction}%", &[m("ReduceCritExtraDamage")])]).have("CritExtraDamageReduction"),
        row("Corr Blood Immune", &[c("True", &[m("CorruptedBloodImmune")])]).have("CorruptedBloodImmunity"),
        row("Maim Immune", &[c("True", &[m("MaimImmune")])]).have("MaimImmunity"),
        row("Hinder Immune", &[c("True", &[m("HinderImmune")])]).have("HinderImmunity"),
        row("Knockback Immune", &[c("True", &[m("KnockbackImmune")])]).have("KnockbackImmunity"),
        row("Blind Duration", &[c("{0:output:SelfBlindDuration}%", &[m("SelfBlindDuration")])]).have("SelfBlindDuration"),
    ]).collapsed(),
    sub("Other Ailment Defences", &[
        row("Ailment Threshold", &[c("{2:output:AilmentThreshold}", &[ml(&["AilmentThreshold"])])]),
        row("Freeze Duration", &[
            c("{1:output:SelfFreezeDuration}%", &[
                ml(&["SelfFreezeDuration", "SelfDebuffExpirationRate", "SelfFreezeDebuffExpirationRate", "SelfAilmentDuration", "SelfElementalAilmentDuration", "SelfIgniteDurationToElementalAilments"]),
            ]),
        ]),
        row("Chill Duration", &[
            c("{1:output:SelfChillDuration}%", &[
                ml(&["SelfChillDuration", "SelfDebuffExpirationRate", "SelfChillDebuffExpirationRate", "SelfAilmentDuration", "SelfElementalAilmentDuration", "SelfIgniteDurationToElementalAilments"]),
            ]),
        ]),
        row("Shock Duration", &[
            c("{1:output:SelfShockDuration}%", &[
                ml(&["SelfShockDuration", "SelfDebuffExpirationRate", "SelfShockDebuffExpirationRate", "SelfAilmentDuration", "SelfElementalAilmentDuration", "SelfIgniteDurationToElementalAilments"]),
            ]),
        ]),
        row("Ignite Duration", &[
            c("{1:output:SelfIgniteDuration}%", &[
                ml(&["SelfIgniteDuration", "SelfDebuffExpirationRate", "SelfIgniteDebuffExpirationRate", "SelfAilmentDuration", "SelfElementalAilmentDuration"]),
            ]),
        ]),
        row("Sap Duration", &[
            c("{1:output:SelfSapDuration}%", &[
                ml(&["SelfSapDuration", "SelfDebuffExpirationRate", "SelfSapDebuffExpirationRate", "SelfAilmentDuration", "SelfElementalAilmentDuration", "SelfIgniteDurationToElementalAilments"]),
            ]),
        ]),
        row("Brittle Duration", &[
            c("{1:output:SelfBrittleDuration}%", &[
                ml(&["SelfBrittleDuration", "SelfDebuffExpirationRate", "SelfBrittleDebuffExpirationRate", "SelfAilmentDuration", "SelfElementalAilmentDuration", "SelfIgniteDurationToElementalAilments"]),
            ]),
        ]),
        row("Scorch Duration", &[
            c("{1:output:SelfScorchDuration}%", &[
                ml(&["SelfScorchDuration", "SelfDebuffExpirationRate", "SelfScorchDebuffExpirationRate", "SelfAilmentDuration", "SelfElementalAilmentDuration", "SelfIgniteDurationToElementalAilments"]),
            ]),
        ]),
        row("Bleed Duration", &[
            c("{1:output:SelfBleedDuration}%", &[
                ml(&["SelfBleedDuration", "SelfDebuffExpirationRate", "SelfBleedDebuffExpirationRate", "SelfAilmentDuration"]),
            ]),
        ]),
        row("Poison Duration", &[
            c("{1:output:SelfPoisonDuration}%", &[
                ml(&["SelfPoisonDuration", "SelfDebuffExpirationRate", "SelfPoisonDebuffExpirationRate", "SelfAilmentDuration"]),
            ]),
        ]),
        row("Freeze Effect", &[c("{1:output:SelfFreezeEffect}%", &[m("SelfFreezeEffect")])]),
        row("Chill Effect", &[c("{1:output:SelfChillEffect}%", &[m("SelfChillEffect")])]),
        row("Shock Effect", &[c("{1:output:SelfShockEffect}%", &[m("SelfShockEffect")])]),
        row("Ignite Effect", &[c("{1:output:SelfIgniteEffect}%", &[m("SelfIgniteEffect")])]),
        row("Sap Effect", &[c("{1:output:SelfSapEffect}%", &[m("SelfSapEffect")])]),
        row("Brittle Effect", &[c("{1:output:SelfBrittleEffect}%", &[m("SelfBrittleEffect")])]),
        row("Scorch Effect", &[c("{1:output:SelfScorchEffect}%", &[m("SelfScorchEffect")])]),
        row("Bleed Effect", &[c("{1:output:SelfBleedEffect}%", &[m("SelfBleedEffect")])]),
        row("Poison Effect", &[c("{1:output:SelfPoisonEffect}%", &[m("SelfPoisonEffect")])]),
    ]).collapsed(),
]);
