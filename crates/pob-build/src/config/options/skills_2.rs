//! Config options: Skill options (part 2 of 2).

use super::*;
use pob_core::ModType as T;
use pob_core::{SkillType, tag};

pub(super) fn rows(r: &mut Vec<ConfigOption>) {
    r.extend([
        heading("Parry:")
            .if_flag("CanParry"),
        check("parryActive", "Enemy has Parry Debuff")
            .if_flag("CanParry")
            .tooltip("The Parry debuff grants:\n\tEnemies take 50% more Attack Damage")
            .apply(|_, a| {
                a.player("Condition:ParryActive", T::Flag, true, "Config", []);
            }),
        heading("Plague Bearer:")
            .if_skill("Plague Bearer"),
        list("plagueBearerState", "State:", vec![ch("INC", "Incubating"), ch("INF", "Infecting")])
            .if_skill("Plague Bearer")
            .apply(|v, a| {
                let val = v.str();
                if val == "INC" {
                    a.player("Condition:PlagueBearerIncubating", T::Flag, true, "Config", []);
                } else if val == "INF" {
                    a.player("Condition:PlagueBearerInfecting", T::Flag, true, "Config", []);
                }
            }),
        heading("Perforate:")
            .if_skill("Perforate")
            .transfigured(),
        count("perforateSpikeOverlap", "# of Overlapping Spikes:")
            .tooltip("Affects the DPS of Perforate in Blood Stance.\nMaximum is limited by the number of Spikes of Perforate.")
            .if_skill("Perforate")
            .transfigured()
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:PerforateSpikeOverlap", T::Base, val, "Config", [tag!(SkillName, skillName = "Perforate", includeTransfigured = true)]);
            }),
        heading("Physical Aegis:")
            .if_skill("Physical Aegis"),
        check("physicalAegisDepleted", "Is Physical Aegis depleted?")
            .if_skill("Physical Aegis")
            .apply(|_, a| {
                a.player("Condition:PhysicalAegisDepleted", T::Flag, true, "Config", []);
            }),
        heading("Predator:")
            .if_skill("Predator"),
        check("deathmarkDeathmarkActive", "Is the enemy marked with Signal Prey?")
            .if_skill("Predator")
            .apply(|_, a| {
                a.player("Condition:EnemyHasDeathmark", T::Flag, true, "Config", []);
            }),
        heading("Pride:")
            .if_skill("Pride"),
        list("prideEffect", "Pride Aura Effect:", vec![ch("MIN", "Initial effect"), ch("MAX", "Maximum effect")])
            .if_skill(["Pride", "AzmeriDemonPhysicalDamageAura"])
            .apply(|v, a| {
                let val = v.str();
                if val == "MAX" {
                    a.player("Condition:PrideMaxEffect", T::Flag, true, "Config", []);
                }
            }),
        heading("Rage Vortex:")
            .if_skill("Rage Vortex"),
        count("sacrificedRageCount", "Amount of ^xFF9922Rage ^7Sacrificed (if not maximum):")
            .if_skill("Rage Vortex")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:RageSacrificedStacks", T::Base, val, "Config", []);
            }),
        heading("Raise Spectre:")
            .if_skill_flag("spectre")
            .transfigured(),
        check("raiseSpectreEnableBuffs", "Enable buffs:")
            .default_state(true)
            .if_skill_flag("spectre")
            .transfigured()
            .tooltip("Enable any buff skills that your spectres have.")
            .apply(|_, a| {
                a.player("SkillData", T::List, key_value("enable", true), "Config", [tag!(SkillType, skillType = st(SkillType::Buff)), tag!(SkillName, skillName = "Spectre", partialMatch = true, summonSkill = true)]);
            }),
        check("raiseSpectreEnableCurses", "Enable curses:")
            .default_state(true)
            .if_skill_flag("spectre")
            .transfigured()
            .tooltip("Enable any curse skills that your spectres have.")
            .apply(|_, a| {
                a.player("SkillData", T::List, key_value("enable", true), "Config", [tag!(SkillType, skillType = st(SkillType::AppliesCurse)), tag!(SkillName, skillName = "Spectre", partialMatch = true, summonSkill = true)]);
            }),
        check("conditionSummonedSpectreInPast8Sec", "Summoned Spectre in past 8 Seconds?")
            .if_cond("SummonedSpectreInPast8Sec")
            .if_skill_flag("spectre")
            .transfigured()
            .apply(|_, a| {
                a.player("Condition:SummonedSpectreInPast8Sec", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("raiseSpectreBladeVortexBladeCount", "Blade Vortex blade count:")
            .if_skill(["DemonModularBladeVortexSpectre", "GhostPirateBladeVortexSpectre"])
            .tooltip("Sets the blade count for Blade Vortex skills used by spectres.\nDefault is 1; maximum is 5.")
            .apply(|v, a| {
                let val = v.num();
                a.player("SkillData", T::List, key_value("dpsMultiplier", val), "Config", [tag!(SkillId, skillId = "DemonModularBladeVortexSpectre")]);
                a.player("SkillData", T::List, key_value("dpsMultiplier", val), "Config", [tag!(SkillId, skillId = "GhostPirateBladeVortexSpectre")]);
            }),
        count("raiseSpectreKaomFireBeamTotemStage", "Scorching Ray Totem stage count:")
            .if_skill("KaomFireBeamTotemSpectre")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:KaomFireBeamTotemStage", T::Base, val, "Config", []);
            }),
        check("raiseSpectreEnableSummonedUrsaRallyingCry", "Enable Summoned Ursa's Rallying Cry:")
            .if_skill("DropBearSummonedRallyingCry")
            .apply(|_, a| {
                a.player("SkillData", T::List, key_value("enable", true), "Config", [tag!(SkillId, skillId = "DropBearSummonedRallyingCry")]);
            }),
        check("raiseSpectreEnableSlashingHorrorEnrage", "Disable Slashing Horror's Enrage:")
            .if_skill("AzmeriDualStrikeDemonFireEnrage")
            .apply(|_, a| {
                a.player("SkillData", T::List, key_value("enable", false), "Config", [tag!(SkillId, skillId = "AzmeriDualStrikeDemonFireEnrage")]);
            }),
        check("raiseSpectreEnableSanguimancerDemonLowLife", "Sanguimancer Demon not on Low Life:")
            .if_skill("ABTTAzmeriShepherdSpellDamage")
            .apply(|_, a| {
                a.player("SkillData", T::List, key_value("enable", false), "Config", [tag!(SkillId, skillId = "ABTTAzmeriShepherdSpellDamage")]);
            }),
        heading("Raise Spiders:")
            .if_skill("Raise Spiders"),
        count("raiseSpidersSpiderCount", "# of Spiders:")
            .if_skill("Raise Spiders")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:RaisedSpider", T::Base, f64::min(val, 20.0), "Config", []);
            }),
        heading("Raise Zombie:")
            .if_skill("Raise Zombie")
            .transfigured()
            .if_cond("SummonedZombieInPast8Sec"),
        check("conditionSummonedZombieInPast8Sec", "Summoned Zombie in past 8 Seconds?")
            .if_cond("SummonedZombieInPast8Sec")
            .if_skill("Raise Zombie")
            .transfigured()
            .apply(|_, a| {
                a.player("Condition:SummonedZombieInPast8Sec", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        check("animateWeaponLingeringBlade", "Are you animating Lingering Blades?")
            .if_skill("Animate Weapon")
            .tooltip("Enables additional damage given to Lingering Blades\nThe exact weapon is unknown but should be similar to Glass Shank")
            .apply(|_, a| {
                a.player("Condition:AnimatingLingeringBlades", T::Flag, true, "Config", []);
            }),
        heading("Rising Tempest:")
            .if_skill("Rising Tempest"),
        check("risingTempestLightning", "Lightning Skill used Recently:")
            .if_skill("Rising Tempest")
            .apply(|_, a| {
                a.player("Multiplier:DifferentElementalSkillUsedRecently", T::Base, 1.0, "Config", []);
            }),
        check("risingTempestCold", "Cold Skill used Recently:")
            .if_skill("Rising Tempest")
            .apply(|_, a| {
                a.player("Multiplier:DifferentElementalSkillUsedRecently", T::Base, 1.0, "Config", []);
            }),
        check("risingTempestFire", "Fire Skill used Recently:")
            .if_skill("Rising Tempest")
            .apply(|_, a| {
                a.player("Multiplier:DifferentElementalSkillUsedRecently", T::Base, 1.0, "Config", []);
            }),
        heading("Scavenged Plating:")
            .if_skill("Scavenged Plating"),
        count("scavengedPlatingStacks", "# of Scavenged Plating Stacks:")
            .if_skill("Scavenged Plating")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:ScavengedPlatingStacks", T::Base, val, "Config", []);
            }),
        heading("Shrapnel Ballista:")
            .if_skill("Shrapnel Ballista")
            .transfigured(),
        count("ShrapnelBallistaProjectileOverlap", "# of Shotgunning Projectiles:")
            .tooltip("Maximum is limited by the number of Projectiles., default of 1, if Arrow nova then default of maximum projectiles")
            .if_skill("Shrapnel Ballista")
            .transfigured()
            .apply(|v, a| {
                let val = v.num();
                a.player("SkillData", T::List, key_value("ShrapnelBallistaProjectileOverlap", val), "Config", [tag!(SkillName, skillName = "Shrapnel Ballista", includeTransfigured = true)]);
            }),
        heading("Sigil of Power:")
            .if_skill("Sigil of Power"),
        count0("sigilOfPowerStages", "Stages:")
            .if_skill("Sigil of Power")
            .placeholder(1.0)
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:SigilOfPowerStage", T::Base, val, "Config", []);
            }),
        heading("Siphoning Trap:")
            .if_skill("Siphoning Trap"),
        count("siphoningTrapAffectedEnemies", "# of Enemies affected:")
            .if_skill("Siphoning Trap")
            .tooltip("Sets the number of enemies affected by Siphoning Trap.")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:EnemyAffectedBySiphoningTrap", T::Base, val, "Config", []);
                a.player("Condition:SiphoningTrapSiphoning", T::Flag, true, "Config", []);
            }),
        heading("Spearfield:")
            .if_skill("Spearfield"),
        check("conditionOldSpear", "Spear older than 0.5s?")
            .if_skill("Spearfield")
            .apply(|_, a| {
                a.player("Condition:SpearOlderThanHalfSecond", T::Flag, true, "Config", []);
            }),
        heading("Spectral Wolf:")
            .if_skill("Summon Spectral Wolf"),
        count("configSpectralWolfCount", "# of Active Spectral Wolves:")
            .if_skill("Summon Spectral Wolf")
            .tooltip("Sets the number of active Spectral Wolves.\nThe maximum number of Spectral Wolves is 10.")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:SpectralWolfCount", T::Base, f64::min(val, 10.0), "Config", []);
            }),
        heading("Spiraling Conspiracy:")
            .if_skill("Spiraling Conspiracy"),
        count("configMistRavenCount", "# of Active Mist Ravens:")
            .if_skill("Spiraling Conspiracy")
            .tooltip("Sets the number of active Spiraling Conspiracy.\nThe maximum number of Spiraling Conspiracy is 30.")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:MistRavenCount", T::Base, f64::min(val, 30.0), "Config", []);
            }),
        heading("Stance Skills:")
            .if_skill(["Blood and Sand", "Flesh and Stone", "Lacerate", "Bladestorm", "Perforate", "Perforate of Duality"]),
        list("bloodSandStance", "Stance:", vec![ch("BLOOD", "Blood Stance"), ch("SAND", "Sand Stance")])
            .if_skill(["Blood and Sand", "Flesh and Stone", "Lacerate", "Bladestorm", "Perforate", "Perforate of Duality"])
            .apply(|v, a| {
                let val = v.str();
                if val == "SAND" {
                    a.player("Condition:SandStance", T::Flag, true, "Config", []);
                }
            }),
        check("changedStance", "Changed Stance recently?")
            .if_cond("ChangedStanceRecently")
            .apply(|_, a| {
                a.player("Condition:ChangedStanceRecently", T::Flag, true, "Config", []);
            }),
        heading("Steel Skills:")
            .if_skill(["Splitting Steel of Ammunition", "Shattering Steel of Ammunition", "Lancing Steel", "Shrapnel Ballista of Steel"]),
        count("shardsConsumed", "Steel Shards consumed:")
            .if_skill(["Splitting Steel of Ammunition", "Shattering Steel of Ammunition", "Lancing Steel", "Shrapnel Ballista of Steel"])
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:SteelShardConsumed", T::Base, f64::min(val, 12.0), "Config", []);
            }),
        count("steelWards", "Steel Wards:")
            .if_skill("Shattering Steel of Ammunition")
            .tooltip("Steel Wards are gained from using Shattering Steel of Ammunition with at least 2 Steel Shards.\nYou can have up to 6 Steel Wards, and each grants +8% chance to Block Projectile Attack Damage.")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:SteelWardCount", T::Base, val, "Config", []);
            }),
        heading("Storm Rain:")
            .if_skill("Storm Rain"),
        count("stormRainBeamOverlap", "# of Overlapping Beams:")
            .if_skill("Storm Rain")
            .apply(|v, a| {
                let val = v.num();
                a.player("SkillData", T::List, key_value("beamOverlapMultiplier", val), "Config", [tag!(SkillName, skillName = "Storm Rain")]);
            }),
        heading("Storm Rain of the Conduit:")
            .if_skill("Storm Rain of the Conduit"),
        count("stormRainActiveArrows", "# of Active Arrows:")
            .if_skill("Storm Rain of the Conduit")
            .apply(|v, a| {
                let val = v.num();
                a.player("SkillData", T::List, key_value("activeArrowMultiplier", val), "Config", [tag!(SkillName, skillName = "Storm Rain of the Conduit")]);
            }),
        heading("Summon Companion:")
            .if_skill_flag("summonBeast")
            .transfigured(),
        check("summonCompanionEnableBuffs", "Enable buffs:")
            .default_state(true)
            .if_skill_flag("summonBeast")
            .transfigured()
            .tooltip("Enable any buff skills that your Companions have.")
            .apply(|_, a| {
                a.player("SkillData", T::List, key_value("enable", true), "Config", [tag!(SkillType, skillType = st(SkillType::Buff)), tag!(SkillName, skillName = "Companion", partialMatch = true, summonSkill = true)]);
            }),
        check("summonCompanionEnableCurses", "Enable curses:")
            .default_state(true)
            .if_skill_flag("summonBeast")
            .transfigured()
            .tooltip("Enable any curse skills that your Companions have.")
            .apply(|_, a| {
                a.player("SkillData", T::List, key_value("enable", true), "Config", [tag!(SkillType, skillType = st(SkillType::AppliesCurse)), tag!(SkillName, skillName = "Companion", partialMatch = true, summonSkill = true)]);
            }),
        heading("Summon Elemental Relic:")
            .if_skill("Summon Elemental Relic"),
        check("summonElementalRelicEnableAngerAura", "Enable Anger Aura:")
            .default_state(true)
            .if_skill("Summon Elemental Relic")
            .apply(|_, a| {
                a.player("SkillData", T::List, key_value("enable", true), "Config", [tag!(SkillId, skillId = "Anger"), tag!(SkillName, skillName = "Summon Elemental Relic", summonSkill = true)]);
            }),
        check("summonElementalRelicEnableHatredAura", "Enable Hatred Aura:")
            .default_state(true)
            .if_skill("Summon Elemental Relic")
            .apply(|_, a| {
                a.player("SkillData", T::List, key_value("enable", true), "Config", [tag!(SkillId, skillId = "Hatred"), tag!(SkillName, skillName = "Summon Elemental Relic", summonSkill = true)]);
            }),
        check("summonElementalRelicEnableWrathAura", "Enable Wrath Aura:")
            .default_state(true)
            .if_skill("Summon Elemental Relic")
            .apply(|_, a| {
                a.player("SkillData", T::List, key_value("enable", true), "Config", [tag!(SkillId, skillId = "Wrath"), tag!(SkillName, skillName = "Summon Elemental Relic", summonSkill = true)]);
            }),
        heading("Summon Holy Relic:")
            .if_skill("Summon Holy Relic"),
        check("summonHolyRelicEnableHolyRelicBoon", "Enable Holy Relic's Boon Aura:")
            .if_skill("Summon Holy Relic")
            .apply(|_, a| {
                a.player("Condition:HolyRelicBoonActive", T::Flag, true, "Config", []);
            }),
        heading("Summon Lightning Golem:")
            .if_skill("Summon Lightning Golem")
            .transfigured(),
        check("summonLightningGolemEnableWrath", "Enable Wrath Aura:")
            .if_skill("Summon Lightning Golem")
            .transfigured()
            .apply(|_, a| {
                a.player("SkillData", T::List, key_value("enable", true), "Config", [tag!(SkillId, skillId = "LightningGolemWrath")]);
            }),
        heading("Summon Reaper:")
            .if_skill("Summon Reaper")
            .transfigured(),
        check("summonReaperConsumeRecently", "Reaper Consumed recently?")
            .if_skill("Summon Reaper")
            .transfigured()
            .apply(|_, a| {
                a.player("SkillData", T::List, key_value("enable", true), "Config", [tag!(SkillId, skillId = "ReaperConsumeMinionForBuff")]);
            }),
        heading("Thirst for Blood:")
            .if_skill("Thirst for Blood"),
        count("nearbyBleedingEnemies", "# of Nearby Bleeding Enemies:")
            .if_skill("Thirst for Blood")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:NearbyBleedingEnemies", T::Base, val, "Config", []);
            }),
        heading("Tornado Shot:")
            .if_skill("Tornado Shot"),
        count("tornadoShotSecondaryHitChance", "% chance for second proj to hit:")
            .tooltip("Override to the percent chance for the secondary projectiles to hit, default of 60% or 80% with helm enchant. (20% per secondary projectile)")
            .if_skill("Tornado Shot")
            .apply(|v, a| {
                let val = v.num();
                a.player("SkillData", T::List, key_value("tornadoShotSecondaryHitChance", val), "Config", [tag!(SkillName, skillName = "Tornado Shot")]);
            }),
        heading("Toxic Rain:")
            .if_skill("Toxic Rain")
            .transfigured(),
        count("toxicRainPodOverlap", "# of Overlapping Pods:")
            .tooltip("Maximum is limited by the number of Projectiles.")
            .if_skill("Toxic Rain")
            .transfigured()
            .apply(|v, a| {
                let val = v.num();
                a.player("SkillData", T::List, key_value("podOverlapMultiplier", val), "Config", [tag!(SkillName, skillName = "Toxic Rain", includeTransfigured = true)]);
            }),
        heading("Trauma:")
            .if_flag("HasTrauma"),
        count("traumaStacks", "# of Trauma Stacks:")
            .if_flag("HasTrauma")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:TraumaStacks", T::Base, val, "Config", [tag!(Condition, var = "Combat")]);
            }),
        heading("Trinity:")
            .if_skill("Trinity"),
        count("configResonanceCount", "Total Resonance Count:")
            .if_skill("Trinity")
            .tooltip("Sets the total Resonance Count.")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:ResonanceCount", T::Base, val.clamp(0.0, 300.0), "Config", []);
            }),
        heading("Twister:")
            .if_skill("Twister"),
        check("twisterCold", "Twister gained ^x3F6DB3Cold^7 Element:")
            .if_skill("Twister")
            .tooltip("Twister has passed over ^x3F6DB3Cold^7 Ground or consumed a ^x3F6DB3Cold^7 Whirlwind.")
            .apply(|_, a| {
                a.player("Condition:TwisterCold", T::Flag, true, "Config", []);
            }),
        check("twisterFire", "Twister gained ^xB97123Fire^7 Element:")
            .if_skill("Twister")
            .tooltip("Twister has passed over ^xB97123Fire^7 Ground or consumed a ^xB97123Fire^7 Whirlwind.")
            .apply(|_, a| {
                a.player("Condition:TwisterFire", T::Flag, true, "Config", []);
            }),
        check("twisterLightning", "Twister gained ^xADAA47Lightning^7 Element:")
            .if_skill("Twister")
            .tooltip("Twister has passed over ^xADAA47Lightning^7 Ground or consumed a ^xADAA47Lightning^7 Whirlwind.")
            .apply(|_, a| {
                a.player("Condition:TwisterLightning", T::Flag, true, "Config", []);
            }),
        heading("Unhinge:")
            .if_skill("Unhinge"),
        check("conditionInsane", "Are you Insane?")
            .if_cond("Insane")
            .apply(|_, a| {
                a.player("Condition:Insane", T::Flag, true, "Config", []);
            }),
        list("conditionUnravelling", "Acolyte's Unravelling:", vec![ch("Cold", "Unravelling Frost"), ch("Fire", "Unravelling Flame"), ch("Lightning", "Unravelling Bolt")])
            .if_flag("Unravelling")
            .tooltip("While affected by Unravelling, your ^xD02090Chaos^7 Damage randomly either also contributes to ^x3F6DB3Freeze^7 buildup,\n^xB97123Ignite^7 chance and magnitude, or ^xADAA47Shock^7 chance - changing which it contributes to every two seconds. ")
            .apply(|v, a| {
                let val = v.str();
                a.player(&format!("Condition:{}Unravel", val), T::Flag, true, "Config", []);
            }),
        heading("Vigilant Strike:")
            .if_skill("Vigilant Strike"),
        check("VigilantStrikeBypassCD", "Bypass CD?")
            .if_skill("Vigilant Strike")
            .default_state(true)
            .apply(|_, a| {
                a.player("CooldownRecovery", T::Override, 0.0, "Config", [tag!(SkillName, skillName = "Vigilant Strike")]);
            }),
        heading("Voltaxic Burst:")
            .if_skill("Voltaxic Burst"),
        count("voltaxicBurstSpellsQueued", "# of Casts currently waiting:")
            .if_skill("Voltaxic Burst")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:WhirlwindStages", T::Base, val, "Config", []);
            }),
        heading("Vortex:")
            .if_skill("Vortex of Projection"),
        check("vortexCastOnFrostbolt", "Cast on Frostbolt?")
            .if_skill("Vortex of Projection")
            .apply(|_, a| {
                a.player("Condition:CastOnFrostbolt", T::Flag, true, "Config", [tag!(SkillName, skillName = "Vortex of Projection")]);
            }),
        heading("Meta Skills:")
            .if_skill_type(&[SkillType::Meta]),
        count("monsterPower", "Monster Power:")
            .if_skill_type(&[SkillType::Meta])
            .placeholder(20.0)
            .tooltip("Meta Skills gain Energy in proportion to the Power of the enemies involved.\nPower is assumed to be 20, the Power of a Unique enemy, but you can override it here.\n\tEach enemy's Power is its base Power multiplied by a rarity coefficient\n\tBase Power is usually between 0.5 and 3, depending on how strong the monster is\n\tThe rarity coefficient is 1, 2 or 5 for Normal, Magic or Rare enemies\n\tUnique enemies always have 20 Power\n\nThe total Power of a full pack is usually also around 15 to 20, but only if you hit every monster in it.")
            .apply(|v, a| {
                let val = v.num();
                a.player("MonsterPower", T::Override, val, "Config", []);
            }),
        float("multiplierCharmChargesUsedPerSecond", "Charm Charges used per second:")
            .if_skill("Cast on Charm Use")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:CharmChargesUsedPerSecond", T::Base, val, "Config", []);
            }),
        heading("Warcry Skills:")
            .if_flag("UsesWarcryPower"),
        count("multiplierWarcryPower", "Warcry Power:")
            .if_flag("UsesWarcryPower")
            .tooltip("Power determines how strong your Warcry buffs will be, and is based on the total strength of nearby enemies.\nPower is assumed to be 20 if your target is a Boss, but you can override it here if necessary.\n\tEach Normal enemy grants 1 Power\n\tEach Magic enemy grants 2 Power\n\tEach Rare enemy grants 10 Power\n\tEach Unique enemy grants 20 Power")
            .apply(|v, a| {
                let val = v.num();
                a.player("WarcryPower", T::Override, val, "Config", []);
            }),
        heading("Whirlwind Stages:")
            .if_skill(["Whirlwind Lance", "Whirling Slash"]),
        count("whirlwindStages", "# of Whirlwind Stages:")
            .if_skill(["Whirlwind Lance", "Whirling Slash"])
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:WhirlwindStageAfterFirst", T::Base, f64::min(val - 1.0, 3.0), "Config", [tag!(Condition, var = "Combat")]);
                a.player("Multiplier:WhirlwindStages", T::Base, f64::min(val, 4.0), "Config", [tag!(Condition, var = "Combat")]);
            }),
        heading("Whirlwind Buffs:")
            .if_skill(["Whirlwind Lance", "Whirling Slash"]),
        check("whirlwindBuffCold", "Whirlwind gained ^x3F6DB3Cold^7 Element:")
            .if_skill(["Whirlwind Lance", "Whirling Slash"])
            .tooltip("Whirlwind has passed over ^x3F6DB3Cold^7 Ground.")
            .apply(|_, a| {
                a.player("Condition:WhirlwindBuffCold", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.enemy("Condition:Chilled", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("whirlwindBuffFire", "Whirlwind gained ^xB97123Fire^7 Element:")
            .if_skill(["Whirlwind Lance", "Whirling Slash"])
            .tooltip("Whirlwind has passed over ^xB97123Fire^7 Ground.")
            .apply(|_, a| {
                a.player("Condition:WhirlwindBuffFire", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.enemy("Condition:Ignited", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("whirlwindBuffLightning", "Whirlwind gained ^xADAA47Lightning^7 Element:")
            .if_skill(["Whirlwind Lance", "Whirling Slash"])
            .tooltip("Whirlwind has passed over ^xADAA47Lightning^7 Ground.")
            .apply(|_, a| {
                a.player("Condition:WhirlwindBuffLightning", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
                a.enemy("Condition:Shocked", T::Flag, true, "Config", [tag!(Condition, var = "Effective")]);
            }),
        heading("Wind Dancer:")
            .if_skill("Wind Dancer"),
        count0("windDancerStacks", "# of Wind Dancer Stacks:")
            .if_skill("Wind Dancer")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:WindDancerStacks", T::Base, val, "Config", []);
            }),
        check("conditionEmpowered", "Is the skill Empowered?")
            .if_cond("Empowered")
            .tooltip("Skills can be temporarily Empowered by certain buff skills.")
            .apply(|_, a| {
                a.player("Condition:Empowered", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        count("multiplierWoCExpiredDuration", "% Wave of Conviction duration expired:")
            .if_mod("WaveOfConvictionDurationDotMulti")
            .apply(|v, a| {
                let val = v.num();
                a.player("Multiplier:WoCDurationExpired", T::Base, f64::min(val, 100.0), "Config", [tag!(Condition, var = "Effective")]);
            }),
        check("absolutionSkillDamageCountedOnce", "Absolution: Count skill damage once")
            .if_skill("Absolution")
            .transfigured()
            .tooltip("Your Absolution Skill Damage will not be scaled with Count setting.\nBy default it multiplies both minion count and skill hit count which leads to incorrect\nTotal DPS calculation since Absolution cannot inherently shotgun.\nDo not enable if you use Spell Totem support, Spell Cascade support or similar supports")
            .apply(|_, a| {
                a.player("Condition:AbsolutionSkillDamageCountedOnce", T::Flag, true, "Config", [tag!(Condition, var = "Combat")]);
            }),
        heading("Molten Shell:")
            .if_skill("Molten Shell"),
        count("MoltenShellDamageMitigated", "Damage mitigated:")
            .tooltip("Molten Shell reflects damage to the enemy,\nbased on the amount of damage it has mitigated.")
            .if_skill("Molten Shell")
            .apply(|v, a| {
                let val = v.num();
                a.player("SkillData", T::List, key_value("MoltenShellDamageMitigated", val), "Config", [tag!(SkillName, skillName = "Molten Shell")]);
            }),
        heading("Vaal Molten Shell:")
            .if_skill("Vaal Molten Shell"),
        count("VaalMoltenShellDamageMitigated", "Damage mitigated:")
            .tooltip("Vaal Molten Shell reflects damage to the enemy,\nbased on the amount of damage it has mitigated in the last second.")
            .if_skill("Vaal Molten Shell")
            .apply(|v, a| {
                let val = v.num();
                a.player("SkillData", T::List, key_value("VaalMoltenShellDamageMitigated", val), "Config", [tag!(SkillName, skillName = "Molten Shell")]);
            }),
        heading("Multi-part area skills:")
            .if_skill(["Seismic Trap", "Lightning Spire Trap", "Explosive Trap"])
            .transfigured(),
        list("enemySizePreset", "Enemy size preset:", vec![ch("Small", "Small"), ch("Medium", "Medium"), ch("Large", "Large"), ch("Huge", "Huge")])
            .if_skill(["Seismic Trap", "Lightning Spire Trap", "Explosive Trap"])
            .transfigured()
            .default_index(2)
            .tooltip("Configure the radius of an enemy hitbox which is used in calculating some area multi-hitting (shotgunning) effects.\n\nSmall sets the radius to 2.\n\tMost monsters and the players' character are this size.\nMedium sets the radius to 3.\n\tThis is the size of most humanoid bosses (i.e. The Maven; The Shaper; Izaro)\nLarge sets the radius to 5.\n\tThis is the size of some larger bosses (i.e. King Kaom; Vaal Oversoul)\nHuge sets the radius to 11.\n\tThis is the size of some of the largest bosses (i.e. Nucleus of the Maven; Tsoagoth, The Brine King)")
            .apply(|v, a| {
                // The Lua version also shows the radius as the enemyRadius placeholder text, without
                // reporting it back (SetPlaceholder(..., false)), so the config set is unaffected.
                let radius = match v.str() {
                    "Small" => 2.0,
                    "Medium" => 3.0,
                    "Large" => 5.0,
                    "Huge" => 11.0,
                    _ => return,
                };
                a.player("EnemyRadius", T::Base, radius, "Config", []);
            }),
        count0("enemyRadius", "Enemy radius:")
            .if_skill(["Seismic Trap", "Lightning Spire Trap", "Explosive Trap"])
            .transfigured()
            .tooltip("Configure the radius of an enemy hitbox to calculate some area overlapping (shotgunning) effects.")
            .apply(|v, a| {
                let val = v.num();
                a.player("EnemyRadius", T::Override, f64::max(val, 1.0), "Config", []);
            }),
        count0("TotalSpectreLife", "Total Spectre Life override:")
            .if_mod("TakenFromSpectresBeforeYou")
            .tooltip("Overrides the automatically calculated total Life of your damageable Spectres that can be taken before yours")
            .apply(|v, a| {
                let val = v.num();
                a.player("TotalSpectreLife", T::Override, val, "Config", []);
            }),
        count0("TotalTotemLife", "Total Totem Life:")
            .if_option("conditionHaveTotem")
            .if_mod("TakenFromTotemsBeforeYou")
            .tooltip("The total life of your Totems (excluding Vaal Rejuvenation Totem) that can be taken before yours (used by totem mastery)")
            .apply(|v, a| {
                let val = v.num();
                a.player("TotalTotemLife", T::Base, val, "Config", []);
            }),
        count0("TotalRadianceSentinelLife", "Total life pool of Sentinel of Radiance")
            .if_mod("takenFromRadianceSentinelBeforeYou")
            .apply(|v, a| {
                let val = v.num();
                a.player("TotalRadianceSentinelLife", T::Base, val, "Config", []);
            }),
        count0("TotalVaalRejuvenationTotemLife", "Total Vaal Rejuvenation Totem Life:")
            .if_skill(["Vaal Rejuvenation Totem"])
            .if_mod("takenFromVaalRejuvenationTotemsBeforeYou")
            .tooltip("The total life of your Vaal Rejuvenation Totems that can be taken before yours")
            .apply(|v, a| {
                let val = v.num();
                a.player("TotalVaalRejuvenationTotemLife", T::Base, val, "Config", []);
            }),
        count0("TotalCompanionLife", "Total Companion Life override:")
            .if_mod(["TakenFromCompanionBeforeYou", "TakenFromCompanionBeforeYouFromDeflected"])
            .tooltip("Overrides the automatically calculated total Life of your damageable Companions\nthat can be taken before yours (e.g. Starkonja's Head, Loyalty)")
            .apply(|v, a| {
                let val = v.num();
                a.player("TotalCompanionLife", T::Override, val, "Config", []);
            }),
    ]);
}
