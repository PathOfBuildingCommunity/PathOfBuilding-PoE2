-- Path of Building
--
-- Module: Calc Triggers
-- Performs trigger rate calculations
--

---@class Calcs
local calcs = require("Modules.CalcBase")

local ipairs = ipairs
local t_insert = table.insert
local t_remove = table.remove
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
---@param mainSkill ActiveSkill
---@return ActiveSkill?
local function findMetaGemSkill(env, mainSkill)
	local srcInstance = mainSkill.triggeredBy.srcInstance
	for _, skill in ipairs(env.player.activeSkillList) do
		if skill.skillTypes[SkillType.Meta] and skill.socketGroup == mainSkill.socketGroup and skill.activeEffect.srcInstance == srcInstance then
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
---@field energy MetaGemEnergyFunc? Energy per event, events per second, and the skill causing them if any. No Energy means no source was found
---@field energyStat string? hitEnergy: skillData key of the meta gem's Energy per Monster Power
---@field onCrit boolean? hitEnergy: only Critical Hits generate Energy
---@field sourceCond (fun(skill: ActiveSkill): boolean?)? hitEnergy: which skills can generate Energy
---@field keepExcessEnergy boolean? Energy beyond maximum counts towards the next trigger instead of being discarded
---@field allowFakeHit boolean? hitEnergy: skills that only inflict Ailments as though Hitting can generate Energy
---@field sourceEnergy (fun(env: Env, cachedData: CachedSkillData, metaData: table<string, any>, config: MetaGemConfig, maxAward: number?): number?, number?, string[]?)? hitEnergy: Energy per event and events per second for a source, defaults to Energy from hit damage. maxAward caps the base Energy of each event

-- Energy gained from our own hits scales with the share of the enemy's Ailment Threshold
-- the hit deals, so harder hits generate more
-- Save only numbers. An accelerated refresh mutates the source skill and its modifiers.
local function hitInputs(output, speed, skill, onCrit)
	local rate = (speed or 0) * (output.DpsMultiplier or 1)
	-- Critical Hit chance already accounts for missing
	rate = rate * (onCrit and (output.CritChance or 0) or (output.HitChance or 100)) / 100
	local damage = unmitigatedDamage(output, onCrit and "StoredCritAvg" or "StoredCombinedAvg", skill.skillData)
	return damage, output.EnemyAilmentThreshold, rate
end

local function energyFromHit(env, metaData, config, maxAward, damage, threshold, rate)
	local power = getMonsterPower(env)
	-- Base Energy per hit is capped at Monster Power
	return m_min(metaData[config.energyStat] * power * damage / threshold, power, maxAward or m_huge), rate
end

---@param env Env
---@param cachedData CachedSkillData
---@param metaData table<string, any>
---@param config MetaGemConfig
---@param maxAward number?
---@return number? energyPerHit
---@return number? hitRate
local function calcHitEnergy(env, cachedData, metaData, config, maxAward)
	return energyFromHit(env, metaData, config, maxAward, hitInputs(cachedData.Env.player.output, cachedData.HitSpeed or cachedData.Speed, cachedData.ActiveSkill, config.onCrit))
end

-- Sustained Freezes per second from evenly spaced hits. A Frozen target gains no buildup. Each Freeze resets
-- buildup and adds a penalty that lasts its full duration, dividing buildup by 1 + the sum of active penalties
---@param hitRate number
---@param buildup number Freeze buildup per hit against the unmodified threshold, in percent
---@param frozenTime number
---@return number
local function calcFreezeRate(hitRate, buildup, frozenTime)
	local penalty = data.gameConstants.FreezeThresholdModifier / 100
	local penaltyDuration = data.gameConstants.FreezeModifierDuration
	-- We skip the first Freezes, where fewer penalties stack so that we can measure the sustained
	-- freeze rate
	local skippedFreezes, measuredFreezes = 32, 32
	local expiries = {}
	local hit, measureStart = 0, 0
	for freeze = 1, skippedFreezes + measuredFreezes do
		if freeze == skippedFreezes + 1 then
			measureStart = hit
		end
		t_insert(expiries, hit / hitRate + penaltyDuration)
		hit = hit + m_max(m_ceil(frozenTime * hitRate - 1e-9), 1)
		local total = 0
		while true do
			while expiries[1] and expiries[1] * hitRate <= hit + 1e-9 do
				t_remove(expiries, 1)
			end
			local perHit = buildup / (1 + penalty * #expiries)
			local needed = m_ceil((100 - total) / perHit - 1e-9)
			-- Hits before the next penalty expires all use the same threshold
			local available = expiries[1] and m_ceil(expiries[1] * hitRate - hit - 1e-9) or m_huge
			if needed <= available then
				hit = hit + needed - 1
				break
			end
			total = total + available * perHit
			hit = hit + available
		end
	end
	return measuredFreezes * hitRate / (hit - measureStart)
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
		freezeRate = calcFreezeRate(hitRate, output.FreezeBuildupAvg, frozenTime)
	end
	local rate = shockRate + igniteRate + freezeRate
	if rate <= 0 then
		return
	end
	local shockEnergy = metaData.energyPerPowerOnShock * power
	local igniteEnergy = m_min(metaData.energyPerPowerOnIgnite * power * (output.IgniteUnmitigatedDamage or 0) / output.EnemyAilmentThreshold, power)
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
			t_insert(breakdown, s_format("^8%.2f Ignites per second, %.2f base Energy each (Monster Power x unmitigated Ignite damage / enemy Ailment Threshold, up to Monster Power)", igniteRate, igniteEnergy))
		end
		if freezeRate > 0 then
			t_insert(breakdown, s_format("^8%.2f Freezes per second, %.2f base Energy each (Monster Power x %d)", freezeRate, freezeEnergy, metaData.energyPerPowerOnFreeze))
			t_insert(breakdown, s_format("^8(frozen for %.2fs, each Freeze adds %d%% to the Freeze threshold for %ds, stacking)", frozenTime, data.gameConstants.FreezeThresholdModifier, data.gameConstants.FreezeModifierDuration))
		end
		if capped then
			t_insert(breakdown, s_format("^8(each capped at %.2f base Energy, as no more can be stored)", maxAward))
		end
	end
	return (shockRate * shockEnergy + igniteRate * igniteEnergy + freezeRate * freezeEnergy) / rate, rate, breakdown
end

-- Only skills used by the player themselves, with the weapon set the triggered skill is used in, can trigger things
---@param env Env
---@param skill ActiveSkill
---@param sourceCond (fun(skill: ActiveSkill): boolean?)?
---@param allowTriggered boolean? Also accept skills that are themselves triggered
local function isUseSource(env, skill, sourceCond, allowTriggered)
	local flags = getSkillFlags(env, skill)
	local usedByPlayer = not (skill.skillTypes[SkillType.OtherThingUsesSkill] or skill.skillTypes[SkillType.UsedByProxy] or flags.totem or flags.trap or flags.mine)
	local weaponSet = skill.socketGroup and skill.socketGroup.usingSkillSet
	local inWeaponSet = not weaponSet or weaponSet == env.weaponSet
	-- Skills whose calculation is waiting on this one can't trigger it, so triggers can't feed each other forever
	local limited = env.limitedSkills and env.limitedSkills[cacheSkillUUID(skill, env)]
	return (allowTriggered or not isTriggered(skill)) and usedByPlayer and inWeaponSet and not flags.disable and not limited and (not sourceCond or sourceCond(skill))
end

---@param env Env
---@param skill ActiveSkill
---@param sourceCond (fun(skill: ActiveSkill): boolean?)?
---@param allowFakeHit boolean? Also accept skills that only inflict Ailments as though Hitting
---@param allowTriggered boolean? Also accept skills that are themselves triggered
local function isHitSource(env, skill, sourceCond, allowFakeHit, allowTriggered)
	local flags = getSkillFlags(env, skill)
	return flags.hit and (allowFakeHit or not flags.fakeHit) and isUseSource(env, skill, sourceCond, allowTriggered)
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
			calcs.buildActiveSkill(env, env.mode, skill, uuid, { [cacheSkillUUID(env.player.mainSkill, env)] = true })
		end
		cachedData = GlobalCache.cachedData[env.mode][uuid]
		if sourceCache then
			sourceCache[uuid] = cachedData
		end
	end
	return cachedData
end

-- Energy gains round down to 0.01
---@param energy number
---@param mult number
---@return number
local function roundEnergy(energy, mult)
	return m_floor(energy * mult * 100 + 1e-9) / 100
end
---@param skill ActiveSkill
local function isMeleeAttack(skill)
	return skill.skillTypes[SkillType.Melee] and skill.skillTypes[SkillType.Attack]
end

local function usesHitInputs(config)
	-- Ailments and other event types have separate Energy calculations.
	return config and config.energyStat and not (config.sourceEnergy or config.energy)
end

-- Pick the skill whose hits trigger the meta gem most often.
-- Energy beyond maximum is discarded, so sources are compared by trigger rate
---@type MetaGemEnergyFunc
local function hitEnergy(env, actor, metaData, energyMult, maxEnergy, config, capacity)
	local source, bestEnergy, bestRate, bestTriggerRate, bestBreakdown, bestSourceMult = nil, 0, 0, 0, nil, 1
	for _, skill in ipairs(env.player.activeSkillList) do
		if isHitSource(env, skill, config.sourceCond, config.allowFakeHit) then
			local hit = env.triggerHitInputs and env.triggerHitInputs[skill]
			if hit and (not usesHitInputs(config) or hit.onCrit ~= config.onCrit) then
				hit = nil
			end
			local cachedData = not hit and getSourceData(env, skill)
			if hit or cachedData then
				local sourceSkill = cachedData and cachedData.ActiveSkill
				local sourceMult = hit and hit.mult or sourceSkill.skillModList:More(sourceSkill.skillCfg, "EnergyGeneratedFromSkill")
				local maxAward = capacity and sourceMult * energyMult > 0 and capacity / (sourceMult * energyMult) or nil
				local energy, rate, energyBreakdown
				if hit then
					energy, rate = energyFromHit(env, metaData, config, maxAward, hit.damage, hit.threshold, hit.rate)
				else
					energy, rate, energyBreakdown = (config.sourceEnergy or calcHitEnergy)(env, cachedData, metaData, config, maxAward)
				end
				local energyPerHit = energy and roundEnergy(energy, sourceMult * energyMult)
				local triggerRate = energyPerHit and energyPerHit > 0 and rate / m_ceil(maxEnergy / energyPerHit - 1e-9) or 0
				-- A source that never triggers, such as one that can't Critically Hit, still beats having none
				if energy and rate and (triggerRate > bestTriggerRate or not source) then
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

-- Keyed by the hidden support each meta gem applies to its socketed skills.
-- energy returns the Energy gained per event, how often that event happens, and the skill causing it if any.
-- Defaults to Energy from the player's hits
---@type table<string, MetaGemConfig>
local metaGemConfigs = {
	["SupportMetaCastOnCritPlayer"] = { eventName = "Critical Hit", energyStat = "energyPerPowerOnCrit", onCrit = true },
	["SupportMetaCastFireSpellOnHitPlayer"] = { eventName = "melee Hit", energyStat = "energyPerPowerOnMeleeHit", sourceCond = isMeleeAttack },
	["SupportMetaCastLightningSpellOnHitPlayer"] = { eventName = "melee Hit", energyStat = "energyPerPowerOnMeleeHit", sourceCond = isMeleeAttack },
	["SupportMetaCastOnElementalAilmentPlayer"] = { eventName = "Elemental Ailment", sourceEnergy = calcAilmentEnergy, allowFakeHit = true },
	["SupportElementalInvocationPlayer"] = { eventName = "Elemental Ailment", sourceEnergy = calcAilmentEnergy, allowFakeHit = true },
	["SupportMetaCastOnBlockPlayer"] = { eventName = "Block", energy = blockEnergy },
	["SupportMetaCastCurseOnBlockPlayer"] = { eventName = "Block", energy = blockEnergy },
	["SupportMetaCastOnDodgePlayer"] = { eventName = "dodge roll metre", energy = function(env, actor, metaData)
			-- Roll distance scales with the square root of movement speed, and roll time with the inverse square root of
			-- movement and roll speed. Energy is gained at each whole metre, and metres left in a roll after a trigger count towards the next one
			local cfg = { skillCond = { DodgeRolledRecently = true } }
			local movementSpeed = actor.output.MovementSpeedMod or 1
			local rollSpeed = calcLib.mod(env.modDB, cfg, "DodgeRollSpeed") * movementSpeed
			if env.modDB:Flag(nil, "Condition:CannotDodgeRoll") or rollSpeed <= 0 then
				return metaData.energyPerMetreDodgeRolling, 0
			end
			-- Roll distance is truncated to 0.1 metres
			local distance = m_floor(calcLib.val(env.modDB, "DodgeRollDistance", cfg) * m_sqrt(movementSpeed) * 10 + 1e-9) / 10
			local metres = m_floor(distance + 1e-9)
			local actionSpeed = actor.output.ActionSpeedMod or 1
			local rollTime = calcLib.val(env.modDB, "DodgeRollTime", cfg) / m_sqrt(rollSpeed) / actionSpeed
			-- Assumes rolling continuously
			local rollsPerSecond = 1 / rollTime
			local breakdown
			if actor.breakdown then
				breakdown = {
					s_format("^8(%d whole metres of a %.2fm roll, %.2f rolls per second)", metres, distance, rollsPerSecond),
					s_format("^8(%.3fs roll time, 1s / sqrt(%.2f roll speed x movement speed) / %.2f action speed)", rollTime, rollSpeed, actionSpeed),
				}
			end
			return metaData.energyPerMetreDodgeRolling, metres * rollsPerSecond, nil, breakdown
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
	local energyPerEvent, eventRate, source, energyBreakdown, sourceMult = (config.energy or hitEnergy)(env, actor, metaSkill.skillData, energyMult, maxEnergy, config, capacity)
	if not energyPerEvent then
		assumeSelfCast(skill, s_format("No %s Triggering Skill Found", triggerName))
		return
	end
	sourceMult = sourceMult or 1

	local baseEnergyPerEvent = energyPerEvent
	energyPerEvent = roundEnergy(energyPerEvent, sourceMult * energyMult)
	if energyPerEvent * eventRate <= 0 then
		if not source then
			assumeSelfCast(skill, s_format("%s gains no Energy from %ss", triggerName, config.eventName))
			return
		end
		output.SkillTriggerRate = 0
		skill.skillData.triggered = true
		skill.skillData.triggerRate = 0
		skill.skillData.triggerSourceUUID = cacheSkillUUID(source, env)
		skill.infoMessage = triggerName .. "'s Trigger: " .. source.activeEffect.grantedEffect.name
		skill.infoTrigger = triggerName
		addTriggerSkillMods(skill, metaSkill)
		if breakdown then
			breakdown.SkillTriggerRate = { s_format("%s gains no Energy from %ss with %s", triggerName, config.eventName, source.activeEffect.grantedEffect.name) }
		end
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
				t_insert(breakdown.EnergyPerSecond, s_format("^8(Monster Power x unmitigated %s damage / enemy Ailment Threshold, up to Monster Power)", config.eventName))
			end
			if sourceMult ~= 1 then
				t_insert(breakdown.EnergyPerSecond, s_format("x %.2f ^8(Energy generated by %s)", sourceMult, source.activeEffect.grantedEffect.name))
			end
		else
			t_insert(breakdown.EnergyPerSecond, s_format("%.2f ^8(base Energy per %s)", baseEnergyPerEvent, config.eventName))
			for _, line in ipairs(energyBreakdown or {}) do
				t_insert(breakdown.EnergyPerSecond, line)
			end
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

-- Triggers based on how often another skill is used or hits, ported from PoB1's defaultTriggerHandler.
---@param cachedData CachedSkillData
---@param sourceData CachedSkillData?
local function defaultComparer(cachedData, sourceData)
	local cachedSpeed = cachedData.HitSpeed or cachedData.Speed
	if not sourceData then
		return cachedSpeed
	end
	return cachedSpeed and cachedSpeed > (sourceData.HitSpeed or sourceData.Speed or 0)
end

---@param data CachedSkillData
local function critRate(data)
	return (data.HitSpeed or data.Speed or 0) * (data.CritChance or 0)
end

-- A fast skill that rarely crits triggers less often than a slower one that crits more
---@param cachedData CachedSkillData
---@param sourceData CachedSkillData?
local function critComparer(cachedData, sourceData)
	return not sourceData or critRate(cachedData) > critRate(sourceData)
end

-- Only Critical Hits that deal Elemental Damage can trigger
---@param cachedData CachedSkillData
---@param sourceData CachedSkillData?
local function elementalCritComparer(cachedData, sourceData)
	local output = cachedData.Env.player.output
	return (output.FireHitAverage or 0) + (output.ColdHitAverage or 0) + (output.LightningHitAverage or 0) > 0 and critComparer(cachedData, sourceData)
end

-- Identify the trigger action skill for trigger conditions, take highest Attack Per Second
---@return ActiveSkill? source
---@return CachedSkillData? sourceData
local function findTriggerSkill(env, skill, source, sourceData, comparer)
	local cachedData = getSourceData(env, skill)
	if cachedData and comparer(cachedData, sourceData) then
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

---@class TriggerConfig
---@field triggerHandler (fun(env: Env, actor: Actor, config: TriggerConfig))? Defaults to defaultTriggerHandler
---@field comparer (fun(cachedData: CachedSkillData, sourceData: CachedSkillData?): any)? Picks the best source, defaults to the fastest
---@field sourceCond (fun(skill: ActiveSkill): boolean?)? Which of the player's hits can trigger
---@field triggerOnUse boolean? Triggers when the source is used, so its hit and Critical Hit chance don't matter
---@field assumingEveryHitKills boolean? On kill triggers, shown in the breakdown
---@field triggerOverlapsDuration boolean? Triggered skill keeps hitting for its duration, overlapping with earlier triggers
---@field rateMult (fun(env: Env, actor: Actor): number?, string?)? Share of the triggers that use the selected effect
---@field fromSupport boolean? Only skills supported by the gem that grants the triggered skill can trigger it
---@field allowTriggered boolean? Skills that are themselves triggered can trigger it
---@field chanceFromMods boolean? Chance to trigger comes from TriggerChance modifiers, such as ones that need an Ignited enemy
---@field sourceRate (fun(env: Env, actor: Actor, sourceData: CachedSkillData): number, string[])? Triggering events per second when they aren't the source's uses or hits, with breakdown lines

-- Whether a skill is supported by a gem instance, such as the support gem that grants a triggered skill
---@param skill ActiveSkill
---@param srcInstance table?
local function isSupportedBy(skill, srcInstance)
	-- Skills granted by the same gem, including the triggered skill itself
	if skill.activeEffect.srcInstance == srcInstance then
		return false
	end
	for _, effect in ipairs(skill.effectList) do
		if effect.srcInstance == srcInstance then
			return true
		end
	end
	return false
end

---@param skill ActiveSkill
---@return boolean
function calcs.isLivingLightningSkill(skill)
	local gemData = skill.activeEffect.gemData
	local id = gemData and gemData.grantedEffectId
	return id == "SupportLivingLightningPlayer" or id == "SupportLivingLightningPlayerTwo"
end

local function dealsLightningHit(output)
	if not output or (output.HitChance or 0) <= 0 then
		return false
	end
	local critChance = output.CritChance or 0
	return (critChance < 100 and (output.LightningHitAverage or 0) > 0)
		or (critChance > 0 and (output.LightningCritAverage or 0) > 0)
end

-- Of the four skills granted by Living Lightning, only the two bolts are used by a proxy.
---@param env Env
---@param skill ActiveSkill
---@return boolean
function calcs.canTriggerLivingBolt(env, skill)
	if not skill.skillTypes[SkillType.UsedByProxy] then
		return false
	end
	for _, source in ipairs(env.player.activeSkillList) do
		-- A superseded support can leave its own bolts in the group.
		if source.socketGroup == skill.socketGroup and not calcs.isLivingLightningSkill(source)
			and isSupportedBy(source, skill.activeEffect.srcInstance) then
			local flags = getSkillFlags(env, source)
			local cached = flags.hit and not flags.fakeHit and not flags.disable and getSourceData(env, source)
			if cached then
				local player = cached.Env.player
				local output = player.output
				-- Matching falls back to the weapon only for skills that are neither attacks nor spells.
				local attack = source.skillTypes[SkillType.Attack] or (not source.skillTypes[SkillType.Spell] and player.modDB.conditions.UsingMartialWeapon)
				-- A triggered source can have damage per hit even when it never fires.
				if output.SkillTriggerRate ~= 0 and skill.skillTypes[attack and SkillType.Attack or SkillType.Spell] and
					(dealsLightningHit(output) or dealsLightningHit(output.MainHand) or dealsLightningHit(output.OffHand)) then
					return true
				end
			end
		end
	end
	return false
end

---@param env Env
---@param actor Actor
---@param config TriggerConfig
local function defaultTriggerHandler(env, actor, config)
	local output = actor.output
	---@class Breakdown
	local breakdown = actor.breakdown
	---@type ActiveSkill
	local skill = actor.mainSkill
	local skillModList, skillCfg, skillData = skill.skillModList, skill.skillCfg, skill.skillData
	local triggerName = skill.activeEffect.grantedEffect.name

	local source, sourceData
	for _, candidate in ipairs(env.player.activeSkillList) do
		local isSource
		-- Skills that trigger on use don't need to Hit, such as Curses and Warcries
		if config.triggerOnUse then
			isSource = isUseSource(env, candidate, config.sourceCond, config.allowTriggered)
		else
			isSource = isHitSource(env, candidate, config.sourceCond, nil, config.allowTriggered)
		end
		if candidate ~= skill and isSource and (not config.fromSupport or isSupportedBy(candidate, skill.activeEffect.srcInstance)) then
			source, sourceData = findTriggerSkill(env, candidate, source, sourceData, config.comparer or defaultComparer)
		end
	end
	if not source or not sourceData then
		assumeSelfCast(skill, s_format("No %s Triggering Skill Found", triggerName))
		return
	end
	addTriggerSkillMods(skill, source)
	skillData.triggered = true
	skillData.triggerOverlapsDuration = config.triggerOverlapsDuration
	local sourceName = source.activeEffect.grantedEffect.name
	local trigRate = sourceData.HitSpeed or sourceData.Speed
	-- Once per use, not on each of its hits
	if config.triggerOnUse then
		trigRate = sourceData.Speed
	end
	local sourceRateBreakdown
	if config.sourceRate then
		trigRate, sourceRateBreakdown = config.sourceRate(env, actor, sourceData)
	end

	local icdr = calcLib.mod(skillModList, skillCfg, "CooldownRecovery")
	local addedCooldown = skillModList:Sum("BASE", skillCfg, "CooldownRecovery")
	local temporalisCooldown = skillData.cooldown and skillModList:Sum("BASE", skillCfg, "CooldownRecoveryFromTemporalis") or 0
	local cooldownOverride = skillModList:Override(skillCfg, "CooldownRecovery")
	local baseCooldown = skillData.cooldown
	local cooldown, rounded, _, noCooldownChance, cooldownAdjusted = calcSkillCooldown(skillModList, skillCfg, skillData)
	skillData.ignoresTickRate = skillData.ignoresTickRate or not rounded
	if skillData.ignoresTickRate then
		cooldown = cooldownAdjusted
	end
	-- A chance to not consume the cooldown only matters when averaging cooldowns
	local noConsumeChance = env.configInput.cooldownMode == "AVERAGE" and noCooldownChance or 0

	output.TriggerRateCap = m_huge
	if cooldown ~= 0 then
		output.TriggerRateCap = 1 / (cooldown * (1 - noConsumeChance))
	end

	if breakdown then
		breakdown.TriggerRateCap = {}
		if cooldownOverride then
			t_insert(breakdown.TriggerRateCap, s_format("%.2f ^8(hard override of cooldown of %s)", cooldownOverride, triggerName))
		elseif cooldownAdjusted == 0 then
			t_insert(breakdown.TriggerRateCap, triggerName .. " has no base cooldown or cooldown override")
		else
			if baseCooldown then
				t_insert(breakdown.TriggerRateCap, s_format("%.2f ^8(base cooldown of triggered skill)", baseCooldown))
			else
				t_insert(breakdown.TriggerRateCap, triggerName .. " has no base cooldown or cooldown override")
			end
			if addedCooldown ~= 0 then
				t_insert(breakdown.TriggerRateCap, s_format("+ %.2f ^8(flat added cooldown)", addedCooldown))
			end
			if temporalisCooldown ~= 0 then
				t_insert(breakdown.TriggerRateCap, s_format("+ %.2f ^8(seconds to cooldown, minimum 0.1s)", temporalisCooldown))
			end
			t_insert(breakdown.TriggerRateCap, s_format("/ %.2f ^8(increased/reduced cooldown recovery)", icdr))
			t_insert(breakdown.TriggerRateCap, s_format("= %.4f ^8(final cooldown of triggered skill)", cooldownAdjusted))
		end
		t_insert(breakdown.TriggerRateCap, "")

		if not skillData.ignoresTickRate and cooldownAdjusted ~= 0 then
			t_insert(breakdown.TriggerRateCap, s_format("%.3f ^8(adjusted for server tick rate)", cooldown))
			if not cooldownOverride then
				local unmodifiedCooldown = (baseCooldown or 0) + addedCooldown + temporalisCooldown
				local timeOverBreakpoint = cooldownAdjusted - (cooldown - data.misc.ServerTickTime)
				if timeOverBreakpoint < unmodifiedCooldown then
					local divNeeded = unmodifiedCooldown / (unmodifiedCooldown - timeOverBreakpoint - (unmodifiedCooldown - cooldownAdjusted))
					local extraICDRNeeded = m_ceil((divNeeded - 1) * 100) - (icdr - 1) * 100
					t_insert(breakdown.TriggerRateCap, s_format("^8(extra ICDR of %d%% would reach next breakpoint)", extraICDRNeeded))
				end
			end
			t_insert(breakdown.TriggerRateCap, "")
		end

		if not (baseCooldown or cooldownOverride) then
			t_insert(breakdown.TriggerRateCap, "Assuming cast on every kill/attack/hit")
		else
			t_insert(breakdown.TriggerRateCap, "Trigger rate:")
			if noConsumeChance > 0 then
				t_insert(breakdown.TriggerRateCap, s_format("1 / (%.3f * %.2f) ^8(%d%% chance to not consume cooldown)", cooldown, 1 - noConsumeChance, noConsumeChance * 100))
			else
				t_insert(breakdown.TriggerRateCap, s_format("1 / %.3f", cooldown))
			end
			t_insert(breakdown.TriggerRateCap, s_format("= %.2f ^8per second", output.TriggerRateCap))
		end
	end

	output.EffectiveSourceRate = trigRate
	if breakdown then
		breakdown.EffectiveSourceRate = {}
		if config.assumingEveryHitKills then
			t_insert(breakdown.EffectiveSourceRate, config.triggerOnUse and "Assuming every use kills" or "Assuming every attack kills")
		end
		if sourceRateBreakdown then
			for _, line in ipairs(sourceRateBreakdown) do
				t_insert(breakdown.EffectiveSourceRate, line)
			end
		else
			t_insert(breakdown.EffectiveSourceRate, s_format("%.2f ^8(%s %s)", trigRate, sourceName, source.skillTypes[SkillType.Spell] and "cast rate" or "attack rate"))
		end
		t_insert(breakdown.EffectiveSourceRate, s_format("= %.2f ^8(Effective source rate)", trigRate))
	end

	if trigRate ~= 0 then
		local triggerChance = 100
		local triggerChanceBreakdown = {}
		local chanceToTrigger = skill.activeEffect.srcInstance and skill.activeEffect.srcInstance.triggerChance
		if config.chanceFromMods then
			chanceToTrigger = skillModList:Sum("BASE", skillCfg, "TriggerChance")
		end

		-- Accuracy or Critical Hit chance. Unlike PoB1, Critical Hit chance already includes the hit check,
		-- so it replaces hit chance instead of stacking with it
		local onCrit = skillData.triggerOnCrit or skillModList:Flag(skillCfg, "TriggerOnCrit")
		if (source.skillTypes[SkillType.Melee] or source.skillTypes[SkillType.Attack] or onCrit) and not config.triggerOnUse then
			if onCrit then
				chanceToTrigger = chanceToTrigger or skillData.chanceToTriggerOnCrit or sourceData.Env.player.mainSkill.skillData.chanceToTriggerOnCrit
			end
			local stat, label = onCrit and "CritChance" or "HitChance", onCrit and "crit chance" or "hit chance"
			local chance = sourceData[stat] or 0
			if chance ~= 100 then
				-- Some skills hit with both weapons at the same time. Each weapon rolls accuracy and crit independently
				if env.player.weaponData1.type and env.player.weaponData2.type and source.skillData.doubleHitsWhenDualWielding then
					local sourceOutput = sourceData.Env.player.output
					chance = 100 - (100 - sourceOutput.MainHand[stat]) * (100 - sourceOutput.OffHand[stat]) / 100
					label = "effective " .. label .. " for skills that hit with both weapons"
				end
				triggerChance = triggerChance * chance / 100
				if breakdown then
					t_insert(triggerChanceBreakdown, s_format("x %.2f%% ^8(%s %s)", chance, sourceName, label))
				end
			end
		end

		if chanceToTrigger and chanceToTrigger ~= 100 then
			triggerChance = triggerChance * chanceToTrigger / 100
			if breakdown then
				t_insert(triggerChanceBreakdown, s_format("x %.2f%% ^8(chance to trigger)", chanceToTrigger))
			end
		end

		if triggerChance <= 0 then
			output.SkillTriggerRate = 0
			if breakdown then
				breakdown.SkillTriggerRate = { "100% ^8(Base chance)" }
				for _, line in ipairs(triggerChanceBreakdown) do
					t_insert(breakdown.SkillTriggerRate, line)
				end
				t_insert(breakdown.SkillTriggerRate, "= 0% ^8(Effective chance to trigger)")
			end
		-- If the current triggered skill ignores tick rate use charge based calcs
		elseif skillData.ignoresTickRate then
			-- Unlike PoB1, the chance to trigger applies here too
			output.SkillTriggerRate = m_min(output.TriggerRateCap, trigRate * triggerChance / 100)
			if breakdown then
				breakdown.SkillTriggerRate = {
					s_format("min(%.2f, %.2f * %.2f%%)", output.TriggerRateCap, trigRate, triggerChance)
				}
			end
		else
			output.SkillTriggerRate = calcCooldownAlignmentImpact(trigRate, cooldown, triggerChance, noConsumeChance)
			if breakdown then
				breakdown.SkillTriggerRate = {
					s_format("%.2f ^8(Effective source rate)", trigRate),
					s_format("/ %.2f ^8(Estimated impact of cooldown alignment and trigger chance)", m_max(trigRate / output.SkillTriggerRate, 1)),
					s_format("= %.2f ^8per second", output.SkillTriggerRate),
				}
				if triggerChance ~= 100 then
					t_insert(breakdown.SkillTriggerRate, 1, "")
					t_insert(breakdown.SkillTriggerRate, 1, s_format("= %.2f%% ^8(Effective chance to trigger)", triggerChance))
					for i = #triggerChanceBreakdown, 1, -1 do
						t_insert(breakdown.SkillTriggerRate, 1, triggerChanceBreakdown[i])
					end
					t_insert(breakdown.SkillTriggerRate, 1, "100% ^8(Base chance)")
				end
			end
		end

		local rateMult, rateMultName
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
	skillData.triggerRate = output.SkillTriggerRate
	output.Speed = skillData.triggerRate
	skillData.triggerSourceUUID = cacheSkillUUID(source, env)
	skill.infoMessage = triggerName .. "'s Trigger: " .. sourceName
	skill.infoTrigger = triggerName
end

---@param skill ActiveSkill
local function isSpell(skill)
	return skill.skillTypes[SkillType.Spell]
end

---@param skill ActiveSkill
local function isAttack(skill)
	return skill.skillTypes[SkillType.Attack]
end

---@param skill ActiveSkill
local function isProjectileAttack(skill)
	return skill.skillTypes[SkillType.Projectile] and skill.skillTypes[SkillType.Attack]
end

-- Curses are removed when they expire, when they are replaced (e.g. Cursed Ground with limit), or when Hexblast detonates them
---@param env Env
---@param actor Actor
---@param sourceData CachedSkillData
local function doomBlastRate(env, actor, sourceData)
	local curseName = sourceData.ActiveSkill.activeEffect.grantedEffect.name
	local curseOutput = sourceData.Env.player.output
	local castRate = sourceData.Speed
	local rate, lines = castRate, { s_format("%.2f ^8(%s cast rate)", castRate, curseName) }
	if sourceData.ActiveSkill.skillData.curseZone then
		return rate, lines
	end
	actor.mainSkill.skillModList:NewMod("ChoosesDoomBlastSource", "FLAG", true, "Config")
	local mode = env.configInput.doomBlastSource or "expiration"
	if mode == "expiration" then
		local expirationRate = 1 / curseOutput.Duration
		if expirationRate < castRate then
			rate, lines = expirationRate, { s_format("1 / %.2f ^8(%s duration)", curseOutput.Duration, curseName) }
		else
			-- If a curse expires before it can be cast again, curse expiration is equivalent to curse replacement
			mode = "replacement"
		end
	elseif mode == "hexblast" then
		local hexblast, hexblastData
		for _, skill in ipairs(env.player.activeSkillList) do
			if skill.activeEffect.grantedEffect.id == "HexblastPlayer" and isUseSource(env, skill) then
				hexblast, hexblastData = findTriggerSkill(env, skill, hexblast, hexblastData, defaultComparer)
			end
		end
		if hexblastData then
			-- Hexblast can detonate the Curse as soon as it applies, without waiting for its bonus at half expiry
			local wait = m_max(1 / hexblastData.Speed, curseOutput.CurseDelay or 0)
			rate = 1 / (1 / castRate + wait)
			lines = { s_format("1 / (%.2f + %.2f) ^8(%s cast time, then Hexblast once the curse applies)", 1 / castRate, wait, curseName) }
		end
	end
	if mode == "replacement" then
		actor.mainSkill.skillModList:NewMod("UsesCurseOverlaps", "FLAG", true, "Config")
		local overlaps = m_max(env.player.modDB:Sum("BASE", nil, "Multiplier:CurseOverlaps"), 1)
		if overlaps > 1 then
			rate = rate * overlaps
			t_insert(lines, s_format("x %d ^8(curse overlaps)", overlaps))
		end
	end
	return rate, lines
end

-- Doedre's Undoing. Each active Cursed Ground area spawns a frog
---@param env Env
---@param actor Actor
---@param sourceData CachedSkillData
local function frogRate(env, actor, sourceData)
	local curse = sourceData.ActiveSkill
	local curseData = curse.skillData
	local castRate = sourceData.Speed
	local areas = (1 + 2 * (curseData.spellCascadesPerSide or 0)) * (sourceData.Env.player.output.Repeats or 1)
	local limit = (curseData.curseZoneLimit or 1) + curse.skillModList:Sum("BASE", curse.skillCfg, "SkillLimit")
	local activeAreas = m_min(castRate * areas * (sourceData.Env.player.output.Duration or 0), limit)
	local interval = actor.mainSkill.skillModList:Sum("BASE", actor.mainSkill.skillCfg, "ToadSpawnInterval") / 1000
	return interval > 0 and activeAreas / interval or 0, {
		s_format("min(%.2f x %d x %.2fs, %d) ^8(active Cursed Ground areas: cast rate x areas per cast x duration, limit)", castRate, areas, sourceData.Env.player.output.Duration or 0, limit),
		s_format("/ %.2fs ^8(Frog spawn interval)", interval),
	}
end

local elementalExpressionAttributes = {
	["Fiery Explosion"] = "Str",
	["Icy Wave"] = "Int",
	["Arcing Bolt"] = "Dex",
}

-- Assume full releases against a single target sustained by one skill at a time.
local function plagueBearer(env, actor)
	local nova, output = actor.mainSkill, actor.output
	local capacity = actor.modDB:Sum("BASE", nil, "PlagueBearerMaxDamage")
	local percent = actor.modDB:Sum("BASE", nil, "PlagueBearerStorageRate")
	local bestDPS, source = 0, nil
	if capacity > 0 and percent > 0 then
		for _, skill in ipairs(env.player.activeSkillList) do
			if skill.activeEffect.grantedEffect.id ~= "PlagueBearerNovaPlayer" and isHitSource(env, skill, nil, true) then
				local cached = getSourceData(env, skill)
				local dps = cached and cached.Env.player.output.PoisonDPSUnmitigated or 0
				if dps > bestDPS then
					bestDPS, source = dps, skill
				end
			end
		end
	end
	output.PlagueBearerStored = source and capacity or 0
	output.PlagueBearerStorage = bestDPS * percent / 100
	nova.skillData.unscalableDamage = true
	nova.skillData.PhysicalMin = output.PlagueBearerStored
	nova.skillData.PhysicalMax = output.PlagueBearerStored
	if not source then
		nova.infoMessage = "No active poison source for Plague Bearer"
		return
	end
	local name = calcs.getActiveSkillDisplayName(source)
	nova.infoMessage = "Plague Bearer source: " .. name
	output.PlagueBearerChargeTime = capacity / output.PlagueBearerStorage
	nova.skillModList:NewMod("AreaOfEffect", "MORE", nova.skillData.areaPerStoredPercent * 100, nova.activeEffect.grantedEffect.modSource)
	if actor.breakdown then
		actor.breakdown.PlagueBearerStorage = {
			"Strongest poison source on one target: " .. name,
			s_format("%.2f ^8(poison DPS before mitigation)", bestDPS),
			s_format("x %g%% ^8(stored per second)", percent),
			s_format("= %.2f", output.PlagueBearerStorage),
		}
		actor.breakdown.PlagueBearerChargeTime = {
			s_format("%d ^8(maximum stored damage)", capacity),
			s_format("/ %.2f ^8(damage stored per second)", output.PlagueBearerStorage),
			s_format("= %.2fs ^8(time to fully charge)", output.PlagueBearerChargeTime),
		}
	end
end

---@type table<string, TriggerConfig>
local configTable = {
	["PlagueBearerNovaPlayer"] = { triggerHandler = plagueBearer },
	-- Unless the wording excludes them, triggered skills can trigger these. Energy can't be gained from triggered skills
	-- Invoker
	["ElementalExpressionTriggeredPlayer"] = {
		comparer = critComparer,
		sourceCond = isMeleeAttack,
		allowTriggered = true,
		-- Each Elemental Expression effect has a chance proportional to its attribute
		rateMult = function(env, actor)
			local activeEffect = actor.mainSkill.activeEffect
			local statSet = env.mode == "CALCS" and activeEffect.statSetCalcs.statSet or activeEffect.statSet.statSet
			local attribute = statSet and elementalExpressionAttributes[statSet.label]
			if attribute then
				local output = actor.output
				local total = (output.Str or 0) + (output.Dex or 0) + (output.Int or 0)
				return total > 0 and (output[attribute] or 0) / total or 1 / 3, s_format("%s chance, %s / total attributes", statSet.label, attribute)
			end
		end,
	},
	-- Stormweaver. There is no storm limit, so storms keep hitting for their whole duration and overlap
	["ElementalStormPlayer"] = { comparer = elementalCritComparer, sourceCond = isSpell, triggerOverlapsDuration = true, allowTriggered = true },
	-- Martial Artist. Critical Hits with other Skills
	["HollowResonancePlayer"] = { comparer = critComparer, allowTriggered = true },
	-- Assumes the Buff is active
	["RainOfBladesTriggeredPlayer"] = { sourceCond = isProjectileAttack, allowTriggered = true },
	-- Unique items
	["UniqueBreachLightningBoltPlayer"] = { comparer = critComparer, allowTriggered = true },
	["UniqueDuskVigilTriggeredBlazingClusterPlayer"] = { sourceCond = isSpell, triggerOnUse = true, allowTriggered = true },
	["UniqueEarthboundTriggeredSparkPlayer"] = { assumingEveryHitKills = true, chanceFromMods = true, allowTriggered = true },
	-- Support gems
	["TriggeredManaFlarePlayer"] = { fromSupport = true, sourceCond = isSpell, comparer = critComparer },
	["TriggeredManaFlareAttackPlayer"] = { fromSupport = true, sourceCond = isAttack, comparer = critComparer },
	-- Sevira's Devotion. Attack Hits
	["TriggeredBloodNovaPlayer"] = { fromSupport = true, sourceCond = isAttack, allowTriggered = true },
	-- Impending Doom. Curses you cast yourself trigger it when the Cursed enemy is killed
	["DoomBlastPlayer"] = { fromSupport = true, triggerOnUse = true, assumingEveryHitKills = true },
	-- Imminent Doom. Curses you cast yourself trigger it when they are removed
	["DoomBlastPlayerTwo"] = { fromSupport = true, triggerOnUse = true, sourceRate = doomBlastRate },
	["ChaosFrogExplosionPlayer"] = { fromSupport = true, triggerOnUse = true, sourceRate = frogRate },
	-- On each enemy Cursed or in the Warcry's area, assuming a single enemy
	["TriggeredDecayingHexPlayer"] = { fromSupport = true, triggerOnUse = true, allowTriggered = true },
	["TriggeredCorruptingCryPlayer"] = { fromSupport = true, triggerOnUse = true, allowTriggered = true },
	["TriggeredCorruptingCryTwoPlayer"] = { fromSupport = true, triggerOnUse = true, allowTriggered = true },
	["TriggeredCorruptingCryThreePlayer"] = { fromSupport = true, triggerOnUse = true, allowTriggered = true },
	-- On killing an Ignited, Frozen, Pinned or Electrocuted enemy
	["TriggeredFieryDeathPlayer"] = { fromSupport = true, assumingEveryHitKills = true, chanceFromMods = true, allowTriggered = true },
	["TriggeredLightningDetonateDeadPlayer"] = { fromSupport = true, assumingEveryHitKills = true, chanceFromMods = true, allowTriggered = true },
	["TriggeredSupportFrozenSpiteIceFragmentPlayer"] = { fromSupport = true, assumingEveryHitKills = true, chanceFromMods = true, allowTriggered = true },
	["TriggeredBoneShrapnelPlayer"] = { fromSupport = true, assumingEveryHitKills = true, chanceFromMods = true, allowTriggered = true },
	-- Melee Strike Skills you use yourself
	["TriggeredVolcanicEruptionPlayer"] = { fromSupport = true, chanceFromMods = true },
	["TriggeredFanTheFlamesPlayer"] = { fromSupport = true, sourceCond = isAttack, chanceFromMods = true, allowTriggered = true },
	["TriggeredFanTheFlamesPlayerTwo"] = { fromSupport = true, sourceCond = isAttack, chanceFromMods = true, allowTriggered = true },
	["TriggeredFanTheFlamesSpellPlayer"] = { fromSupport = true, sourceCond = isSpell, chanceFromMods = true, allowTriggered = true },
	["TriggeredFanTheFlamesSpellPlayerTwo"] = { fromSupport = true, sourceCond = isSpell, chanceFromMods = true, allowTriggered = true },
	["TriggeredBrambleslamPlayer"] = { fromSupport = true, triggerOnUse = true, allowTriggered = true },
	["TriggeredCraterPlayer"] = { fromSupport = true, triggerOnUse = true, allowTriggered = true },
}

-- Results of these skills depend on other skills, so they can't be cached by their own mods
---@param skill ActiveSkill
---@return boolean
function calcs.hasTriggerConfig(skill)
	return configTable[skill.activeEffect.grantedEffect.id] ~= nil
end

-- Reuse an ordinary hit source within one passive override. Resolve the trigger
-- first so a spell or ranged attack can supply critical hits, but cannot supply
-- a melee-only trigger. Keep the same recursion guard as getSourceData.
function calcs.prepareTriggerHits(env, refresh, capture)
	local group = env.build.skillsTab.socketGroupList[env.mainSocketGroup]
	if not group or not group.enabled or env.limitedSkills then
		return
	end
	local consumer, trigger
	for _, skill in ipairs(env.player.activeSkillList) do
		local socket = skill.socketGroup
		if socket and socket.includeInFullDPS then
			if socket.usingSkillSet ~= env.weaponSet or calcs.hasTriggerConfig(skill) or calcs.isLivingLightningSkill(skill) then
				return
			end
			if skill.triggeredBy and skill.skillData.energyPerCastTimeMs then
				local config = metaGemConfigs[skill.triggeredBy.grantedEffect.id]
				if not usesHitInputs(config) or (trigger and trigger ~= config) then
					return
				end
				local _, enabled = calcs.getActiveSkillCount(skill)
				if enabled and not getSkillFlags(env, skill).disable then
					local meta = findMetaGemSkill(env, skill)
					-- Stage calculations for second skill parts can read the recursion
					-- guard in CalcPerform. Keep their source and direct passes separate.
					if not meta or meta.skillTypes[SkillType.Invocation] or skill.skillPart == 2 or calcMaxEnergy(env, meta) <= 0 then
						return
					end
					consumer = consumer or cacheSkillUUID(skill, env)
					trigger = config
				end
			end
		end
	end
	if not consumer then return end

	-- An unrelated minion still gets its normal Full DPS pass. Only the
	-- player's direct sources can be reused as trigger inputs.
	local sources = { }
	for _, skill in ipairs(env.player.activeSkillList) do
		if isHitSource(env, skill, trigger.sourceCond) then
			local socket = skill.socketGroup
			if not socket or not socket.enabled or skill.triggeredBy or skill.minion or skill.skillPart == 2
				or calcs.hasTriggerConfig(skill) or calcs.isLivingLightningSkill(skill) then
				return
			end
			t_insert(sources, skill)
		end
	end
	if not sources[1] then
		return
	end
	local hits = { }
	env.limitedSkills = { [consumer] = true }
	for _, skill in ipairs(sources) do
		-- A cached source must never point at an environment about to switch skills.
		local uuid = cacheSkillUUID(skill, env)
		local cache = GlobalCache.cachedData[env.mode]
		local previous = cache[uuid]
		env.player.mainSkill = skill
		calcs.perform(env, true)
		cache[uuid] = previous
		local output = env.player.output
		capture(skill, output)
		local damage, threshold, rate = hitInputs(output, output.HitSpeed or output.Speed, skill, trigger.onCrit)
		hits[skill] = { damage = damage, threshold = threshold, rate = rate, onCrit = trigger.onCrit,
			mult = skill.skillModList:More(skill.skillCfg, "EnergyGeneratedFromSkill") }
		refresh()
	end
	env.limitedSkills = nil
	env.triggerHitInputs = hits
end

---@param env Env
---@param actor Actor?
function calcs.triggers(env, actor)
	if not actor or getSkillFlags(env, actor.mainSkill).disable then
		return
	end
	local triggerConfig = configTable[actor.mainSkill.activeEffect.grantedEffect.id]
	if triggerConfig then
		local handler = triggerConfig.triggerHandler or defaultTriggerHandler
		handler(env, actor, triggerConfig)
		return
	end
	-- Only Energy based meta gems are handled here. Other triggers such as Blasphemy keep their own flags
	local triggeredBy = actor.mainSkill.triggeredBy
	if not (triggeredBy and actor.mainSkill.skillData.energyPerCastTimeMs) then
		return
	end
	local config = metaGemConfigs[triggeredBy.grantedEffect.id]
	local metaSkill = findMetaGemSkill(env, actor.mainSkill)
	if config and metaSkill then
		metaGemTriggerHandler(env, actor, metaSkill, config)
	else
		local triggerName = metaSkill and metaSkill.activeEffect.grantedEffect.name or triggeredBy.grantedEffect.name
		assumeSelfCast(actor.mainSkill, s_format("%s is not supported yet", triggerName))
	end
end
