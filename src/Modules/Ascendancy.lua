-- PoE2 1.0. Exact wording is kept separate from the general parser so a
-- partial match cannot apply a bonus to a different skill or actor.
local M = {}
local function condition(var, neg)
	return { type = "Condition", var = var, neg = neg }
end
local function skill(kind, neg)
	return { type = "SkillType", skillType = SkillType[kind], neg = neg }
end
local function per(var, div)
	return { type = "Multiplier", var = var, div = div }
end

-- The base Djinn already knows its innate skills. Gate only the optional
-- commands on the corresponding passive, retaining the original skill order.
M.commands = {
	ExplosiveTeleportSandDjinn = "Kelari's Deception",
	HandSlamSandDjinn = "Kelari's Judgement",
	ChilledGroundBurstWaterDjinn = "Navira's Fracturing",
	ChilledGroundOasisConvertWaterDjinn = "Navira's Oasis",
	ESRechargeForceRestartWaterDjinn = "Navira's Well",
	MassFusilladeFireDjinn = "Ruzhan's Fury",
	FireRuneFireDjinn = "Ruzhan's Gambit",
	MeteorFireDjinn = "Ruzhan's Reckoning",
}

function M.rules(mod, flag)
	local rules = {
		["life flask effects do not queue"] = { flag("NoLifeFlaskQueue") },
		["select 1 free weapon mastery for each weapon set"] = { flag("SelectWeaponMastery") },
		["grants item: maligaro's perfection"] = { mod("AdditionalExtract", "BASE", 1) },
		["deflected hits do not break stealth"] = { flag("KeepStealthOnDeflect", condition("InStealth")) },
		["skills can build and retain combo regardless of weapon set"] = { mod("RetainedCombo", "BASE", 1, per("OtherCombo")) },
		["tame beast can capture unique beasts"] = { flag("CanTameUnique") },
		["can have up to one unique tamed beast summoned"] = { mod("UniqueBeastLimit", "BASE", 1) },
		["unique tamed beasts have 30% increased movement speed"] = { mod("UniqueBeastSpeed", "INC", 30) },
		["when you become honourbound, gain a random non-damaging shrine buff for 20 seconds"] = { mod("HonourShrine", "BASE", 20) },
		["unique tamed beasts are possessed by random azmeri spirits, changing every 20 seconds"] = { mod("SpiritInterval", "BASE", 20) },
		["vivid stags leap towards enemies"] = { flag("StagLeap") },
		["tempests no longer copy projectiles"] = { flag("NoTempestCopies") },
		["sacrificing energy shield does not interrupt recharge"] = { flag("SacrificeKeepsRecharge") },
		["impales inflicted are spectral"] = { flag("SpectralImpale"), mod("ImpaleStacksMax", "BASE", 15) },
		["chaos area damage dealt when extracting impales inflicts neurotoxin"] = {
			flag("SpectralNeurotoxin"),
			mod("EnemyModifier", "LIST", { mod = flag("Condition:Immobilised") }, condition("NeurotoxinActive")),
			mod("EnemyModifier", "LIST", { mod = mod("ChaosDamageTaken", "INC", 20) }, condition("NeurotoxinActive")),
		},
		["strikes deal splash damage"] = { mod("StrikeSplashRadius", "BASE", 15, skill("MeleeSingleTarget")) },
		["molten eruptions grant redblade-forged on hit"] = { mod("ForgedGain", "BASE", 1, per("EruptionHits")) },
		["central projectile of owl feather-empowered skills leaves a trail of soaring ground"] = {
			mod("Evasion", "INC", 30, condition("SoaringGround")),
			mod("Damage", "INC", 40, condition("SoaringGround"), condition("FullLife")),
			flag("Condition:Onslaught", condition("SoaringGround")),
		},
		["pinned enemies cannot perform actions"] = { mod("EnemyModifier", "LIST", { mod = flag("CannotActPinned", condition("Pinned")) }) },
		["reveal weaknesses against rare and unique enemies"] = { flag("RevealWeakness", { type = "ActorCondition", actor = "enemy", var = "RareOrUnique" }) },
		["adapt to the highest elemental damage type of each hit you take"] = { flag("AdaptFromHit") },
		["ignites you inflict spread to other enemies that stay within 1.5 metres for 0.5 seconds"] = {
			mod("IgniteSpreadRadius", "BASE", 1.5), mod("IgniteSpreadDelay", "BASE", 0.5),
		},
		["chosen skill has 100% increased runic ward cost efficiency and no reservation"] = { flag("ForgeRunes") },
		["bear spirit gains embrace of the wild"] = { mod("BearIntercept", "BASE", 8) },
		["damage of enemies hitting you is unlucky"] = { flag("UnluckyIncomingDamage") },
		["totems only use skills when you fire an attack projectile"] = { flag("TotemRequiresShot") },
		["conduit of the stormy seas creates two conduits"] = { mod("ConduitCount", "BASE", 2) },
		["conduit of the stormy seas also triggers brinerot arc when you use a strike within the its radius"] = { mod("ArcEvents", "BASE", 1, per("ConduitStrikes")) },
		["create 3 tempests with 40% less durability"] = { mod("Tempests", "BASE", 3), mod("TempestDurability", "MORE", -40) },
		["tempests destroyed by projectiles trigger icy slam under enemies within their radius"] = { mod("IcyEvents", "BASE", 1, per("TempestKills")) },
		["trigger dart traps when one of your hazards detonate"] = { mod("DartEvents", "BASE", 1, per("HazardDetonations")) },
		["hits from your sand disks inflict 1 wind blade"] = { mod("DiskBlades", "BASE", 1, per("DiskHits")) },
		["consuming redblade-forged causes a forged mirage to echo the strike"] = { mod("MirageStrikes", "BASE", 1, per("ForgedConsumed")) },
		["final strikes can be performed twice in succession"] = { mod("FinalStrikeUses", "BASE", 2, skill("PerformsFinalStrike")) },
		["fissures branch an additional time"] = { mod("ExtraBranches", "BASE", 1, skill("CreatesFissure")) },
		["grants skill: queen's procession"] = {
			mod("ExtraSkill", "LIST", { skillId = "QueensProcessionReservationPlayer", level = 1 }),
			mod("Damage", "MORE", 2, per("SwarmAdvance"), { type = "SkillId", skillId = "QueensProcessionReservationPlayer" }),
		},
		["grants sands of time"] = { flag("SandsOfTime") },
		["you have stolen sight while a blinded enemy is in your presence"] = {
			mod("Accuracy", "MORE", 20, condition("StolenSight")),
			mod("Evasion", "MORE", 20, condition("StolenSight")),
			mod("CritChance", "INC", 30, condition("StolenSight")),
		},
		["you and your keeper of the flame melee hits grant the other flame training"] = {
			mod("DamageGainAsChaos", "BASE", 4, nil, ModFlag.Attack, 0, per("FlameTraining")),
			mod("MinionModifier", "LIST", { mod = mod("DamageGainAsChaos", "BASE", 4, nil, ModFlag.Attack, 0,
				{ type = "Multiplier", actor = "parent", var = "KeeperTraining" }) }, { type = "SkillName", skillName = "Keeper of the Flame" }),
		},
		["cannot inflict non-necrotic poison on targets already inflicted with non-necrotic poison"] = { mod("PoisonStacks", "OVERRIDE", 1, skill("Necrotic", true)) },
		["non-necrotic poison you inflict has 50% chance to be re-inflicted as necrotic poison after expiring, with an unscalable duration of 16 seconds"] = {
			mod("NecroticChance", "BASE", 50, skill("Necrotic", true)),
		},
		["your hits are crushing blows"] = {
			mod("EnemyModifier", "LIST", { mod = flag("Condition:HeavyStunned") }, condition("CrushedPrimed")),
			mod("EnemyModifier", "LIST", { mod = flag("Condition:Stunned") }, condition("CrushedPrimed")),
			mod("EnemyModifier", "LIST", { mod = flag("Condition:Immobilised") }, condition("CrushedPrimed")),
		},
		["life flasks also recover mana"] = { flag("LifeFlaskAppliesToMana") },
		["mana flasks also recover life"] = { flag("ManaFlaskAppliesToLife") },
		["can only use a normal body armour"] = { flag("NormalBodyOnly") },
		["ignore attribute requirements to equip gloves"] = { flag("IgnoreGloveAttributes") },
		["non-persistent area fire skills are detonators"] = { flag("FireAreaDetonator") },
		["attribute passive skills can instead grant 5% increased armour, evasion and energy shield"] = { flag("UnlockDefenceAttribute") },
		["targets you electrocute are shocked"] = { mod("EnemyModifier", "LIST", { mod = flag("Condition:Shocked", condition("Electrocuted")) }) },
		["intimidate enemies in your presence on kill"] = { mod("EnemyModifier", "LIST", { mod = flag("Condition:Intimidated") }, condition("PresenceKill")) },
		["debuffs you inflict have 6% increased slow magnitude"] = { mod("EnemyModifier", "LIST", { mod = mod("SlowEffectOnSelf", "INC", 6) }) },
		["can instead consume 20% of maximum mana to trigger charms with insufficient charges"] = { mod("CharmMana", "BASE", 1, { type = "PercentStat", stat = "Mana", percent = 20 }) },
		["darkness remnants you create also grant 5 shadowcloak"] = { mod("ShadowcloakGain", "BASE", 5, per("DarkRemnants")) },
		["ambushing hits inflict corrupted blood equal to 30% of damage"] = { mod("AmbushBlood", "BASE", 30, condition("AmbushingSkill")) },
		["20% of blood loss on enemies leeched as life on killing blow"] = { mod("BloodLossLeech", "BASE", 0.2, per("BloodLoss")) },
		["deflecting grants a frenzy charge if you haven't deflected recently"] = { mod("FrenzyOnDeflect", "BASE", 1, condition("DeflectedRecently", true)) },
		["expend an owl feather when you dodge to trigger primal bounty"] = { mod("FeathersPerDodge", "BASE", 1) },
		["dodging can expend up to 3 owl feathers, granting primal bounty 100% more empowerment effect per additional feather expended"] = { mod("FeathersPerDodge", "BASE", 2) },
		["expend all vivid wisps to trigger vivid stampede when you attack"] = { flag("SpendWisps") },
		["100% surpassing chance per enemy power to gain mountain's teachings on immobilising an enemy, up to a maximum of 30"] = { mod("TeachingGain", "BASE", 1, per("ImmobilisedPower")) },
		["lose a mountain's teaching when you are hit, or when you use or sustain an attack that benefits from mountain's teachings"] = { mod("TeachingLoss", "BASE", 1, per("TeachingEvents")) },
		["10% chance to aggravate bleeding on targets you hit with attacks"] = { mod("AggravatePerHit", "BASE", 10) },
		["chance is doubled against undead and demons"] = { flag("DoubleInquisition", condition("UndeadOrDemon")) },
		["20% of damage from hits is taken from your nearest shade's life before you"] = { mod("ShadeAbsorb", "BASE", 20) },
		["shades have 20% increased maximum life"] = { mod("ShadeLife", "INC", 20) },
		["totems die 6 seconds after their life is reduced to 0"] = { mod("TotemGrace", "BASE", 6) },
		["your strikes are vampirically boosted once every 6 seconds"] = {
			mod("VampiricInterval", "BASE", 6),
			mod("PhysicalDamage", "MORE", 30, skill("MeleeSingleTarget"), condition("VampiricBoost")),
			mod("PhysicalDamageLifeLeech", "BASE", 30, skill("MeleeSingleTarget"), condition("VampiricBoost")),
		},
		["freeze you inflict can be consumed +1 times before being removed"] = { mod("ExtraFreezeUses", "BASE", 1) },
		["curses you inflict have infinite duration"] = { mod("Duration", "BASE", math.huge, skill("AppliesCurse")) },
		["parried debuff lasts for an additional +1 second"] = { mod("ParryDebuffDuration", "BASE", 1) },
		["gain a stack of jade every second"] = {
			mod("PhysicalDamageReduction", "BASE", 1, per("JadeStacks"), condition("Combat"), { type = "MultiplierThreshold", var = "JadeSpent", threshold = 1, upper = true }),
			mod("GuardAbsorbRate", "BASE", 100, { type = "MultiplierThreshold", var = "JadeSpent", threshold = 1 }),
			mod("GuardAbsorbLimit", "MAX", 1, { type = "PercentStat", stat = "Life", percent = 6 }, per("JadeSpent")),
		},
		["gain guard for 4 seconds equal to 25% of damage blocked"] = {
			mod("GuardAbsorbRate", "BASE", 100, { type = "MultiplierThreshold", var = "BlockedDamage", threshold = 1 }),
			mod("GuardAbsorbLimit", "MAX", 0.25, per("BlockedDamage")),
		},
		["stags deal 20% more damage per leap"] = { mod("Damage", "MORE", 20, per("StagLeaps"), { type = "SkillName", skillName = "Vivid Stampede" }) },
		["stags have 20% more shock magnitude per leap"] = { mod("EnemyShockMagnitude", "MORE", 20, per("StagLeaps"), { type = "SkillName", skillName = "Vivid Stampede" }) },
		["skills which require glory generate 1 glory every 2 seconds"] = { mod("GloryPerTick", "BASE", 1) },
		["skills which require glory generate 3 glory every 2 seconds"] = { mod("GloryPerTick", "BASE", 3) },
		["banners gain 5 glory per second"] = { mod("BannerGlory", "BASE", 5) },
		["skills can store up to double their maximum glory"] = { mod("GloryCapacity", "MORE", 100) },
		["body armour grants 60% increased glory generation"] = { mod("GloryGeneration", "INC", 60, { type = "ItemCondition", itemSlot = "Body Armour", rarityCond = "NORMAL" }) },
		["gain 4 valour every 2 seconds while a rare or unique monster is in your presence"] = {
			mod("ValourPerTick", "BASE", 4, { type = "ActorCondition", actor = "enemy", varList = { "NearbyRareOrUniqueEnemy", "RareOrUnique" } }),
		},
		["gain 4 valour per 10 glory consumed"] = { mod("ValourFromGlory", "BASE", 4, per("GloryConsumed", 10)) },
		["generate 1 glory when you kill an enemy"] = { mod("GloryOnKill", "BASE", 1) },
		["gain a vivid wisp for every 10 metres you move, up to a maximum of 3"] = { mod("VividWisp", "BASE", 1, per("WispDistance", 10)) },
		["gain a vivid wisp when vivid stampede ends"] = { mod("VividWisp", "BASE", 1, condition("StampedeEnded")) },
		["gain a primal owl feather every 4 seconds, up to a maximum of 3"] = { mod("OwlFeatherRate", "BASE", 0.25) },
		["gain owl feathers 50% faster"] = { mod("OwlFeatherRate", "INC", 50) },
		["gain 1 reaper's touch per power of slain rare or unique enemies"] = { mod("ReaperTouch", "BASE", 1, per("RarePowerSlain")) },
		["gain 1 killstreak per power of slain enemies"] = { mod("KillstreakGained", "BASE", 1, per("SlainPower")) },
		["gain combo from all attack hits"] = { flag("ComboAllHits") },
		["when you gain combo, gain an additional combo"] = { mod("ComboPerGain", "BASE", 1) },
		["-0.2 seconds to current energy shield recharge delay per combo expended when using skills"] = { mod("ComboDelayReduction", "BASE", 0.2, per("ComboSpent")) },
		["sacrifice 5% of maximum energy shield when you cast a spell"] = { mod("SacrificePerSpell", "BASE", 1, { type = "PercentStat", stat = "EnergyShield", percent = 5 }) },
		["35% surpassing chance for slam skills you use yourself to cause an aftershock"] = { mod("SelfSlamAftershocks", "BASE", 35) },
		["every third slam skill that doesn't create fissures which you use yourself causes 3 additional aftershocks ahead and to each side of the initial area"] = { mod("ThirdSlamAftershocks", "BASE", 3) },
		["repeatable spells have 20% chance to repeat an additional time"] = { mod("RepeatChance", "BASE", 20, skill("Spell")) },
		["repeatable attacks have 20% chance to repeat an additional time"] = { mod("RepeatChance", "BASE", 20, skill("Attack")) },
		["cascadable spells have 20% chance to echo"] = { mod("EchoChance", "BASE", 20, skill("Spell"), skill("Cascadable")) },
		["50% chance when you gain a frenzy charge to gain an additional frenzy charge"] = { mod("ExtraFrenzyChance", "BASE", 50) },
		["10% chance when you gain a power charge to gain an additional power charge"] = { mod("ExtraPowerChance", "BASE", 10) },
		["decimating strike"] = { flag("DecimatingStrike") },
		["enemies have maximum concentration equal to 30% of their maximum life"] = { mod("ConcentrationPercent", "BASE", 30) },
		["break enemy concentration on hit equal to 100% of damage dealt"] = { mod("ConcentrationBreak", "BASE", 100) },
		["enemies regain 10% of concentration every second if they haven't lost concentration in the past 5 seconds"] = { mod("ConcentrationRecovery", "BASE", 10, condition("ConcentrationRecovering")) },
		["4 seconds after being damaged by an enemy hit, take damage equal to 30% of that hit's damage"] = { mod("DelayedHit", "BASE", 0.3, per("PriorHit")) },
		["regenerate 3 darkness per second"] = { mod("DarknessPerSecond", "BASE", 3) },
		["skills that consume darkness count as consuming 8% increased amount of darkness"] = { mod("DarknessConsumed", "INC", 8) },
		["+5 to maximum darkness"] = { mod("DarknessLimitBonus", "BASE", 5) },
		["remnants can be collected from 25% further away"] = { mod("RemnantDistance", "INC", 25) },
		["remnants can be collected from 50% further away"] = { mod("RemnantDistance", "INC", 50) },
		["enemies within 10 metres have 15% reduced stealth detection range"] = { mod("NearbyDetectionRange", "INC", -15) },
		["when collecting an elemental infusion, gain another different elemental infusion"] = { mod("ExtraInfusions", "BASE", 1) },
		["remnants you create reappear once, 3 seconds after being collected"] = { mod("ExtraRemnants", "BASE", 1) },
		["adaptations have a duration of 5 seconds"] = { mod("AdaptationDuration", "OVERRIDE", 5) },
		["prevent 0.5% of life loss from hits per rage, up to a maximum of 50%, then lose that much life over 4 seconds"] = {
			mod("LifeLossPrevented", "BASE", 0.5, { type = "Multiplier", var = "Rage", limit = 100 }),
		},
		["life leech can overflow maximum life"] = { flag("CanLeechLifeOnFullLife") },
		["hit damage is taken from mana before life if your current mana is higher than your current life"] = { flag("ManaFirstHit") },
		["15% increased impale magnitude"] = { mod("ImpaleEffect", "INC", 15) },
		["warcries do not expend their cooldown when used"] = { mod("CooldownRecovery", "OVERRIDE", 0, skill("Warcry")) },
		["non-instant skills with cooldowns have +1 cooldown use"] = { mod("AdditionalCooldownUses", "BASE", 1, skill("Cooldown"), skill("Instant", true)) },
		["projectiles have 50% additional chance to chain"] = { mod("ChainChance", "BASE", 50, skill("Projectile")) },
		["brinerot arc chains an additional time"] = { mod("ChainCountMax", "BASE", 1, { type = "SkillName", skillName = "Brinerot Arc" }) },
		["30% less effects of rage"] = { mod("RageEffect", "MORE", -30) },
		["hits with empowered attacks impale"] = { mod("ImpaleChance", "BASE", 100, nil, ModFlag.Attack, 0, condition("Empowered")) },
		["cold damage from hits also contributes to flammability and ignite magnitudes"] = { flag("ColdCanIgnite") },
		["chaos damage from hits also contributes to flammability and ignite magnitudes"] = { flag("ChaosCanIgnite") },
		["lightning damage from hits does not contribute to shock chance"] = { flag("LightningCannotShock") },
		["deflect all hits while in stealth"] = { flag("AlwaysDeflect", condition("InStealth")) },
		["deflect hits you take if you haven't deflected recently"] = { flag("AlwaysDeflect", condition("DeflectedRecently", true)) },
		["50% increased cost efficiency of skills used by totems"] = { mod("CostEfficiency", "INC", 50, nil, 0, KeywordFlag.Totem) },
		["spells which do not already consume power charges consume a power charge if able to deal 40% more damage"] = {
			mod("Damage", "MORE", 40, nil, 0, KeywordFlag.Spell, skill("SkillConsumesPowerChargesOnUse", true),
				{ type = "MultiplierThreshold", var = "RemovablePowerCharge", threshold = 1 }),
		},
		["15% more damage against enemies affected by blood boils"] = { mod("Damage", "MORE", 15, condition("EnemyBloodBoils")) },
		["20% increased damage with ambushing skills"] = { mod("Damage", "INC", 20, condition("AmbushingSkill")) },
		["skills detonated by detonators deal 20% more damage"] = { mod("Damage", "MORE", 20, skill("DetonatesAfterTime"), condition("DetonatedByDetonator")) },
		["20% increased effect of arcane surge on you per ten percent missing mana"] = { mod("ArcaneSurgeEffect", "INC", 20, per("AscMissingMana", 10)) },
		["10% increased life recovery rate per 5% missing unreserved life"] = { mod("LifeRecoveryRate", "INC", 10, per("AscMissingLife", 5)) },
		["deal up to 40% more damage to enemies based on their missing concentration"] = { mod("Damage", "MORE", 0.4, per("MissingConcentration")) },
		["summon 2 additional infernal hounds"] = {
			mod("ActiveInfernalHoundLimit", "BASE", 2),
			mod("MinionPerCastCount", "BASE", 3, { type = "SkillId", skillId = "SummonInfernalHoundPlayer" }),
		},
		["100% increased effect of bonuses gained from socketed jewel"] = { mod("SocketedJewelEffect", "INC", 100) },
		["+1 to maximum runic ward per 5 armour and evasion on equipped body armour"] = {
			mod("Ward", "BASE", 1, { type = "PerStat", statList = { "ArmourOnBody Armour", "EvasionOnBody Armour" }, div = 5 }),
		},
		["+2 to maximum runic ward per 5 energy shield on equipped body armour"] = {
			mod("Ward", "BASE", 2, { type = "PerStat", stat = "EnergyShieldOnBody Armour", div = 5 }),
		},
		["10% less damage taken of each elemental damage type per matching adaptation"] = { flag("ElementalAdaptation") },
		["double adaptation effect"] = { flag("DoubleAdaptation") },
	}
	for _, element in ipairs({"Fire", "Cold", "Lightning"}) do
		local lower = element:lower()
		rules["when you consume a charge, trigger elemental surge to gain 1 "..lower.." surge"] = { mod(element.."SurgesPerCharge", "BASE", 1) }
		rules["gain added "..lower.." attack damage equal to 30% of thrown weapon's "..lower.." damage"] = { mod("Thrown"..element, "BASE", 30) }
	end
	for id, name in pairs(M.commands) do
		rules["grants skill: "..name:lower()] = { flag("Command:"..id) }
	end
	return rules
end

local function count(var, label, maximum, node, tooltip)
	return { var = "asc"..var, type = "count", label = label, ifNode = node, tooltip = tooltip,
		apply = function(val, modList)
			modList:NewMod("Multiplier:"..var, "BASE", math.min(maximum, math.max(0, val)), "Config")
		end }
end
local function toggle(var, label)
	return { var = "asc"..var, type = "check", label = label, ifCond = var,
		apply = function(_, modList) modList:NewMod("Condition:"..var, "FLAG", true, "Config") end }
end

local masteries = {
	{val = 0, label = "Use tree choice"}, {val = 8478, label = "Malice"}, {val = 13437, label = "Conviction"},
	{val = 18262, label = "Consideration"}, {val = 18378, label = "Bombardment"}, {val = 32805, label = "Ruin"},
	{val = 46444, label = "Determination"}, {val = 49122, label = "Pinpoint"},
}
function M.selectMastery(env)
	if not env.allocNodes[50042] then return end
	local choice = env.configInput["ascMastery"..env.weaponSet]
	if not choice or choice == 0 then return end
	for _, option in ipairs(masteries) do
		if choice == option.val and env.spec.nodes[choice] then
			for _, other in ipairs(masteries) do env.allocNodes[other.val] = nil end
			env.allocNodes[choice] = env.spec.nodes[choice]
			return
		end
	end
end

function M.options()
	local options = {
		count("FlaskInterval", "Life Flask use interval (ms):", 100000, 41619, "For a regularly used active flask, ignore any recovery time left when the next use starts."),
		count("OtherCombo", "Combo from other set:", 10000, 61586),
		count("CurrentCombo", "Combo earned in this set:", 10000, 61586),
		count("ShrineElapsed", "Seconds since Honourbound:", 10000, 14460),
		count("PossessedTime", "Seconds Beast summoned:", 1000000, 39887),
		count("TempestShots", "Projectiles through Tempest:", 10000, 40578),
		count("StoredImpale", "Total damage extracted:", 100000000, 29322, "Stored damage of the Spectral Impales consumed by one eligible hit, before mitigation. The explosion also hits the original target."),
		toggle("NeurotoxinActive", "Enemy paralysed by Neurotoxin?"),
		toggle("SoaringGround", "Standing on Soaring Ground?"),
		count("EruptionHits", "Molten Eruption hits:", 10, 52449),
		count("LastFire", "Previous hit Fire taken:", 100000000, 58646),
		count("LastCold", "Previous hit Cold taken:", 100000000, 58646),
		count("LastLightning", "Previous hit Lightning taken:", 100000000, 58646),
		count("BearLife", "Bear Spirit available Life:", 10000000, 28254, "Enter remaining Life while the Bear Spirit is active."),
		count("RollSpread", "Enemy hit range (+/- %):", 100, 34313, "Enemy damage inputs are midpoints. Enter half the range as a percentage of the midpoint. Blank assumes fixed damage. Assumes uniform independent rolls."),
		{ var = "ascShotsPerSecond", type = "countAllowZero", ifNode = 37523, label = "Shot events per second:", tooltip = "Rate of firing projectile attacks, counting simultaneous projectiles once. Leave blank to assume enough shots to sustain totems." },
		count("ThrownSlot", "Thrown hand (1 or 2):", 2, {15234,38214,62321}, "1 for main hand or 2 for off hand. Blank when the bonus is inactive."),
		count("SurgeCharges", "Charges consumed:", 6, {7979,42441}, "Charges consumed during the last 15 seconds, before spending Surges. Maximum six of each element."),
		count("ConduitStrikes", "Strikes inside one Conduit:", 10000, 5252),
		count("TempestKills", "Tempests shot down:", 10000, 26959, "Count destroyed Tempests covering the selected enemy."),
		count("DiskHits", "Sand Disk hits:", 10000, 37),
		count("HazardDetonations", "Hazards detonated:", 10000, 38263),
		count("ForgedConsumed", "Redblade-Forged consumed:", 10000, 15479),
		count("SwarmAdvance", "Swarm's Advance stacks:", 50, 38813),
		count("FlameTraining", "Your Flame Training stacks:", 5, 41076),
		count("KeeperTraining", "Keeper's Training stacks:", 5, 41076),
		count("SandsSpeed", "Sands speed bonus %:", 60, 10731, "1 to 60. Area bonus is 61 minus speed. Blank uses the mid-point of the cycle."),
		toggle("StolenSight", "Blinded enemy in Presence?"),
		toggle("CrushedPrimed", "Crushed a Primed enemy?"),
		toggle("VampiricBoost", "Vampirically boosted Strike?"),
		toggle("PresenceKill", "Enemy in Presence on kill?"),
		toggle("UndeadOrDemon", "Enemy is Undead or Demon?"),
		count("DarkRemnants", "Darkness Remnants collected:", 10000, 63282),
		count("BloodLoss", "Blood Loss at killing blow:", 100000000, 13437),
		count("AttackHits", "Attack hits on bleeding target:", 10000, 1718),
		count("ShadeBase", "Base Life of nearest Shade:", 10000000, 60377),
		count("ShadeHit", "Incoming hit before Shade:", 100000000, 1226),
		count("ImmobilisedPower", "Power immobilised:", 30, 51546),
		count("TeachingEvents", "Teachings spent or lost:", 30, 51546),
		count("FeatherSeconds", "Seconds gaining Feathers:", 12, 46070),
		count("JadeSpent", "Jade consumed for Guard:", 10, 6127, "Stacks consumed by Encase in Jade for the current Guard. You cannot gain Jade during Guard."),
		count("JadeStacks", "Current Jade stacks:", 10, 6127, "One per second, maximum 10. Set to zero after spending them on Encase in Jade."),
		count("BlockedDamage", "Damage blocked in last 4s:", 100000000, 60095, "Enter damage blocked for the currently active Guard, excluding expired or consumed amounts."),
		count("StagLeaps", "Stag leaps before this hit:", 100, 27773),
		count("WispDistance", "Metres since last Stampede:", 30, 41401),
		toggle("StampedeEnded", "Gained Wisp at Stampede end?"),
		count("GloryConsumed", "Glory consumed:", 10000, 39210),
		count("RarePowerSlain", "Rare/Unique Power slain:", 10000, 12799),
		count("SlainPower", "Total enemy Power slain:", 10000, 29307),
		count("ComboSpent", "Combo spent on this use:", 10000, 41751),
		count("PriorHit", "Damage of hit 4s ago:", 100000000, 28153),
		count("TargetLife", "Target maximum Life:", 1000000000, {3704,17646}),
		toggle("ConcentrationRecovering", "No Concentration lost in 5s?"),
		count("DarknessSpent", "Darkness spent:", 100000, 10414),
		{ var = "pactManaPercent", type = "countAllowZero", ifSkill = "Pyromantic Pact", label = "Pact current Mana %:", defaultPlaceholderState = 100,
			tooltip = "Percentage of maximum Mana available before casting. Capped by unreserved Mana." },
		{ var = "pactHighMana", type = "check", ifSkill = "Pyromantic Pact", label = "Pact at High Mana?",
			tooltip = "Double both Pyromantic Pact effects while at High Mana." },
		count("MissingConcentration", "Enemy missing Concentration %:", 100, 46535, "Enter the percentage depleted, from 0 to 100. No Mercy scales from 0% to 40% more damage."),
		count("AscMissingMana", "Missing Mana %:", 100, 39204, "Each full 10% missing grants 20% increased Arcane Surge effect."),
		count("AscMissingLife", "Missing unreserved Life %:", 100, 62804, "Each full 5% missing grants 10% increased Life Recovery Rate."),
		toggle("EnemyBloodBoils", "Enemy affected by Blood Boils?"),
		toggle("AmbushingSkill", "Is this an Ambushing skill?"),
		toggle("DetonatedByDetonator", "Detonated by a Detonator?"),
		toggle("DeflectedRecently", "Have you Deflected Recently?"),
	}
	for _, element in ipairs({"Fire","Cold","Lightning"}) do
		table.insert(options, count(element.."Adaptations", "Active "..element.." Adaptations:", 3, 58646,
			"Enter active stacks. Maximum 3 shared across elements. Invalid totals are ignored."))
	end
	for set = 1, 3 do
		table.insert(options, { var = "ascMastery"..set, type = "list", label = "Set "..set.." Weapon Mastery:", ifNode = 50042,
			list = masteries, defaultState = 0, tooltip = "Overrides the tree mastery for calculations with this weapon set." })
	end
	return options
end

function M.beforeDefence(db)
	if db:Flag(nil, "SandsOfTime") then
		local speed = db:Sum("BASE", nil, "Multiplier:SandsSpeed")
		if speed < 1 then speed = 30.5 end
		for _, stat in ipairs({"Speed", "WarcrySpeed", "TotemPlacementSpeed"}) do
			db:NewMod(stat, "INC", speed, "Sands of Time")
		end
		db:NewMod("AreaOfEffect", "INC", 61 - speed, "Sands of Time")
	end
	if db:Flag(nil, "ElementalAdaptation") then
		local effect = db:Flag(nil, "DoubleAdaptation") and 20 or 10
		local total, peak, selected = 0, 0, nil
		for _, element in ipairs({"Fire","Cold","Lightning"}) do
			total = total + db:Sum("BASE", nil, "Multiplier:"..element.."Adaptations")
			local amount = db:Sum("BASE", nil, "Multiplier:Last"..element)
			if amount > peak then
				peak, selected = amount, element
			elseif amount == peak then
				selected = nil -- tied elements require manual selection
			end
		end
		if total > 3 then return end -- no valid hit history exceeds the shared cap
		for _, element in ipairs({"Fire","Cold","Lightning"}) do
			local n = db:Sum("BASE", nil, "Multiplier:"..element.."Adaptations")
			if total < 3 and element == selected and db:Flag(nil, "AdaptFromHit") then n = n + 1 end
			if n > 0 then
				db:NewMod(element.."DamageTaken", "MORE", -math.min(100, effect * n), "Adaptation")
			end
		end
	end
end
function M.pact(env)
	local db, out = env.modDB, env.player.output
	local cost = db:Max(nil, "PactManaPermyriad") or 0
	if cost <= 0 then return end
	local scale = env.configInput.pactHighMana and 2 or 1
	local pct = math.max(0, math.min(100, env.configInput.pactManaPercent or 100))
	local mana = math.min(out.ManaUnreserved or out.Mana, out.Mana * pct / 100)
	local extra = (db:Max(nil, "PactFirePerHundred") or 0) * math.floor(math.max(0, mana) / 100)
	db:NewMod("ManaCostBase", "BASE", math.floor(out.Mana * cost * scale / 10000), "Pyromantic Pact", 0, 0, skill("Spell"), skill("Channel", true))
	db:NewMod("DamageGainAsFire", "BASE", extra * scale, "Pyromantic Pact", 0, 0, skill("Spell"), skill("Channel", true))
end
-- These are event estimates, not extra hits on every target. Keep them
-- separate from Total DPS when the game does not guarantee overlap or uptime.
local fields = {
	{ "FlaskTime", "Life Flask time / use", "s" }, { "FlaskLost", "Overwritten time", "s" },
	{ "Extract", "Extraction limit / hit" }, { "KeepStealth", "Stealth kept / hit", "%" },
	{ "Banked", "Combo after swap" }, { "Shrine", "Shrine remaining", "s" },
	{ "Spirit", "Next spirit change", "s" }, { "CopiesLost", "Copies prevented" },
	{ "Recharge", "ES/s during sacrifice" }, { "Stag", "Leaps per Stag" },
	{ "SpectralHit", "Chaos on extraction" }, { "SpectralArea", "Chaos explosion" }, { "Neurotoxin", "Neurotoxin / blast", "%" },
	{ "StrikeSplash", "Strike splash radius", "m" }, { "Forged", "Redblade-Forged" },
	{ "Weakness", "Weakness reveal", "%" }, { "Pinned", "Actions prevented", "%" },
	{ "SpreadRadius", "Ignite spread radius", "m" }, { "SpreadDelay", "Ignite spread delay", "s" },
	{ "BearLife", "Bear pool" },
	{ "FireSurges", "Fire Surges" }, { "ColdSurges", "Cold Surges" }, { "LightningSurges", "Lightning Surges" },
	{ "Conduits", "Conduits / use" }, { "Arc", "Arc triggers / Conduit" }, { "Tempests", "Tempests / use" },
	{ "Durability", "Durability / Tempest" }, { "Icy", "Icy Slam triggers" }, { "Darts", "Dart Trap triggers" },
	{ "Blades", "Wind Blades applied" }, { "Mirages", "Mirage echoes" }, { "Final", "Final Strike uses" }, { "Branches", "Extra branches" },
	{ "SwarmMin", "Raw self-hit min" }, { "SwarmMax", "Raw self-hit max" },
	{ "SwarmLoss", "Raw self-damage / s" }, { "NecroticTime", "Avg. sec / expiry", "s" },
	{ "CharmCost", "Mana / empty Charm" }, { "Shadowcloak", "Shadowcloak gain" },
	{ "AmbushBlood", "Blood / ambush hit" }, { "BloodLeech", "Leech on kill" },
	{ "DeflectFrenzy", "Frenzy / next deflect" }, { "Feathers", "Feathers ready" },
	{ "FeatherEffect", "Bounty effect", "x" }, { "WispSpend", "Wisps / next attack" },
	{ "Teachings", "Teachings remaining" }, { "Aggravate", "Aggravate chance", "%" },
	{ "Explosion", "Inquisition chance", "%" }, { "ShadeLife", "Maximum Shade Life" },
	{ "Intercept", "Hit taken by Shade" }, { "TotemTime", "Totem time at 0 Life", "s" },
	{ "Boost", "Vampiric boosts / s" }, { "Freeze", "Uses per Freeze" },
	{ "GloryCapacity", "Glory capacity" }, { "GloryRate", "Passive Glory / s" },
	{ "GloryReady", "Passive fill time", "s" }, { "GloryKill", "Glory per kill" },
	{ "ValourRate", "Valour / s" }, { "ValourGain", "Valour on spend" },
	{ "Wisps", "Vivid Wisps ready" }, { "FeatherTime", "Seconds / Feather" },
	{ "Touches", "Reaper's Touch gain" }, { "Streak", "Killstreak gain" },
	{ "Combo", "Combo / gain" }, { "ComboDelay", "ES delay removed", "s" },
	{ "Sacrifice", "ES / spell cast" }, { "SlamEvents", "Aftershocks / slam" },
	{ "Repeats", "Expected repeats / use" }, { "Echoes", "Extra echoes / use" },
	{ "Frenzy", "Frenzy / gain" }, { "Power", "Power charges / gain" },
	{ "DecimateMin", "Opening Life loss min" }, { "DecimateMax", "Opening Life loss max" },
	{ "Focus", "Max Concentration" }, { "FocusHit", "Break / avg. hit" },
	{ "FocusRegen", "Concentration / s" }, { "Delayed", "Delayed hit (4s)" },
	{ "DarkRate", "Darkness / s" }, { "DarkSpent", "Effective spend" },
	{ "DarkBonus", "Added max Darkness" }, { "Range", "Remnant range", "x" },
	{ "Detection", "Detection (<10m)", "x" }, { "Infusions", "Infusions / pickup" },
	{ "Remnants", "Collections / Remnant" }, { "AdaptTime", "Adaptation duration", "s" },
}
function M.section()
	local rows = { haveOutput = "AscendancyStats" }
	for _, field in ipairs(fields) do
		local key = "Asc"..field[1]
		table.insert(rows, { label = field[2], haveOutput = key, { format = "{2:output:"..key.."}"..(field[3] or "") } })
	end
	return { 1, "AscendancyStats", 1, colorCodes.OFFENCE, {{ label = "Ascendancy mechanics", data = rows }} }
end

function M.calculate(env)
	local db, out, active = env.modDB, env.player.output, env.player.mainSkill
	local function base(name) return db:Sum("BASE", nil, name) end
	local function put(key, value)
		if value and value > 0 then
			out.AscendancyStats = 1
			out["Asc"..key] = value
		end
	end
	local types, cfg, list = active.skillTypes, active.skillCfg, active.skillModList
	if active.activeEffect.grantedEffect.id == "QueensProcessionReservationPlayer" then
		local level = active.activeEffect.grantedEffectLevel
		put("SwarmMin", level.selfMin)
		put("SwarmMax", level.selfMax)
		put("SwarmLoss", (level.selfMin + level.selfMax) / 2 * (out.Speed or 0))
	end
	put("NecroticTime", 16 * list:Sum("BASE", cfg, "NecroticChance") / 100)
	for _, element in ipairs({"Fire", "Cold", "Lightning"}) do
		put(element.."Surges", math.min(6, base(element.."SurgesPerCharge") * base("Multiplier:SurgeCharges")))
	end
	put("Conduits", base("ConduitCount"))
	put("Arc", base("ArcEvents"))
	put("Tempests", base("Tempests"))
	if out.AscTempests then put("Durability", 10 * db:More(nil, "TempestDurability")) end
	put("Icy", base("IcyEvents"))
	put("Darts", base("DartEvents"))
	put("Blades", base("DiskBlades"))
	put("Mirages", base("MirageStrikes"))
	put("Final", list:Sum("BASE", cfg, "FinalStrikeUses"))
	put("Branches", list:Sum("BASE", cfg, "ExtraBranches"))
	put("SpreadRadius", base("IgniteSpreadRadius"))
	put("SpreadDelay", base("IgniteSpreadDelay"))
	put("Forged", math.min(10, base("ForgedGain")))
	if db:Flag(nil, "RevealWeakness") then put("Weakness", 100) end
	if env.enemy.modDB:Flag(nil, "CannotActPinned") then put("Pinned", 100) end
	put("BearLife", out.AscBearPool)
	if out.AscSpectralArea and out.AscSpectralArea > 0 and db:Flag(nil, "SpectralNeurotoxin") and (out.EnemyAilmentThreshold or 0) > 0 then
		put("Neurotoxin", math.min(100, 20 * out.AscSpectralArea / out.EnemyAilmentThreshold))
	end
	if out.AscSpectralArea or out.AscStrikeSplash then out.AscendancyStats = 1 end
	if base("AdditionalExtract") > 0 then put("Extract", 1 + base("AdditionalExtract")) end
	if db:Flag(nil, "KeepStealthOnDeflect") then put("KeepStealth", out.DeflectChance) end
	if env.allocNodes[61586] then put("Banked", base("RetainedCombo") + base("Multiplier:CurrentCombo")) end
	local shrine = base("HonourShrine")
	if shrine > 0 then put("Shrine", shrine - base("Multiplier:ShrineElapsed")) end
	local period = base("SpiritInterval")
	if period > 0 and active.uniqueBeast then put("Spirit", period - base("Multiplier:PossessedTime") % period) end
	if db:Flag(nil, "NoTempestCopies") then put("CopiesLost", base("Multiplier:TempestShots")) end
	if db:Flag(nil, "SacrificeKeepsRecharge") then put("Recharge", out.EnergyShieldRecharge) end
	if db:Flag(nil, "StagLeap") then put("Stag", base("Multiplier:StagLeaps")) end
	if env.nonQueuedFlaskDuration then
		local interval = base("Multiplier:FlaskInterval") / 1000
		local duration = env.nonQueuedFlaskDuration
		put("FlaskTime", interval == 0 and duration or math.min(interval, duration))
		-- Only an early reuse overwrites the remaining recovery; a later one loses nothing.
		if interval > 0 then put("FlaskLost", math.max(0, duration - interval)) end
	end
	put("CharmCost", math.floor(base("CharmMana")))
	put("Shadowcloak", base("ShadowcloakGain"))
	put("AmbushBlood", (out.AverageHit or 0) * base("AmbushBlood") / 100)
	put("BloodLeech", base("BloodLossLeech"))
	put("DeflectFrenzy", base("FrenzyOnDeflect"))
	put("Teachings", math.min(30, base("TeachingGain")) - base("TeachingLoss"))
	put("Aggravate", 100 * (1 - (1 - base("AggravatePerHit") / 100) ^ base("Multiplier:AttackHits")))
	if env.allocNodes[37078] then put("Explosion", db:Flag(nil, "DoubleInquisition") and 20 or 10) end
	local shadeLife = base("Multiplier:ShadeBase") * (1 + db:Sum("INC", nil, "ShadeLife") / 100)
	if base("ShadeAbsorb") > 0 then
		put("ShadeLife", shadeLife)
		put("Intercept", math.min(shadeLife, base("Multiplier:ShadeHit") * base("ShadeAbsorb") / 100))
	end
	put("TotemTime", base("TotemGrace"))
	if base("VampiricInterval") > 0 then put("Boost", 1 / base("VampiricInterval")) end
	if base("ExtraFreezeUses") > 0 then put("Freeze", 1 + base("ExtraFreezeUses")) end
	local glory = active.skillData.gloryCost
	if glory and glory > 0 then
		local banner = types[SkillType.Banner] and base("BannerGlory") or 0
		local tick = base("GloryPerTick")
		local mult = 1 + list:Sum("INC", cfg, "GloryGeneration") / 100
		put("GloryCapacity", glory * db:More(nil, "GloryCapacity"))
		put("GloryRate", (tick / 2 + banner) * mult)
		if out.AscGloryRate then
			local pairs = math.max(0, math.ceil(glory / (out.AscGloryRate * 2)) - 1)
			put("GloryReady", pairs * 2 + ((pairs * (tick + banner * 2) + banner) * mult >= glory and 1 or 2))
		end
	end
	put("GloryKill", base("GloryOnKill"))
	put("ValourRate", base("ValourPerTick") / 2)
	put("ValourGain", base("ValourFromGlory"))
	put("Wisps", math.min(3, base("VividWisp")))
	local feathers = base("OwlFeatherRate") * (1 + db:Sum("INC", nil, "OwlFeatherRate") / 100)
	if feathers > 0 then
		put("FeatherTime", 1 / feathers)
		local available = math.min(3, math.floor(feathers * base("Multiplier:FeatherSeconds")))
		put("Feathers", available)
		put("FeatherEffect", math.min(available, base("FeathersPerDodge")))
	end
	if db:Flag(nil, "SpendWisps") then put("WispSpend", out.AscWisps) end
	put("Touches", base("ReaperTouch"))
	put("Streak", base("KillstreakGained"))
	if base("ComboPerGain") > 0 or db:Flag(nil, "ComboAllHits") then put("Combo", 1 + base("ComboPerGain")) end
	put("ComboDelay", base("ComboDelayReduction"))
	put("Sacrifice", base("SacrificePerSpell"))
	if types[SkillType.Slam] and not types[SkillType.UsedByTotem] and not types[SkillType.Triggered] then
		put("SlamEvents", base("SelfSlamAftershocks") / 100 + (types[SkillType.CreatesFissure] and 0 or base("ThirdSlamAftershocks") / 3))
	end
	put("Echoes", list:Sum("BASE", cfg, "EchoChance") / 100)
	for _, kind in ipairs({"Power", "Frenzy"}) do
		local chance = base("Extra"..kind.."Chance")
		if chance > 0 then put(kind, 1 + math.min(chance, 100) / 100) end
	end
	local life = base("Multiplier:TargetLife")
	if db:Flag(nil, "DecimatingStrike") then
		put("DecimateMin", life * 0.05)
		put("DecimateMax", life * 0.30)
	end
	local focus = life * base("ConcentrationPercent") / 100
	put("Focus", focus)
	put("FocusHit", math.min(focus, (out.AverageHit or 0) * base("ConcentrationBreak") / 100))
	put("FocusRegen", focus * base("ConcentrationRecovery") / 100)
	put("Delayed", base("DelayedHit"))
	put("DarkRate", base("DarknessPerSecond"))
	local spent = db:Sum("INC", nil, "DarknessConsumed")
	if spent > 0 then put("DarkSpent", math.floor(base("Multiplier:DarknessSpent") * (1 + spent / 100))) end
	put("DarkBonus", base("DarknessLimitBonus"))
	local range = db:Sum("INC", nil, "RemnantDistance")
	if range > 0 then put("Range", 1 + range / 100) end
	local detection = db:Sum("INC", nil, "NearbyDetectionRange")
	if detection ~= 0 then put("Detection", 1 + detection / 100) end
	if base("ExtraInfusions") > 0 then put("Infusions", 1 + base("ExtraInfusions")) end
	if base("ExtraRemnants") > 0 then put("Remnants", 1 + base("ExtraRemnants")) end
	put("AdaptTime", db:Override(nil, "AdaptationDuration"))
end
return M
