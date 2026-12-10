//! Config options: General.

use super::*;
use pob_core::ModType as T;

pub(super) fn rows(r: &mut Vec<ConfigOption>) {
    r.extend([
        section("General", 1),
        list("resistancePenalty", "Elemental Resistance penalty:", vec![ch(0.0, "Act 1 (0%)"), ch(-10.0, "Act 2 (-10%)"), ch(-20.0, "Act 3 (-20%)"), ch(-30.0, "Act 4 (-30%)"), ch(-40.0, "Act 5 (-40%)"), ch(-50.0, "Act 6 (-50%)"), ch(-60.0, "Endgame (-60%)")])
            .default_index(7),
        count("detonateDeadCorpseLife", "Enemy Corpse ^xE05030Life:")
            .if_skill_data("explodeCorpse")
            .tooltip(corpse_life_tooltip())
            .apply(|v, a| {
                let val = v.num();
                a.player("SkillData", T::List, key_value("corpseLife", val), "Config", []);
            }),
        count("multiplierCurrentManaPercentage", "Current ^x7070FFMana^7 %:")
            .if_skill_data("currentManaPercentage")
            .default_state(100.0)
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:CurrentManaPercentage", T::Base, val.clamp(0.0, 100.0), "Config", []);
            }),
        count("conditionStationary", "Time spent stationary")
            .if_cond("Stationary")
            .tooltip("Applies mods that use `while stationary` and `per / every second while stationary`")
            .apply(|v, a| {
                // Older builds stored this option as a boolean.
                let val = match v {
                    ConfigValue::Bool(b) => f64::from(u8::from(*b)),
                    other => other.num(),
                };
                let sanitized = f64::max(0.0, val);
                a.player("Multiplier:StationarySeconds", T::Base, sanitized, "Config", []);
                if sanitized > 0.0 {
                    a.player("Condition:Stationary", T::Flag, true, "Config", []);
                }
            }),
        check("conditionMoving", "Are you always moving?")
            .if_cond("Moving")
            .apply(|_, a| {
                a.player("Condition:Moving", T::Flag, true, "Config", []);
            }),
        check("conditionFullLife", "Are you always on Full ^xE05030Life?")
            .if_cond("FullLife")
            .apply(|_, a| {
                a.player("Condition:FullLife", T::Flag, true, "Config", []);
            }),
        check("conditionLowLife", "Are you always on Low ^xE05030Life?")
            .if_cond("LowLife")
            .apply(|_, a| {
                a.player("Condition:LowLife", T::Flag, true, "Config", []);
            }),
        check("conditionFullMana", "Are you always on Full ^x7070FFMana?")
            .if_cond("FullMana")
            .apply(|_, a| {
                a.player("Condition:FullMana", T::Flag, true, "Config", []);
            }),
        check("conditionLowMana", "Are you always on Low ^x7070FFMana?")
            .if_cond("LowMana")
            .tooltip("You will automatically be considered to be on Low ^x7070FFMana ^7if you have at least 50% ^x7070FFmana ^7reserved,\nbut you can use this option to force it if necessary.")
            .apply(|_, a| {
                a.player("Condition:LowMana", T::Flag, true, "Config", []);
            }),
        check("conditionFullEnergyShield", "Are you always on Full ^x88FFFFEnergy Shield?")
            .if_cond("FullEnergyShield")
            .apply(|_, a| {
                a.player("Condition:FullEnergyShield", T::Flag, true, "Config", []);
            }),
        check("conditionLowEnergyShield", "Are you always on Low ^x88FFFFEnergy Shield?")
            .if_cond("LowEnergyShield")
            .tooltip("You will automatically be considered to be on Low ^x88FFFFEnergy Shield ^7if you have at least 50% ^x88FFFFES ^7reserved,\nbut you can use this option to force it if necessary.")
            .apply(|_, a| {
                a.player("Condition:LowEnergyShield", T::Flag, true, "Config", []);
            }),
        check("conditionHaveEnergyShield", "Do you always have ^x88FFFFEnergy Shield?")
            .if_cond("HaveEnergyShield")
            .apply(|_, a| {
                a.player("Condition:HaveEnergyShield", T::Flag, true, "Config", []);
            }),
        count("multiplierCurrentEnergyShield", "Current ^x88FFFFEnergy Shield^7 percentage:")
            .if_cond("UseCurrentEnergyShield")
            .placeholder(100.0)
            .tooltip("Used in calculations for ^xAF6025Silks of Veneration^7 and ^xAF6025The Mutable Star^7.\nOverflowed ^x88FFFFEnergy Shield^7 is allowed, up to 150%.")
            .apply(|v, a| {
                let val = v.num();
                a.player("Condition:UseCurrentEnergyShield", T::Flag, true, "Config", []);
                a.player("Multiplier:CurrentEnergyShield", T::Base, val, "Config", []);
            }),
        check("conditionLowRunicWard", "Are you on low ^xFFFF77Runic Ward?")
            .if_cond("LowRunicWard")
            .tooltip("You are on Low ^xFFFF77Runic Ward^7 if you have 35% of your maximum ^xFFFF77Runic Ward^7 or less.")
            .apply(|_, a| {
                a.player("Condition:LowRunicWard", T::Flag, true, "Config", []);
                a.player("Condition:MissingRunicWard", T::Flag, true, "Config", []);
            }),
        check("conditionMissingRunicWard", "Are you missing ^xFFFF77Runic Ward?")
            .if_cond("MissingRunicWard")
            .apply(|_, a| {
                a.player("Condition:MissingRunicWard", T::Flag, true, "Config", []);
            }),
        check("conditionNoRunicWard", "Do you have no ^xFFFF77Runic Ward?")
            .if_cond("NoRunicWard")
            .apply(|_, a| {
                a.player("Condition:NoRunicWard", T::Flag, true, "Config", []);
                a.player("Condition:LowRunicWard", T::Flag, true, "Config", []);
                a.player("Condition:MissingRunicWard", T::Flag, true, "Config", []);
            }),
        check("minionsConditionFullLife", "Are your Minions always on Full ^xE05030Life?")
            .if_minion_cond("FullLife")
            .apply(|_, a| {
                a.player("MinionModifier", T::List, wrap_mod(create_mod("Condition:FullLife", T::Flag, true, "Config", [])), "Config", []);
            }),
        check("minionsConditionFullEnergyShield", "Minion is always on Full ^x88FFFFEnergy Shield?")
            .if_minion_cond("FullEnergyShield")
            .apply(|_, a| {
                a.player("MinionModifier", T::List, wrap_mod(create_mod("Condition:FullEnergyShield", T::Flag, true, "Config", [])), "Config", []);
            }),
        check("minionsConditionCreatedRecently", "Have your Minions been created Recently?")
            .if_cond("MinionsCreatedRecently")
            .apply(|_, a| {
                a.player("Condition:MinionsCreatedRecently", T::Flag, true, "Config", []);
            }),
        list("ailmentMode", "Ailment calculation mode:", vec![ch("AVERAGE", "Average"), ch("CRIT", "Crits Only")])
            .tooltip("Controls how the base damage for applying Ailments is calculated:\n\tAverage: damage is based on the average application, including both crits and non-crits\n\tCrits Only: damage is based solely on Ailments inflicted with crits"),
        list("cooldownMode", "Cooldown calculation mode:", vec![ch("BASE", "Base"), ch("AVERAGE", "Average")])
            .tooltip("Controls how the cooldown for skills is calculated:\n\tBase: The cooldown is calculated with normal behavior.\n\tAverage: The cooldown is adjusted to reflect the average time between uses, factoring in effects such as a chance to not consume a cooldown."),
        list("physMode", "Random element mode:", vec![ch("AVERAGE", "Average"), ch("FIRE", "^xB97123Fire"), ch("COLD", "^x3F6DB3Cold"), ch("LIGHTNING", "^xADAA47Lightning")])
            .if_flag("randomPhys")
            .tooltip("Controls how modifiers which choose a random element will function.\n\tAverage: Modifiers will grant one third of their value to ^xB97123Fire^7, ^x3F6DB3Cold^7, and ^xADAA47Lightning ^7simultaneously\n\t^xB97123Fire ^7/ ^x3F6DB3Cold ^7/ ^xADAA47Lightning^7: Modifiers will grant their full value as the specified element\nIf a modifier chooses between just two elements, the full value can only be given as those two elements."),
        list("lifeRegenMode", "^xE05030Life ^7regen calculation mode:", vec![ch("MIN", "Minimum"), ch("AVERAGE", "Average"), ch("FULL", "Burst")])
            .if_cond(["LifeRegenBurstAvg", "LifeRegenBurstFull"])
            .tooltip("Controls how ^xE05030Life ^7regeneration is calculated:\n\tMinimum: does not include burst regen\n\tAverage: includes burst regen, averaged based on uptime\n\tBurst: includes full burst regen")
            .apply(|v, a| {
                let val = v.str();
                if val == "AVERAGE" {
                    a.player("Condition:LifeRegenBurstAvg", T::Flag, true, "Config", []);
                } else if val == "FULL" {
                    a.player("Condition:LifeRegenBurstFull", T::Flag, true, "Config", []);
                }
            }),
        list("resourceGainMode", "Resource gain calculation mode:", vec![ch("MIN", "Minimum"), ch("AVERAGE", "Average"), ch("MAX", "Maximum")])
            .if_cond("AverageResourceGain")
            .default_index(2)
            .tooltip("Controls how resource on hit/kill is calculated:\n\tMinimum: does not include chances\n\tAverage: includes chance gains, averaged based on uptime\n\tMaximum: treats all chances as certain")
            .apply(|v, a| {
                let val = v.str();
                if val == "AVERAGE" {
                    a.player("Condition:AverageResourceGain", T::Flag, true, "Config", []);
                } else if val == "MAX" {
                    a.player("Condition:MaxResourceGain", T::Flag, true, "Config", []);
                }
            }),
        list("EHPUnluckyWorstOf", "EHP calc unlucky:", vec![ch(1.0, "Average"), ch(2.0, "Unlucky"), ch(4.0, "Very Unlucky")])
            .tooltip("Sets the EHP calc to pretend its unlucky and reduce the effects of random events such as\n\tBlock/Spell Block Chance\n\tDodge/Spell Dodge Chance\n\tSpell Suppression Chance\n\tAvoidance Chance"),
        check("DisableEHPGainOnBlock", "Disable EHP gain on block/suppress:")
            .if_mod(["LifeOnBlock", "ManaOnBlock", "WardOnBlock", "EnergyShieldOnBlock", "EnergyShieldOnSpellBlock", "LifeOnSuppress", "EnergyShieldOnSuppress"])
            .tooltip("Sets the EHP calc to not apply gain on block and suppress effects"),
        list("armourCalculationMode", "Armour calculation mode:", vec![ch("MIN", "Minimum"), ch("AVERAGE", "Average"), ch("MAX", "Maximum")])
            .if_cond(["ArmourMax", "ArmourAvg"])
            .tooltip("Controls how Defending with Double Armour is calculated:\n\tMinimum: never Defend with Double Armour\n\tAverage: Damage Reduction from Defending with Double Armour is proportional to chance\n\tMaximum: always Defend with Double Armour\nThis setting has no effect if you have 100% chance to Defend with Double Armour.")
            .apply(|v, a| {
                let val = v.str();
                if val == "MAX" {
                    a.player("Condition:ArmourMax", T::Flag, true, "Config", []);
                } else if val == "AVERAGE" {
                    a.player("Condition:ArmourAvg", T::Flag, true, "Config", []);
                }
            }),
        list("warcryMode", "Boosted calc mode:", vec![ch("AVERAGE", "Average"), ch("MAX", "Max Hit")])
            .tooltip("Controls how ancestrally boosted attacks are calculated:\nAverage: Averages out Boost usage with cast time, attack speed and cooldown.\nMax Hit: Shows maximum hit for lining up all sources of ancestral boost.")
            .apply(|v, a| {
                let val = v.str();
                if val == "MAX" {
                    a.player("Condition:WarcryMaxHit", T::Flag, true, "Config", []);
                }
            }),
        check("EVBypass", "Disable Emperor's Vigilance Bypass")
            .if_cond("EVBypass")
            .apply(|_, a| {
                a.player("Condition:EVBypass", T::Flag, true, "Config", []);
            }),
        check("ignoreItemDisablers", "Don't disable items")
            .if_tag_type("DisablesItem")
            .tooltip("Ignore the effects of things which disable items, like Bringer of Rain"),
        check("ignoreJewelLimits", "Ignore Jewel Limits")
            .tooltip("Ignore the limits on jewels"),
    ]);
}

fn corpse_life_tooltip() -> String {
    let life = |level| {
        let table = pob_data::global().misc.get("monsterLifeTable");
        table.map_or_else(String::new, |t| t.idx(level).to_lua_string())
    };
    format!(
        "Sets the maximum ^xE05030life ^7of the target corpse for Detonate Dead and similar skills.\nFor reference, a level 70 monster has {} base ^xE05030life^7, and a level 80 monster has {}.",
        life(70),
        life(80)
    )
}
