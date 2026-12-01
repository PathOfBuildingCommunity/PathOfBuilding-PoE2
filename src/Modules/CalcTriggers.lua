-- Path of Building
--
-- Module: Calc Triggers
-- Performs trigger rate calculations
--

---@class Calcs
local calcs = require("Modules.CalcBase")

local ipairs = ipairs
local t_insert = table.insert
local m_min = math.min
local m_max = math.max
local m_floor = math.floor
local m_ceil = math.ceil
local m_sqrt = math.sqrt
local s_format = string.format
local m_huge = math.huge

-- Mods a skill that triggers others grants to the skills it triggers, such as from its quality or supports
---@param skill ActiveSkill
---@param triggerSkill ActiveSkill
local function addTriggerSkillMods(skill, triggerSkill)
	local source = "Skill:" .. triggerSkill.activeEffect.grantedEffect.id
	for _, value in ipairs(triggerSkill.skillModList:List(triggerSkill.skillCfg, "TriggeredSkillMod")) do
		local mod = value.mod
		skill.skillModList:NewMod(mod.name, mod.type, mod.value, mod.source or source, mod.flags, mod.keywordFlags, unpack(mod))
	end
end

local function isTriggered(skill)
	return skill.skillData.triggeredByUnique or skill.skillData.triggered or skill.skillTypes[SkillType.InbuiltTrigger] or skill.skillTypes[SkillType.Triggered] or skill.activeEffect.grantedEffect.triggered or (skill.activeEffect.srcInstance and skill.activeEffect.srcInstance.triggered)
end

local dmgTypeList = {"Physical", "Lightning", "Cold", "Fire", "Chaos"}

---@param env Env
---@param skill ActiveSkill
---@return table<string, boolean>
local function getSkillFlags(env, skill)
	local statSet = env.mode == "CALCS" and skill.activeEffect.statSetCalcs or skill.activeEffect.statSet
	return statSet and statSet.skillFlags or {}
end

-- PoE2 Meta gems
--
-- A meta gem accumulates Energy from its own condition and triggers every skill
-- socketed alongside it once Energy reaches maximum while discarding excess energy.
-- Maximum Energy is the sum of the Energy cost of each socketed skill, which is
-- derived from that skill's total cast time.

-- Energy cost of a single skill socketed in a meta gem.
-- Modifiers to Total cast time count double towards the cost.
---@param skill ActiveSkill
---@return number
local function calcSocketedSkillEnergy(skill)
	local energyPerSecond = 1000 / skill.skillData.energyPerCastTimeMs
	local baseCastTime = skill.activeEffect.grantedEffect.castTime or 0
	local addedCastTime = skill.skillModList:Sum("BASE", skill.skillCfg, "TotalCastTime")
	return baseCastTime * energyPerSecond + addedCastTime * energyPerSecond * 2
end

-- The meta gem driving the skill currently being calculated
---@param env Env
---@param actor Actor
---@return ActiveSkill?
local function findMetaGemSkill(env, actor)
	local srcInstance = actor.mainSkill.triggeredBy.srcInstance
	for _, skill in ipairs(env.player.activeSkillList) do
		if skill.skillTypes[SkillType.Meta] and skill.socketGroup == actor.mainSkill.socketGroup and skill.activeEffect.srcInstance == srcInstance then
			return skill
		end
	end
end

-- Total Energy needed for one trigger, and the skills that will be triggered.
-- Invocations store up to their own maximum Energy and spend the socketed skills' total on each trigger
---@param env Env
---@param metaSkill ActiveSkill
---@param breakdown string[]?
---@return number maxEnergy
---@return ActiveSkill[] triggeredSkills
local function calcMaxEnergy(env, metaSkill, breakdown)
	local isInvocation = metaSkill.skillTypes[SkillType.Invocation]
	local maxEnergy = not isInvocation and metaSkill.skillData.maxEnergy or 0
	local triggeredSkills = {}
	for _, skill in ipairs(env.player.activeSkillList) do
		if skill.socketGroup == metaSkill.socketGroup and skill.skillData.energyPerCastTimeMs and not getSkillFlags(env, skill).disable then
			t_insert(triggeredSkills, skill)
			if metaSkill.skillData.maxEnergyFromSocketedSkills or isInvocation then
				local energy = calcSocketedSkillEnergy(skill)
				maxEnergy = maxEnergy + energy
				if breakdown then
					t_insert(breakdown, s_format("+ %.0f ^8(%s)", energy, skill.activeEffect.grantedEffect.name))
				end
			end
		end
	end
	return maxEnergy, triggeredSkills
end

---@param skill ActiveSkill
local function canHit(skill)
	return skill.skillTypes[SkillType.Attack] or skill.skillTypes[SkillType.Damage]
end

---@param output Output
---@param kind "StoredCritAvg"|"StoredCombinedAvg"
---@return number
local function sumDamageTypes(output, kind)
	local total = 0
	for _, damageType in ipairs(dmgTypeList) do
		total = total + (output[damageType .. kind] or 0)
	end
	return total
end

-- Hit damage before mitigation, as used for ailments.
---@param output Output
---@param kind "StoredCritAvg"|"StoredCombinedAvg"
---@param skillData table<string, any>
---@return number
local function unmitigatedDamage(output, kind, skillData)
	if output.MainHand or output.OffHand then
		local mainHand = output.MainHand and sumDamageTypes(output.MainHand, kind) or 0
		local offHand = output.OffHand and sumDamageTypes(output.OffHand, kind) or 0
		if mainHand > 0 and offHand > 0 and not skillData.combinesHitsWhenDualWielding then
			return (mainHand + offHand) / 2
		end
		return mainHand + offHand
	end
	return sumDamageTypes(output, kind)
end

---@param env Env
---@return number
local function getMonsterPower(env)
	return env.modDB:Override(nil, "MonsterPower") or env.modDB:Sum("BASE", nil, "MonsterPower")
end

---@alias MetaGemEnergyFunc fun(env: Env, actor: Actor, metaData: table<string, any>, energyMult: number, maxEnergy: number, config: MetaGemConfig, capacity: number?): energyPerEvent: number?, eventRate: number?, source: ActiveSkill?, breakdown: string[]?, sourceEnergyMult: number?

---@class MetaGemConfig
---@field eventName string What gains the Energy, used in breakdowns
---@field energy MetaGemEnergyFunc Energy per event, events per second, and the skill causing them if any. No Energy means no source was found
---@field energyStat string? hitEnergy: skillData key of the meta gem's Energy per Monster Power
---@field onCrit boolean? hitEnergy: only Critical Hits generate Energy
---@field sourceCond (fun(skill: ActiveSkill): boolean?)? hitEnergy: which skills can generate Energy
---@field keepExcessEnergy boolean? Energy beyond maximum counts towards the next trigger instead of being discarded
---@field allowFakeHit boolean? hitEnergy: skills that only inflict Ailments as though Hitting can generate Energy
---@field sourceEnergy (fun(env: Env, cachedData: CachedSkillData, metaData: table<string, any>, config: MetaGemConfig, maxAward: number?): number?, number?, string[]?)? hitEnergy: Energy per event and events per second for a source, defaults to Energy from hit damage. maxAward caps the base Energy of each event

-- Energy gained from our own hits scales with the share of the enemy's Ailment Threshold
-- the hit deals, so harder hits generate more
---@param env Env
---@param cachedData CachedSkillData
---@param metaData table<string, any>
---@param config MetaGemConfig
---@param maxAward number?
---@return number? energyPerHit
---@return number? hitRate
local function calcHitEnergy(env, cachedData, metaData, config, maxAward)
	local output = cachedData.Env.player.output
	local rate = (cachedData.HitSpeed or cachedData.Speed or 0) * (output.DpsMultiplier or 1)
	if config.onCrit then
		if (output.CritChance or 0) <= 0 then
			return
		end
		-- Critical Hit chance already accounts for missing
		rate = rate * output.CritChance / 100
	else
		rate = rate * (output.HitChance or 100) / 100
	end
	local damage = unmitigatedDamage(output, config.onCrit and "StoredCritAvg" or "StoredCombinedAvg", cachedData.ActiveSkill.skillData)
	return m_min(metaData[config.energyStat] * getMonsterPower(env) * damage / output.EnemyAilmentThreshold, maxAward or m_huge), rate
end

-- Hits after a Freeze ends until Freeze buildup reaches 100% again. Freezing multiplies the target's
-- Freeze threshold, which then returns to normal over time
---@param hitRate number
---@param buildup number Freeze buildup per hit against the unmodified threshold, in percent
---@param frozenTime number
---@return integer
local function calcHitsToFreeze(hitRate, buildup, frozenTime)
	local mult = data.gameConstants.FreezeThresholdModifier / 100
	local decayTime = data.gameConstants.FreezeModifierDuration
	local decayRate = (mult - 1) / decayTime
	local hits, total, time = 0, 0, frozenTime
	while time < decayTime do
		total = total + buildup / (mult - decayRate * time)
		hits = hits + 1
		if total >= 100 - 1e-9 then
			return hits
		end
		time = frozenTime + hits / hitRate
	end
	-- The threshold is back to normal, so the rest builds up at the full rate
	return hits + m_ceil((100 - total) / buildup - 1e-9)
end

-- Energy per Elemental Ailment inflicted with hits, averaged over the Ailments the skill inflicts
---@param env Env
---@param cachedData CachedSkillData
---@param metaData table<string, any>
---@param config MetaGemConfig
---@param maxAward number? Base Energy that can be stored, as an Invocation can't hold more than its maximum
---@return number? energyPerAilment
---@return number? ailmentRate
---@return string[]? breakdown
local function calcAilmentEnergy(env, cachedData, metaData, config, maxAward)
	-- TODO: fake hit Ignites only apply once Flammability reaches 50%: https://www.poe2wiki.net/wiki/Fake_hit
	local output = cachedData.Env.player.output
	local hitRate = (cachedData.HitSpeed or cachedData.Speed or 0) * (output.DpsMultiplier or 1) * (output.HitChance or 100) / 100
	if hitRate <= 0 then
		return
	end
	local power = getMonsterPower(env)
	local shockRate = hitRate * (output.ShockChance or 0) / 100
	local igniteRate = hitRate * (output.IgniteChancePerHit or 0) / 100
	local freezeRate, frozenTime = 0, 0
	if (output.FreezeBuildupAvg or 0) > 0 then
		frozenTime = data.gameConstants.FreezeDuration * (output.FreezeDurationMod or 1)
		freezeRate = 1 / (frozenTime + calcHitsToFreeze(hitRate, output.FreezeBuildupAvg, frozenTime) / hitRate)
	end
	local rate = shockRate + igniteRate + freezeRate
	if rate <= 0 then
		return
	end
	local shockEnergy = metaData.energyPerPowerOnShock * power
	local igniteEnergy = metaData.energyPerPowerOnIgnite * power * (output.IgniteUnmitigatedDamage or 0) / output.EnemyAilmentThreshold
	local freezeEnergy = metaData.energyPerPowerOnFreeze * power
	maxAward = maxAward or m_huge
	local capped = shockEnergy > maxAward or igniteEnergy > maxAward or freezeEnergy > maxAward
	shockEnergy, igniteEnergy, freezeEnergy = m_min(shockEnergy, maxAward), m_min(igniteEnergy, maxAward), m_min(freezeEnergy, maxAward)
	local breakdown
	if env.player.breakdown then
		breakdown = {}
		if shockRate > 0 then
			t_insert(breakdown, s_format("^8%.2f Shocks per second, %.2f base Energy each (Monster Power)", shockRate, shockEnergy))
		end
		if igniteRate > 0 then
			t_insert(breakdown, s_format("^8%.2f Ignites per second, %.2f base Energy each (Monster Power x unmitigated Ignite damage / enemy Ailment Threshold)", igniteRate, igniteEnergy))
		end
		if freezeRate > 0 then
			t_insert(breakdown, s_format("^8%.2f Freezes per second, %.2f base Energy each (Monster Power x %d)", freezeRate, freezeEnergy, metaData.energyPerPowerOnFreeze))
			t_insert(breakdown, s_format("^8(frozen for %.2fs, Freeze threshold x%d after each Freeze, returning to normal over %ds)", frozenTime, data.gameConstants.FreezeThresholdModifier / 100, data.gameConstants.FreezeModifierDuration))
		end
		if capped then
			t_insert(breakdown, s_format("^8(each capped at %.2f base Energy, as no more can be stored)", maxAward))
		end
	end
	return (shockRate * shockEnergy + igniteRate * igniteEnergy + freezeRate * freezeEnergy) / rate, rate, breakdown
end
-- Only hits made by the player themselves, with the weapon set the triggered skill is used in, can trigger things
---@param env Env
---@param skill ActiveSkill
---@param sourceCond (fun(skill: ActiveSkill): boolean?)?
---@param allowFakeHit boolean? Also accept skills that only inflict Ailments as though Hitting
local function isHitSource(env, skill, sourceCond, allowFakeHit)
	local flags = getSkillFlags(env, skill)
	local usedByPlayer = not (skill.skillTypes[SkillType.OtherThingUsesSkill] or skill.skillTypes[SkillType.UsedByProxy] or flags.totem or flags.trap or flags.mine)
	local weaponSet = skill.socketGroup and skill.socketGroup.usingSkillSet
	local inWeaponSet = not weaponSet or weaponSet == env.weaponSet
	return canHit(skill) and (allowFakeHit or not flags.fakeHit) and not isTriggered(skill) and usedByPlayer and inWeaponSet and not flags.disable and (not sourceCond or sourceCond(skill))
end

-- Source skill calculations, shared by one calculator override's passes
---@param env Env
---@param skill ActiveSkill
---@return CachedSkillData?
local function getSourceData(env, skill)
	local uuid = cacheSkillUUID(skill, env)
	local sourceCache = env.triggerSourceCache
	local cachedData = sourceCache and sourceCache[uuid]
	if not cachedData then
		if not GlobalCache.cachedData[env.mode][uuid] or env.mode == "CALCULATOR" then
			calcs.buildActiveSkill(env, env.mode, skill, uuid)
		end
		cachedData = GlobalCache.cachedData[env.mode][uuid]
		if sourceCache then
			sourceCache[uuid] = cachedData
		end
	end
	return cachedData
end

-- Pick the skill whose hits trigger the meta gem most often.
-- Energy beyond maximum is discarded, so sources are compared by trigger rate
---@type MetaGemEnergyFunc
local function hitEnergy(env, actor, metaData, energyMult, maxEnergy, config, capacity)
	local source, bestEnergy, bestRate, bestTriggerRate, bestBreakdown, bestSourceMult = nil, 0, 0, 0, nil, 1
	for _, skill in ipairs(env.player.activeSkillList) do
		if isHitSource(env, skill, config.sourceCond, config.allowFakeHit) then
			local cachedData = getSourceData(env, skill)
			if cachedData then
				local sourceSkill = cachedData.ActiveSkill
				local sourceMult = sourceSkill.skillModList:More(sourceSkill.skillCfg, "EnergyGeneratedFromSkill")
				local maxAward = capacity and sourceMult * energyMult > 0 and capacity / (sourceMult * energyMult) or nil
				local energy, rate, energyBreakdown = (config.sourceEnergy or calcHitEnergy)(env, cachedData, metaData, config, maxAward)
				local energyPerHit = energy and m_floor(energy * sourceMult * energyMult * 100 + 1e-9) / 100
				local triggerRate = energyPerHit and energyPerHit > 0 and rate / m_ceil(maxEnergy / energyPerHit - 1e-9)
				if triggerRate and triggerRate > bestTriggerRate then
					source, bestEnergy, bestRate, bestTriggerRate, bestBreakdown, bestSourceMult = skill, energy, rate, triggerRate, energyBreakdown, sourceMult
				end
			end
		end
	end
	if source then
		return bestEnergy, bestRate, source, bestBreakdown, bestSourceMult
	end
end

-- Enemy hit types with the outputs for avoiding them. "Average" uses an equal mix of the first four
local blockHitTypes = {
	{ name = "Melee", evade = "MeleeEvadeChance", dodge = "EffectiveAttackDodgeChance", block = "EffectiveBlockChance" },
	{ name = "Projectile", evade = "ProjectileEvadeChance", dodge = "EffectiveAttackDodgeChance", block = "EffectiveProjectileBlockChance" },
	{ name = "Spell", evade = "SpellEvadeChance", dodge = "EffectiveSpellDodgeChance", block = "EffectiveSpellBlockChance" },
	{ name = "SpellProjectile", evade = "SpellProjectileEvadeChance", dodge = "EffectiveSpellDodgeChance", block = "EffectiveSpellProjectileBlockChance" },
	{ name = "Untyped", block = "EffectiveBlockChance" },
}

---@type MetaGemEnergyFunc
local function blockEnergy(env, actor, metaData)
	local output = actor.output
	local enemySkillTime = output.enemySkillTime or 0
	local damageCategory = env.configInput.enemyDamageType or "Average"
	if enemySkillTime <= 0 then
		return metaData.energyOnBlock, 0
	end
	-- Hits that are evaded or dodged can't be blocked
	local blockChance, hitTypes = 0, 0
	for _, hitType in ipairs(blockHitTypes) do
		if hitType.name == damageCategory or (damageCategory == "Average" and hitType.name ~= "Untyped") then
			local hitChance = (1 - (output[hitType.evade] or 0) / 100) * (1 - (output[hitType.dodge] or 0) / 100)
			blockChance = blockChance + hitChance * (output[hitType.block] or 0) / 100
			hitTypes = hitTypes + 1
		end
	end
	if hitTypes == 0 then
		return metaData.energyOnBlock, 0
	end
	return metaData.energyOnBlock, blockChance / hitTypes / enemySkillTime
end

---@param skill ActiveSkill
local function isMeleeAttack(skill)
	return skill.skillTypes[SkillType.Melee] and skill.skillTypes[SkillType.Attack]
end

-- Keyed by the hidden support each meta gem applies to its socketed skills.
-- energy returns the Energy gained per event, how often that event happens, and the skill causing it if any
---@type table<string, MetaGemConfig>
local metaGemConfigs = {
	["SupportMetaCastOnCritPlayer"] = { eventName = "Critical Hit", energy = hitEnergy, energyStat = "energyPerPowerOnCrit", onCrit = true },
	["SupportMetaCastFireSpellOnHitPlayer"] = { eventName = "melee Hit", energy = hitEnergy, energyStat = "energyPerPowerOnMeleeHit", sourceCond = isMeleeAttack },
	["SupportMetaCastLightningSpellOnHitPlayer"] = { eventName = "melee Hit", energy = hitEnergy, energyStat = "energyPerPowerOnMeleeHit", sourceCond = isMeleeAttack },
	["SupportMetaCastOnElementalAilmentPlayer"] = { eventName = "Elemental Ailment", energy = hitEnergy, sourceEnergy = calcAilmentEnergy, keepExcessEnergy = true, allowFakeHit = true },
	["SupportElementalInvocationPlayer"] = { eventName = "Elemental Ailment", energy = hitEnergy, sourceEnergy = calcAilmentEnergy, allowFakeHit = true },
	["SupportMetaCastOnBlockPlayer"] = { eventName = "Block", energy = blockEnergy },
	["SupportMetaCastCurseOnBlockPlayer"] = { eventName = "Block", energy = blockEnergy },
	["SupportMetaCastOnDodgePlayer"] = { eventName = "dodge roll metre", energy = function(env, actor, metaData)
		-- Roll distance scales with the square root of movement speed. Energy is gained at each whole metre,
		-- and metres left in a roll after a trigger count towards the next one
			local distance = m_floor(calcLib.val(env.modDB, "DodgeRollDistance", { skillCond = { DodgeRolledRecently = true } }) * m_sqrt(actor.output.MovementSpeedMod or 1) + 1e-9)
		local rollsPerSecond = env.modDB:Override(nil, "DodgeRollsPerSecond") or env.modDB:Sum("BASE", nil, "DodgeRollsPerSecond")
		return metaData.energyPerMetreDodgeRolling, distance * rollsPerSecond
	end },
	["SupportMetaCastOnCharmUsePlayer"] = { eventName = "Charm Charge", energy = function(env, actor, metaData)
		return metaData.energyPerCharmCharge, env.modDB:Sum("BASE", nil, "Multiplier:CharmChargesUsedPerSecond")
	end },
}

---@param skill ActiveSkill
---@param message string
local function assumeSelfCast(skill, message)
	skill.skillData.triggered = nil
	skill.infoMessage = message
	skill.infoMessage2 = "DPS reported assuming Self-Cast"
	skill.infoTrigger = ""
end

---@param env Env
---@param actor Actor
---@param metaSkill ActiveSkill
---@param config MetaGemConfig
local function metaGemTriggerHandler(env, actor, metaSkill, config)
	local output = actor.output
	---@class Breakdown
	local breakdown = actor.breakdown
	---@type ActiveSkill
	local skill = actor.mainSkill
	local triggerName = metaSkill.activeEffect.grantedEffect.name

	local maxEnergyBreakdown = breakdown and {}
	local maxEnergy, triggeredSkills = calcMaxEnergy(env, metaSkill, maxEnergyBreakdown)
	if maxEnergy <= 0 then
		assumeSelfCast(skill, s_format("%s has no socketed skills that use Energy", triggerName))
		return
	end
	-- Invocations keep unspent Energy and are assumed to be used as soon as they can trigger everything once
	local isInvocation = metaSkill.skillTypes[SkillType.Invocation]
	local keepExcessEnergy = config.keepExcessEnergy or isInvocation
	local energyLabel = isInvocation and "Energy per trigger" or "maximum Energy"
	local capacity = isInvocation and round((metaSkill.skillData.maxEnergy or 0) * calcLib.mod(metaSkill.skillModList, metaSkill.skillCfg, "MaximumEnergy")) or nil
	if isInvocation and maxEnergy > capacity then
		assumeSelfCast(skill, s_format("%s cannot store enough Energy to trigger its socketed skills", triggerName))
		return
	end
	local energyMult = calcLib.mod(metaSkill.skillModList, metaSkill.skillCfg, "EnergyGenerated")
	local energyPerEvent, eventRate, source, energyBreakdown, sourceMult = config.energy(env, actor, metaSkill.skillData, energyMult, maxEnergy, config, capacity)
	if not energyPerEvent then
		assumeSelfCast(skill, s_format("No %s Triggering Skill Found", triggerName))
		return
	end
	sourceMult = sourceMult or 1

	-- Energy gains round down to 0.01
	local baseEnergyPerEvent = energyPerEvent
	energyPerEvent = m_floor(energyPerEvent * sourceMult * energyMult * 100 + 1e-9) / 100
	if energyPerEvent * eventRate <= 0 then
		assumeSelfCast(skill, s_format("%s gains no Energy from %ss", triggerName, config.eventName))
		return
	end
	-- Each triggered skill separately rolls to refund half of the Energy it spent, and for Invocations
	-- to only consume half of its Energy cost
	local refundChance = m_min(metaSkill.skillModList:Sum("BASE", metaSkill.skillCfg, "EnergyRefundChance"), 100) / 100
	local consumeHalfChance = m_min(metaSkill.skillModList:Sum("BASE", metaSkill.skillCfg, "EnergyConsumeHalfChance"), 100) / 100
	local refunds = { [0] = 1 }
	if refundChance > 0 or consumeHalfChance > 0 then
		-- calculate all possible combinations of Energy saved and odds for them
		for _, triggeredSkill in ipairs(triggeredSkills) do
			local cost = calcSocketedSkillEnergy(triggeredSkill)
			local outcomes = {
				{ 0, (1 - consumeHalfChance) * (1 - refundChance) },
				{ cost / 2, consumeHalfChance * (1 - refundChance) + (1 - consumeHalfChance) * refundChance },
				{ cost * 3 / 4, consumeHalfChance * refundChance },
			}
			local nextRefunds = {}
			for amount, chance in pairs(refunds) do
				for _, outcome in ipairs(outcomes) do
					if outcome[2] > 0 then
						nextRefunds[amount + outcome[1]] = (nextRefunds[amount + outcome[1]] or 0) + chance * outcome[2]
					end
				end
			end
			refunds = nextRefunds
		end
	end
	-- Excess Energy is usually discarded when the meta gem triggers, so each trigger takes a whole
	-- number of events. This is correct for meta gems that don't have large variations in energy
	-- event size, but it is disabled for e.g. Cast on Elemental Ailment
	local events, averageCost = 0, 0
	for refund, chance in pairs(refunds) do
		local eventsToMax = (maxEnergy - refund) / energyPerEvent
		events += chance * (keepExcessEnergy and eventsToMax or m_ceil(eventsToMax - 1e-9))
		averageCost += chance * (maxEnergy - refund)
	end
	output.EnergyPerSecond = energyPerEvent * eventRate
	output.MaxEnergy = maxEnergy

	-- A triggered skill's own cooldown still caps how often it can go off
	local triggerRateCap = m_huge
	local cooldown, rounded = calcSkillCooldown(skill.skillModList, skill.skillCfg, skill.skillData)
	if cooldown > 0 then
		triggerRateCap = 1 / cooldown
		output.TriggerRateCap = triggerRateCap
		if breakdown then
			breakdown.TriggerRateCap = {
				s_format("1 / %.3fs ^8(cooldown%s)", cooldown, rounded and ", rounded up to nearest server tick" or ""),
				s_format("= %.2f ^8per second", triggerRateCap),
			}
		end
	end
	-- Each use of an Invocation can only trigger as many times as the Energy it can store pays for
	if isInvocation then
		local invocationCooldown, invocationRounded = calcSkillCooldown(metaSkill.skillModList, metaSkill.skillCfg, metaSkill.skillData)
		local triggersPerUse = m_floor(capacity / averageCost + 1e-9)
		if invocationCooldown > 0 and triggersPerUse / invocationCooldown < triggerRateCap then
			triggerRateCap = triggersPerUse / invocationCooldown
			output.TriggerRateCap = triggerRateCap
			if breakdown then
				breakdown.TriggerRateCap = {
					s_format("%d ^8(triggers per use, %.0f stored Energy / %.2f average Energy per trigger)", triggersPerUse, capacity, averageCost),
					s_format("/ %.3fs ^8(%s cooldown%s)", invocationCooldown, triggerName, invocationRounded and ", rounded up to nearest server tick" or ""),
					s_format("= %.2f ^8per second", triggerRateCap),
				}
			end
		end
	end

	output.SkillTriggerRate = m_min(eventRate / events, triggerRateCap)
	skill.skillData.triggered = true
	skill.skillData.triggerRate = output.SkillTriggerRate
	if source then
		skill.skillData.triggerSourceUUID = cacheSkillUUID(source, env)
		skill.infoMessage = triggerName .. "'s Trigger: " .. source.activeEffect.grantedEffect.name
	else
		skill.infoMessage = triggerName .. " Trigger"
	end
	skill.infoTrigger = triggerName
	addTriggerSkillMods(skill, metaSkill)

	if breakdown then
		breakdown.MaxEnergy = maxEnergyBreakdown
		if metaSkill.skillData.maxEnergyFromSocketedSkills or isInvocation then
			t_insert(breakdown.MaxEnergy, 1, "Energy cost of each socketed skill (100 per second of base cast time, 200 per second of added total cast time):")
		end
		t_insert(breakdown.MaxEnergy, s_format("= %.0f ^8(%s)", maxEnergy, energyLabel))
		if isInvocation then
			t_insert(breakdown.MaxEnergy, s_format("^8(%s can store up to %.0f Energy)", triggerName, capacity))
		end

		breakdown.EnergyPerSecond = {}
		if source then
			t_insert(breakdown.EnergyPerSecond, s_format("%.2f ^8(base Energy per %s from %s)", baseEnergyPerEvent, config.eventName, source.activeEffect.grantedEffect.name))
			if energyBreakdown then
				t_insert(breakdown.EnergyPerSecond, s_format("^8(average over %ss inflicted)", config.eventName))
				for _, line in ipairs(energyBreakdown) do
					t_insert(breakdown.EnergyPerSecond, line)
				end
			else
				t_insert(breakdown.EnergyPerSecond, s_format("^8(Monster Power x unmitigated %s damage / enemy Ailment Threshold)", config.eventName))
			end
		else
			t_insert(breakdown.EnergyPerSecond, s_format("%.2f ^8(base Energy per %s)", baseEnergyPerEvent, config.eventName))
		end
		if sourceMult ~= 1 then
			t_insert(breakdown.EnergyPerSecond, s_format("x %.2f ^8(Energy generated by %s)", sourceMult, source.activeEffect.grantedEffect.name))
		end
		if energyMult ~= 1 then
			t_insert(breakdown.EnergyPerSecond, s_format("x %.2f ^8(increased Energy gained)", energyMult))
		end
		if sourceMult ~= 1 or energyMult ~= 1 then
			t_insert(breakdown.EnergyPerSecond, s_format("= %.2f ^8(Energy per %s, rounded down to 0.01)", energyPerEvent, config.eventName))
		end
		t_insert(breakdown.EnergyPerSecond, s_format("x %.2f ^8(%ss per second)", eventRate, config.eventName))
		t_insert(breakdown.EnergyPerSecond, s_format("= %.2f ^8(Energy per second)", output.EnergyPerSecond))
		-- Energy modifiers are on the meta gem, not the triggered skill the calcs show
		breakdown.EnergyPerSecond.modList = metaSkill.skillModList:Tabulate(nil, metaSkill.skillCfg, "EnergyGenerated")

		breakdown.SkillTriggerRate = {
			s_format("%.2f ^8(%ss per second)", eventRate, config.eventName),
		}
		if refundChance > 0 or consumeHalfChance > 0 then
			local chances = {}
			if consumeHalfChance > 0 then
				t_insert(chances, s_format("%d%% chance per skill to consume half its cost", consumeHalfChance * 100))
			end
			if refundChance > 0 then
				t_insert(chances, s_format("%d%% chance per skill to refund half of the Energy spent", refundChance * 100))
			end
			t_insert(breakdown.SkillTriggerRate, s_format("/ %.2f ^8(average %ss to reach %.0f %s, %s)", events, config.eventName, maxEnergy, energyLabel, table.concat(chances, ", ")))
		elseif keepExcessEnergy then
			t_insert(breakdown.SkillTriggerRate, s_format("/ %.2f ^8(%ss to reach %.0f %s, keeping unspent Energy)", events, config.eventName, maxEnergy, energyLabel))
		else
			t_insert(breakdown.SkillTriggerRate, s_format("/ %d ^8(%ss to reach %.0f %s)", events, config.eventName, maxEnergy, energyLabel))
		end
		t_insert(breakdown.SkillTriggerRate, s_format("= %.2f ^8per second", eventRate / events))
		if output.SkillTriggerRate < eventRate / events then
			t_insert(breakdown.SkillTriggerRate, s_format("capped at %.2f ^8(trigger rate cap)", triggerRateCap))
		end
	end
end

-- Triggers based on how often another skill is used or hits, ported from PoB1.
-- Kept close to PoB1's defaultTriggerHandler, with PoE1-only mechanics removed.

---@param cachedData CachedSkillData
---@param sourceData CachedSkillData?
local function defaultComparer(cachedData, sourceData)
	local cachedSpeed = cachedData.HitSpeed or cachedData.Speed
	return (not sourceData and cachedSpeed) or (cachedSpeed and cachedSpeed > (sourceData.HitSpeed or sourceData.Speed or 0))
end

---@param data CachedSkillData
local function critRate(data)
	return (data.HitSpeed or data.Speed or 0) * (data.CritChance or 0)
end

-- A fast skill that rarely crits triggers less often than a slower one that crits more
---@param cachedData CachedSkillData
---@param sourceData CachedSkillData?
local function critComparer(cachedData, sourceData)
	return critRate(cachedData) > (sourceData and critRate(sourceData) or 0)
end

---@param data CachedSkillData
local function elementalCritRate(data)
	local output = data.Env.player.output
	local dealsElemental = (output.FireHitAverage or 0) + (output.ColdHitAverage or 0) + (output.LightningHitAverage or 0) > 0
	return dealsElemental and critRate(data) or 0
end

-- Only Critical Hits that deal Elemental Damage can trigger
---@param cachedData CachedSkillData
---@param sourceData CachedSkillData?
local function elementalCritComparer(cachedData, sourceData)
	return elementalCritRate(cachedData) > (sourceData and elementalCritRate(sourceData) or 0)
end

-- Identify the trigger action skill for trigger conditions, take highest Attack Per Second
---@return ActiveSkill? source
---@return CachedSkillData? sourceData
local function findTriggerSkill(env, skill, source, sourceData, comparer)
	local comparer = comparer or defaultComparer
	local cachedData = getSourceData(env, skill)
	if cachedData and comparer(cachedData, sourceData) and not getSkillFlags(env, skill).disable and not skill.skillTypes[SkillType.OtherThingUsesSkill] then
		return skill, cachedData
	end
	return source, sourceData
end

-- Replaces PoB1's calcMultiSpellRotationImpact for a single triggered skill.
-- Source events during the cooldown are wasted, so the cooldown rounds up to a whole number of events.
-- The chance to trigger then adds the expected wait of a geometric distribution, as in PoB1 (#7244)
---@param sourceRate number
---@param cooldown number
---@param chance number
---@param noConsumeChance number Chance for a trigger to not start the cooldown
---@return number
local function calcCooldownAlignmentImpact(sourceRate, cooldown, chance, noConsumeChance)
	local interval = 1 / sourceRate
	local eventsPerCooldown = m_max(m_ceil(cooldown / interval - 1e-9), 1)
	return 1 / ((eventsPerCooldown - 1) * interval * (1 - noConsumeChance) + interval / chance * 100)
end

---@param env Env
local function defaultTriggerHandler(env, config)
	local actor = config.actor
	local output = config.actor.output
	---@class Breakdown
	local breakdown = config.actor.breakdown
	local source = config.source
	local trigRate = config.trigRate
	local sourceData
	local skillFlags = getSkillFlags(env, actor.mainSkill)

	-- Find trigger skill
	if config.triggerSkillCond then
		for _, skill in ipairs(env.player.activeSkillList) do
			if config.triggerSkillCond(env, skill) and (not isTriggered(skill) or skillFlags.globalTrigger or config.allowTriggered) and skill ~= actor.mainSkill then
				source, sourceData = findTriggerSkill(env, skill, source, sourceData, config.comparer)
			end
		end
		if sourceData then
			trigRate = sourceData.HitSpeed or sourceData.Speed
		end
	end
	if not source then
		actor.mainSkill.skillData.triggered = nil
		actor.mainSkill.infoMessage2 = "DPS reported assuming Self-Cast"
		actor.mainSkill.infoMessage = s_format("No %s Triggering Skill Found", config.triggerName)
		actor.mainSkill.infoTrigger = ""
		return
	end
	actor.mainSkill.skillData.triggered = true

	if breakdown then
		breakdown.EffectiveSourceRate = {}
		if trigRate and source then
			if config.assumingEveryHitKills then
				t_insert(breakdown.EffectiveSourceRate, "Assuming every attack kills")
			end
			t_insert(breakdown.EffectiveSourceRate, s_format("%.2f ^8(%s %s)", trigRate, config.sourceName or source.activeEffect.grantedEffect.name, (config.useCastRate or source.skillTypes[SkillType.Spell]) and "cast rate" or "attack rate"))
		end
	end

	local skillModList, skillCfg, skillData = actor.mainSkill.skillModList, actor.mainSkill.skillCfg, actor.mainSkill.skillData
	local icdr = calcLib.mod(skillModList, skillCfg, "CooldownRecovery") or 1
	local addedCooldown = skillModList:Sum("BASE", skillCfg, "CooldownRecovery")
	addedCooldown = addedCooldown ~= 0 and addedCooldown or nil
	local temporalisCooldown = skillData.cooldown and skillModList:Sum("BASE", skillCfg, "CooldownRecoveryFromTemporalis") or 0
	local cooldownOverride = skillModList:Override(skillCfg, "CooldownRecovery")
	local triggerCD = actor.mainSkill.triggeredBy and env.player.mainSkill.triggeredBy.grantedEffect.levels[env.player.mainSkill.triggeredBy.level].cooldown
	triggerCD = triggerCD or source and source.triggeredBy and source.triggeredBy.grantedEffect.levels[source.triggeredBy.level].cooldown
	local triggeredCD = skillData.cooldown
	local triggeredCDTickRounded, rounded, _, noCooldownChance, triggeredCDAdjusted = calcSkillCooldown(skillModList, skillCfg, skillData)
	skillData.ignoresTickRate = skillData.ignoresTickRate or not rounded
	if skillData.ignoresTickRate then
		triggeredCDTickRounded = triggeredCDAdjusted
	end

	local triggeredName = (actor.mainSkill.activeEffect.grantedEffect and actor ~= env.minion and actor.mainSkill.activeEffect.grantedEffect.name) or "Triggered skill"

	local triggerCDAdjusted = (triggerCD or 0) / icdr
	local triggerCDTickRounded = actor.mainSkill.triggeredBy and actor.mainSkill.triggeredBy.ignoresTickRate and triggerCDAdjusted or m_ceil(triggerCDAdjusted * data.misc.ServerTickRate) / data.misc.ServerTickRate
	local actionCooldown = cooldownOverride or m_max(triggerCD or 0, (triggeredCD or 0) + (addedCooldown or 0) + temporalisCooldown)
	local actionCooldownAdjusted = cooldownOverride or m_max(triggerCDAdjusted, triggeredCDAdjusted)
	local actionCooldownTickRounded = cooldownOverride and (m_ceil(cooldownOverride * data.misc.ServerTickRate) / data.misc.ServerTickRate) or m_max(triggerCDTickRounded, triggeredCDTickRounded)
	-- A chance to not consume the triggered skill's cooldown only matters when that cooldown is the limit
	local noConsumeChance = env.configInput.cooldownMode == "AVERAGE" and triggeredCDTickRounded >= triggerCDTickRounded and noCooldownChance or 0

	output.TriggerRateCap = source == actor.mainSkill and skillData.triggerRateCapOverride or m_huge
	if actionCooldownTickRounded ~= 0 then
		output.TriggerRateCap = 1 / (actionCooldownTickRounded * (1 - noConsumeChance))
	end

	if breakdown and not breakdown.TriggerRateCap then
		breakdown.TriggerRateCap = {}

		if cooldownOverride then
			t_insert(breakdown.TriggerRateCap, s_format("%.2f ^8(hard override of cooldown of %s)", cooldownOverride, triggeredName))
		elseif triggeredCDAdjusted == 0 then
			t_insert(breakdown.TriggerRateCap, triggeredName .. " has no base cooldown or cooldown override")
		else -- triggeredCDAdjusted ~= 0 triggered skill has some kind of cooldown
			if triggeredCD then
				t_insert(breakdown.TriggerRateCap, s_format("%.2f ^8(base cooldown of triggered skill)", triggeredCD))
			else
				t_insert(breakdown.TriggerRateCap, triggeredName .. " has no base cooldown or cooldown override")
			end
			if addedCooldown then
				t_insert(breakdown.TriggerRateCap, s_format("+ %.2f ^8(flat added cooldown)", addedCooldown))
			end
			if temporalisCooldown ~= 0 then
				t_insert(breakdown.TriggerRateCap, s_format("+ %.2f ^8(seconds to cooldown, minimum 0.1s)", temporalisCooldown))
			end
			t_insert(breakdown.TriggerRateCap, s_format("/ %.2f ^8(increased/reduced cooldown recovery)", icdr))
			t_insert(breakdown.TriggerRateCap, s_format("= %.4f ^8(final cooldown of triggered skill)", triggeredCDAdjusted))
		end

		t_insert(breakdown.TriggerRateCap, "")

		if actor ~= env.minion then -- Minion triggers have internal triggers
			if triggerCDAdjusted == 0 then
				t_insert(breakdown.TriggerRateCap, s_format("Trigger rate based on %s cooldown", triggeredName))
			else -- triggerCDAdjusted ~= 0 trigger has some kind of cooldown
				if triggerCD then
					t_insert(breakdown.TriggerRateCap, s_format("%.2f ^8(base cooldown of %s)", triggerCD, config.triggerName))
				else
					t_insert(breakdown.TriggerRateCap, config.triggerName .. " has no base cooldown")
				end
				t_insert(breakdown.TriggerRateCap, s_format("/ %.2f ^8(increased/reduced cooldown recovery)", icdr))
				t_insert(breakdown.TriggerRateCap, s_format("= %.4f ^8(final cooldown of trigger)", triggerCDAdjusted))
			end
		end

		t_insert(breakdown.TriggerRateCap, "")

		if triggeredCDAdjusted ~= 0 and triggerCDAdjusted ~= 0 then
			t_insert(breakdown.TriggerRateCap, s_format("%.3f ^8(biggest of trigger cooldown and triggered skill cooldown)", actionCooldownAdjusted))
		end

		local displayCooldownRounding = (actor.mainSkill.skillData and not actor.mainSkill.skillData.ignoresTickRate and triggeredCDAdjusted ~= 0) or (actor.mainSkill.triggeredBy and not actor.mainSkill.triggeredBy.ignoresTickRate and triggerCDAdjusted ~= 0)
		if displayCooldownRounding then
			t_insert(breakdown.TriggerRateCap, s_format("%.3f ^8(adjusted for server tick rate)", actionCooldownTickRounded))
		end

		local function extraIncreaseNeeded(affectedCD)
			if not cooldownOverride then
				local nextBreakpoint = actionCooldownTickRounded - data.misc.ServerTickTime
				local timeOverBreakpoint = actionCooldownAdjusted - nextBreakpoint
				local alreadyReducedTime = actionCooldown - actionCooldownAdjusted
				if timeOverBreakpoint < affectedCD then
					local divNeeded = affectedCD / (affectedCD - timeOverBreakpoint - alreadyReducedTime)
					local incTotal = m_ceil((divNeeded - 1) * 100)
					return incTotal - (icdr - 1) * 100
				end
			end
		end

		local extraICDRNeeded = extraIncreaseNeeded(actionCooldown)
		if extraICDRNeeded then
			t_insert(breakdown.TriggerRateCap, s_format("^8(extra ICDR of %d%% would reach next breakpoint)", extraICDRNeeded))
		end

		t_insert(breakdown.TriggerRateCap, "")

		if not (triggeredCD or triggerCD or cooldownOverride) then
			t_insert(breakdown.TriggerRateCap, "Assuming cast on every kill/attack/hit")
		else
			t_insert(breakdown.TriggerRateCap, "Trigger rate:")
			if noConsumeChance > 0 then
				t_insert(breakdown.TriggerRateCap, s_format("1 / (%.3f * %.2f) ^8(%d%% chance to not consume cooldown)", actionCooldownTickRounded, 1 - noConsumeChance, noConsumeChance * 100))
			else
				t_insert(breakdown.TriggerRateCap, s_format("1 / %.3f", actionCooldownTickRounded))
			end
			t_insert(breakdown.TriggerRateCap, s_format("= %.2f ^8per second", output.TriggerRateCap))
		end
	end

	if trigRate ~= nil and not skillFlags.globalTrigger then
		output.EffectiveSourceRate = trigRate
	else
		output.EffectiveSourceRate = output.TriggerRateCap
		skillFlags.globalTrigger = true
	end

	if breakdown then
		t_insert(breakdown.EffectiveSourceRate, s_format("= %.2f ^8(Effective source rate)", output.EffectiveSourceRate))
	end

	local skillName = (source and source.activeEffect.grantedEffect.name) or (actor.mainSkill.triggeredBy and actor.mainSkill.triggeredBy.grantedEffect.name) or actor.mainSkill.activeEffect.grantedEffect.name

	if output.EffectiveSourceRate ~= 0 then
		local triggerChance = 100
		local triggerChanceBreakdown = {}

		--Accuracy and crit chance
		if source and (source.skillTypes[SkillType.Melee] or source.skillTypes[SkillType.Attack] or actor.mainSkill.skillData.triggerOnCrit) and sourceData and not config.triggerOnUse then
			local sourceOutput = sourceData.Env.player.output
			local bothWeapons = env.player.weaponData1.type and env.player.weaponData2.type and source.skillData.doubleHitsWhenDualWielding
			-- Unlike PoB1, Critical Hit chance already includes the hit check, so it replaces hit chance instead of stacking with it
			if not actor.mainSkill.skillData.triggerOnCrit then
				local sourceHitChance = sourceData.HitChance or 0
				if sourceHitChance ~= 100 then
					-- Some skills hit with both weapons at the same time. Each weapon rolls accuracy and crit independently
					if bothWeapons then
						local mainHandHit = sourceOutput.MainHand.HitChance
						local offHandHit = sourceOutput.OffHand.HitChance
						local bothHit = mainHandHit * offHandHit / 100
						local mainHandMiss = (100 - mainHandHit)
						local offHandMiss = (100 - offHandHit)
						local effectiveHitChance = bothHit + mainHandHit * offHandMiss / 100 + mainHandMiss * offHandHit / 100
						triggerChance = triggerChance * effectiveHitChance / 100
						if breakdown then
							t_insert(triggerChanceBreakdown, s_format("x %.2f%% ^8(%s effective hit chance for skills that hit with both weapons)", effectiveHitChance, source.activeEffect.grantedEffect.name))
						end
					else
						triggerChance = triggerChance * (sourceHitChance or 0) / 100
						if breakdown then
							t_insert(triggerChanceBreakdown, s_format("x %.2f%% ^8(%s hit chance)", sourceHitChance, source.activeEffect.grantedEffect.name))
						end
					end
				end
			else
				config.triggerChance = config.triggerChance or actor.mainSkill.skillData.chanceToTriggerOnCrit or sourceData.Env.player.mainSkill.skillData.chanceToTriggerOnCrit

				local sourceCritChance = sourceData.CritChance or 0
				if sourceCritChance ~= 100 then
					-- Some skills hit with both weapons at the same time. Each weapon rolls accuracy and crit independently
					if bothWeapons then
						local mainHandCrit = sourceOutput.MainHand.CritChance
						local offHandCrit = sourceOutput.OffHand.CritChance
						local bothHit = mainHandCrit * offHandCrit / 100
						local mainHandMiss = (100 - mainHandCrit)
						local offHandMiss = (100 - offHandCrit)
						local effectiveCritChance = bothHit + mainHandCrit * offHandMiss / 100 + mainHandMiss * offHandCrit / 100
						triggerChance = triggerChance * effectiveCritChance / 100
						if breakdown then
							t_insert(triggerChanceBreakdown, s_format("x %.2f%% ^8(%s effective crit chance for skills that hit with both weapons)", effectiveCritChance, source.activeEffect.grantedEffect.name))
						end
					else
						triggerChance = triggerChance * (sourceCritChance or 0) / 100
						if breakdown then
							t_insert(triggerChanceBreakdown, s_format("x %.2f%% ^8(%s crit chance)", sourceCritChance, source.activeEffect.grantedEffect.name))
						end
					end
				end
			end
		end

		--Trigger chance
		if config.triggerChance and config.triggerChance ~= 100 then
			triggerChance = triggerChance * config.triggerChance / 100
			if breakdown then
				t_insert(triggerChanceBreakdown, s_format("x %.2f%% ^8(chance to trigger)", config.triggerChance))
			end
		end

		-- If the current triggered skill ignores tick rate use charge based calcs
		if actor.mainSkill.skillData.ignoresTickRate then
			-- Unlike PoB1, the chance to trigger applies here too
			output.SkillTriggerRate = m_min(output.TriggerRateCap, output.EffectiveSourceRate * triggerChance / 100)
			if breakdown then
				breakdown.SkillTriggerRate = {
					s_format("min(%.2f, %.2f * %.2f%%)", output.TriggerRateCap, output.EffectiveSourceRate, triggerChance)
				}
			end
		elseif skillFlags.globalTrigger then -- Trigger does not use source rate breakpoints for one reason or another
			output.SkillTriggerRate = output.EffectiveSourceRate
		else
			output.SkillTriggerRate = calcCooldownAlignmentImpact(output.EffectiveSourceRate, actionCooldownTickRounded, triggerChance, noConsumeChance)
			if breakdown then
				breakdown.SkillTriggerRate = {
					s_format("%.2f ^8(%s)", output.EffectiveSourceRate, (not trigRate and s_format("%s triggers per second", skillName)) or "Effective source rate"),
					s_format("/ %.2f ^8(Estimated impact of cooldown alignment and trigger chance)", m_max(output.EffectiveSourceRate / output.SkillTriggerRate, 1)),
					s_format("= %.2f ^8per second", output.SkillTriggerRate),
				}
				if triggerChance ~= 100 then
					t_insert(breakdown.SkillTriggerRate, 1, "")
					t_insert(breakdown.SkillTriggerRate, 1, s_format("= %.2f%% ^8(Effective chance to trigger)", triggerChance))
					for _, line in ipairs(triggerChanceBreakdown) do
						t_insert(breakdown.SkillTriggerRate, 1, line)
					end
					t_insert(breakdown.SkillTriggerRate, 1, "100% ^8(Base chance)")
				end
			end
		end

		-- Share of the triggers that use the selected effect of a skill with several random effects
		local rateMult, rateMultName = 1, nil
		if config.rateMult then
			rateMult, rateMultName = config.rateMult(env, actor)
		end
		if rateMult and rateMult ~= 1 then
			output.SkillTriggerRate = output.SkillTriggerRate * rateMult
			if breakdown then
				t_insert(breakdown.SkillTriggerRate, s_format("x %.2f%% ^8(%s)", rateMult * 100, rateMultName))
				t_insert(breakdown.SkillTriggerRate, s_format("= %.2f ^8per second", output.SkillTriggerRate))
			end
		end
	else
		if breakdown then
			breakdown.SkillTriggerRate = {
				s_format("The trigger needs to be triggered for any skill to be triggered."),
			}
		end
		output.SkillTriggerRate = 0
	end
	actor.mainSkill.skillData.triggerRate = output.SkillTriggerRate

	output.Speed = actor.mainSkill.skillData.triggerRate
	if source and source ~= actor.mainSkill then
		actor.mainSkill.skillData.triggerSourceUUID = cacheSkillUUID(source, env)
		actor.mainSkill.infoMessage = (config.customTriggerName or ((config.triggerName ~= source.activeEffect.grantedEffect.name and config.triggerName or triggeredName) .. (actor == env.minion and "'s attack Trigger: " or "'s Trigger: "))) .. source.activeEffect.grantedEffect.name
	else
		actor.mainSkill.infoMessage = actor.mainSkill.triggeredBy and actor.mainSkill.triggeredBy.grantedEffect.name or config.triggerName .. " Trigger"
	end

	actor.mainSkill.infoTrigger = config.triggerName
end

---@param skill ActiveSkill
local function isSpell(skill)
	return skill.skillTypes[SkillType.Spell]
end


local elementalExpressionAttributes = {
	["Fiery Explosion"] = "Str",
	["Icy Wave"] = "Int",
	["Arcing Bolt"] = "Dex",
}

local configTable = {
	-- Invoker
	["ElementalExpressionTriggeredPlayer"] = function(env)
		return {
			comparer = critComparer,
			triggerSkillCond = function(env, skill) return isHitSource(env, skill, isMeleeAttack) end,
			rateMult = function(env, actor)
				-- Each Elemental Expression effect has a chance proportional to its attribute
				local activeEffect = actor.mainSkill.activeEffect
				local statSet = env.mode == "CALCS" and activeEffect.statSetCalcs.statSet or activeEffect.statSet.statSet
				local attribute = statSet and elementalExpressionAttributes[statSet.label]
				if attribute then
					local output = actor.output
					local total = (output.Str or 0) + (output.Dex or 0) + (output.Int or 0)
					return total > 0 and (output[attribute] or 0) / total or 1 / 3, s_format("%s chance, %s / total attributes", statSet.label, attribute)
				end
			end,
		}
	end,
	-- Stormweaver
	["ElementalStormPlayer"] = function(env)
		-- There is no storm limit, so storms keep hitting for their whole duration and overlap
		env.player.mainSkill.skillData.triggerOverlapsDuration = true
		return {
			comparer = elementalCritComparer,
			triggerSkillCond = function(env, skill) return isHitSource(env, skill, isSpell) end,
		}
	end,
	-- Martial Artist
	["HollowResonancePlayer"] = function(env)
		return {
			comparer = critComparer,
			triggerSkillCond = function(env, skill) return isHitSource(env, skill) end,
		}
	end,
}
---@param env Env
---@param actor Actor?
function calcs.triggers(env, actor)
	if not actor or getSkillFlags(env, actor.mainSkill).disable then
		return
	end
	local skillId = actor.mainSkill.activeEffect.grantedEffect.id
	local config = configTable[skillId] and configTable[skillId](env)
	if config then
		config.actor = config.actor or actor
		config.triggerName = config.triggerName or actor.mainSkill.activeEffect.grantedEffect.name
		config.triggerChance = config.triggerChance or (actor.mainSkill.activeEffect.srcInstance and actor.mainSkill.activeEffect.srcInstance.triggerChance)
		defaultTriggerHandler(env, config)
		return
	end
	-- Only Energy based meta gems are handled here. Other triggers such as Blasphemy keep their own flags
	local triggeredBy = actor.mainSkill.triggeredBy
	if not (triggeredBy and actor.mainSkill.skillData.energyPerCastTimeMs) then
		return
	end
	local config = metaGemConfigs[triggeredBy.grantedEffect.id]
	local metaSkill = findMetaGemSkill(env, actor)
	if config and metaSkill then
		metaGemTriggerHandler(env, actor, metaSkill, config)
	else
		local triggerName = metaSkill and metaSkill.activeEffect.grantedEffect.name or triggeredBy.grantedEffect.name
		assumeSelfCast(actor.mainSkill, s_format("%s is not supported yet", triggerName))
	end
end
