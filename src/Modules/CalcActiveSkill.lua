-- Path of Building
--
-- Module: Calc Active Skill
-- Active skill setup.
--
---@class Calcs
local calcs = require("Modules.CalcBase")

local pairs = pairs
local ipairs = ipairs
local t_insert = table.insert
local t_remove = table.remove
local m_floor = math.floor
local m_min = math.min
local m_max = math.max
local bor = OR64 -- bit.bor
local band = AND64 -- bit.band
local bnot = NOT64 -- bit.bnot

-- Merge level modifier with given mod list
local mergeLevelCache = { }
local function mergeLevelMod(modList, mod, value)
	if not value then
		modList:AddMod(mod)
		return
	end
	if not mergeLevelCache[mod] then
		mergeLevelCache[mod] = { }
	end
	if mergeLevelCache[mod][value] then
		modList:AddMod(mergeLevelCache[mod][value])
	elseif value then
		local newMod = copyTable(mod, true)
		if type(newMod.value) == "table" then
			newMod.value = copyTable(newMod.value, true)
			if newMod.value.mod then
				newMod.value.mod = copyTable(newMod.value.mod, true)
				newMod.value.mod.value = value
			else
				newMod.value.value = value
			end
		else
			newMod.value = value
		end
		mergeLevelCache[mod][value] = newMod
		modList:AddMod(newMod)
	else
		modList:AddMod(mod)
	end
end

-- allow Multiplier mods to be scaled by sources of the multipliedVariableEffect, e.g. var = RemovablePowerCharges, scalar = ConsumedPowerChargeEffect
-- e.g. Pinnacle of Power, I had this scaling logic in ModStore prior as tag.scalar but it was not working with the Buff portion
local function checkForScalarMultiplier(modOrGroup, modList)
	local scale = 0
	if modOrGroup.scalar then
		scale = modList:Sum("BASE", nil, "Multiplier:"..modOrGroup.scalar)
	else
		for _, config in ipairs(modOrGroup) do
			if config.scalar then
				scale = modList:Sum("BASE", nil, "Multiplier:"..config.scalar)
				break
			end
		end
	end
	return 1 + scale / 100
end

local function isGlobalEffect(modOrGroup)
	local modList = modOrGroup.name and { modOrGroup } or modOrGroup
	for _, mod in ipairs(modList) do
		for _, tag in ipairs(mod) do
			if tag.type == "GlobalEffect" then
				return true
			end
		end
	end
	return false
end
local function mergeStatSet(set, onlyGlobals, skillEffect, grantedEffect, env, extraStats, modList, selectedGlobalStats)
		local stats = calcLib.buildSkillInstanceStats(skillEffect, grantedEffect, set, env.useAltGemQualityStats)
		if extraStats and extraStats[1] then
			for _, stat in pairs(extraStats) do
				stats[stat.key] = (stats[stat.key] or 0) + stat.value
			end
		end
		for stat, statValue in pairs(stats) do
			local map = set.statMap[stat]
			if map then
				-- Some mods need different scalars for different stats, but the same value.  Putting them in a group allows this
				for _, modOrGroup in ipairs(map) do
					local isGlobal = isGlobalEffect(modOrGroup)
					if isGlobal and not onlyGlobals then
						selectedGlobalStats[stat] = true
					end
					if (not onlyGlobals or isGlobal) and not (onlyGlobals and selectedGlobalStats[stat]) then
						local scalar = checkForScalarMultiplier(modOrGroup, modList)
						-- Found a mod, since all mods have names
						if modOrGroup.name then
							modOrGroup.source = string.format("Skill:%s", grantedEffect.id)
							mergeLevelMod(modList, modOrGroup, map.value or statValue * (map.mult or 1) * scalar / (map.div or 1) + (map.base or 0))
						else
							for _, mod in ipairs(modOrGroup) do
								local scalar = checkForScalarMultiplier(mod, modList)
								mod.source = string.format("Skill:%s", grantedEffect.id)
								mergeLevelMod(modList, mod, modOrGroup.value or statValue * (modOrGroup.mult or 1) * scalar / (modOrGroup.div or 1) + (modOrGroup.base or 0))
							end
						end
					end
				end
			end
		end
	end
-- Merge skill effect modifiers with given mod list
-- If a stat set is provided, merge it and global effects from the other stat sets
function calcs.mergeSkillInstanceMods(env, modList, skillEffect, statSet, extraStats)
	calcLib.validateGemLevel(skillEffect)
	-- Verify that statSet provided is from skillEffect
	if statSet and not isValueInArray(skillEffect.grantedEffect.statSets, statSet) then
		return
	end
	local selectedGlobalStats = {}
	local grantedEffect = skillEffect.grantedEffect
	for _, set in ipairs(statSet and {statSet} or grantedEffect.statSets) do
		mergeStatSet(set, nil, skillEffect, grantedEffect, env, extraStats, modList, selectedGlobalStats)
		modList:AddList(set.baseMods)
	end
	if statSet then
		for _, set in ipairs(grantedEffect.statSets) do
			if set ~= statSet then
				mergeStatSet(set, true, skillEffect, grantedEffect, env, extraStats, modList, selectedGlobalStats)
				for _, baseMod in ipairs(set.baseMods or { }) do
					if isGlobalEffect(baseMod) then
						modList:AddMod(baseMod)
					end
				end
			end
		end
	end
end

-- A saved stat set may have been removed. Keep the selection used by the dropdown and future saves in sync.
function calcs.resolveStatSetIndex(grantedEffect, selections, key)
	local index = selections and selections[key]
	if index and not grantedEffect.statSets[index] then
		selections[key] = 1
		return 1
	end
	return index or 1
end

-- Create an active skill using the given active gem and list of support gems
-- It will determine the base flag set, and check which of the support gems can support this skill
-- True if the skill is supported by the hidden support of a spell-casting minion gem (Demon Magus),
-- i.e. the Spell is socketed into that gem and is cast by the minion rather than the player.
function calcs.isCastBySocketedMinion(activeSkill)
	for _, effect in ipairs(activeSkill.effectList or { }) do
		local grantedEffect = effect.grantedEffect
		if grantedEffect.support and grantedEffect.statSets then
			for _, statSet in ipairs(grantedEffect.statSets) do
				for _, stat in ipairs(statSet.stats or { }) do
					if stat == "used_by_demon_magus" then
						return true
					end
				end
			end
		end
	end
	return false
end

function calcs.createActiveSkill(activeEffect, supportList, env, actor, socketGroup, summonSkill)
	---@type ActiveSkill
	local activeSkill = {
		activeEffect = activeEffect,
		supportList = supportList,
		actor = actor,
		summonSkill = summonSkill,
		socketGroup = socketGroup,
		skillData = { },
		buffList = { },
	}

	local activeGrantedEffect = activeEffect.grantedEffect

	-- Initialise skill types
	activeSkill.skillTypes = copyTable(activeGrantedEffect.skillTypes)
	local kinds = activeSkill.skillTypes
	if actor == env.player and kinds[SkillType.Area] and kinds[SkillType.Fire] and not kinds[SkillType.Persistent] and env.modDB:Flag(nil, "FireAreaDetonator") then
		kinds[SkillType.Detonator] = true
	end
	if activeGrantedEffect.minionSkillTypes then
		activeSkill.minionSkillTypes = copyTable(activeGrantedEffect.minionSkillTypes)
	end

	-- Initialise skill flag set ('attack', 'projectile', etc)
	---@class SkillFlags
	local skillFlags
	local statSet
	if env.mode == "CALCS" then
		statSet = activeEffect.grantedEffect.statSets[activeEffect.statSetCalcs.index]
		skillFlags = statSet and copyTable(statSet.baseFlags) or { }
		activeEffect.statSetCalcs.statSet = statSet
		activeEffect.statSetCalcs.skillFlags = skillFlags
	else
		statSet = activeEffect.grantedEffect.statSets[activeEffect.statSet.index]
		skillFlags = statSet and copyTable(statSet.baseFlags) or { }
		activeEffect.statSet.statSet = statSet
		activeEffect.statSet.skillFlags = skillFlags
	end
	skillFlags.hit = skillFlags.hit or activeSkill.skillTypes[SkillType.Attack] or activeSkill.skillTypes[SkillType.Damage] or activeSkill.skillTypes[SkillType.Projectile]
	-- Some 1.0 skill stats ship with empty baseFlags. Fall back to the skill type so
	-- these attacks still get their weapon flags and the mods that use them.
	skillFlags.attack = skillFlags.attack or (not skillFlags.nonWeaponAttack and activeSkill.skillTypes[SkillType.Attack])

	-- Process support skills
	activeSkill.effectList = { activeEffect }
	local rejectedSupportsIndices = {}

	for index, supportEffect in ipairs(supportList) do
		-- Pass 1: Add skill types from compatible supports
		if calcLib.canGrantedEffectSupportActiveSkill(supportEffect.grantedEffect, activeSkill) then
			for _, skillType in pairs(supportEffect.grantedEffect.addSkillTypes) do
				activeSkill.skillTypes[skillType] = true
			end
		else
			t_insert(rejectedSupportsIndices, index)
		end
	end

	-- loop over rejected supports until none are added.
	-- Makes sure that all skillType flags that should be added are added regardless of support gem order in group
	local notAddedNewSupport = true
	repeat
		notAddedNewSupport = true
		for index, supportEffectIndex in ipairs(rejectedSupportsIndices) do
			local supportEffect = supportList[supportEffectIndex]
			if calcLib.canGrantedEffectSupportActiveSkill(supportEffect.grantedEffect, activeSkill) then
				notAddedNewSupport = false
				rejectedSupportsIndices[index] = nil
				for _, skillType in pairs(supportEffect.grantedEffect.addSkillTypes) do
					activeSkill.skillTypes[skillType] = true
				end
			end
		end
	until (notAddedNewSupport)

	for _, supportEffect in ipairs(supportList) do
		-- Pass 2: Add all compatible supports
		if calcLib.canGrantedEffectSupportActiveSkill(supportEffect.grantedEffect, activeSkill) then
			t_insert(activeSkill.effectList, supportEffect)
			-- Track how many active skills are supported by this support effect
			if supportEffect.isSupporting and activeEffect.srcInstance then
				supportEffect.isSupporting[activeEffect.srcInstance] = true
				if supportEffect.srcInstance ~= activeEffect.srcInstance or not (activeEffect.gemData and activeEffect.gemData.grantedEffect.support) then
					supportEffect.activeSkillLevel = activeEffect.level
				end
			end
			if supportEffect.grantedEffect.addFlags and not summonSkill then
				-- Support skill adds flags to supported skills (eg. Remote Mine adds 'mine')
				for k in pairs(supportEffect.grantedEffect.addFlags) do
					skillFlags[k] = true
				end
			end
		end
	end

	return activeSkill
end

local function getSourceGemPropertyInfo(env, activeSkill)
	local activeEffect = activeSkill.activeEffect
	local sourceGem = activeEffect.srcInstance
	if not sourceGem or not activeEffect.gemData or activeEffect.gemData.tags.support then
		return { }
	end

	env.sourceGemPropertyInfo = env.sourceGemPropertyInfo or { }
	if not env.sourceGemPropertyInfo[sourceGem] then
		local modList = new("ModList"):ModList(activeSkill.actor.modDB)
		local supportCount = 0
		for _, supportEffect in ipairs(activeSkill.supportList) do
			if supportEffect.isSupporting and supportEffect.isSupporting[sourceGem] then
				calcs.mergeSkillInstanceMods(env, modList, supportEffect)
				if not supportEffect.grantedEffect.hidden then
					supportCount = supportCount + 1
				end
			end
		end
		modList:NewMod("Multiplier:SupportCount", "BASE", supportCount, "Support Count")
		env.sourceGemPropertyInfo[sourceGem] = modList:Tabulate("LIST", {
			skillName = activeEffect.gemData.name,
			skillGem = activeEffect.gemData,
			slotName = activeSkill.slotName,
		}, "SupportedGemProperty")
	end
	return env.sourceGemPropertyInfo[sourceGem]
end

function calcs.getActiveSkillDisplayName(activeSkill)
	local skillName = activeSkill.activeEffect.grantedEffect.name
	local skillMinion = activeSkill.minion
	if skillMinion and skillMinion.minionData then
		if skillName:match("^Companion:") then
			return "Companion: "..skillMinion.minionData.name
		elseif skillName:match("^Spectre:") then
			return "Spectre: "..skillMinion.minionData.name
		end
	end
	local context = activeSkill.activeEffect.grantedEffect.supportContext
	if context then
		return skillName .. " (" .. context:sub(1, 1):upper() .. context:sub(2) .. ")"
	end
	return skillName
end

-- Copy an Active Skill
function calcs.copyActiveSkill(env, mode, skill)
	local activeEffect = {
		grantedEffect = skill.activeEffect.grantedEffect,
		level = skill.activeEffect.srcInstance.level,
		quality = skill.activeEffect.srcInstance.quality,
		srcInstance = skill.activeEffect.srcInstance,
		gemData = skill.activeEffect.srcInstance.gemData,
	}
	local newSkill = calcs.createActiveSkill(activeEffect, skill.supportList, env, env.player, skill.socketGroup, skill.summonSkill)
	local newEnv, _, _, _ = calcs.initEnv(env.build, mode, env.override)
	calcs.buildActiveSkillModList(newEnv, newSkill)
	newSkill.skillModList = new("ModList"):ModList(newSkill.baseSkillModList)
	if newSkill.minion then
		newSkill.minion.modDB = new("ModDB"):ModDB()
		newSkill.minion.modDB.actor = newSkill.minion
		calcs.createMinionSkills(env, newSkill)
		newSkill.skillPartName = newSkill.minion.mainSkill.activeEffect.grantedEffect.name
	end
	return newSkill, newEnv
end

-- Check for "asThoughUsing..." weaponTypes match, which is mechanically different from "countAs..."
---@param weaponData table
---@param weaponTypes table
---@return boolean @whether a match was found
local function checkAsThoughWeaponTypes(weaponData, weaponTypes)
	if (not weaponData.asThoughUsing) or (not weaponTypes) then
		return false
	else
		-- check if any 'usingKey' for which 'usingValue = true' is also true in weaponTypes
		for usingKey, usingValue in pairs(weaponData.asThoughUsing) do
			for _, types in ipairs(weaponTypes) do
				if usingValue and types[usingKey] then return true end
			end
		end
	end
	return false
end

-- Get weapon flags and info for given weapon
local function getWeaponFlags(env, weaponData, weaponTypes, gemTags)
	local info = env.data.weaponTypeInfo[weaponData.type]
	if not info then
		return
	end
	if weaponData.cannotUseGemTag and gemTags and gemTags[weaponData.cannotUseGemTag] then
		return nil, info
	end
	if weaponTypes then
		for _, types in ipairs(weaponTypes) do
			if not types[weaponData.type] and
			(not weaponData.countsAsAll1H or not (types["Claw"] or types["Dagger"] or types["One Hand Axe"] or types["One Hand Mace"] or types["One Hand Sword"]
			or types["Spear"])) and not (weaponData.asThoughUsing and checkAsThoughWeaponTypes(weaponData, weaponTypes)) then
				return nil, info
			end
		end
	end
	local flags = ModFlag[info.flag]
	if weaponData.countsAsAll1H then
		flags = bor(ModFlag.Axe, ModFlag.Claw, ModFlag.Dagger, ModFlag.Mace, ModFlag.Sword, ModFlag.Spear)
	end
	if weaponData.type ~= "None" then
		flags = bor(flags, ModFlag.Weapon)
		if info.oneHand then
			flags = bor(flags, ModFlag.Weapon1H)
		else
			flags = bor(flags, ModFlag.Weapon2H)
		end
		if info.melee then
			flags = bor(flags, ModFlag.WeaponMelee)
		else
			flags = bor(flags, ModFlag.WeaponRanged)
		end
	end
	return flags, info
end

-- Get stats from totem base skill in case of separate active skills or skills that receive totem status via supports
---@param activeSkill table @activeSkill with totem tag
local function getTotemBaseStats(activeSkill)
	local totemBase = {}

	if activeSkill.skillTypes[SkillType.SummonsTotem] then -- Skill that summons totems already has stats on activeEffect
		totemBase.grantedEffect = activeSkill.activeEffect.grantedEffect
		totemBase.gemData = activeSkill.activeEffect.gemData
		totemBase.skillLevel = activeSkill.activeEffect.level
	elseif activeSkill.skillTypes[SkillType.UsedByTotem] then
		if activeSkill.activeEffect.grantedEffect.skillTypes[SkillType.UsedByTotem] then -- is totem skill by default
			totemBase.grantedEffect = activeSkill.activeEffect.gemData.grantedEffect
			totemBase.gemData = activeSkill.activeEffect.gemData
			totemBase.skillLevel = activeSkill.activeEffect.level
		elseif activeSkill.supportList then -- skill is receives totem status via support
			for _, support in ipairs(activeSkill.supportList) do
				if support.grantedEffect.addSkillTypes and (not support.superseded) and support.isSupporting[activeSkill.activeEffect.srcInstance] then
					for _, skillType in ipairs(support.grantedEffect.addSkillTypes) do
						if skillType == SkillType.UsedByTotem then
							totemBase.grantedEffect = support.gemData.grantedEffect
							totemBase.gemData = support.gemData
							break
						end
					end
				end
				if totemBase.gemData or totemBase.grantedEffect then
					totemBase.skillLevel = support.level
					break
				end
			end
		else
			-- A totem skill that neither `SummonsTotem` nor `UsedByTotem` should not be possible, but I am leaving this here to alert us in case of unexpected future edge cases
			error("Error: Unexpected SkillType behavior for skill with 'totem' flag")
		end
	end

	return totemBase
end

--- Applies additional modifiers to skills with the "Empowered" flag.
--- Checks for "ExtraEmpoweredMod" mods and applies them
--- if they match the conditions set by the empowering effect.
--- @param activeSkill table @Active skill data.
local function applyExtraEmpowerMods(activeSkill)
	local skillModList = activeSkill.skillModList
	local empoweredMod
	for _, mod in ipairs(skillModList) do
		if mod.name == "Empowered" then
			empoweredMod = mod
			break
		end
	end
	if empoweredMod then
		for _, value in ipairs(skillModList:List(activeSkill.skillCfg, "ExtraEmpowerMod")) do
			local mod = value.mod
			if band(mod.flags, empoweredMod.flags) == mod.flags and MatchKeywordFlags(empoweredMod.flags, mod.keywordFlags) then
				local newMod = copyTable(mod)
				for _, etag in ipairs(empoweredMod) do
					t_insert(newMod, copyTable(etag))
					if etag.type == "GlobalEffect" then
						newMod[#newMod].unscalable = value.unscalable
					end
				end
				skillModList:AddMod(newMod)
			end
		end
	end
end

-- Build list of modifiers for given active skill
function calcs.buildActiveSkillModList(env, activeSkill)
	local skillTypes = activeSkill.skillTypes
	local activeEffect = activeSkill.activeEffect
	local activeGrantedEffect = activeEffect.grantedEffect
	local gemTags = activeEffect.gemData and activeEffect.gemData.tags
	local activeStatSet, skillFlags
	if env.mode == "CALCS" then
		activeStatSet = activeEffect.statSetCalcs.statSet
		skillFlags = activeEffect.statSetCalcs.skillFlags
	else
		activeStatSet = activeEffect.statSet.statSet
		skillFlags = activeEffect.statSet.skillFlags
	end
	-- Active skills granted by support gems inherit the level of the skill that support applied to.
	local supportGrantedInheritedLevel
	if activeEffect.gemData and activeEffect.gemData.grantedEffect.support then
		for _, skill in ipairs(env.player.activeSkillList) do
			local effect = skill.activeEffect
			if effect ~= activeEffect and effect.level and skill.socketGroup == activeSkill.socketGroup
				and not (effect.gemData and effect.gemData.grantedEffect.support) then
				-- A meta group can contain unrelated active skills. Only inherit from
				-- a skill to which this specific support instance was applied.
				for _, supportEffect in ipairs(skill.effectList) do
					if supportEffect.grantedEffect.support and supportEffect.srcInstance == activeEffect.srcInstance then
						supportGrantedInheritedLevel = m_max(effect.level - (effect.corruptLevel or 0), 1)
						activeEffect.level = supportGrantedInheritedLevel
						activeSkill.skillData.inheritsGemLevel = true
						break
					end
				end
				if supportGrantedInheritedLevel then
					break
				end
			end
		end
	end
	local effectiveRange = 0

	-- Set mode flags
	if env.mode_buffs then
		skillFlags.buffs = true
	end
	if env.mode_combat then
		skillFlags.combat = true
	end
	if env.mode_effective then
		skillFlags.effective = true
	end

	-- Handle multipart skills
	local activeGemParts = activeGrantedEffect.parts
	if activeGemParts and #activeGemParts > 1 then
		if env.mode == "CALCS" and activeSkill == env.player.mainSkill then
			activeEffect.srcInstance.skillPartCalcs = m_min(#activeGemParts, activeEffect.srcInstance.skillPartCalcs or 1)
			activeSkill.skillPart = activeEffect.srcInstance.skillPartCalcs
		else
			activeEffect.srcInstance.skillPart = m_min(#activeGemParts, activeEffect.srcInstance.skillPart or 1)
			activeSkill.skillPart = activeEffect.srcInstance.skillPart
		end
		local part = activeGemParts[activeSkill.skillPart]
		for k, v in pairs(part) do
			if v == true then
				skillFlags[k] = true
			elseif v == false then
				skillFlags[k] = nil
			end
		end
		activeSkill.skillPartName = part.name
		skillFlags.multiPart = #activeGemParts > 1
	elseif activeEffect.srcInstance and not (activeEffect.gemData and #activeEffect.gemData.additionalGrantedEffects >= 1) then
		activeEffect.srcInstance.skillPart = nil
		activeEffect.srcInstance.skillPartCalcs = nil
	end

	if (skillTypes[SkillType.RequiresShield] or skillFlags.shieldAttack) and not activeSkill.summonSkill and (not activeSkill.actor.itemList["Weapon 2"] or activeSkill.actor.itemList["Weapon 2"].type ~= "Shield") then
		-- Skill requires a shield to be equipped
		skillFlags.disable = true
		activeSkill.disableReason = "This skill requires a Shield"
	end

	-- initialize weapon flags
	activeSkill.weapon1Flags = 0
	activeSkill.weapon2Flags = 0
	-- Initialise skill modifier list
	local skillModList = new("ModList"):ModList(activeSkill.actor.modDB)
	activeSkill.skillModList = skillModList
	activeSkill.baseSkillModList = skillModList

	local useMainHandMartialWeapon = activeSkill.actor.grenadesUseMainHandMartialWeapon
		and skillTypes[SkillType.Grenade] and skillTypes[SkillType.Attack] and not activeSkill.summonSkill

	-- Handle Spectral Shield Throw
	if skillFlags.shieldAttack then
		-- Special handling for Spectral Shield Throw
		skillFlags.weapon2Attack = true
		activeSkill.weapon2Flags = 0
	else
		-- Set weapon flags
		local weaponTypes = { not useMainHandMartialWeapon and activeGrantedEffect.weaponTypes or nil }
		for _, skillEffect in pairs(activeSkill.effectList) do
			if skillEffect.grantedEffect.support and skillEffect.grantedEffect.weaponTypes then
				t_insert(weaponTypes, skillEffect.grantedEffect.weaponTypes)
			end
		end
		local weapon1Flags, weapon1Info = getWeaponFlags(env, activeSkill.actor.weaponData1, weaponTypes, gemTags)
		if not weapon1Flags and activeSkill.summonSkill then
			-- Minion skills seem to ignore weapon types
			weapon1Flags, weapon1Info = ModFlag[env.data.weaponTypeInfo["None"].flag], env.data.weaponTypeInfo["None"]
		end
		local mainHand = useMainHandMartialWeapon and activeSkill.actor.itemList["Weapon 1"]
		local missingMartialWeapon = useMainHandMartialWeapon and not (mainHand and mainHand.base.weapon)
		if weapon1Flags and not missingMartialWeapon then
			if skillFlags.attack or skillFlags.dotFromAttack then
				-- Concoction skills ignore weapon flags
				activeSkill.weapon1Flags = (skillFlags.unarmed and ModFlag.Unarmed) or weapon1Flags
				skillFlags.weapon1Attack = true
				if weapon1Info.melee and skillFlags.melee then
					skillFlags.projectile = nil
				elseif not weapon1Info.melee and skillFlags.projectile then
					skillFlags.melee = nil
				end
			end
		elseif (missingMartialWeapon or skillTypes[SkillType.DualWieldOnly] or skillTypes[SkillType.MainHandOnly] or skillFlags.forceMainHand or weapon1Info) and not activeSkill.summonSkill then
			-- Skill requires a compatible main hand weapon
			skillFlags.disable = true
			activeSkill.disableReason = "Main Hand weapon is not usable with this skill"
		end
		if not useMainHandMartialWeapon and not skillTypes[SkillType.MainHandOnly] and not skillFlags.forceMainHand then
			local weapon2Flags, weapon2Info = getWeaponFlags(env, activeSkill.actor.weaponData2, weaponTypes, gemTags)
			if weapon2Flags then
				if skillTypes[SkillType.DualWieldRequiresDifferentTypes] and (activeSkill.actor.weaponData1.type == activeSkill.actor.weaponData2.type) then
					-- Skill requires a different compatible off hand weapon to main hand weapon
					skillFlags.disable = true
					activeSkill.disableReason = activeSkill.disableReason or "Weapon Types Need to be Different"
				elseif skillFlags.attack or skillFlags.dotFromAttack then
					activeSkill.weapon2Flags = (skillFlags.unarmed and ModFlag.Unarmed) or weapon2Flags
					skillFlags.weapon2Attack = true
				end
			elseif (skillTypes[SkillType.DualWieldOnly] or weapon2Info) and not activeSkill.summonSkill then
				-- Skill requires a compatible off hand weapon
				skillFlags.disable = true
				activeSkill.disableReason = activeSkill.disableReason or "Off Hand weapon is not usable with this skill"
			elseif skillFlags.disable then
				-- Neither weapon is compatible
				activeSkill.disableReason = activeSkill.disableReason or "No usable weapon equipped"
			end
		end
		if skillFlags.attack then
			skillFlags.bothWeaponAttack = skillFlags.weapon1Attack and skillFlags.weapon2Attack
		end
	end

	-- Apply stat-map flagged skill flags.
	for stat, statValue in pairs(calcLib.buildSkillInstanceStats(activeEffect, activeGrantedEffect, activeStatSet, env.useAltGemQualityStats)) do
		local map = activeGrantedEffect.statMap[stat]
		if statValue ~= 0 and map and map.skillFlag then
			skillFlags[map.skillFlag] = true
		end
	end
	-- Build skill mod flag set
	local skillModFlags = 0
	if skillFlags.hit then
		skillModFlags = bor(skillModFlags, ModFlag.Hit)
	end
	if skillFlags.attack or skillFlags.nonWeaponAttack then
		skillModFlags = bor(skillModFlags, ModFlag.Attack)
	elseif skillFlags.thorns then
		skillModFlags = bor(skillModFlags, ModFlag.Thorns)
	else
		skillModFlags = bor(skillModFlags, ModFlag.Cast)
		if skillFlags.spell then
			skillModFlags = bor(skillModFlags, ModFlag.Spell)
		end
	end
	if skillFlags.melee then
		skillModFlags = bor(skillModFlags, ModFlag.Melee)
	elseif skillFlags.projectile then
		skillModFlags = bor(skillModFlags, ModFlag.Projectile)
		skillFlags.chaining = true
	end
	if skillFlags.area then
		skillModFlags = bor(skillModFlags, ModFlag.Area)
	end

	-- Build skill keyword flag set
	local skillKeywordFlags = 0
	if skillFlags.hit then
		skillKeywordFlags = bor(skillKeywordFlags, KeywordFlag.Hit)
	end
	if skillTypes[SkillType.Aura] then
		skillKeywordFlags = bor(skillKeywordFlags, KeywordFlag.Aura)
	end
	if skillTypes[SkillType.AppliesCurse] then
		skillKeywordFlags = bor(skillKeywordFlags, KeywordFlag.Curse)
	end
	if skillTypes[SkillType.Warcry] then
		skillKeywordFlags = bor(skillKeywordFlags, KeywordFlag.Warcry)
	end
	if skillTypes[SkillType.Movement] then
		skillKeywordFlags = bor(skillKeywordFlags, KeywordFlag.Movement)
	end
	if skillTypes[SkillType.Vaal] then
		skillKeywordFlags = bor(skillKeywordFlags, KeywordFlag.Vaal)
	end
	if skillTypes[SkillType.Lightning] then
		skillKeywordFlags = bor(skillKeywordFlags, KeywordFlag.Lightning)
	end
	if skillTypes[SkillType.Cold] then
		skillKeywordFlags = bor(skillKeywordFlags, KeywordFlag.Cold)
	end
	if skillTypes[SkillType.Fire] then
		skillKeywordFlags = bor(skillKeywordFlags, KeywordFlag.Fire)
	end
	if skillTypes[SkillType.Chaos] then
		skillKeywordFlags = bor(skillKeywordFlags, KeywordFlag.Chaos)
	end
	if skillTypes[SkillType.Physical] then
		skillKeywordFlags = bor(skillKeywordFlags, KeywordFlag.Physical)
	end
	if skillFlags.weapon1Attack and band(activeSkill.weapon1Flags, ModFlag.Bow) ~= 0 then
		skillKeywordFlags = bor(skillKeywordFlags, KeywordFlag.Bow)
	end
	if skillFlags.brand then
		skillKeywordFlags = bor(skillKeywordFlags, KeywordFlag.Brand)
	end
	if skillFlags.arrow then
		skillKeywordFlags = bor(skillKeywordFlags, KeywordFlag.Arrow)
	end
	if skillFlags.totem then
		skillKeywordFlags = bor(skillKeywordFlags, KeywordFlag.Totem)
	elseif skillFlags.trap then
		skillKeywordFlags = bor(skillKeywordFlags, KeywordFlag.Trap)
	elseif skillFlags.mine then
		skillKeywordFlags = bor(skillKeywordFlags, KeywordFlag.Mine)
	elseif not skillTypes[SkillType.Triggered] then
		skillFlags.selfCast = true
	end
	if skillTypes[SkillType.Attack] then
		skillKeywordFlags = bor(skillKeywordFlags, KeywordFlag.Attack)
	end
	if skillTypes[SkillType.Spell] and not skillFlags.cast then
		skillKeywordFlags = bor(skillKeywordFlags, KeywordFlag.Spell)
	end

	-- Find totem base stats
	if skillFlags.totem then
		local totemBase = getTotemBaseStats(activeSkill)
		if totemBase.grantedEffect and totemBase.gemData then
			activeSkill.skillData.totemBase = totemBase
		end
		activeSkill.skillData.totemLevel = data.minionLevelTable[totemBase.skillLevel] or 1

		-- Get skill totem ID for totem skills
		-- This is used to calculate totem life
		activeSkill.skillTotemId = activeGrantedEffect.skillTotemId or (activeSkill.skillData.totemBase and activeSkill.skillData.totemBase.grantedEffect.skillTotemId)
		if not activeSkill.skillTotemId then
			if activeGrantedEffect.color == 2 then
				activeSkill.skillTotemId = 2
			elseif activeGrantedEffect.color == 3 then
				activeSkill.skillTotemId = 3
			else
				activeSkill.skillTotemId = 1
			end
		end
	end

	-- Calculate distance from enemy
	effectiveRange = env.configInput.enemyDistance or env.configPlaceholder.enemyDistance

	-- Build config structure for modifier searches
	---@class ModCfg
	activeSkill.skillCfg = {
		flags = bor(skillModFlags, activeSkill.weapon1Flags or activeSkill.weapon2Flags or 0),
		keywordFlags = skillKeywordFlags,
		skillName = activeGrantedEffect.name:gsub("^Vaal ", ""), -- This allows modifiers that target specific skills to also apply to their Vaal counterpart
		summonSkillName = activeSkill.summonSkill and activeSkill.summonSkill.activeEffect.grantedEffect.name,
		skillGem = activeEffect.gemData,
		skillGrantedEffect = activeGrantedEffect,
		skillPart = activeSkill.skillPart,
		skillTypes = activeSkill.skillTypes,
		skillCond = { },
		skillDist = env.mode_effective and effectiveRange,
		slotName = activeSkill.slotName,
	}
	if skillFlags.weapon1Attack then
		activeSkill.weapon1Cfg = copyTable(activeSkill.skillCfg, true)
		activeSkill.weapon1Cfg.skillCond = setmetatable({ ["MainHandAttack"] = true }, { __index = activeSkill.skillCfg.skillCond })
		activeSkill.weapon1Cfg.flags = bor(skillModFlags, activeSkill.weapon1Flags)
	end
	if skillFlags.weapon2Attack then
		activeSkill.weapon2Cfg = copyTable(activeSkill.skillCfg, true)
		activeSkill.weapon2Cfg.skillCond = setmetatable({ ["OffHandAttack"] = true }, { __index = activeSkill.skillCfg.skillCond })
		activeSkill.weapon2Cfg.flags = bor(skillModFlags, activeSkill.weapon2Flags)
	end

	-- The damage fixup stat applies x% less base Attack Damage and x% more base Attack Speed as confirmed by Openarl Jan 4th 2024
	-- Implemented in this manner as the stat exists on the minion not the skills
	if activeSkill.actor and activeSkill.actor.minionData then
		if activeSkill.actor.minionData.damageFixup then
			skillModList:NewMod("Damage", "MORE", -100 * activeSkill.actor.minionData.damageFixup, "Damage Fixup", ModFlag.Attack)
			skillModList:NewMod("Speed", "MORE", 100 * activeSkill.actor.minionData.damageFixup, "Damage Fixup", ModFlag.Attack)
		elseif activeSkill.actor.minionData.damage ~= 1 then
			skillModList:NewMod("AddedDamage", "MORE", (activeSkill.actor.minionData.damage - 1) * 100, activeSkill.actor.minionData.name .." Damage Multiplier", ModFlag.Attack, { type = "SkillName", skillNameList = { "Spectre", "Companion" }, partialMatch = true, summonSkill = true, neg = true })
		end
	end
	if skillModList:Flag(activeSkill.skillCfg, "DisableSkill") and not skillModList:Flag(activeSkill.skillCfg, "EnableSkill") then
		skillFlags.disable = true
		activeSkill.disableReason = "Skills of this type are disabled"
	end
	-- Spells socketed into a spell-casting minion gem (Demon Magus) are cast by that minion, not by the player.
	-- The minion's copy is built in calcs.createMinionSkills; the player's copy only carries the gem in the UI.
	if activeSkill.actor == env.player and calcs.isCastBySocketedMinion(activeSkill) then
		skillFlags.disable = true
		activeSkill.disableReason = "Cast by the Demon Magus: select the Magus and pick this Spell as its minion skill"
	end

	if skillFlags.disable then
		wipeTable(skillFlags)
		skillFlags.disable = true
		calcLib.validateGemLevel(activeEffect)
		local grantedEffectLevel = copyTable(activeGrantedEffect.levels[activeEffect.level])
		if activeStatSet and activeStatSet.levels then
			for k, v in pairs(activeStatSet.levels[activeEffect.level] or { }) do
				grantedEffectLevel[k] = v
			end
		end
		activeEffect.grantedEffectLevel = grantedEffectLevel
		return
	end
	-- Add support gem modifiers to skill mod list
	for _, skillEffect in pairs(activeSkill.effectList) do
		if skillEffect.grantedEffect.support then
			calcs.mergeSkillInstanceMods(env, skillModList, skillEffect)
			if skillEffect.grantedEffect.id == "SupportMetaTotemSpellTotemPlayer" then
				local totemEffect = skillEffect.gemData.grantedEffect
				local stats = calcLib.buildSkillInstanceStats(skillEffect, totemEffect, totemEffect.statSets[1], env.useAltGemQualityStats)
				skillModList:NewMod("ActiveTotemLimit", "BASE", stats.base_number_of_totems_allowed, "Skill:" .. totemEffect.id)
			end
			local level = skillEffect.grantedEffect.levels[skillEffect.level]
			if level.manaMultiplier then
				skillModList:NewMod("SupportManaMultiplier", "MORE", level.manaMultiplier, skillEffect.grantedEffect.modSource)
			end
			if level.reservationMultiplier then
				skillModList:NewMod("ReservationMultiplier", "MORE", level.reservationMultiplier, skillEffect.grantedEffect.modSource)
			end
			if level.manaReservationPercent then
				activeSkill.skillData.manaReservationPercent = level.manaReservationPercent
			end
			if level.spiritReservationFlat then
				skillModList:NewMod("ExtraSpirit", "BASE", level.spiritReservationFlat, skillEffect.grantedEffect.modSource)
			end
			if level.cooldown then
				skillModList:NewMod("CooldownRecovery", "BASE", level.cooldown, skillEffect.grantedEffect.modSource)
			end
			-- Handle multiple triggers situation and if triggered by a trigger skill save a reference to the trigger.
			local match = skillEffect.grantedEffect.addSkillTypes and (not skillFlags.disable)
			if match and skillEffect.grantedEffect.isTrigger then
				if activeSkill.triggeredBy then
					skillFlags.disable = true
					activeSkill.disableReason = "This skill is supported by more than one trigger"
				else
					activeSkill.triggeredBy = skillEffect
				end
			end
			if not skillEffect.grantedEffect.hidden then
				skillModList:NewMod("Multiplier:SupportCount", "BASE", 1, "Support Count")
			end
			if level.PvPDamageMultiplier then
				skillModList:NewMod("PvpDamageMultiplier", "MORE", level.PvPDamageMultiplier, skillEffect.grantedEffect.modSource)
			end
			if level.storedUses then
				activeSkill.skillData.storedUses = level.storedUses
			end
		end
	end

	-- Apply gem/quality modifiers from support gems
	local gemMaxLevel = supportGrantedInheritedLevel or (activeSkill.activeEffect.srcInstance and activeSkill.activeEffect.srcInstance.level) or activeSkill.activeEffect.level
	local gemMaxLevelSource = supportGrantedInheritedLevel and "Inherited Max Level" or "Max Level"
	skillModList:NewMod("GemLevel", "BASE", gemMaxLevel, gemMaxLevelSource)
	local gemBaseQuality = (activeSkill.activeEffect.srcInstance and activeSkill.activeEffect.srcInstance.quality) or activeSkill.activeEffect.quality
	if gemBaseQuality then
		skillModList:NewMod("GemQuality", "BASE", gemBaseQuality, "Gem Quality")
	end
	if activeSkill.activeEffect.srcInstance and activeSkill.activeEffect.srcInstance.corrupted and not (activeSkill.activeEffect.srcInstance.fromItem or activeSkill.activeEffect.srcInstance.fromTree or activeSkill.activeEffect.grantedEffect.fromItem or activeSkill.activeEffect.grantedEffect.fromTree) then
		skillModList:NewMod("GemCorruptionLevel", "BASE", activeSkill.activeEffect.srcInstance.corruptLevel, "Corruption")
		activeSkill.skillCfg.skillCond["GemCorrupted"] = true
	end
	for _, supportProperty in ipairs(getSourceGemPropertyInfo(env, activeSkill)) do
		local value = supportProperty.value
		if value.keyword == "grants_active_skill" then
			activeEffect[value.key] = activeEffect[value.key] + value.value
			local gemTag = supportProperty.mod[1]
			gemTag = gemTag and gemTag.type == "GemTag" and gemTag or nil
			skillModList:NewMod("GemSupport".. value.key:gsub("^%l", string.upper), "BASE", value.value, supportProperty.mod.source, gemTag)
		end
	end

	for _, gemProperty  in ipairs((activeSkill.activeEffect.gemPropertyInfo or {})) do
		local value =  gemProperty.value
		skillModList:NewMod("GemGlobal" .. value.key:gsub("^%l", string.upper), "BASE", value.value, gemProperty.mod.source, #gemProperty.mod > 0 and gemProperty.mod[1] or nil)
	end

	-- Add active gem modifiers
	activeEffect.actorLevel = activeSkill.actor.minionData and activeSkill.actor.level
	calcs.mergeSkillInstanceMods(env, skillModList, activeEffect, activeStatSet, skillModList:List(activeSkill.skillCfg, "ExtraSkillStat"))
	local grantedEffectLevel = copyTable(activeGrantedEffect.levels[activeEffect.level])
	if activeStatSet and activeStatSet.levels then
		for k, v in pairs(activeStatSet.levels[activeEffect.level] or { }) do
			grantedEffectLevel[k] = v
		end
	end
	if activeEffect.srcInstance and activeEffect.srcInstance.forgeRunes then
		skillModList:NewMod("WardCostEfficiency", "INC", 100, "Cadigan's Forge")
	end
	if activeEffect.srcInstance and activeEffect.srcInstance.noReservation then
		for _, resource in ipairs({ "mana", "life", "spirit" }) do
			grantedEffectLevel[resource.."ReservationFlat"] = 0
			grantedEffectLevel[resource.."ReservationPercent"] = 0
		end
	end
	activeEffect.grantedEffectLevel = grantedEffectLevel

	-- Add extra modifiers from granted effect level
	local level = activeEffect.grantedEffectLevel
	if level.reservationMultiplier then
		skillModList:NewMod("ReservationMultiplier", "MORE", level.reservationMultiplier, activeGrantedEffect.modSource)
	end
	activeSkill.skillData.CritChance = level.critChance
	if level.damageMultiplier then
		skillModList:NewMod("Damage", "MORE", level.damageMultiplier, activeEffect.grantedEffect.modSource, ModFlag.Attack)
	end
	if level.attackTime then
		activeSkill.skillData.attackTime = level.attackTime
	end
	if level.attackSpeedMultiplier then
		activeSkill.skillData.attackSpeedMultiplier = level.attackSpeedMultiplier
	end
	if level.additionalAttackTime then
		activeSkill.skillData.additionalAttackTime = level.additionalAttackTime
	end
	if level.cooldown then
		activeSkill.skillData.cooldown = level.cooldown
	end
	if level.storedUses then
		activeSkill.skillData.storedUses = level.storedUses
	end
	if level.soulPreventionDuration then
		activeSkill.skillData.soulPreventionDuration = level.soulPreventionDuration
	end
	if level.PvPDamageMultiplier then
		skillModList:NewMod("PvpDamageMultiplier", "MORE", level.PvPDamageMultiplier, activeEffect.grantedEffect.modSource)
	end

	-- Add extra modifiers from other sources
	activeSkill.extraSkillModList = { }
	for _, value in ipairs(skillModList:List(activeSkill.skillCfg, "ExtraSkillMod")) do
		skillModList:AddMod(value.mod)
		t_insert(activeSkill.extraSkillModList, value.mod)
	end

	applyExtraEmpowerMods(activeSkill)

	-- Add active mine multiplier
	if skillFlags.mine then
		activeSkill.activeMineCount = (env.mode == "CALCS" and activeEffect.srcInstance.skillMineCountCalcs) or (env.mode ~= "CALCS" and activeEffect.srcInstance.skillMineCount)
		if activeSkill.activeMineCount and activeSkill.activeMineCount > 0 then
			skillModList:NewMod("Multiplier:ActiveMineCount", "BASE", activeSkill.activeMineCount, "Base")
			env.enemy.modDB.multipliers["ActiveMineCount"] = m_max(activeSkill.activeMineCount or 0, env.enemy.modDB.multipliers["ActiveMineCount"] or 0)
		end
	elseif activeEffect.srcInstance and not (activeEffect.gemData and #activeEffect.gemData.additionalGrantedEffects >= 1) then
		activeEffect.srcInstance.skillMineCountCalcs = nil
		activeEffect.srcInstance.skillMineCount = nil
	end

	-- Determine if it possible to have a stage on this skill based upon skill parts.
	local noPotentialStage = true
	if activeEffect.grantedEffect.parts then
		for _, part in ipairs(activeEffect.grantedEffect.parts) do
			if part.stages then
				noPotentialStage = false
				break
			end
		end
	end

	if skillModList:Sum("BASE", activeSkill.skillCfg, "Multiplier:"..activeGrantedEffect.name:gsub("%s+", "").."MaxStages") > 0 then
		skillFlags.multiStage = true
		activeSkill.activeStageCount = m_max((env.mode == "CALCS" and activeEffect.srcInstance.skillStageCountCalcs) or (env.mode ~= "CALCS" and activeEffect.srcInstance.skillStageCount) or 1, 1 + skillModList:Sum("BASE", activeSkill.skillCfg, "Multiplier:"..activeGrantedEffect.name:gsub("%s+", "").."MinimumStage"))
		local limit = skillModList:Sum("BASE", activeSkill.skillCfg, "Multiplier:"..activeGrantedEffect.name:gsub("%s+", "").."MaxStages")
		if limit > 0 then
			if activeSkill.activeStageCount and activeSkill.activeStageCount > 0 then
				skillModList:NewMod("Multiplier:"..activeGrantedEffect.name:gsub("%s+", "").."Stage", "BASE", m_min(limit, activeSkill.activeStageCount), "Base")
				activeSkill.activeStageCount = (activeSkill.activeStageCount or 0) - 1
				skillModList:NewMod("Multiplier:"..activeGrantedEffect.name:gsub("%s+", "").."StageAfterFirst", "BASE", m_min(limit - 1, activeSkill.activeStageCount), "Base")
			end
		end
	elseif noPotentialStage and activeEffect.srcInstance and not (activeEffect.gemData and #activeEffect.gemData.additionalGrantedEffects >= 1) then
		activeEffect.srcInstance.skillStageCountCalcs = nil
		activeEffect.srcInstance.skillStageCount = nil
	end

	-- Hollow Palm Technique added phys for skills that would use Quarterstaff
	if activeSkill.actor.modDB.conditions.HollowPalm and not (skillModList:Flag(nil, "UseFacebreakerItemDamage") and activeEffect.grantedEffect.weaponTypes and activeEffect.grantedEffect.weaponTypes["One Hand Mace"]) and ((activeEffect.grantedEffect.weaponTypes and activeEffect.grantedEffect.weaponTypes.Staff) or skillModList:Flag(activeSkill.skillCfg, "UseHollowPalmDamage")) then
		local gemLevel = activeEffect.level
		local physMin = data.hollowPalmAddedPhys[gemLevel and gemLevel or 1][1]
		local physMax = data.hollowPalmAddedPhys[gemLevel and gemLevel or 1][2]
		skillModList:NewMod("PhysicalMin", "BASE", physMin, "Hollow Palm Technique", ModFlag.Attack, nil, { type = "Condition", var = "HollowPalm" })
		skillModList:NewMod("PhysicalMax", "BASE", physMax, "Hollow Palm Technique", ModFlag.Attack, nil, { type = "Condition", var = "HollowPalm" })
	end

	-- Extract skill data
	for _, value in ipairs(env.modDB:List(activeSkill.skillCfg, "SkillData")) do
		activeSkill.skillData[value.key] = value.value
	end
	for _, value in ipairs(skillModList:List(activeSkill.skillCfg, "SkillData")) do
		activeSkill.skillData[value.key] = value.value
	end

	-- Create minion
	local minionList, monsterDamage
	if activeGrantedEffect.minionList and activeGrantedEffect.name:match("^Spectre") then
			minionList = copyTable(env.build.spectreList)
			monsterDamage = true
	elseif activeGrantedEffect.minionList and activeGrantedEffect.name:match("^Companion") then
			minionList = copyTable(env.build.beastList)
			monsterDamage = true
	elseif activeGrantedEffect.minionList and activeGrantedEffect.minionList[1] then
			minionList = copyTable(activeGrantedEffect.minionList)
	else
		minionList = { }
	end
	for _, skillEffect in ipairs(activeSkill.effectList) do
		if skillEffect.grantedEffect.support and skillEffect.grantedEffect.addMinionList then
			for _, minionType in ipairs(skillEffect.grantedEffect.addMinionList) do
				t_insert(minionList, minionType)
			end
		end
	end
	activeSkill.minionList = minionList
	if minionList[1] and not activeSkill.actor.minionData then
		local minionType
		if env.mode == "CALCS" and activeSkill == env.player.mainSkill then
			local index = isValueInArray(minionList, activeEffect.srcInstance.skillMinionCalcs) or 1
			minionType = minionList[index]
			activeEffect.srcInstance.skillMinionCalcs = minionType
		else
			local index = isValueInArray(minionList, activeEffect.srcInstance.skillMinion) or 1
			minionType = minionList[index]
			activeEffect.srcInstance.skillMinion = minionType
		end
		if activeGrantedEffect.id == "SummonBeastPlayer" and env.data.minions[minionType] and env.data.minions[minionType].extraFlags and env.data.minions[minionType].extraFlags.uniqueBoss then
			activeSkill.uniqueBeast = true
			-- The Natural Order: only Tamed unique beasts up to the limit can be summoned; any others are
			-- disabled and reserve no Spirit
			env.uniqueBeastOrder = env.uniqueBeastOrder or { count = 0 }
			if not env.uniqueBeastOrder[activeEffect.srcInstance] then
				env.uniqueBeastOrder.count = env.uniqueBeastOrder.count + 1
				env.uniqueBeastOrder[activeEffect.srcInstance] = env.uniqueBeastOrder.count
			end
			if not env.modDB:Flag(nil, "CanTameUnique") or env.uniqueBeastOrder[activeEffect.srcInstance] > env.modDB:Sum("BASE", nil, "UniqueBeastLimit") then
				skillFlags.disable = true
				activeSkill.disableReason = "Can't summon more unique beasts"
				activeSkill.uniqueBeastBlocked = true
				env.itemWarnings.uniqueBeast = true
				minionType = nil
			end
		end
		if minionType then
			local minion = { }
			activeSkill.minion = minion
			skillFlags.haveMinion = true
			minion.type = minionType
			minion.minionData = env.data.minions[minionType]
			minion.hostile = minion.minionData and minion.minionData.hostile or false
			if minion.hostile then
				minion.parent = env.enemy
				minion.enemy = env.player
			else
				minion.parent = env.player
				minion.enemy = env.enemy
			end
			minion.level = activeSkill.skillData.minionLevelIsEnemyLevel and env.enemyLevel or
								activeSkill.skillData.minionLevelIsTriggeredSkillLevel and activeEffect.srcInstance.supportEffect and activeEffect.srcInstance.supportEffect.activeSkillLevel and data.minionLevelTable[activeEffect.srcInstance.supportEffect.activeSkillLevel] or
								activeSkill.skillData.minionLevelIsPlayerLevel and (m_min(env.build and env.build.characterLevel or activeSkill.skillData.minionLevel or activeEffect.grantedEffectLevel.levelRequirement, activeSkill.skillData.minionLevelIsPlayerLevel)) or
								activeSkill.skillData.minionLevel or data.minionLevelTable[activeSkill.activeEffect.level] or 1
			-- fix minion level between 1 and 100
			minion.level = m_min(m_max(minion.level,1),100)
			minion.itemList = { }
			minion.uses = activeGrantedEffect.minionUses
			minion.lifeTable = env.data.monsterAllyLifeTable
			if minion.minionData.hostile then
				minion.lifeTable = env.data.monsterLifeTable
			else
				minion.lifeTable = env.data.monsterAllyLifeTable
			end
			local attackTime = minion.minionData.attackTime
			local damageTable = (monsterDamage or minion.minionData.hostile) and env.data.monsterDamageTable or env.data.monsterAllyDamageTable
			minion.hiddenDamageFixup = monsterDamage and (round(env.data.monsterAllyDamageTable[minion.level] / damageTable[minion.level] * data.misc.SpectreBeastDamageFixup, 2) - 1) or 0
			local damage = floor(damageTable[minion.level]) * minion.minionData.damage
			if not minion.minionData.baseDamageIgnoresAttackSpeed then -- minions with this flag do not factor attack time into their base damage
				 damage = damage * attackTime
			end
			if activeGrantedEffect.minionHasItemSet then
				if env.mode == "CALCS" and activeSkill == env.player.mainSkill then
					if not env.build.itemsTab.itemSets[activeEffect.srcInstance.skillMinionItemSetCalcs] then
						activeEffect.srcInstance.skillMinionItemSetCalcs = env.build.itemsTab.itemSetOrderList[1]
					end
					minion.itemSet = env.build.itemsTab.itemSets[activeEffect.srcInstance.skillMinionItemSetCalcs]
				else
					if not env.build.itemsTab.itemSets[activeEffect.srcInstance.skillMinionItemSet] then
						activeEffect.srcInstance.skillMinionItemSet = env.build.itemsTab.itemSetOrderList[1]
					end
					minion.itemSet = env.build.itemsTab.itemSets[activeEffect.srcInstance.skillMinionItemSet]
				end
			elseif activeEffect.srcInstance and not (activeEffect.gemData and #activeEffect.gemData.additionalGrantedEffects >= 1) then
				activeEffect.srcInstance.skillMinionItemSetCalcs = nil
				activeEffect.srcInstance.skillMinionItemSet = nil
			end
			if activeSkill.skillData.minionUseBowAndQuiver and env.player.weaponData1.type == "Bow" then
				minion.weaponData1 = env.player.weaponData1
			elseif env.theIronMass and minionType == "RaisedSkeleton" then
				minion.weaponData1 = env.player.weaponData1
			else
				minion.weaponData1 = {
					type = minion.minionData.weaponType1 or "None",
					AttackRate = 1 / attackTime,
					CritChance = minion.minionData.critChance,
					PhysicalMin = floor(damage * (1 - minion.minionData.damageSpread)),
					PhysicalMax = floor(damage * (1 + minion.minionData.damageSpread)),
					range = minion.minionData.attackRange,
				}
			end
			minion.weaponData2 = { }
			if minion.uses then
				if minion.uses["Weapon 1"] then
					if minion.itemSet then
						local item = env.build.itemsTab.items[minion.itemSet[weaponSetSlotName("Weapon 1", minion.itemSet.weaponSet)].selItemId]
						if item and item.weaponData then
							minion.weaponData1 = item.weaponData[1]
						end
					else
						minion.weaponData1 = env.player.weaponData1
					end
				end
				if minion.uses["Weapon 2"] then
					if minion.itemSet then
						local item = env.build.itemsTab.items[minion.itemSet[weaponSetSlotName("Weapon 2", minion.itemSet.weaponSet)].selItemId]
						if item and item.weaponData then
							minion.weaponData2 = item.weaponData[2]
						end
					else
						minion.weaponData2 = env.player.weaponData2
					end
				end
			end
		end
	elseif activeEffect.srcInstance and not (activeEffect.gemData and #activeEffect.gemData.additionalGrantedEffects >= 1) then
		activeEffect.srcInstance.skillMinionCalcs = nil
		activeEffect.srcInstance.skillMinion = nil
		activeEffect.srcInstance.skillMinionItemSetCalcs = nil
		activeEffect.srcInstance.skillMinionItemSet = nil
		activeEffect.srcInstance.skillMinionSkill = nil
		activeEffect.srcInstance.skillMinionSkillCalcs = nil
	end

	-- Separate global effect modifiers (mods that can affect defensive stats or other skills)
	local i = 1
	while skillModList[i] do
		local effectType, effectName, effectTag
		for _, tag in ipairs(skillModList[i]) do
			if tag.type == "GlobalEffect" then
				effectType = tag.effectType
				effectName = tag.effectName or activeGrantedEffect.name
				if activeSkill.minion and activeSkill.minion.minionData then
					if effectName:find("{0}", 1, true) then
						effectName = effectName:gsub("{0}", activeSkill.minion.minionData.name)
					elseif activeGrantedEffect.minionList and effectName:match("^Companion") then
						effectName = "Companion: "..activeSkill.minion.minionData.name
					elseif activeGrantedEffect.minionList and effectName:match("^Spectre") then
						effectName = "Spectre: "..activeSkill.minion.minionData.name
					end
				end
				effectTag = tag
				break
			end
		end
		if effectTag and effectTag.modCond and not skillModList:GetCondition(effectTag.modCond, activeSkill.skillCfg) then
			t_remove(skillModList, i)
		elseif effectType then
			local buff
			for _, skillBuff in ipairs(activeSkill.buffList) do
				if skillBuff.type == effectType and skillBuff.name == effectName then
					buff = skillBuff
					break
				end
			end
			if not buff then
				buff = {
					type = effectType,
					name = effectName,
					allowTotemBuff = effectTag.allowTotemBuff,
					cond = effectTag.effectCond,
					enemyCond = effectTag.effectEnemyCond,
					stackVar = effectTag.effectStackVar,
					stackLimit = effectTag.effectStackLimit,
					stackLimitVar = effectTag.effectStackLimitVar,
					applyNotPlayer = effectTag.applyNotPlayer,
					applyMinions = effectTag.applyMinions,
					remnantsAffectAllies = effectTag.remnant and skillModList:Flag(activeSkill.skillCfg, "RemnantsAffectAllies"),
					modList = { },
				}
				if skillModList[i].source == activeGrantedEffect.modSource then
					-- Inherit buff configuration from the active skill
					buff.activeSkillBuff = true
					buff.applyNotPlayer = buff.applyNotPlayer or activeSkill.skillData.buffNotPlayer
					buff.applyMinions = buff.applyMinions or activeSkill.skillData.buffMinions
					buff.applyAllies = activeSkill.skillData.buffAllies
					buff.allowTotemBuff = activeSkill.skillData.allowTotemBuff
				end
				t_insert(activeSkill.buffList, buff)
			end
			local match = false
			local modList = buff.modList
			for d = 1, #modList do
				local destMod = modList[d]
				if modLib.compareModParams(skillModList[i], destMod) and (destMod.type == "BASE" or destMod.type == "INC") then
					destMod = copyTable(destMod)
					destMod.value = destMod.value + skillModList[i].value
					modList[d] = destMod
					match = true
					break
				end
			end
			if not match then
				t_insert(modList, skillModList[i])
			end
			t_remove(skillModList, i)
		else
			i = i + 1
		end
	end

	if activeSkill.buffList[1] then
		-- Add to auxiliary skill list
		t_insert(env.auxSkillList, activeSkill)
	end
end

-- Initialise the active skill's minion skills
function calcs.createMinionSkills(env, activeSkill)
	local activeEffect = activeSkill.activeEffect
	local minion = activeSkill.minion
	local minionData = minion.minionData

	minion.activeSkillList = { }

	-- Spell-casting minion gems (Demon Magus): the minion casts the Spells socketed with the gem,
	-- at their own gem level, quality and supports, using the minion's modifiers instead of the player's.
	local srcInstance = activeEffect.srcInstance
	local minionStatSetLookup = srcInstance.skillMinionSkillStatSetIndexLookup and srcInstance.skillMinionSkillStatSetIndexLookup[activeEffect.grantedEffect.id]
	local minionStatSetLookupCalcs = srcInstance.skillMinionSkillStatSetIndexLookupCalcs and srcInstance.skillMinionSkillStatSetIndexLookupCalcs[activeEffect.grantedEffect.id]
	if activeSkill.skillData.minionCastsSocketedSpells and activeSkill.socketGroup then
		local distinctSkills, distinctCount = { }, 0
		for _, sourceSkill in ipairs(env.player.activeSkillList) do
			if sourceSkill ~= activeSkill and sourceSkill.socketGroup == activeSkill.socketGroup
				and calcs.isCastBySocketedMinion(sourceSkill) then
				local sourceEffect = sourceSkill.activeEffect
				local spellEffect = {
					grantedEffect = sourceEffect.grantedEffect,
					level = sourceEffect.level,
					quality = sourceEffect.quality,
					qualityId = sourceEffect.qualityId,
					gemData = sourceEffect.gemData,
				}
				-- The stat set picked for this minion skill on the Magus wins; otherwise keep the one picked on the Spell itself
				local minionSkillIndex = #minion.activeSkillList + 1
				if env.mode == "CALCS" then
					local index = minionStatSetLookupCalcs and minionStatSetLookupCalcs[minionSkillIndex] and calcs.resolveStatSetIndex(spellEffect.grantedEffect, minionStatSetLookupCalcs, minionSkillIndex)
					spellEffect.statSetCalcs = { index = index or sourceEffect.statSetCalcs and sourceEffect.statSetCalcs.index or 1 }
				else
					local index = minionStatSetLookup and minionStatSetLookup[minionSkillIndex] and calcs.resolveStatSetIndex(spellEffect.grantedEffect, minionStatSetLookup, minionSkillIndex)
					spellEffect.statSet = { index = index or sourceEffect.statSet and sourceEffect.statSet.index or 1 }
				end
				-- Created without a summon skill so its supports are matched against the Spell's own skill types
				-- (a minion skill is otherwise matched against the summoning skill's types), then linked to the Magus.
				local minionSkill = calcs.createActiveSkill(spellEffect, sourceSkill.supportList, env, minion, nil, nil)
				minionSkill.summonSkill = activeSkill
				calcs.buildActiveSkillModList(env, minionSkill)
				-- The Magus casts every socketed Spell in rotation, so its curses and buffs are live by default
				-- (other minions' curse/buff skills need a config toggle to set this).
				if minionSkill.skillData.enable == nil then
					minionSkill.skillData.enable = true
				end
				local skillFlags = env.mode == "CALCS" and minionSkill.activeEffect.statSetCalcs.skillFlags or minionSkill.activeEffect.statSet.skillFlags
				skillFlags.minion = true
				skillFlags.minionSkill = true
				skillFlags.haveMinion = true
				t_insert(minion.activeSkillList, minionSkill)
				if not distinctSkills[sourceEffect.grantedEffect.id] then
					distinctSkills[sourceEffect.grantedEffect.id] = true
					distinctCount = distinctCount + 1
				end
			end
		end
		-- "Minion deals X% more Damage per different socketed Skill"
		minion.modDB.multipliers["SkillSocketedIntoMinionGem"] = distinctCount
		if minion.activeSkillList[1] then
			local skillIndex
			if env.mode == "CALCS" then
				skillIndex = m_max(m_min(activeEffect.srcInstance.skillMinionSkillCalcs or 1, #minion.activeSkillList), 1)
				activeEffect.srcInstance.skillMinionSkillCalcs = skillIndex
			else
				skillIndex = m_max(m_min(activeEffect.srcInstance.skillMinionSkill or 1, #minion.activeSkillList), 1)
				if env.mode == "MAIN" then
					activeEffect.srcInstance.skillMinionSkill = skillIndex
				end
			end
			minion.mainSkill = minion.activeSkillList[skillIndex]
			return
		end
		-- No Spells socketed: fall through to the generic placeholder skill so the minion still exists
	end

	local skillIdList = { }
	local commands = require("Modules.Ascendancy").commands
	for _, skillId in ipairs(minionData.skillList) do
		if env.data.skills[skillId] then
			t_insert(skillIdList, skillId)
		end
	end
	for _, skill in ipairs(activeSkill.skillModList:List(activeSkill.skillCfg, "ExtraMinionSkill")) do
		if not skill.minionList or isValueInArray(skill.minionList, minion.type) then
			t_insert(skillIdList, skill.skillId)
		end
	end
	if #skillIdList == 0 then
		-- Not ideal, but let's avoid horrible crashes if a spectre has no skills for some reason
		t_insert(skillIdList, "MeleeAtAnimationSpeed")
	end
	for skillIndex, skillId in ipairs(skillIdList) do
		local activeEffect = {
			grantedEffect = env.data.skills[skillId],
			level = 1,
			quality = 0,
		}
		if env.mode == "CALCS" then
			activeEffect.statSetCalcs = { index = calcs.resolveStatSetIndex(activeEffect.grantedEffect, minionStatSetLookupCalcs, skillIndex) }
		else
			activeEffect.statSet = { index = calcs.resolveStatSetIndex(activeEffect.grantedEffect, minionStatSetLookup, skillIndex) }
		end
		if #activeEffect.grantedEffect.levels > 1 then
			for level, levelData in ipairs(activeEffect.grantedEffect.levels) do
				if levelData.levelRequirement > minion.level then
					break
				else
					activeEffect.level = level
				end
			end
		end
		local minionSkill = calcs.createActiveSkill(activeEffect, activeSkill.supportList, env, minion, nil, activeSkill)
		calcs.buildActiveSkillModList(env, minionSkill)
		local skillFlags
		if env.mode == "CALCS" then
			skillFlags = minionSkill.activeEffect.statSetCalcs.skillFlags
		else
			skillFlags = minionSkill.activeEffect.statSet.skillFlags
		end
		skillFlags.minion = true
		skillFlags.minionSkill = true
		skillFlags.haveMinion = true
		-- Djinn commands granted by Ascendancy passives keep their place in the list, so saved minion skill
		-- choices keep their index, but can't be used until a passive grants them
		if commands[skillId] and not env.modDB:Flag(nil, "Command:"..skillId) then
			skillFlags.disable = true
			minionSkill.disableReason = "Requires an Ascendancy passive that grants "..commands[skillId]
		end
		minionSkill.skillData.damageEffectiveness = 1 + (activeSkill.skillData.minionDamageEffectiveness or 0) / 100
		t_insert(minion.activeSkillList, minionSkill)
	end
	local skillIndex
	if env.mode == "CALCS" then
		skillIndex = m_max(m_min(activeEffect.srcInstance.skillMinionSkillCalcs or 1, #minion.activeSkillList), 1)
		activeEffect.srcInstance.skillMinionSkillCalcs = skillIndex
	else
		skillIndex = m_max(m_min(activeEffect.srcInstance.skillMinionSkill or 1, #minion.activeSkillList), 1)
		if env.mode == "MAIN" then
			activeEffect.srcInstance.skillMinionSkill = skillIndex
		end
	end
	minion.mainSkill = minion.activeSkillList[skillIndex]
end
