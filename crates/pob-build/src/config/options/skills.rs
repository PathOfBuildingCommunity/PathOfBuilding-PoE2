//! Config options: Skill options (part 1 of 2).

use super::*;
use pob_core::ModType as T;
use pob_core::modifier::fmt_num;
use pob_core::{Mod, tag};

pub(super) fn rows(r: &mut Vec<ConfigOption>) {
    r.extend([
        section("Skill Options", 2),
        heading("Arcane Cloak:")
            .if_skill("Arcane Cloak"),
        check("arcaneCloakUsedRecentlyCheck", "Include in ^x7070FFMana ^7spent Recently?")
            .if_skill("Arcane Cloak")
            .tooltip("When enabled, the mana spent by Arcane Cloak used at full mana \nwill be added to the value provided in # of ^x7070FFMana ^7spent Recently.")
            .apply(|_, a| {
                a.player("Condition:ArcaneCloakUsedRecently", T::Flag, true, "Config", []);
            }),
        heading("Arc:")
            .if_skill("Arc"),
        check("arcLightningInfused", "Lightning Infused?")
            .if_skill("Arc")
            .apply(|_, a| {
                a.player("Condition:ArcLightningInfused", T::Flag, true, "Config", [tag!(Condition, var = "CannotConsumeInfusion", neg = true)]);
            }),
        heading("Eldritch Empowerment:")
            .if_flag("EldritchEmpowerment"),
        check("eldritchEmpowermentSacrifice", "Are you Sacrificing?")
            .tooltip("Sacrifice 5% ^x88FFFFEnergy Shield^7 when you cast a Spell to give that Spell 30% more Damage.")
            .if_flag("EldritchEmpowerment")
            .apply(|_, a| {
                a.player("Condition:EldritchEmpowermentSacrifice", T::Flag, true, "Config", []);
            }),
        heading("Unwilling Offering:")
            .if_flag("UnwillingOffering"),
        count("unwillingOfferingPower", "Power of Culled Enemy?")
            .tooltip("Offerings created by culling enemies gain 1% increased effect per Power.\nUnique enemies always have 20 Power.")
            .if_flag("UnwillingOffering")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:UnwillingOfferingPower", T::Base, val, "Config", []);
            }),
        heading("Aspect of the Avian:")
            .if_skill("Aspect of the Avian"),
        check("aspectOfTheAvianAviansMight", "Is Avian's Might active?")
            .if_skill("Aspect of the Avian")
            .apply(|_, a| {
                a.player("Condition:AviansMightActive", T::Flag, true, "Config", []);
            }),
        check("aspectOfTheAvianAviansFlight", "Is Avian's Flight active?")
            .if_skill("Aspect of the Avian")
            .apply(|_, a| {
                a.player("Condition:AviansFlightActive", T::Flag, true, "Config", []);
            }),
        heading("Aspect of the Cat:")
            .if_skill("Aspect of the Cat"),
        check("aspectOfTheCatCatsStealth", "Is Cat's Stealth active?")
            .if_skill("Aspect of the Cat")
            .apply(|_, a| {
                a.player("Condition:CatsStealthActive", T::Flag, true, "Config", []);
            }),
        check("aspectOfTheCatCatsAgility", "Is Cat's Agility active?")
            .if_skill("Aspect of the Cat")
            .apply(|_, a| {
                a.player("Condition:CatsAgilityActive", T::Flag, true, "Config", []);
            }),
        heading("Aspect of the Crab:")
            .if_skill("Aspect of the Crab"),
        count("overrideCrabBarriers", "# of Crab Barriers (if not maximum):")
            .if_skill("Aspect of the Crab")
            .apply(|v, a| {
                let val = v.num();
                a.player("CrabBarriers", T::Override, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        heading("Aspect of the Spider:")
            .if_skill("Aspect of the Spider"),
        count("aspectOfTheSpiderWebStacks", "# of Spider's Web Stacks:")
            .if_skill("Aspect of the Spider")
            .apply(|v, a| {
                let val = v.num();
                a.player("ExtraSkillMod", T::List, wrap_mod(Mod::new("Multiplier:SpiderWebApplyStack", T::Base, val)), "Config", [tag!(SkillName, skillName = "Aspect of the Spider")]);
            }),
        heading("Banner Skills:")
            .if_skill(["Dread Banner", "War Banner", "Defiance Banner"]),
        check("bannerPlanted", "Is Banner Planted?")
            .if_skill(["Dread Banner", "War Banner", "Defiance Banner"])
            .apply(|_, a| {
                a.player("Condition:BannerPlanted", T::Flag, true, "Config", []);
            }),
        count("bannerValour", "Banner Valour:")
            .tooltip("The amount of valour consumed for the placed banner")
            .if_skill(["Dread Banner", "War Banner", "Defiance Banner"])
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:ValourStacks", T::Base, val, "Config", [tag!(IgnoreCond), tag!(Condition, var = "Combat")]);
            }),
        heading("Unbound Avatar:")
            .if_skill("Unbound Avatar"),
        check("Unbound", "Are you Unbound?")
            .if_skill("Unbound Avatar")
            .apply(|_, a| {
                a.player("Condition:Unbound", T::Flag, true, "Config", []);
            }),
        heading("Bladestorm:")
            .if_skill("Bladestorm")
            .transfigured(),
        check("bladestormInBloodstorm", "Are you in a Bloodstorm?")
            .if_skill("Bladestorm")
            .transfigured()
            .apply(|_, a| {
                a.player("Condition:BladestormInBloodstorm", T::Flag, true, "Config", [tag!(SkillName, skillName = "Bladestorm", includeTransfigured = true)]);
            }),
        check("bladestormInSandstorm", "Are you in a Sandstorm?")
            .if_skill("Bladestorm")
            .transfigured()
            .apply(|_, a| {
                a.player("Condition:BladestormInSandstorm", T::Flag, true, "Config", [tag!(SkillName, skillName = "Bladestorm", includeTransfigured = true)]);
            }),
        heading("Blood Sacrament:")
            .if_skill("Blood Sacrament"),
        check("bloodSacramentReservationEHP", "Count Skill Reservation towards eHP?")
            .if_skill("Blood Sacrament")
            .tooltip("Use this option to disable the skill reservation factoring into eHP calculations")
            .apply(|_, a| {
                a.player("Condition:BloodSacramentReservationEHP", T::Flag, true, "Config", []);
            }),
        heading("Brand Skills:")
            .if_skill(["Armageddon Brand", "Storm Brand", "Arcanist Brand", "Penance Brand", "Wintertide Brand"])
            .transfigured(),
        count("ActiveBrands", "# of active Brands:")
            .if_skill(["Armageddon Brand", "Storm Brand", "Arcanist Brand", "Penance Brand", "Wintertide Brand"])
            .transfigured()
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:ConfigActiveBrands", T::Base, val, "Config", []);
            }),
        count("BrandsAttachedToEnemy", "# of Brands attached to the enemy:")
            .if_enemy_mult("BrandsAttached")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:ConfigBrandsAttachedToEnemy", T::Base, val, "Config", []);
            }),
        check("targetBrandedEnemy", "Skill is targeting the Branded enemy")
            .if_cond("TargetingBrandedEnemy")
            .default_state(true)
            .apply(|_, a| {
                a.player("Condition:TargetingBrandedEnemy", T::Flag, true, "Config", []);
            }),
        check("BrandsInLastQuarter", "Last 25% of attached duration?")
            .if_cond("BrandLastQuarter")
            .apply(|_, a| {
                a.player("Condition:BrandLastQuarter", T::Flag, true, "Config", []);
                a.player("Condition:BrandLastHalf", T::Flag, true, "Config", []);
            }),
        check("BrandsInLastHalf", "Last 50% of attached duration?")
            .if_cond("BrandLastHalf")
            .apply(|_, a| {
                a.player("Condition:BrandLastHalf", T::Flag, true, "Config", []);
            }),
        heading("Carrion Golem:")
            .if_skill("Summon Carrion Golem")
            .transfigured(),
        count("carrionGolemNearbyMinion", "# of Nearby Non-Golem Minions:")
            .if_skill("Summon Carrion Golem")
            .transfigured()
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:NearbyNonGolemMinion", T::Base, val, "Config", []);
            }),
        check("carrionGolemEqualsChaosGolem", "# Carrion Golem = # Chaos Golem:")
            .if_cond("CarrionEqualChaosGolem")
            .if_skill("Summon Chaos Golem")
            .transfigured()
            .apply(|_, a| {
                a.player("Condition:CarrionEqualChaosGolem", T::Flag, true, "Config", []);
            }),
        check("chaosGolemEqualsStoneGolem", "# Chaos Golem = # Stone Golem:")
            .if_cond("ChaosEqualStoneGolem")
            .if_skill("Summon Stone Golem")
            .transfigured()
            .apply(|_, a| {
                a.player("Condition:ChaosEqualStoneGolem", T::Flag, true, "Config", []);
            }),
        check("stoneGolemEqualsCarrionGolem", "# Stone Golem = # Carrion Golem:")
            .if_cond("StoneEqualCarrionGolem")
            .if_skill("Summon Carrion Golem")
            .transfigured()
            .apply(|_, a| {
                a.player("Condition:StoneEqualCarrionGolem", T::Flag, true, "Config", []);
            }),
        heading("Clash Support:")
            .if_skill("Clash"),
        check("clashCondition", "Enemy ^xE05030Life ^7% higher than Player?")
            .if_skill("Clash")
            .tooltip("Does the Enemy have a higher percentage of ^xE05030Life ^7remaining than the player")
            .apply(|_, a| {
                a.player("Condition:EnemyHigherLifePercent", T::Flag, true, "Config", []);
            }),
        heading("Cold Snap:")
            .if_skill("Cold Snap")
            .transfigured(),
        check("ColdSnapBypassCD", "Bypass CD?")
            .if_skill("Cold Snap")
            .transfigured()
            .apply(|_, a| {
                a.player("CooldownRecovery", T::Override, 0.0, "Config", [tag!(SkillName, skillName = "Cold Snap", includeTransfigured = true)]);
            }),
        heading("Consecrated Path of Endurance:")
            .if_skill("Consecrated Path of Endurance"),
        check("ConcPathBypassCD", "Bypass CD?")
            .if_skill("Consecrated Path of Endurance")
            .default_state(true)
            .apply(|_, a| {
                a.player("CooldownRecovery", T::Override, 0.0, "Config", [tag!(SkillName, skillName = "Consecrated Path of Endurance")]);
            }),
        heading("Drain Ailments:")
            .if_skill("Drain Ailments"),
        check("conditionAilmentConsumed", "Consumed an Ailment?")
            .if_skill("Drain Ailments")
            .apply(|_, a| {
                a.player("Condition:AilmentConsumed", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        heading("Elemental Discharge:")
            .if_skill("Elemental Discharge"),
        check("conditionIgniteConsumed", "Consumed Ignite")
            .if_skill("Elemental Discharge")
            .apply(|_, a| {
                a.player("Condition:IgniteConsumed", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionFreezeConsumed", "Consumed Freeze")
            .if_skill("Elemental Discharge")
            .apply(|_, a| {
                a.player("Condition:FreezeConsumed", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("conditionShockConsumed", "Consumed Shock")
            .if_skill("Elemental Discharge")
            .apply(|_, a| {
                a.player("Condition:ShockConsumed", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        heading("Corrupting Cry:")
            .if_gem_family("Corrupting Cry"),
        count("conditionCorruptingCryStages", "# of Corrupted Blood stacks:")
            .if_gem_family("Corrupting Cry")
            .placeholder(10.0)
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:CorruptingCryStageAfterFirst", T::Base, val - 1.0, "Config", [tag!(Condition, var = "Effective")]);
            }),
        heading("Cruelty:")
            .if_skill("Cruelty"),
        count("overrideCruelty", "Damage % (if not maximum):")
            .if_skill("Cruelty")
            .tooltip("Cruelty is a buff provided by Cruelty Support which grants\nup to 40% more damage over time to the skills it supports.")
            .apply(|v, a| {
                let val = v.num();
                a.player("Cruelty", T::Override, f64::min(val, 40.0), "Config", [tag!(Condition, var = "Combat")]);
            }),
        heading("Cyclone:")
            .if_skill("Cyclone")
            .transfigured(),
        check("channellingCycloneCheck", "Are you Channelling Cyclone?")
            .if_skill("Cyclone")
            .transfigured()
            .apply(|_, a| {
                a.player("Condition:ChannellingCyclone", T::Flag, true, "Config", []);
            }),
        heading("Dark Pact:")
            .if_skill("Dark Pact"),
        count("darkPactSkeletonLife", "Skeleton ^xE05030Life:")
            .if_skill("Dark Pact")
            .tooltip("Sets the maximum ^xE05030Life ^7of the Skeleton that is being targeted.")
            .apply(|v, a| {
                let val = v.num();
                a.player("SkillData", T::List, key_value("skeletonLife", val), "Config", [tag!(SkillName, skillName = "Dark Pact")]);
            }),
        heading("Demon Form:")
            .if_skill("Demon Form"),
        check("inDemonForm", "Are you in Demon Form?")
            .if_skill("Demon Form")
            .default_state(true)
            .tooltip("Players need a minimum of 2 ^xE05030Life ^7to enter Demon Form, so you cannot use it with Chaos Inoculation")
            .apply(|_, a| {
                a.player("Condition:DemonForm", T::Flag, true, "Config", [tag!(StatThreshold, stat = "Life", threshold = 2.0)]);
            }),
        count("demonFormStacks", "Demonflame Stacks")
            .if_skill("Demon Form")
            .placeholder(10.0)
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:DemonFlameStacks", T::Base, val, "Config", [tag!(Condition, var = "DemonForm")]);
            }),
        heading("Embrace Madness:")
            .if_skill("Embrace Madness"),
        check("embraceMadnessActive", "Is Embrace Madness active?")
            .if_skill("Embrace Madness")
            .apply(|_, a| {
                a.player("Condition:AffectedByGloriousMadness", T::Flag, true, "Config", []);
            }),
        heading("Eye of Winter:")
            .if_skill("Eye of Winter"),
        check("eyeOfWinterCold", "Eye of Winter gained ^x3F6DB3Cold^7 Damage:")
            .if_skill("Eye of Winter")
            .tooltip("Eye of Winter has passed over ^x3F6DB3Cold^7 Ground Effect or Orb.")
            .apply(|_, a| {
                a.player("Condition:EyeOfWinterCold", T::Flag, true, "Config", []);
            }),
        check("eyeOfWinterFire", "Eye of Winter gained ^xB97123Fire^7 Damage:")
            .if_skill("Eye of Winter")
            .tooltip("Eye of Winter has passed over ^xB97123Fire^7 Ground Effect or Orb.")
            .apply(|_, a| {
                a.player("Condition:EyeOfWinterFire", T::Flag, true, "Config", []);
            }),
        check("eyeOfWinterLightning", "Eye of Winter gained ^xADAA47Lightning^7 Damage:")
            .if_skill("Eye of Winter")
            .tooltip("Eye of Winter has passed over ^xADAA47Lightning^7 Ground Effect or Orb.")
            .apply(|_, a| {
                a.player("Condition:EyeOfWinterLightning", T::Flag, true, "Config", []);
            }),
        count0("touchedDebuffsCount", "Glorious Madness Stacks")
            .if_option("embraceMadnessActive")
            .default_state(10.0)
            .tooltip("Glorious Madness Stacks grants:\n\tEroding Touch: 6% inc Damage Taken per stack\n\tParalysing Touch: 6% reduced Action Speed per stack\n\tDiluting Touch: 9% reduced Flask charges gained and 9% reduced Flask Effect per stack\n\tWasting Touch: 9% reduced ^xE05030Life ^7and ^x88FFFFEnergy Shield ^7recovery rate per stack")
            .apply(|v, a| {
                let val = v.num();
                let val = f64::min(val, 10.0);
                a.player("DamageTaken", T::Inc, val * 6.0, &format!("{} Eroding Touch Stacks", fmt_num(val)), [tag!(GlobalEffect, effectType = "Debuff"), tag!(Condition, var = "AffectedByGloriousMadness")]);
                a.player("ActionSpeed", T::Inc, -val * 6.0, &format!("{} Paralysing Touch Stacks", fmt_num(val)), [tag!(GlobalEffect, effectType = "Debuff"), tag!(Condition, var = "AffectedByGloriousMadness")]);
                a.player("FlaskChargesGained", T::Inc, -val * 9.0, &format!("{} Diluting Touch Stacks", fmt_num(val)), [tag!(GlobalEffect, effectType = "Debuff"), tag!(Condition, var = "AffectedByGloriousMadness")]);
                a.player("FlaskEffect", T::Inc, -val * 9.0, &format!("{} Diluting Touch Stacks", fmt_num(val)), [tag!(GlobalEffect, effectType = "Debuff"), tag!(Condition, var = "AffectedByGloriousMadness")]);
                a.player("LifeRecoveryRate", T::Inc, -val * 9.0, &format!("{} Wasting Touch Stacks", fmt_num(val)), [tag!(GlobalEffect, effectType = "Debuff"), tag!(Condition, var = "AffectedByGloriousMadness")]);
                a.player("EnergyShieldRecoveryRate", T::Inc, -val * 9.0, &format!("{} Wasting Touch Stacks", fmt_num(val)), [tag!(GlobalEffect, effectType = "Debuff"), tag!(Condition, var = "AffectedByGloriousMadness")]);
            }),
        heading("Flame Wall:")
            .if_skill("Flame Wall"),
        check("flameWallAddedDamage", "Projectile Travelled through?")
            .if_skill("Flame Wall")
            .apply(|_, a| {
                a.player("Condition:FlameWallAddedDamage", T::Flag, true, "Config", []);
            }),
        check("flameWallInfused", "Lightning Infused?")
            .if_option("flameWallAddedDamage")
            .apply(|_, a| {
                a.player("Condition:FlameWallInfused", T::Flag, true, "Config", [tag!(Condition, var = "FlameWallAddedDamage")]);
            }),
        heading("Flicker Strike:")
            .if_skill("Flicker Strike")
            .transfigured(),
        check("FlickerStrikeBypassCD", "Bypass CD?")
            .if_skill("Flicker Strike")
            .transfigured()
            .default_state(true)
            .apply(|_, a| {
                a.player("CooldownRecovery", T::Override, 0.0, "Config", [tag!(SkillName, skillName = "Flicker Strike", includeTransfigured = true)]);
            }),
        list("elementalConfluxElement", "Elemental Conflux Element:", vec![ch(1.0, "Average"), ch(2.0, "Lightning"), ch(3.0, "Cold"), ch(4.0, "Fire")])
            .if_skill("Elemental Conflux")
            .default_index(1)
            .apply(|v, a| {
                let val = v.num();
                let mut cold_multiplier = 0.0;
                let mut fire_multiplier = 0.0;
                let mut lightning_multiplier = 0.0;
                if val == 1.0 {
                    cold_multiplier = 3.0;
                    fire_multiplier = 3.0;
                    lightning_multiplier = 3.0;
                } else if val == 2.0 {
                    lightning_multiplier = 1.0;
                } else if val == 3.0 {
                    cold_multiplier = 1.0;
                } else if val == 4.0 {
                    fire_multiplier = 1.0;
                }
                a.player("Multiplier:ElementalConfluxLightningEffect", T::Base, lightning_multiplier, "Config", [tag!(GlobalEffect)]);
                a.player("Multiplier:ElementalConfluxColdEffect", T::Base, cold_multiplier, "Config", [tag!(GlobalEffect)]);
                a.player("Multiplier:ElementalConfluxFireEffect", T::Base, fire_multiplier, "Config", [tag!(GlobalEffect)]);
            }),
        heading("Fresh Meat:")
            .if_skill("Fresh Meat"),
        check("freshMeatBuffs", "Is Fresh Meat active?")
            .if_skill("Fresh Meat")
            .apply(|_, a| {
                a.player("Condition:FreshMeatActive", T::Flag, true, "Config", []);
            }),
        heading("Frost Shield:")
            .if_skill("Frost Shield"),
        count("frostShieldStages", "Stages:")
            .if_skill("Frost Shield")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:FrostShieldStage", T::Base, val, "Config", []);
            }),
        heading("Greater Harbinger of Time:")
            .if_skill("Summon Greater Harbinger of Time"),
        check("greaterHarbingerOfTimeSlipstream", "Is Slipstream active?:")
            .if_skill("Summon Greater Harbinger of Time")
            .tooltip("Greater Harbinger of Time Slipstream buff grants:\n10% increased Action Speed\nBuff affects the player and allies\nBuff has a base duration of 8s with a 10s Cooldown")
            .apply(|_, a| {
                a.player("Condition:GreaterHarbingerOfTime", T::Flag, true, "Config", []);
            }),
        heading("Harbinger of Time:")
            .if_skill("Summon Harbinger of Time"),
        check("harbingerOfTimeSlipstream", "Is Slipstream active?:")
            .if_skill("Summon Harbinger of Time")
            .tooltip("Harbinger of Time Slipstream buff grants:\n10% increased Action Speed\nBuff affects the player, allies and enemies in a small radius\nBuff has a base duration of 8s with a 20s Cooldown")
            .apply(|_, a| {
                a.player("Condition:HarbingerOfTime", T::Flag, true, "Config", []);
            }),
        heading("Hex:")
            .if_skill_flag("hex")
            .if_mult("MaxDoom"),
        count("multiplierHexDoom", "Doom on Hex:")
            .if_skill_flag("hex")
            .if_mult("MaxDoom")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:HexDoomStack", T::Base, val, "Config", []);
            }),
        heading("Herald of Agony:")
            .if_skill("Herald of Agony"),
        count("heraldOfAgonyVirulenceStack", "# of Virulence Stacks:")
            .if_skill("Herald of Agony")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:VirulenceStack", T::Base, val, "Config", []);
            }),
        heading("Herald of Ash:")
            .if_skill("Herald of Ash"),
        count("hoaOverkill", "Overkill damage:")
            .tooltip("Herald of Ash's base ^xB97123Burning ^7damage is equal to 25% of Overkill damage.")
            .if_skill("Herald of Ash")
            .apply(|v, a| {
                let val = v.num();
                a.player("SkillData", T::List, key_value("hoaOverkill", val), "Config", [tag!(SkillName, skillName = "Herald of Ash")]);
            }),
        heading("Ice Nova:")
            .if_skill("Ice Nova of Frostbolts"),
        check("iceNovaCastOnFrostbolt", "Cast on Frostbolt?")
            .if_skill("Ice Nova of Frostbolts")
            .apply(|_, a| {
                a.player("Condition:CastOnFrostbolt", T::Flag, true, "Config", [tag!(SkillName, skillName = "Ice Nova of Frostbolts")]);
            }),
        heading("Incision Support:")
            .if_skill("Incision"),
        count("incisionConsumedRecently", "# of Incisions consumed recently:")
            .if_skill("Incision")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:IncisionConsumedRecently", T::Base, val, "Config", []);
            }),
        heading("Inexorable Critical Support:")
            .if_skill(["Inexorable Critical I", "Inexorable Critical II"]),
        count("SecondsSinceInevitableCrit", "# of seconds since Inevitable Crit:")
            .if_skill(["Inexorable Critical I", "Inexorable Critical II"])
            .default_state(10.0)
            .tooltip("Also implies you've crit recently if the value is 3s or below")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:SecondsSinceInevitableCrit", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
                if val < 4.0 {
                    a.player("Condition:CritRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                    a.player("Condition:SkillCritRecently", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                }
            }),
        heading("Infusion:")
            .if_skill("Infused Channelling"),
        check("infusedChannellingInfusion", "Is Infusion active?")
            .if_skill("Infused Channelling")
            .apply(|_, a| {
                a.player("Condition:InfusionActive", T::Flag, true, "Config", []);
            }),
        heading("Intensify:")
            .if_skill(["Intensify", "Crackling Lance", "Pinpoint"]),
        count("intensifyIntensity", "# of Intensity:")
            .if_skill(["Intensify", "Crackling Lance", "Pinpoint"])
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:Intensity", T::Base, val, "Config", []);
            }),
        heading("Into the Breach:")
            .if_skill("Into the Breach"),
        count("purpleFlameStacks", "Purple Flames collected:")
            .tooltip("Number of Purple Flames of Chayula collected (max 10).")
            .if_skill("Into the Breach")
            .default_state(10.0)
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:PurpleFlamesCount", T::Base, f64::min(val, 10.0), "Config", []);
            }),
        heading("Leylines:")
            .if_skill("Leylines"),
        check("onLeyline", "Are you on a Leyline?")
            .if_skill("Leylines")
            .apply(|_, a| {
                a.player("Condition:OnLeyline", T::Flag, true, "Config", []);
            }),
        heading("Link Skills:")
            .if_skill(["Destructive Link", "Flame Link", "Intuitive Link", "Protective Link", "Soul Link", "Vampiric Link"]),
        count("multiplierLinkedTargets", "# of linked Targets:")
            .if_skill(["Destructive Link", "Flame Link", "Intuitive Link", "Protective Link", "Soul Link", "Vampiric Link"])
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:LinkedTargets", T::Base, val, "Config", []);
            }),
        check("linkedToMinion", "Linked To Minion?")
            .if_skill(["Destructive Link", "Flame Link", "Intuitive Link", "Protective Link", "Soul Link", "Vampiric Link"])
            .if_flag("Condition:CanLinkToMinions")
            .apply(|_, a| {
                a.player("Condition:LinkedToMinion", T::Flag, true, "Config", []);
            }),
        float("linkedSourceRate", "Source rate for Intuitive Link")
            .if_skill("Intuitive Link")
            .apply(|v, a| {
                let val = v.num();
                a.player("IntuitiveLinkSourceRate", T::Base, val, "Config", []);
            }),
        heading("Manabond:")
            .if_skill("Manabond"),
        count("manabondMissingUnreservedManaPercentage", "Missing Unreserved ^x7070FFMana^7 %:")
            .tooltip("Ignores values outside the 0-100 range, defaults to 100% if not specified. \nA more realistic value would be to match your Arcane Cloak spend %.")
            .if_skill("Manabond")
            .apply(|v, a| {
                let val = v.num();
                a.player("SkillData", T::List, key_value("ManabondMissingUnreservedManaPercentage", val.clamp(0.0, 100.0)), "Config", [tag!(SkillName, skillName = "Manabond")]);
            }),
        heading("Meat Shield:")
            .if_skill("Meat Shield"),
        check("meatShieldEnemyNearYou", "Is the enemy near you?")
            .if_skill("Meat Shield")
            .apply(|_, a| {
                a.player("Condition:MeatShieldEnemyNearYou", T::Flag, true, "Config", []);
            }),
        heading("Momentum:")
            .if_skill("Momentum"),
        check("momentumDamage", "Moved 2m during Skill use?")
            .if_skill("Momentum")
            .if_flag("CanPerformSkillWhileMoving")
            .apply(|_, a| {
                a.player("Condition:Moved2m", T::Flag, true, "Config", []);
            }),
        heading("Stoicism:")
            .if_skill(["Stoicism I", "Stoicism II"]),
        count("stoicismSeconds", "Seconds building Stoicism:")
            .if_skill(["Stoicism I", "Stoicism II"])
            .tooltip("Seconds since last reset. Stoicism I: 1%/s (full 20s). Stoicism II: 2%/s (full 10s).")
            .apply(|v, a| {
                let val = v.num();
                a.player("Condition:UsingStoicism", T::Flag, true, "Config", []);
                a.player("Multiplier:StoicismSeconds", T::Base, val.clamp(0.0, 20.0), "Config", []);
                a.player("Multiplier:StoicismCap", T::Base, 20.0, "Config", []);
            }),
    ]);
}
