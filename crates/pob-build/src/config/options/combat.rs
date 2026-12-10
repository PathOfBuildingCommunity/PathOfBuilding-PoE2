//! Config options: When in combat (part 1 of 3).

use super::*;
use pob_core::ModType as T;
use pob_core::{Mod, SkillType, Value, tag};

pub(super) fn rows(r: &mut Vec<ConfigOption>) {
    r.extend([
        section("When In Combat", 1),
        check("usePowerCharges", "Do you use Power Charges?")
            .apply(|_, a| {
                a.player("Condition:UsePowerCharges", T::Flag, true, "Config", []);
            }),
        count("overridePowerCharges", "# of Power Charges (if not maximum):")
            .if_option("usePowerCharges")
            .apply(|v, a| {
                let val = v.num();
                a.player("PowerCharges", T::Override, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("useFrenzyCharges", "Do you use Frenzy Charges?")
            .apply(|_, a| {
                a.player("Condition:UseFrenzyCharges", T::Flag, true, "Config", []);
            }),
        count("overrideFrenzyCharges", "# of Frenzy Charges (if not maximum):")
            .if_option("useFrenzyCharges")
            .apply(|v, a| {
                let val = v.num();
                a.player("FrenzyCharges", T::Override, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("useEnduranceCharges", "Do you use Endurance Charges?")
            .apply(|_, a| {
                a.player("Condition:UseEnduranceCharges", T::Flag, true, "Config", []);
            }),
        count("overrideEnduranceCharges", "# of Endurance Charges (if not maximum):")
            .if_option("useEnduranceCharges")
            .apply(|v, a| {
                let val = v.num();
                a.player("EnduranceCharges", T::Override, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("useSiphoningCharges", "Do you use Siphoning Charges?")
            .if_mult("SiphoningCharge")
            .apply(|_, a| {
                a.player("UseSiphoningCharges", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("overrideSiphoningCharges", "# of Siphoning Charges (if not maximum):")
            .if_option("useSiphoningCharges")
            .apply(|v, a| {
                let val = v.num();
                a.player("SiphoningCharges", T::Override, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("useChallengerCharges", "Do you use Challenger Charges?")
            .if_mult("ChallengerCharge")
            .apply(|_, a| {
                a.player("UseChallengerCharges", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("overrideChallengerCharges", "# of Challenger Charges (if not maximum):")
            .if_option("useChallengerCharges")
            .apply(|v, a| {
                let val = v.num();
                a.player("ChallengerCharges", T::Override, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("useBlitzCharges", "Do you use Blitz Charges?")
            .if_mult("BlitzCharge")
            .apply(|_, a| {
                a.player("UseBlitzCharges", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("overrideBlitzCharges", "# of Blitz Charges (if not maximum):")
            .if_option("useBlitzCharges")
            .apply(|v, a| {
                let val = v.num();
                a.player("BlitzCharges", T::Override, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count0("overrideInspirationCharges", "# of Inspiration Charges (if not maximum):")
            .if_mult("InspirationCharge")
            .apply(|v, a| {
                let val = v.num();
                a.player("InspirationCharges", T::Override, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("useGhostShrouds", "Do you use Ghost Shrouds?")
            .legacy()
            .if_mult("GhostShroud")
            .apply(|_, a| {
                a.player("UseGhostShrouds", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("overrideGhostShrouds", "# of Ghost Shrouds (if not maximum):")
            .if_option("useGhostShrouds")
            .apply(|v, a| {
                let val = v.num();
                a.player("GhostShrouds", T::Override, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("configBossFaceBroken", "# of Boss's Faces Broken:")
            .if_mult("BossFaceBroken")
            .tooltip("Boss's Face Broken refers to unique bosses defeated in the campaign that have a skull marker on the World Screen. Rare monster encounters with the skull marker do not count.")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:BossFaceBroken", T::Base, val, "Config", []);
            }),
        check("waitForMaxSeals", "Do you wait for Max Seals?")
            .if_flag("HasSeals")
            .apply(|_, a| {
                a.player("UseMaxUnleash", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        list("repeatMode", "Repeat Mode:", vec![ch("NONE", "None"), ch("AVERAGE", "Average"), ch("FINAL", "Final only"), ch("FINAL_DPS", "Final (all hits use final)")])
            .if_cond("alwaysFinalRepeat")
            .default_index(2)
            .apply(|v, a| {
                let val = v.str();
                if val == "AVERAGE" {
                    a.player("Condition:averageRepeat", T::Flag, true, "Config", []);
                    a.player_mod(Mod::new("MinionModifier", T::List, wrap_mod(create_mod("Condition:averageRepeat", T::Flag, true, "Config", []))));
                } else if val == "FINAL" || val == "FINAL_DPS" {
                    a.player("Condition:alwaysFinalRepeat", T::Flag, true, "Config", []);
                    a.player_mod(Mod::new("MinionModifier", T::List, wrap_mod(create_mod("Condition:alwaysFinalRepeat", T::Flag, true, "Config", []))));
                }
            }),
        list("ruthlessSupportMode", "Ruthless Support Mode:", vec![ch("AVERAGE", "Average"), ch("MAX", "Max Effect")])
            .if_skill("Ruthless")
            .tooltip("Controls how the hit/ailment effect of Ruthless Support is calculated:\n\tAverage: damage is based on the average application\n\tMax Effect: damage is based on maximum effect"),
        list("ChanceToIgnoreEnemyPhysicalDamageReductionMode", "Chance To Ignore PDR Mode:", vec![ch("MIN", "Minimum"), ch("AVERAGE", "Average"), ch("MAX", "Max Effect")])
            .if_mod("ChanceToIgnoreEnemyPhysicalDamageReduction")
            .tooltip("Controls how the chance on hit to ignore enemy physical damage reduction is calculated:\n\tMinimum: never ignores unless chance is at least 100%\n\tAverage: damage is based on the average application\n\tMax Effect: always ignores if you have any chance")
            .default_index(2),
        check("conditionSprinting", "Are you Sprinting?")
            .if_flag("Condition:CanSprint")
            .apply(|_, a| {
                a.player("Condition:Sprinting", T::Flag, true, "Config", [tag!(Condition, var = "Combat"), tag!(Condition, var = "CanSprint")]);
            }),
        count0("overrideBloodCharges", "# of Blood Charges (if not maximum):")
            .if_mult("BloodCharge")
            .apply(|v, a| {
                let val = v.num();
                a.player("BloodCharges", T::Override, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count0("overrideSpiritCharges", "# of Spirit Charges:")
            .if_mult("SpiritCharge")
            .apply(|v, a| {
                let val = v.num();
                a.player("SpiritCharges", T::Override, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("minionsUsePowerCharges", "Do your Minions use Power Charges?")
            .if_flag("haveMinion")
            .apply(|_, a| {
                a.player("MinionModifier", T::List, wrap_mod(create_mod("UsePowerCharges", T::Flag, true, "Config", [tag!(Condition, var = "Combat")])), "Config", []);
            }),
        check("minionsUseFrenzyCharges", "Do your Minions use Frenzy Charges?")
            .if_flag("haveMinion")
            .apply(|_, a| {
                a.player("MinionModifier", T::List, wrap_mod(create_mod("UseFrenzyCharges", T::Flag, true, "Config", [tag!(Condition, var = "Combat")])), "Config", []);
            }),
        check("minionsUseEnduranceCharges", "Do your Minions use Endur. Charges?")
            .if_flag("haveMinion")
            .apply(|_, a| {
                a.player("MinionModifier", T::List, wrap_mod(create_mod("UseEnduranceCharges", T::Flag, true, "Config", [tag!(Condition, var = "Combat")])), "Config", []);
            }),
        count("minionsOverridePowerCharges", "# of Power Charges (if not maximum):")
            .if_flag("haveMinion")
            .if_option("minionsUsePowerCharges")
            .apply(|v, a| {
                let val = v.num();
                a.player("MinionModifier", T::List, wrap_mod(create_mod("PowerCharges", T::Override, val, "Config", [tag!(Condition, var = "Combat")])), "Config", []);
            }),
        count("minionsOverrideFrenzyCharges", "# of Frenzy Charges (if not maximum):")
            .if_flag("haveMinion")
            .if_option("minionsUseFrenzyCharges")
            .apply(|v, a| {
                let val = v.num();
                a.player("MinionModifier", T::List, wrap_mod(create_mod("FrenzyCharges", T::Override, val, "Config", [tag!(Condition, var = "Combat")])), "Config", []);
            }),
        count("minionsOverrideEnduranceCharges", "# of Endurance Charges (if not maximum):")
            .if_flag("haveMinion")
            .if_option("minionsUseEnduranceCharges")
            .apply(|v, a| {
                let val = v.num();
                a.player("MinionModifier", T::List, wrap_mod(create_mod("EnduranceCharges", T::Override, val, "Config", [tag!(Condition, var = "Combat")])), "Config", []);
            }),
        count("multiplierRampage", "# of Rampage Kills:")
            .if_flag("Condition:Rampage")
            .tooltip("Rampage grants the following, up to 1000 stacks:\n\t1% increased Movement Speed per 20 Rampage\n\t2% increased Damage per 20 Rampage\nYou lose Rampage if you do not get a Kill within 5 seconds.")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:Rampage", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierSoulEater", "# of Soul Eater Stacks:")
            .if_flag("Condition:CanHaveSoulEater")
            .tooltip("Soul Eater grants the following, up to a base of 45 stacks:\n\t5% increased Attack Speed\n\t5% increased Cast Speed\n\t1% increased character size per stack.")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:SoulEaterStack", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionFocused", "Are you Focused?")
            .if_cond("Focused")
            .apply(|_, a| {
                a.player("Condition:Focused", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("buffLifetap", "Do you have Lifetap?")
            .if_cond("Lifetap")
            .apply(|_, a| {
                a.player("Condition:Lifetap", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("FlaskLifeRecovery", T::Inc, 20.0, "Lifetap", []);
            }),
        check("buffOnslaught", "Do you have Onslaught?")
            .tooltip("In addition to allowing any 'while you have Onslaught' modifiers to apply,\nthis will enable the Onslaught buff itself. (Grants 20% increased Attack, Cast, and Movement Speed)")
            .apply(|_, a| {
                a.player("Condition:Onslaught", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("buffArcaneSurge", "Do you have Arcane Surge?")
            .tooltip("In addition to allowing any 'while you have Arcane Surge' modifiers to apply,\nthis will enable the Arcane Surge buff itself. (Grants 15% increased Cast Speed and 20% more Mana Regeneration rate)")
            .apply(|_, a| {
                a.player("Condition:ArcaneSurge", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("buffQuicksandHourglass", "Do you have Quicksand Hourglass?")
            .if_flag("Condition:CanGainQuicksandHourglass")
            .tooltip("this will enable the Quicksand Hourglass buff itself.")
            .apply(|_, a| {
                a.player("Condition:QuicksandHourglass", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("minionBuffOnslaught", "Do your minions have Onslaught?")
            .if_flag("haveMinion")
            .tooltip("In addition to allowing any 'while your minions have Onslaught' modifiers to apply,\nthis will enable the Onslaught buff itself. (Grants 20% increased Attack, Cast, and Movement Speed)")
            .apply(|_, a| {
                a.player_mod(Mod::new("MinionModifier", T::List, wrap_mod(create_mod("Condition:Onslaught", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]))));
            }),
        check("buffUnholyMight", "Do you have Unholy Might?")
            .tooltip("This will enable the Unholy Might buff.\n(Grants 30% of All Damage as extra ^xD02090Chaos ^7Damage)")
            .apply(|_, a| {
                a.player("Condition:UnholyMight", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("minionbuffUnholyMight", "Do your minions have Unholy Might?")
            .if_flag("haveMinion")
            .tooltip("This will enable the Unholy Might buff on your minions.\n\n(Grants 30% of All Damage as extra ^xD02090Chaos ^7Damage)")
            .apply(|_, a| {
                a.player_mod(Mod::new("MinionModifier", T::List, wrap_mod(create_mod("Condition:UnholyMight", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]))));
            }),
        check("buffChaoticMight", "Do you have Chaotic Might?")
            .tooltip("This will enable the Chaotic Might buff.\n(Grants 30% of Physical Damage as Extra ^xD02090Chaos ^7Damage)")
            .apply(|_, a| {
                a.player("Condition:ChaoticMight", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("minionbuffChaoticMight", "Do your minions have Chaotic Might?")
            .if_flag("haveMinion")
            .tooltip("This will enable the Chaotic Might buff on your minions.\n(Grants 30% of Physical Damage as Extra ^xD02090Chaos ^7Damage)")
            .apply(|_, a| {
                a.player_mod(Mod::new("MinionModifier", T::List, wrap_mod(create_mod("Condition:ChaoticMight", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]))));
            }),
        check("buffPhasing", "Do you have Phasing?")
            .if_cond("Phasing")
            .apply(|_, a| {
                a.player("Condition:Phasing", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("overrideFortification", "# of Fortification Stacks (if not maximum):")
            .if_flag("Condition:Fortified")
            .tooltip("You have 1% less damage taken from hits per stack of fortification:\nHas a default cap of 20 stacks.")
            .apply(|v, a| {
                let val = v.num();
                a.player("FortificationStacks", T::Override, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierTailwind", "# of Tailwind Stacks:")
            .if_flag("Condition:CanHaveTailwind")
            .tooltip("Tailwind grants the following, up to a base of 10 stacks:\n\t1% increased movement speed\n\t3% increased Skill Speed\n\t15% increased Evasion Rating")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:Tailwind", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("buffAdrenaline", "Do you have Adrenaline?")
            .tooltip("This will enable the Adrenaline buff, which grants:\n\t100% increased Damage\n\t25% increased Attack, Cast and Movement Speed\n\t10% additional Physical Damage Reduction")
            .apply(|_, a| {
                a.player("Condition:Adrenaline", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionChangedStanceLastSecond", "Changed Stance in the last 1s?")
            .if_cond("StanceChangeLastSecond")
            .tooltip("'Changing Stance' occurs by activating a Stance skill while it's toggled on")
            .apply(|_, a| {
                a.player("Condition:StanceChangeLastSecond", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("buffAlchemistsGenius", "Do you have Alchemist's Genius?")
            .if_flag("Condition:CanHaveAlchemistGenius")
            .tooltip("This will enable the Alchemist's Genius buff:\n20% increased Flask Charges gained\n10% increased effect of Flasks")
            .apply(|_, a| {
                a.player("Condition:AlchemistsGenius", T::Flag, true, "Config", [tag!(Condition, var = "Combat"), tag!(Condition, var = "CanHaveAlchemistGenius")]);
            }),
        check("buffVaalArcLuckyHits", "Do you have Vaal Arc's Lucky Buff?")
            .if_flag("Condition:CanBeLucky")
            .tooltip("Causes Damage with Arc Hits to be rolled twice, and the maximum roll used.")
            .apply(|_, a| {
                a.player("LuckyHits", T::Flag, true, "Config", [tag!(Condition, varList = Value::list(["Combat", "CanBeLucky"])), tag!(SkillName, skillName = "Arc", includeTransfigured = true)]);
            }),
        check("buffElusive", "Are you Elusive?")
            .if_flag("Condition:CanBeElusive")
            .tooltip("In addition to allowing any 'while Elusive' modifiers to apply,\nthis will enable the Elusive buff itself:\n\t15% Chance to Avoid all Damage from Hits\n\t30% increased Movement Speed\nThe effect of Elusive decays over time.")
            .apply(|_, a| {
                a.player("Condition:Elusive", T::Flag, true, "Config", [tag!(Condition, var = "Combat"), tag!(Condition, var = "CanBeElusive")]);
                a.player("Elusive", T::Flag, true, "Config", [tag!(Condition, var = "Combat"), tag!(Condition, var = "CanBeElusive")]);
            }),
        count("overrideBuffElusive", "Effect of Elusive (if not average):")
            .if_option("buffElusive")
            .tooltip("If you have a guaranteed source of Elusive, the strongest one will apply. \nYou can change this to see various buff values")
            .apply(|v, a| {
                let val = v.num();
                a.player("ElusiveEffect", T::Override, val, "Config", [tag!(GlobalEffect, effectType = "Buff")]);
            }),
        check("buffDivinity", "Do you have Divinity?")
            .if_cond("Divinity")
            .tooltip("This will enable the Divinity buff, which grants:\n\t50% more Elemental Damage\n\t20% less Elemental Damage taken")
            .apply(|_, a| {
                a.player("Condition:Divinity", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierDefiance", "Defiance:")
            .if_mult("Defiance")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:Defiance", T::Base, f64::min(val, 10.0), "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierRage", "^xFF9922Rage:")
            .if_player_flag("Condition:CanGainRage")
            .tooltip("Base Maximum ^xFF9922Rage ^7is 30, and inherently grants 1% More Attack Damage per 1 ^xFF9922Rage^7\nYou lose 5 ^xFF9922Rage ^7every second if you have not been Hit or gained ^xFF9922Rage ^7in the last 4 seconds.")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:RageStack", T::Base, val, "Config", [tag!(IgnoreCond), tag!(Condition, var = "Combat"), tag!(Condition, var = "CanGainRage")]);
            }),
        count("multiplierMinionRage", "Minion ^xFF9922Rage:")
            .if_minion_flag("Condition:CanGainRage")
            .tooltip("Sets the Minion's current Rage.\nRage is capped at Minion's Maximum Rage.")
            .apply(|v, a| {
                let val = v.num();
                a.player("MinionModifier", T::List, wrap_mod(create_mod("Multiplier:RageStack", T::Base, val, "Config", [tag!(IgnoreCond), tag!(Condition, var = "Combat"), tag!(Condition, var = "CanGainRage")])), "Config", []);
            }),
        count("multiplierCombo", "Combo:")
            .if_mult("ComboStacks")
            .tooltip("Some skills and effects require a certain Combo count to use.\nCombo is built by successfully Striking Enemies.")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:ComboStacks", T::Base, val, "Config", [tag!(IgnoreCond), tag!(Condition, var = "Combat")]);
            }),
        check("conditionLeeching", "Are you Leeching?")
            .if_cond("Leeching")
            .tooltip("You will automatically be considered to be Leeching if you have '^xE05030Life ^7Leech effects are not removed at Full ^xE05030Life^7',\nbut you can use this option to force it if necessary.")
            .apply(|_, a| {
                a.player("Condition:Leeching", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionLeechingLife", "Are you Leeching ^xE05030Life?")
            .if_cond("LeechingLife")
            .imply_cond("Leeching")
            .apply(|_, a| {
                a.player("Condition:LeechingLife", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:Leeching", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionLeechingEnergyShield", "Are you Leeching ^x88FFFFEnergy Shield?")
            .if_cond("LeechingEnergyShield")
            .imply_cond("Leeching")
            .apply(|_, a| {
                a.player("Condition:LeechingEnergyShield", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:Leeching", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionLeechingMana", "Are you Leeching ^x7070FFMana?")
            .if_cond("LeechingMana")
            .imply_cond("Leeching")
            .apply(|_, a| {
                a.player("Condition:LeechingMana", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:Leeching", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("minionsConditionLeechingEnergyShield", "Minion is Leeching ^x88FFFFEnergy Shield?")
            .if_minion_cond("LeechingEnergyShield")
            .apply(|_, a| {
                a.player("MinionModifier", T::List, wrap_mod(create_mod("Condition:LeechingEnergyShield", T::Flag, true, "Config", [])), "Config", []);
                a.player("MinionModifier", T::List, wrap_mod(create_mod("Condition:Leeching", T::Flag, true, "Config", [])), "Config", []);
            }),
        check("conditionUsingFlask", "Do you have a Flask active?")
            .if_cond("UsingFlask")
            .tooltip("This is automatically enabled if you have a flask active,\nbut you can use this option to force it if necessary.")
            .apply(|_, a| {
                a.player("Condition:UsingFlask", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionNoLifeFlaskUsesLeft", "Are you out of Life Flask uses?")
            .if_cond("NoLifeFlaskUsesLeft")
            .tooltip("This is automatically enabled if you have a flask active,\nbut you can use this option to force it if necessary.")
            .apply(|_, a| {
                a.player("Condition:NoLifeFlaskUsesLeft", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionUsingCharm", "Do you have a Charm active?")
            .if_cond("UsingCharm")
            .tooltip("This is automatically enabled if you have a charm active,\nbut you can use this option to force it if necessary.")
            .apply(|_, a| {
                a.player("Condition:UsingCharm", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionHaveTotem", "Do you have a Totem summoned?")
            .if_cond("HaveTotem")
            .tooltip("You will automatically be considered to have a Totem if your main skill is a Totem,\nbut you can use this option to force it if necessary.")
            .apply(|_, a| {
                a.player("Condition:HaveTotem", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionSummonedTotemRecently", "Have you Summoned a Totem Recently?")
            .if_cond("SummonedTotemRecently")
            .tooltip("You will automatically be considered to have Summoned a Totem Recently if your main skill is a Totem,\nbut you can use this option to force it if necessary.")
            .apply(|_, a| {
                a.player("Condition:SummonedTotemRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("TotemsSummoned", "# of Summoned Totems (if not maximum):")
            .if_stat("TotemsSummoned")
            .if_flag("totem")
            .imply_cond("HaveTotem")
            .tooltip("This also implies that you have a Totem summoned.\nThis will affect all 'per Summoned Totem' modifiers, even for non-Totem skills.")
            .apply(|v, a| {
                let val = v.num();
                a.player("TotemsSummoned", T::Override, val, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:HaveTotem", T::Flag, val >= 1.0, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionSummonedGolemInPast8Sec", "Summoned Golem in past 8 Seconds?")
            .if_cond("SummonedGolemInPast8Sec")
            .imply_cond("SummonedGolemInPast10Sec")
            .apply(|_, a| {
                a.player("Condition:SummonedGolemInPast8Sec", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionSummonedGolemInPast10Sec", "Summoned Golem in past 10 Seconds?")
            .if_cond("SummonedGolemInPast10Sec")
            .apply(|_, a| {
                a.player("Condition:SummonedGolemInPast10Sec", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("companionInPresence", "Is a Companion in your Presence?")
            .if_skill_type(&[SkillType::CreatesCompanion])
            .default_state(true)
            .apply(|_, a| {
                a.player("Condition:CompanionInPresence", T::Flag, true, "Config", [tag!(Condition, var = "HaveCompanion")]);
            }),
        count("multiplierNearbyAlly", "# of Nearby Allies:")
            .if_mult("NearbyAlly")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:NearbyAlly", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierNearbyCorpse", "# of Nearby Corpses:")
            .if_mult("NearbyCorpse")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:NearbyCorpse", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierSummonedMinion", "# of Summoned Minions (if not maximum):")
            .if_mult("SummonedMinion")
            .tooltip("Use this to override the count if you do not have all your minions summoned")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:SummonedMinion", T::Override, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierMinionsInPresence", "# of Minions in your Presence:")
            .if_mult("MinionPresenceCount")
            .tooltip("Use this to override the count if you do not have all your minions summoned")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:MinionPresenceCount", T::Override, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionOnConsecratedGround", "Are you on Consecrated Ground?")
            .tooltip("In addition to allowing any 'while on Consecrated Ground' modifiers to apply,\nConsecrated Ground grants 5% ^xE05030Life ^7Regeneration to players and allies.")
            .apply(|_, a| {
                a.player("Condition:OnConsecratedGround", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player_mod(Mod::new("MinionModifier", T::List, wrap_mod(create_mod("Condition:OnConsecratedGround", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]))));
            }),
        check("conditionOnCausticGround", "Are you on Caustic Ground?")
            .if_cond("OnCausticGround")
            .apply(|_, a| {
                a.player("Condition:OnCausticGround", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionOnFungalGround", "Are you on Fungal Ground?")
            .if_cond(["OnFungalGround", "CreateFungalGround"])
            .tooltip("Allies on your Fungal Ground gain +25% ^xD02090Chaos ^7Resistance.")
            .apply(|_, a| {
                a.player("Condition:OnFungalGround", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionOnBurningGround", "Are you on ^xB97123Burning ^7Ground?")
            .if_cond("OnBurningGround")
            .imply_cond("Burning")
            .tooltip("This also implies that you are ^xB97123Burning.")
            .apply(|_, a| {
                a.player("Condition:OnBurningGround", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:Burning", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionOnIgnitedGround", "Are you on ^xB97123Ignited ^7Ground?")
            .if_cond("OnIgnitedGround")
            .imply_cond("Ignited")
            .tooltip("This also implies that you are ^xB97123Ignited.")
            .apply(|_, a| {
                a.player("Condition:OnIgnitedGround", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:Ignited", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionOnChilledGround", "Are you on ^x3F6DB3Chilled ^7Ground?")
            .if_cond("OnChilledGround")
            .imply_cond("Chilled")
            .tooltip("This also implies that you are ^x3F6DB3Chilled.")
            .apply(|_, a| {
                a.player("Condition:OnChilledGround", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:Chilled", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("conditionOnShockedGround", "Are you on ^xADAA47Shocked ^7Ground?")
            .if_cond("OnShockedGround")
            .imply_cond("Shocked")
            .tooltip("This also implies that you are ^xADAA47Shocked.")
            .apply(|_, a| {
                a.player("Condition:OnShockedGround", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.player("Condition:Shocked", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
    ]);
}
