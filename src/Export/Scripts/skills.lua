local skillTypeMap = { }
for row in dat("ActiveSkillType"):Rows() do
	table.insert(skillTypeMap, row.Id)
end


-- This is here to fix name collisions like in the case of Barrage
local fullNameGems = {
	["Metadata/Items/Gems/SupportGemBarrage"] = true,
}

local function mapAST(ast)
	return "SkillType."..(skillTypeMap[ast._rowIndex] or ("Unknown"..ast._rowIndex))
end

local function cleanAndSplit(str) -- Same as in Flavour Text exporter.
	-- Normalize newlines
	str = str:gsub("\r\n", "\n")

	local lines = {}
	for line in str:gmatch("[^\n]+") do
		line = line:match("^%s*(.-)%s*$") -- trim each line
		if line ~= "" then
			-- Escape quotes
			line = line:gsub('"', '\\"')
			table.insert(lines, line)
		end
	end

	return lines
end

local weaponClassMap = {
	["Claw"] = "Claw",
	["Dagger"] = "Dagger",
	["One Hand Sword"] = "One Hand Sword",
	["Thrusting One Hand Sword"] = "Thrusting One Hand Sword",
	["One Hand Axe"] = "One Hand Axe",
	["One Hand Mace"] = "One Hand Mace",
	["Bow"] = "Bow",
	["Crossbow"] = "Crossbow",
	["Fishing Rod"] = "Fishing Rod",
	["Warstaff"] = "Quarterstaff",
	["Staff"] = "Staff",
	["Two Hand Sword"] = "Two Hand Sword",
	["Two Hand Axe"] = "Two Hand Axe",
	["Two Hand Mace"] = "Two Hand Mace",
	["Unarmed"] = "None",
	["Flail"] = "Flail",
	["Spear"] = "Spear",
	["Talisman"] = "Talisman",
	["Targe"] = "Targe",
	["Tower Shield"] = "Tower Shield",
	["Crest Shield"] = "Crest Shield",
	["Buckler"] = "Buckler",
}

local gems = { }
local trueGemNames = { }
local exportedSkills = { }
local currentTemplate

-- Granted effects of gems that never drop (Tier 0), keyed by what grants the gem: item mods and bases, or passives.
local grantSources = { item = { }, tree = { } }
do
	local function addGem(kind, gem, source)
		if not gem or gem.Tier ~= 0 then
			return
		end
		for _, gemEffect in ipairs(gem.GemEffects) do
			grantSources[kind][gemEffect.GrantedEffect.Id] = grantSources[kind][gemEffect.GrantedEffect.Id] or source
			for _, additional in ipairs(gemEffect.AdditionalGrantedEffects) do
				grantSources[kind][additional.Id] = grantSources[kind][additional.Id] or source
			end
		end
	end
	for row in dat("ModGrantedSkills"):Rows() do
		addGem("item", row.SkillGem, row.Mod.Id)
	end
	for row in dat("CharacterSkillDisplayMods"):Rows() do
		addGem("item", row.SkillGem, row.Mod.Id)
	end
	for row in dat("ItemInherentSkills"):Rows() do
		for _, gem in ipairs(row.Skill) do
			addGem("item", gem, row.BaseItemType.Id)
		end
	end
	for row in dat("PassiveSkills"):Rows() do
		addGem("tree", row.GrantedSkill, row.Id)
	end
end

local directiveTable = { }

local whiteListStat = {
	["is_area_damage"] = true,
}
local loadedStatDescriptionLua = { }
function checkModInStatDescription(statDescription, line)
	if whiteListStat[line] then
		return true
	end

	local searchIn = statDescription:gsub(".csd","")
	local stat

	repeat
		if loadedStatDescriptionLua[searchIn] then
			stat = loadedStatDescriptionLua[searchIn]
		else
			local errMsg, newStat
			errMsg, newStat = PLoadModule("../Data/StatDescriptions/"..searchIn..".lua")
			if errMsg then
				errMsg, newStat = PLoadModule("../Data/StatDescriptions/Specific_Skill_Stat_Descriptions/"..searchIn..".lua")

				if errMsg then
					ConPrintf("Error loading stat description: %s", errMsg)
					return false
				end
			end

			loadedStatDescriptionLua[searchIn] = newStat
			stat = newStat
		end

		if stat and stat[line] then
			return true
		end

		if stat and stat.parent then
			searchIn = stat.parent
		else
			searchIn = ""
		end
	until searchIn == ""

	return false
end

-- #noGem
-- Disables the gem component of the next skill
directiveTable.noGem = function(state, args, out)
	state.noGem = true
end

-- #hideFromSideBar
-- Loads the skill but prevents it from being offered as an active skill choice.
directiveTable.hideFromSideBar = function(state, args, out)
	out:write('\thideFromSideBar = true,\n')
end

-- #addSkillTypes <flag>[ <flag>[...]]
-- skill types to be added to the skillTypes flags for this active skill
directiveTable.addSkillTypes = function(state, args, out)
	state.addSkillTypes = {}
	for flag in args:gmatch("%a+") do
		table.insert(state.addSkillTypes, flag)
	end
end

-- #skill <GrantedEffectId> [<Display name>]
-- Initialises the skill data and emits the skill header
directiveTable.skill = function(state, args, out)
	local grantedId, displayName = args:match("(%w+) (.+)")
	if not grantedId then
		grantedId = args
		displayName = args
	end
	state.infoGrantedId = grantedId
	state.indent = 1
	local granted = dat("GrantedEffects"):GetRow("Id", grantedId)
	if not granted then
		error(("Skills/%s.txt: #skill %s is not in GrantedEffects. It was probably renamed or removed in the game data"):format(currentTemplate, grantedId), 0)
	end
	exportedSkills[grantedId] = true
	out:write('skills["', grantedId, '"] = {\n')
	local gemEffect = dat("GemEffects"):GetRow("GrantedEffect", granted)
	local secondaryEffect
	if not gemEffect then
		gemEffect = dat("GemEffects"):GetRow("AdditionalGrantedEffects", granted)
		if gemEffect then
			secondaryEffect = true
		end
	end
	local skillGem
	local gemColor
	if gemEffect then
		for gem in dat("SkillGems"):Rows() do
			for _, variant in ipairs(gem.GemEffects) do
				if gem.Str >= 50 then
					gemColor = 1
				elseif gem.Int >= 50 then
					gemColor = 3
				elseif gem.Dex >= 50 then
					gemColor = 2
				else
					gemColor = 4
				end
				if gemEffect.Id == variant.Id then
					skillGem = gem
					local trueGemNameObj = dat("GemEffects"):GetRow("Id", gemEffect.Id)
					if trueGemNameObj.Name ~= "" then
						trueGemNames[gemEffect.Id] = trueGemNameObj.Name
					end
					break
				end
			end
			if skillGem then break end
		end
	end
	local skill = { }
	local gemLevels = #dat("GrantedEffectsPerLevel"):GetRowList("GrantedEffect", granted)
	state.skill = skill
	state.granted = granted
	if skillGem and not state.noGem then
		gems[gemEffect.Id] = true
		if granted.IsSupport then
			skill.displayName = fullNameGems[skillGem.BaseItemType.Id] and skillGem.BaseItemType.Name or skillGem.BaseItemType.Name:gsub(" Support", "")
			skill.displayName = sanitiseText(skill.displayName)
			out:write('\tname = "', skill.displayName, '",\n')
			if #gemEffect.Description > 0 then
				out:write('\tdescription = "', gemEffect.Description:gsub('"', '\\"'):gsub('\r', ''):gsub('\n', '\\n'), '",\n')
			end
			gemLevels = 1
		else
			skill.displayName = secondaryEffect and granted.ActiveSkill.DisplayName or trueGemNames[gemEffect.Id] or granted.ActiveSkill.DisplayName
			out:write('\tname = "', sanitiseText(skill.displayName), '",\n')
			-- Hybrid gems (e.g. Vaal gems) use the display name of the active skill e.g. Vaal Summon Skeletons of Sorcery
			out:write('\tbaseTypeName = "', granted.ActiveSkill.DisplayName, '",\n')
		end
	else
		if displayName == args and not granted.IsSupport then
			displayName = gemEffect and trueGemNames[gemEffect.Id] or granted.ActiveSkill.DisplayName
		end
		-- GGG only uses the Matching keyword on a single gem's labels (at least in 1.0.1). The rest use <<>> icon tags,
		-- which sanitiseText removes. Data.lua reads the support context from the (A) or (S) in the name
		skill.displayName = sanitiseText(displayName:gsub("<<support_context_attack>>", "[Matching|A]"):gsub("<<support_context_spell>>", "[Matching|S]"))
		out:write('\tname = "', escapeGGGString(skill.displayName), '",\n')
		out:write('\thidden = true,\n')
	end
	if granted.ActiveSkill and granted.ActiveSkill.Icon then
		out:write('\ticon = "', granted.ActiveSkill.Icon, '",\n')
	end
	if state.fromSpec then
		out:write('\tfrom' .. state.fromSpec:gsub("^%l", string.upper) .. ' = true,\n')
	else
		-- Skills granted by both items and passives need an explicit #from.
		local item, tree = grantSources.item[grantedId], grantSources.tree[grantedId]
		if item and not tree then
			out:write('\tfromItem = true, -- granted by ', item, '\n')
		elseif tree and not item then
			out:write('\tfromTree = true, -- granted by ', tree, '\n')
		end
	end
	if state.minionList then
		out:write('\tminionList = {\n')
		for _, minion in ipairs(state.minionList) do
			out:write('\t\t"', minion, '",\n')
		end
		out:write('\t},\n')
	end
	state.noGem = false
	skill.baseStatRow = { }
	skill.baseGrantedEffectStatSet = { }
	skill.levels = { }
	skill.sets = { }
	skill.setIndex = 1
	skill.addSkillTypes = state.addSkillTypes
	state.addSkillTypes = nil
	if skillGem and not state.noGem then
		out:write('\tcolor = ', gemColor, ',\n')
	end
	local nextGemLevelReqValue = 0
	local perLevel = dat("GrantedEffectsPerLevel"):GetRowList("GrantedEffect", granted)
	local statsPerLevel = dat("GrantedEffectStatSetsPerLevel"):GetRowList("GrantedEffect", granted)
	-- Use primary stat set rows if both stat sets contain the same number of levels
	local primaryStatsPerLevel = dat("GrantedEffectStatSetsPerLevel"):GetRowList("GrantedEffectStatSets", dat("GrantedEffectStatSets"):GetRow("Id", granted.Id))
	if primaryStatsPerLevel and #primaryStatsPerLevel >= gemLevels then
		statsPerLevel = primaryStatsPerLevel
	end
	local gemLevelProgression = nil
	if skillGem and not state.noGem then
		gemLevelProgression = dat("ItemExperiencePerLevel"):GetRowList("ItemExperienceType", skillGem.GemLevelProgression)
	end
	for indx = 1, gemLevels do
		local levelRow = perLevel[indx]
		local statRow = statsPerLevel[indx]
		skill.baseStatRow[indx] = statRow
		local level = { extra = { }, cost = { } }
		level.level = levelRow.Level
		level.extra.levelRequirement = math.max(gemLevelProgression and gemLevelProgression[indx] and gemLevelProgression[indx].PlayerLevel or 0, nextGemLevelReqValue)
		nextGemLevelReqValue = level.extra.levelRequirement
		for i, cost in ipairs(granted.CostType) do
			level.cost[cost["Resource"]] = levelRow.CostAmounts[i]
		end
		if levelRow.SpiritReservation ~= 0 then
			level.extra.spiritReservationFlat = levelRow.SpiritReservation
		end
		if levelRow.ReservationMultiplier ~= 100 then
			level.extra.reservationMultiplier = levelRow.ReservationMultiplier - 100
		end
		--if levelRow.ManaReservationFlat ~= 0 then
		--	level.extra.manaReservationFlat = levelRow.ManaReservationFlat
		--end
		--if levelRow.ManaReservationPercent ~= 0 then
		--	level.extra.manaReservationPercent = levelRow.ManaReservationPercent / 100
		--end
		--if levelRow.LifeReservationFlat ~= 0 then
		--	level.extra.lifeReservationFlat = levelRow.LifeReservationFlat
		--end
		--if levelRow.LifeReservationPercent ~= 0 then
		--	level.extra.lifeReservationPercent = levelRow.LifeReservationPercent / 100
		--end
		if levelRow.CostMultiplier ~= 100 then
			level.extra.manaMultiplier = levelRow.CostMultiplier - 100
		end
		if levelRow.AttackSpeedMultiplier and levelRow.AttackSpeedMultiplier ~= 0 then
			level.extra.attackSpeedMultiplier = levelRow.AttackSpeedMultiplier
		end
		if levelRow.AttackTime ~= 0 then
			level.extra.attackTime = levelRow.AttackTime
		end
		if levelRow.AdditionalAttackTime and levelRow.AdditionalAttackTime ~= 0 then
			level.extra.additionalAttackTime = levelRow.AdditionalAttackTime / 1000
		end
		if levelRow.Cooldown and levelRow.Cooldown ~= 0 then
			level.extra.cooldown = levelRow.Cooldown / 1000
		end
		if levelRow.PvPDamageMultiplier ~= 0 then
			level.extra.PvPDamageMultiplier = levelRow.PvPDamageMultiplier
		end
		if levelRow.StoredUses ~= 0 then
			level.extra.storedUses = levelRow.StoredUses
		end
		if statRow and statRow.AttackCritChance ~= 0 then
			level.extra.critChance = statRow.AttackCritChance / 100
		end
		if statRow and statRow.OffhandCritChance ~= 0 then
			level.extra.critChance = statRow.OffhandCritChance / 100
		end
		if statRow and statRow.BaseMultiplier and statRow.BaseMultiplier ~= 0 then
			level.extra.baseMultiplier = statRow.BaseMultiplier / 10000 + 1
		end
		if levelRow.VaalSouls ~= 0 then
			level.cost.Soul = levelRow.VaalSouls
		end
		if levelRow.VaalStoredUses ~= 0 then
			level.extra.vaalStoredUses = levelRow.VaalStoredUses
		end
		if levelRow.SoulGainPreventionDuration ~= 0 then
			level.extra.soulPreventionDuration = levelRow.SoulGainPreventionDuration / 1000
		end
		-- stat based level info
		--if statRow.DamageEffectiveness ~= 0 then
		--	level.extra.damageEffectiveness = statRow.DamageEffectiveness / 10000 + 1
		--end
		table.insert(skill.levels, level)
	end
	if not (skillGem and granted.IsSupport) then
		skill.qualityStats = { }
		skill.altQualityStats = { }
		local qualityStats = dat("GrantedEffectQualityStats"):GetRow("GrantedEffect", granted)
		if qualityStats and qualityStats.GrantedStats then
			for i, stat in ipairs(qualityStats.GrantedStats) do
				table.insert(skill.qualityStats, { stat.Id, qualityStats.StatValues[i] / 1000, qualityStats.StatSetIndex })
				--ConPrintf("[%d] %s %s", i, granted.ActiveSkill.DisplayName, stat.Id)
			end
			for i, stat in ipairs(qualityStats.AltStats) do
				table.insert(skill.altQualityStats, { stat.Id, qualityStats.AltStatValues[i] / 1000, qualityStats.AltStatSetIndex })
				--ConPrintf("[%d] %s %s", i, granted.ActiveSkill.DisplayName, stat.Id)
			end
		end
	end
	if granted.IsSupport then
		skill.isSupport = true
		out:write('\tsupport = true,\n')
		out:write('\trequireSkillTypes = { ')
		for _, type in ipairs(granted.SupportTypes) do
			out:write(mapAST(type), ', ')
		end
		out:write('},\n')
		out:write('\taddSkillTypes = { ')
		skill.isTrigger = false
		for _, type in ipairs(granted.AddTypes) do
			local typeString = mapAST(type)
			if typeString == "SkillType.Triggered" then
				skill.isTrigger = true
			end
			out:write(typeString, ', ')
		end
		out:write('},\n')
		out:write('\texcludeSkillTypes = { ')
		for _, type in ipairs(granted.ExcludeTypes) do
			out:write(mapAST(type), ', ')
		end
		out:write('},\n')
		if skillGem then
			local gemFamily = { }
			local supportGem = dat("SupportGems"):GetRow("SkillGem", dat("SkillGems"):GetRow("BaseItemType", dat("BaseItemTypes"):GetRow("Id", skillGem.BaseItemType.Id)))
			for _, type in ipairs(supportGem.Family) do
				table.insert(gemFamily, type.Id)
			end
			if next(gemFamily) then
				out:write('\tgemFamily = { ')
				for _, type in ipairs(gemFamily) do
					out:write('"', type, '",')
				end
				out:write('},\n')
			end
			if supportGem.Lineage and supportGem.FlavourText then
				out:write('\tisLineage = true,\n')
				out:write('\tflavourText = {')
				for _, line in ipairs(cleanAndSplit(supportGem.FlavourText.Text)) do
					out:write('"', line, '", ')
				end
				out:write('},\n')
			end
		end
		if skill.isTrigger then
			out:write('\tisTrigger = true,\n')
		end
		if granted.SupportGemsOnly then
			out:write('\tsupportGemsOnly = true,\n')
		end
		if granted.IgnoreMinionTypes then
			out:write('\tignoreMinionTypes = true,\n')
		end
		local weaponTypes = { }
		if granted.WeaponRestrictions[1] and not granted.IsSupport then
			for _, class in ipairs(granted.WeaponRestrictions[1].WeaponClass) do
				if weaponClassMap[class.ItemClass.Id] then
					weaponTypes[weaponClassMap[class.ItemClass.Id]] = true
				end
			end
		end
		if next(weaponTypes) then
			out:write('\tweaponTypes = {\n')
			for type in pairsSortByKey(weaponTypes) do
				out:write('\t\t["', type, '"] = true,\n')
			end
			out:write('\t},\n')
		end
	else
		if #granted.ActiveSkill.Description > 0 then
			out:write('\tdescription = "', granted.ActiveSkill.Description:gsub('"', '\\"'):gsub('\r', ''):gsub('\n', '\\n'), '",\n')
		end
		out:write('\tskillTypes = { ')
		for _, type in ipairs(granted.ActiveSkill.SkillTypes) do
			out:write('[', mapAST(type), '] = true, ')
		end
		if skill.addSkillTypes then
			for _, type in ipairs(skill.addSkillTypes) do
				out:write('[SkillType.', type , '] = true, ')
			end
		end
		out:write('},\n')
		if granted.ActiveSkill.MinionSkillTypes[1] then
			out:write('\tminionSkillTypes = { ')
			for _, type in ipairs(granted.ActiveSkill.MinionSkillTypes) do
				out:write('[', mapAST(type), '] = true, ')
			end
			out:write('},\n')
		end
		local weaponTypes = { }
		if granted.ActiveSkill.WeaponRestrictions then
			for _, class in ipairs(granted.ActiveSkill.WeaponRestrictions.WeaponClass) do
				if weaponClassMap[class.ItemClass.Id] then
					weaponTypes[weaponClassMap[class.ItemClass.Id]] = true
				end
			end
		end
		if next(weaponTypes) then
			out:write('\tweaponTypes = {\n')
			for type in pairsSortByKey(weaponTypes) do
				out:write('\t\t["', type, '"] = true,\n')
			end
			out:write('\t},\n')
		end
		if granted.ActiveSkill.SkillTotem < 25 then
			out:write('\tskillTotemId = ', granted.ActiveSkill.SkillTotem, ',\n')
		end
		out:write('\tcastTime = ', granted.CastTime / 1000, ',\n')
		if granted.CannotBeSupported then
			out:write('\tcannotBeSupported = true,\n')
		end
	end
	if skill.qualityStats then
		out:write('\tqualityStats = {\n')
		for _, stat in ipairs(skill.qualityStats) do
			out:write('\t\t{ "', stat[1], '", ', stat[2], ', { ', table.concat(stat[3], ", "), ' } },\n')
		end
		out:write('\t},\n')
	end
	if skill.altQualityStats then
		out:write('\taltQualityStats = {\n')
		for _, stat in ipairs(skill.altQualityStats) do
			out:write('\t\t{ "', stat[1], '", ', stat[2], ', { ', table.concat(stat[3], ", "), ' } },\n')
		end
		out:write('\t},\n')
	end
	out:write('\tlevels = {\n')
	for _, level in ipairs(skill.levels) do
		out:write('\t\t[', level.level, '] = { ')
		for _, statVal in ipairs(level) do
			out:write(tostring(statVal), ', ')
		end
		for k, v in pairsSortByKey(level.extra) do
			out:write(k, ' = ', tostring(v), ', ')
		end
		if level.actorLevel ~= nil then
			out:write('actorLevel = ', level.actorLevel, ', ')
		end
		if next(level.cost) ~= nil then
			out:write('cost = { ')
			for k, v in pairsSortByKey(level.cost) do
				out:write(k, ' = ', tostring(v), ', ')
			end
			out:write('}, ')
		end
		out:write('},\n')
	end
	out:write('\t},\n')
end

directiveTable.skillEnd = function(state, args, out)
	if next(state.skill.sets) ~= nil then
		out:write('\t}\n')
	end
	out:write('}')
	state.indent = 0
	state.skill = nil
	state.fromSpec = nil
	state.minionList = nil
end

-- #set <GrantedEffectStatSetsId>
-- Initialises the statSet data and emits information pertaining to statSet
directiveTable.set = function(state, args, out)
	local statSetId = args
	local originalGrantedEffectStatSet = dat("GrantedEffectStatSets"):GetRow("Id", statSetId)
	if not originalGrantedEffectStatSet then
		error(("Skills/%s.txt: #set %s in skill %s is not in GrantedEffectStatSets. It was probably renamed or removed in the game data"):format(currentTemplate, statSetId, state.infoGrantedId), 0)
	end
	local grantedEffectStatSet = copyTableSafe(originalGrantedEffectStatSet, false, true)
	local statsPerLevel = copyTableSafe(dat("GrantedEffectStatSetsPerLevel"):GetRowList("GrantedEffectStatSets", originalGrantedEffectStatSet), false, true)
	local label = grantedEffectStatSet.LabelType and grantedEffectStatSet.LabelType.Label or state.skill.displayName
	local taggedLabel = sanitiseText(label)
	label = escapeGGGString(taggedLabel)
	local set = { }
	local skill = state.skill
	state.indent = 3
	if next(skill.sets) == nil then
		out:write('\tstatSets = {\n')
	end
	skill.sets[args] = set
	state.set = set
	set.labelId = grantedEffectStatSet.LabelType and grantedEffectStatSet.LabelType.Id
	set.baseFlags = { }
	set.flagRules = { }
	set.mods = { }
	set.levels = { }
	set.stats = { }
	set.CannotGrantToMinion = { }
	set.constantStats = { }
	set.removeStats = { }
	for k, v in pairs(grantedEffectStatSet.RemoveStats) do
		set.removeStats[k] = v.Id
	end

	if state.skill.setIndex == 1 then
		skill.baseSet = set
		skill.baseGrantedEffectStatSet = grantedEffectStatSet
	else
		-- For stat sets after the first we merge the base set with the current set
		grantedEffectStatSet.ImplicitStats = tableConcat(skill.baseGrantedEffectStatSet.ImplicitStats, grantedEffectStatSet.ImplicitStats)
		grantedEffectStatSet.ConstantStats = tableConcat(skill.baseGrantedEffectStatSet.ConstantStats, grantedEffectStatSet.ConstantStats)
		grantedEffectStatSet.ConstantStatsValues = tableConcat(skill.baseGrantedEffectStatSet.ConstantStatsValues, grantedEffectStatSet.ConstantStatsValues)

		if grantedEffectStatSet.BaseEffectiveness == 1 then
			grantedEffectStatSet.BaseEffectiveness = skill.baseGrantedEffectStatSet.BaseEffectiveness
		end
		if grantedEffectStatSet.IncrementalEffectiveness == 0 then
			grantedEffectStatSet.IncrementalEffectiveness = skill.baseGrantedEffectStatSet.IncrementalEffectiveness
		end
		if grantedEffectStatSet.DamageIncrementalEffectiveness == 0 then
			grantedEffectStatSet.DamageIncrementalEffectiveness = skill.baseGrantedEffectStatSet.DamageIncrementalEffectiveness
		end
	end

	local statMap = { }
	local statMapOrder = {}
	-- A stat that first appears after the first level (as Shock and Awe's buff does from level 3) takes the next value
	-- position, in set.stats and in every level, ahead of the boolean stats. Positions of this level it comes after get a
	-- zero, and so do the levels before it (before the stat set is written): the game has no value for it there.
	local hasLateStats = false
	local function addLateStat(level, statId, statMapOrderIndex)
		while statMapOrderIndex <= #statMapOrder do
			table.insert(level, 0)
			table.insert(level.statInterpolation, statMapOrderIndex, 1)
			statMapOrderIndex = statMapOrderIndex + 1
		end
		table.insert(statMapOrder, statId)
		statMap[statId] = #statMapOrder
		table.insert(set.stats, #statMapOrder, { id = statId })
		hasLateStats = true
		return statMapOrderIndex
	end

	for indx = 1, #statsPerLevel do
		local statRow = statsPerLevel[indx]
		local baseStatRow = skill.baseStatRow[indx]
		local level = { extra = { }, statInterpolation = { }, actorLevel = 1 }
		level.level = statRow.GemLevel
		-- stat based level info
		if state.skill.setIndex ~= 1 and statRow.AttackCritChance ~= 0 then
			level.extra.critChance = (baseStatRow.AttackCritChance + statRow.AttackCritChance) / 100
		end
		if state.skill.setIndex ~= 1 and statRow.OffhandCritChance ~= 0 then
			level.extra.critChance = (baseStatRow.OffhandCritChance + statRow.OffhandCritChance) / 100
		end
		-- If UseSetAttackMulti is true, then take the multi from the stat set, otherwise add the value from base set and current set
		if state.skill.setIndex ~= 1 and grantedEffectStatSet.UseSetAttackMulti and statRow.BaseMultiplier and statRow.BaseMultiplier ~= 0 then
			level.extra.baseMultiplier = statRow.BaseMultiplier / 10000 + 1
		elseif state.skill.setIndex ~= 1 and not grantedEffectStatSet.UseSetAttackMulti and statRow.BaseMultiplier and statRow.BaseMultiplier ~= 0 then
			if skill.levels[indx].extra.baseMultiplier then
				level.extra.baseMultiplier = skill.levels[indx].extra.baseMultiplier + statRow.BaseMultiplier / 10000
			end
			level.extra.baseMultiplier = statRow.BaseMultiplier / 10000 + 1
		end
		if state.skill.setIndex ~= 1 then
			-- For stat sets after the first we merge the base set with the current set
			statRow.BaseResolvedValues = tableConcat(baseStatRow.BaseResolvedValues, statRow.BaseResolvedValues)
			statRow.FloatStats = tableConcat(baseStatRow.FloatStats, statRow.FloatStats)
			statRow.FloatStatsValues = tableConcat(baseStatRow.FloatStatsValues, statRow.FloatStatsValues)
			statRow.StatInterpolations = tableConcat(baseStatRow.StatInterpolations, statRow.StatInterpolations)
			statRow.InterpolationBases = tableConcat(baseStatRow.InterpolationBases, statRow.InterpolationBases)
			statRow.AdditionalStats = tableConcat(baseStatRow.AdditionalStats, statRow.AdditionalStats)
			statRow.AdditionalStatsValues = tableConcat(baseStatRow.AdditionalStatsValues, statRow.AdditionalStatsValues)
			statRow.BaseStats = tableConcat(tableConcat(tableConcat(skill.baseGrantedEffectStatSet.ImplicitStats, skill.baseGrantedEffectStatSet.ConstantStats), baseStatRow.FloatStats), baseStatRow.AdditionalStats)
		end
		level.statInterpolation = statRow.StatInterpolations
		level.actorLevel = statRow.ActorLevel
		local tempRemoveStats = copyTable(set.removeStats, true)
		for i = #set.removeStats, 1, -1 do
			local removeStat = set.removeStats[i]
			-- Fixes the case where a removeStat does not exist in the base set but does in future sets
			-- It should not be removed if this is the case
			local remove = false
			for _, stat in ipairs(statRow.BaseStats) do
				if stat.Id == removeStat then
					remove = true
				end
			end
			if remove == false then
				table.remove(tempRemoveStats, i)
				table.remove(set.removeStats, i)
			end
		end
		local resolveInterpolation = true
		local injectConstantValuesIntoEachLevel = false
		local statMapOrderIndex = 1
		for i, stat in ipairs(statRow.FloatStats) do
			for k, v in pairs(tempRemoveStats) do
				if stat.Id == v then
					statRow.BaseResolvedValues[i] = 0 -- Set the removed stat value to zero, but would be better if we could remove the value and the corresponding statInterpolation value too
					statRow.FloatStatsValues[i] = 0
					table.remove(tempRemoveStats, k) -- Only remove the first stat which will be from the copied base set and not the current set
					break
				end
			end
			if not statMap[stat.Id] or indx == 1 then
				if indx == 1 then
					statMap[stat.Id] = #set.stats + 1
					table.insert(set.stats, { id = stat.Id })
					table.insert(statMapOrder, stat.Id)
					if stat.CannotGrantToMinion and not isValueInTable(set.CannotGrantToMinion, stat.Id) then
						table.insert(set.CannotGrantToMinion, stat.Id)
					end
				else
					print(label .. ": stat missing from earlier levels: ".. stat.Id)
					statMapOrderIndex = addLateStat(level, stat.Id, statMapOrderIndex)
				end
			elseif statMapOrder[statMapOrderIndex] ~= stat.Id then
				-- add missing stats
				while statMapOrderIndex < #statMapOrder and statMapOrder[statMapOrderIndex] ~= stat.Id do
					table.insert(level, 0)
					if #level.statInterpolation < #statMapOrder then
						table.insert(level.statInterpolation, statMapOrderIndex, "0")
					end
					statMapOrderIndex = statMapOrderIndex + 1
				end
			end
			if resolveInterpolation and #statsPerLevel > 5 then -- Don't resolve values for minion skills as it will break them
				table.insert(level, statRow.BaseResolvedValues[i])
				if state.skill.setIndex ~= 1 then
					-- Modify the correct statInterpolation value in the current set by offsetting the value from the count in the base set
					level.statInterpolation[#level] = 1
				else
					level.statInterpolation[statMapOrderIndex] = 1
				end
			else
				table.insert(level, statRow.FloatStatsValues[i] / math.max(statRow.InterpolationBases[i].Value, 0.00001) )
			end
			statMapOrderIndex = statMapOrderIndex + 1
		end
		if injectConstantValuesIntoEachLevel then
			for i, stat in ipairs(grantedEffectStatSet.ConstantStats) do
				if not statMap[stat.Id] or indx == 1 then
					statMap[stat.Id] = #set.stats + #set.constantStats + 1
					table.insert(set.stats, { id = stat.Id })
					if indx == 1 then
						table.insert(statMapOrder, stat.Id)
						if stat.CannotGrantToMinion and not isValueInTable(set.CannotGrantToMinion, stat.Id) then
							table.insert(set.CannotGrantToMinion, stat.Id)
						end
					else
						print(label .. ": stat missing from earlier levels: ".. stat.Id)
					end
				elseif statMapOrder[statMapOrderIndex] ~= stat.Id then
					-- add missing stats
					while statMapOrderIndex < #statMapOrder and statMapOrder[statMapOrderIndex] ~= stat.Id do
						table.insert(level, 0)
						if #level.statInterpolation < #statMapOrder then
							table.insert(level.statInterpolation, statMapOrderIndex, "0")
						end
						statMapOrderIndex = statMapOrderIndex + 1
					end
				end
				statMapOrderIndex = statMapOrderIndex + 1
				table.insert(level, grantedEffectStatSet.ConstantStatsValues[i])
				table.insert(level.statInterpolation, #statRow.FloatStats + 1, 1)
			end
		end
		for i, stat in ipairs(statRow.AdditionalStats) do
			for k, v in pairs(tempRemoveStats) do
				if stat.Id == v then
					statRow.AdditionalStatsValues[i] = 0 -- Set the removed stat value to zero, but would be better if we could remove the value and the corresponding statInterpolation value too
					table.remove(tempRemoveStats, k) -- Only remove the first stat which will be from the copied base set and not the current set
					break
				end
			end
			if not statMap[stat.Id] or indx == 1 then
				if indx == 1 then
					statMap[stat.Id] = #set.stats + 1
					table.insert(set.stats, { id = stat.Id })
					table.insert(statMapOrder, stat.Id)
					if stat.CannotGrantToMinion and not isValueInTable(set.CannotGrantToMinion, stat.Id) then
						table.insert(set.CannotGrantToMinion, stat.Id)
					end
				else
					print(label .. ": stat missing from earlier levels: ".. stat.Id)
					statMapOrderIndex = addLateStat(level, stat.Id, statMapOrderIndex)
				end
			elseif statMapOrder[statMapOrderIndex] ~= stat.Id then
				-- add missing stats
				while statMapOrderIndex < #statMapOrder and statMapOrder[statMapOrderIndex] ~= stat.Id do
					table.insert(level, 0)
					if #level.statInterpolation < #statMapOrder then
						table.insert(level.statInterpolation, statMapOrderIndex, "0")
					end
					statMapOrderIndex = statMapOrderIndex + 1
				end
			end
			table.insert(level, statRow.AdditionalStatsValues[i])
			level.statInterpolation[statMapOrderIndex] = 1
			statMapOrderIndex = statMapOrderIndex + 1
		end
		for i, stat in ipairs(statRow.AdditionalBooleanStats) do
			local copy = true
			for k, v in pairs(tempRemoveStats) do
				if stat.Id == v then
					copy = false
					table.remove(tempRemoveStats, k)
					break
				end
			end
			if copy then
				if not statMap[stat.Id] then
					statMap[stat.Id] = #set.stats + 1
					table.insert(set.stats, { id = stat.Id })
					if stat.CannotGrantToMinion and not isValueInTable(set.CannotGrantToMinion, stat.Id) then
						table.insert(set.CannotGrantToMinion, stat.Id)
					end
				end
			end
		end
		table.insert(set.levels, level)
	end
	if grantedEffectStatSet and grantedEffectStatSet.ImplicitStats then
		local seen = { }
		for i, stat in ipairs(grantedEffectStatSet.ImplicitStats) do
			local copy = true
			for k, v in pairs(set.removeStats) do
				if stat.Id == v then
					copy = false
					table.remove(set.removeStats, k)
					break
				end
			end
			if copy and not seen[stat.Id] then
				seen[stat.Id] = true
				local index = statMap[stat.Id]
				if not index then
					table.insert(set.stats, { id = stat.Id })
				else
					-- An explicit level adjustment would replace the implicit +1.
					for _, level in ipairs(set.levels) do
						if level[index] ~= nil then
							table.insert(set.constantStats, { stat.Id, 1 })
							break
						end
					end
				end
			end
		end
	end
	if grantedEffectStatSet and grantedEffectStatSet.ConstantStats then
		for i, stat in ipairs(grantedEffectStatSet.ConstantStats) do
			local copy = true
			for k, v in pairs(set.removeStats) do
				if stat.Id == v then
					copy = false
					table.remove(set.removeStats, k)
					break
				end
			end
			if copy then
				table.insert(set.constantStats, { stat.Id, grantedEffectStatSet.ConstantStatsValues[i] })
			end
		end
	end

	-- Levels before a stat first appears have no value for it
	if hasLateStats then
		for _, level in ipairs(set.levels) do
			while #level < #statMapOrder do
				table.insert(level, 0)
				level.statInterpolation[#level] = 1
			end
		end
	end

	-- Emitting statSet data
	out:write('\t\t['..skill.setIndex..'] = {\n')
	out:write('\t\t\tlabel = "'..label..'",\n')
	out:write('\t\t\ttaggedLabel = "' .. taggedLabel .. '",\n')
	if grantedEffectStatSet.BaseEffectiveness ~= 1 then
		out:write('\t\t\tbaseEffectiveness = ', grantedEffectStatSet.BaseEffectiveness, ',\n')
	end
	if grantedEffectStatSet.IncrementalEffectiveness ~= 0 then
		out:write('\t\t\tincrementalEffectiveness = ', grantedEffectStatSet.IncrementalEffectiveness, ',\n')
	end
	if grantedEffectStatSet.DamageIncrementalEffectiveness ~= 0 then
		out:write('\t\t\tdamageIncrementalEffectiveness = ', grantedEffectStatSet.DamageIncrementalEffectiveness, ',\n')
	end
	if state.granted.IsSupport then
		local gemEffect = dat("GemEffects"):GetRowList("AdditionalGrantedEffects", state.granted )
		if gemEffect[1] and gemEffect[1].Tags then
			for _, tag in ipairs(gemEffect[1].Tags) do
				if tag.Id == "meta" then
					skill.isMeta = true
				end
			end
		end
		if skill.isMeta then
			state.statDescriptionScope = "meta_gem_stat_descriptions"
		else
			state.statDescriptionScope = "gem_stat_descriptions"
		end
	else
		-- The stat description file is numbered by the stat set's position in the
		-- granted effect's full list (primary = 0, then AdditionalStatSets in order),
		-- not by the order of the sets we export. Sets we skip must not shift it.
		local statDescriptionIndex
		if statSetId == state.granted.Id then
			statDescriptionIndex = 0
		else
			for i, additionalStatSet in ipairs(state.granted.AdditionalStatSets or { }) do
				if additionalStatSet.Id == statSetId then
					statDescriptionIndex = i
					break
				end
			end
		end
		if not statDescriptionIndex then
			-- Not listed on the granted effect, fall back to the old behaviour
			statDescriptionIndex = skill.setIndex - 1
		end
		state.statDescriptionScope = state.granted.ActiveSkill.StatDescription:gsub("^Data/StatDescriptions/", ""):
		gsub("specific_skill_stat_descriptions/", ""):gsub("statset_0", "statset_"..statDescriptionIndex):gsub("/$", ""):gsub("/", "_"):gsub(".csd", ""), '",\n'
	end
	out:write('\t\t\tstatDescriptionScope = "' .. state.statDescriptionScope .. '",\n')
	skill.setIndex = skill.setIndex + 1
end

-- #from <tree | item>
-- Sets an optional from specifier if skill is granted by tree or item.
-- Without it, the specifier is inferred for skills of non-dropping gems that only items or only passives grant.
directiveTable.from = function(state, args, out)
	state.fromSpec = args
end

-- #minionList <minion>[ <minion>[...]]
-- Sets the minion list for this active set
directiveTable.minionList = function(state, args, out)
	state.minionList = { }
	for minion in args:gmatch("%a+") do
		table.insert(state.minionList, minion)
	end
end

-- A stat applies to this part if its contributions have a nonzero sum at any level.
local function activeStatIds(set)
	local constants = { }
	for _, stat in ipairs(set.constantStats) do
		constants[stat[1]] = (constants[stat[1]] or 0) + stat[2]
	end
	local stats = { }
	for _, level in ipairs(set.levels) do
		local totals = copyTable(constants, true)
		for i, stat in ipairs(set.stats) do
			totals[stat.id] = (totals[stat.id] or 0) + (level[i] or 1)
		end
		for id, value in pairs(totals) do
			if value ~= 0 then
				stats[id] = true
			end
		end
	end
	return stats
end

local function hasStatMatching(stats, pattern)
	for id in pairs(stats) do
		if id:match(pattern) then
			return true
		end
	end
	return false
end

local function inferBaseFlags(state)
	if state.granted.IsSupport then
		return
	end
	-- Types and contexts are skill-wide. Stats distinguish individual parts.
	local active = state.granted.ActiveSkill
	local types, contexts = { }, { }
	for _, skillType in ipairs(active.SkillTypes) do
		types[skillType.Id] = true
	end
	for _, skillType in ipairs(state.skill.addSkillTypes or { }) do
		types[skillType] = true
	end
	for _, context in ipairs(active.StatContextFlags) do
		contexts[context.Id] = true
	end
	local stats = activeStatIds(state.set)
	local flags, rules = state.set.baseFlags, state.set.flagRules
	local function add(flag, enabled, rule, value)
		if enabled then
			value = value ~= false
			if flags[flag] ~= value then
				flags[flag] = value
				rules[flag] = { }
			end
			table.insert(rules[flag], rule)
		end
	end

	-- Shield attacks can also have NonWeaponAttack, but need the offhand damage path.
	local shield = types.Attack and types.ShieldSkill and (stats.replace_off_hand_unarmed_attack_stats_with_shield_wieldable_type
		or hasStatMatching(stats, "^off_hand_weapon_minimum_%a+_damage$"))
	add("attack", shield, "Attack + ShieldSkill with shield/offhand damage stats")
	-- Attack totems that use socketed skills lack Attack. Some monster beam spells have both types.
	add("attack", types.SummonsTotem and types.Meta and (types.Melee or types.TotemsAreBallistae), "meta totem that uses socketed melee or ballista attacks")
	add("attack", types.Attack and not types.Spell and not types.NonWeaponAttack, "Attack type without Spell or NonWeaponAttack")
	add("nonWeaponAttack", types.Attack and types.NonWeaponAttack and not shield, "Attack + NonWeaponAttack types")
	add("shieldAttack", shield, "Attack + ShieldSkill with shield/offhand damage stats")
	-- Concoctions require an empty hand but replace its damage with their own.
	local weapons = active.WeaponRestrictions and active.WeaponRestrictions.WeaponClass
	add("unarmed", types.Attack and not stats.base_deal_no_damage and weapons and #weapons == 1 and weapons[1].ItemClass.Id == "Unarmed"
		and not stats.replace_main_hand_unarmed_attack_stats_with_nothing_type, "attack restricted to Unarmed weapon class")
	add("thorns", stats.display_skill_deals_thorns_damage, "display_skill_deals_thorns_damage stat")
	add("spell", types.Spell, "Spell type")
	-- Some support-granted effects omit Spell despite having a spell hit context.
	add("spell", types.SkillGrantedBySupport and not types.Attack and contexts.SpellHit, "support-granted non-attack with SpellHit context")
	local spell = flags.spell

	-- A reservation buff can carry projectile stats for the skill it triggers.
	local canProject = (types.Hit or types.Projectile) and not stats.is_not_projectile_override
	add("projectile", canProject and stats.base_is_projectile, "base_is_projectile stat on a hit/projectile skill")
	-- Basic attacks can support both melee and ranged weapons without base_is_projectile.
	add("projectile", canProject and types.RangedAttack and types.Projectile and
		(stats.arrow_projectile_variation or stats.maintain_projectile_direction_when_using_contact_position), "RangedAttack + Projectile with arrow/contact projectile stats")
	local meleeAttack = types.Attack and (types.Melee or stats.attack_is_melee_override or stats["melee_range_+"]) and not stats.attack_is_not_melee_override
	add("melee", meleeAttack and not flags.projectile, "melee attack type or stat, and not a projectile")
	-- A generic monster attack can switch between melee and projectile with its weapon.
	add("melee", meleeAttack and types.Melee and types.RangedAttack and stats.skill_can_fire_arrows and stats.base_is_projectile, "melee monster attack that can also fire arrows")

	local warcry = types.Warcry and types.Nova
	add("warcry", warcry, "Warcry + Nova types")
	-- Ground damage and non-hitting area spells need not carry the hit's area stat.
	local dot = hasStatMatching(stats, "^base_%a+_damage_to_deal_per_minute$")
	add("area", stats.is_area_damage, "is_area_damage stat")
	add("area", types.Area and warcry, "Area type on a warcry")
	add("area", types.Area and not types.Hit and (types.Spell or types.AreaSpell or types.AppliesCurse or types.Offering), "Area type on a non-Hit spell, curse or offering")
	add("area", types.Area and types.AreaSpell and dot, "AreaSpell type with a damage over time stat")

	-- Ailment-only parts use hit damage without dealing a direct hit. Use the
	-- stat set's internal label ID so a neighbouring explosion still hits.
	add("fakeHit", state.set.labelId == "Ignite" or state.set.labelId == "IgnitedGround", "Ignite or IgnitedGround stat set label")
	add("fakeHit", spell and types.DamageOverTime and stats.base_fire_damage_to_deal_per_minute and stats.spell_minimum_base_fire_damage, "DamageOverTime spell with fire hit and burning damage stats")
	add("fakeHit", stats.display_skill_poisons_without_hit, "display_skill_poisons_without_hit stat")
	local fakeHit = flags.fakeHit
	-- CalcActiveSkill already derives hit from Attack, Hit and Projectile.
	-- Contexts are skill-wide, so require area damage on this part as well.
	add("hit", not (types.Attack or types.Hit or types.Projectile) and types.Area and stats.is_area_damage and not types.DamageOverTime
		and (contexts.SpellHit or contexts.SecondaryHit), "area damage with a spell/secondary hit context but no hit type")
	-- Ground and other DoT-only parts would otherwise get hit from the skill's types. Another part's
	-- DoT stat is not evidence, and a main attack part hits with its weapon without damage stats.
	local baseStats = state.set == state.skill.baseSet and { } or activeStatIds(state.skill.baseSet)
	local ownDot = false
	for id in pairs(stats) do
		ownDot = ownDot or (not baseStats[id] and id:match("^base_%a+_damage_to_deal_per_minute$") ~= nil)
	end
	-- spell-checker: disable
	local hitDamage = hasStatMatching(stats, "m[ia][nx]imum_base_%a+_damage$") or hasStatMatching(stats, "weapon_m[ia][nx]imum_%a+_damage$")
	-- spell-checker: enable
	local weaponHit = types.Attack and state.set == state.skill.baseSet
	local typeHit = types.Attack or types.Hit or types.Damage or types.Projectile
	add("hit", typeHit and types.CrossbowAmmoSkill, "crossbow ammo skills do not hit themselves", false)
	add("hit", typeHit and ownDot and not hitDamage and not weaponHit and not fakeHit and not stats.display_statset_no_hit_damage, "stat set adds damage over time without hit damage", false)

	add("aura", types.Aura and types.Persistent and not types.Meta, "persistent non-meta Aura")
	add("totem", types.SummonsTotem, "SummonsTotem type")
	add("totem", types.UsedByTotem, "UsedByTotem type")
	add("minion", state.minionList, "has a #minionList")
	add("minion", types.Minion and types.CreatesMinion and not types.Offering and not types.Hit, "Minion + CreatesMinion types without hit or offering")
	local minion = flags.minion
	-- An empty #minionList selects a monster from the build instead of a fixed summon.
	if state.minionList and not next(state.minionList) then
		add("summonBeast", types.CreatesCompanion, "empty #minionList on a companion summon")
		add("spectre", types.CreatesUndeadMinion, "empty #minionList on an undead summon")
	end

	-- A sustained channel can hit repeatedly without a release.
	if types.Channel and not types.Sustained then
		add("channelRelease", types.Hit and (types.GainsStages or types.Travel or stats.base_minimum_channel_time_ms
			or stats["channel_end_duration_as_%_of_use_time"]), "non-sustained channel with a release hit")
		add("channelRelease", types.EmpowersOtherSkill and stats.channel_skill_end_animation_duration_override_ms, "non-sustained channel that empowers on release")
	end
	add("chaining", types.Chains and (stats.number_of_chains or stats["active_skill_damage_+%_final_per_time_chained"]), "Chains type with a chain count or per-chain damage stat")
	-- On a summon, a timer marks the minions as temporary.
	local timed = stats.base_skill_effect_duration or stats.base_secondary_skill_effect_duration or stats.base_tertiary_skill_effect_duration
		or stats.base_totem_duration or stats.entangle_vine_duration_ms or stats.charged_staff_buff_duration_per_stack_ms
		or stats.active_skill_withered_base_duration_ms or stats.elemental_power_buff_base_duration_ms
	add("duration", types.Buff and types.EmpowersOtherSkill and stats.base_osm_duration, "empowering buff with base_osm_duration")
	add("duration", timed and minion, "duration stat on a minion summon")
	add("duration", timed and types.Duration, "duration stat with Duration type")
	add("duration", timed and (dot or stats.spell_damage_modifiers_apply_to_skill_dot), "duration stat on a damage over time skill")
end

-- #flags [auto] [<flag> | -<flag> | <flag>=false ...]
-- auto starts from the inferred flags wherever it appears, e.g. #flags auto duration -melee.
-- -flag removes a flag, while flag=false emits false to stop the runtime deriving it.
directiveTable.flags = function(state, args, out)
	local flags = state.set.baseFlags
	if args:match("%f[%w]auto%f[%W]") then
		inferBaseFlags(state)
	end
	for token in args:gmatch("%S+") do
		local remove, flag, value = token:match("^(%-?)(%a+)=?(%a*)$")
		if not flag or (value ~= "" and value ~= "false") or (remove == "-" and value ~= "") then
			error(("Skills/%s.txt: invalid #flags token '%s' in skill %s"):format(currentTemplate, token, state.infoGrantedId), 0)
		elseif flag ~= "auto" then
			local new
			if remove ~= "-" then
				new = value == ""
			end
			if flags[flag] ~= new then
				state.set.flagRules[flag] = nil
			end
			flags[flag] = new
		end
	end
end

-- #baseMod <mod definition>
-- Adds a base modifier to the set
directiveTable.baseMod = function(state, args, out)
	local set = state.set
	table.insert(set.mods, args)
end

-- #mods
-- Emits the set modifiers
directiveTable.mods = function(state, args, out)
	local set = state.set
	if not set then
		print("No statSet set, you're likely missing a #set directive in the .txt file")
		return
	end
	if not args:match("noBaseFlags") then
		if not set.isSupport then
			out:write('\t\t\tbaseFlags = {\n')
			for flag, value in pairsSortByKey(set.baseFlags) do
				local rules = set.flagRules[flag]
				out:write('\t\t\t\t', flag, ' = ', tostring(value), ',', rules and ' -- ' .. table.concat(rules, ', ') or '', '\n')
			end
			out:write('\t\t\t},\n')
		end
	end
	if not args:match("noBaseMods") then
		if next(set.mods) ~= nil then
			out:write('\t\t\tbaseMods = {\n')
			for _, mod in ipairs(set.mods) do
				out:write('\t\t\t\t', mod, ',\n')
			end
			out:write('\t\t\t},\n')
		end
	end
	if not args:match("noStats") then
		if next(set.constantStats) ~= nil then
			-- write out constant stats that don't change per level
			out:write('\t\t\tconstantStats = {\n')
			for _, stat in ipairs(set.constantStats) do
				out:write('\t\t\t\t{ "', stat[1], '", ', stat[2], ' },\n')
			end
			out:write('\t\t\t},\n')
		end
		out:write('\t\t\tstats = {\n')
		for _, stat in ipairs(set.stats) do
			out:write('\t\t\t\t"', stat.id, '",\n')
		end
		out:write('\t\t\t},\n')
		if next(set.CannotGrantToMinion) then
			out:write('\t\t\tnotMinionStat = {\n')
			for _, stat in ipairs(set.CannotGrantToMinion) do
				out:write('\t\t\t\t"', stat, '",\n')
			end
			out:write('\t\t\t},\n')
		end
	end
	if not args:match("noLevels") then
		out:write('\t\t\tlevels = {\n')
		for index, level in ipairs(set.levels) do
			out:write('\t\t\t\t[', level.level, '] = { ')
			for _, statVal in ipairs(level) do
				out:write(tostring(statVal), ', ')
			end
			for k, v in pairsSortByKey(level.extra) do
				out:write(k, ' = ', tostring(v), ', ')
			end
			if next(level.statInterpolation) ~= nil then
				out:write('statInterpolation = { ')
				for _, type in ipairs(level.statInterpolation) do
					out:write(type, ', ')
				end
				out:write('}, ')
			end
			if level.actorLevel ~= nil then
				out:write('actorLevel = ', level.actorLevel, ', ')
			end
			out:write('},\n')
		end
		out:write('\t\t\t},\n')
	end
	out:write('\t\t},\n')

	-- validate stats
	local printHeader = true
	for _, stat in ipairs(set.stats) do
		if not checkModInStatDescription(state.statDescriptionScope, stat.id) then
			if printHeader then
				printHeader = false
				ConPrintf("====================================\nSkill %s: ", state.infoGrantedId)
			end
			ConPrintf("Stat %s not found in stat description %s",  stat.id, state.statDescriptionScope)
		end
	end
	for _, listStat in ipairs(set.constantStats) do
		local stat = listStat[1]
		if not checkModInStatDescription(state.statDescriptionScope, stat) then
			if printHeader then
				printHeader = false
				ConPrintf("====================================\nSkill %s: ", state.infoGrantedId)
			end
			ConPrintf("Constant Stat %s not found in stat description %s",  stat, state.statDescriptionScope)
		end
	end
	state.set = nil
	state.indent = 1
end

for _, name in pairs({"act_str","act_dex","act_int","other","minion","spectre","sup_str","sup_dex","sup_int"}) do
	currentTemplate = name
	processTemplateFile(name, "Skills/", "../Data/Skills/", directiveTable)
end

local out = io.open("../Data/Gems.lua", "w")
out:write('-- This file is automatically generated, do not edit!\n')
out:write('-- Gem data (c) Grinding Gear Games\n\nreturn {\n')
for skillGem in dat("SkillGems"):Rows() do
	for _, gemEffect in ipairs(skillGem.GemEffects) do
		if gems[gemEffect.Id] then
			out:write('\t["', "Metadata/Items/Gems/SkillGem" .. gemEffect.Id, '"] = {\n')
			out:write('\t\tname = "', sanitiseText(fullNameGems[skillGem.BaseItemType.Id] and skillGem.BaseItemType.Name or trueGemNames[gemEffect.Id] or skillGem.BaseItemType.Name:gsub(" Support","")), '",\n')
			-- Hybrid gems (e.g. Vaal gems) use the display name of the active skill e.g. Vaal Summon Skeletons of Sorcery
			if not skillGem.IsSupport then
				out:write('\t\tbaseTypeName = "', gemEffect.GrantedEffect.ActiveSkill.DisplayName, '",\n')
			end
			out:write('\t\tgameId = "', skillGem.BaseItemType.Id, '",\n')
			out:write('\t\tvariantId = "', gemEffect.Id, '",\n')
			out:write('\t\tgrantedEffectId = "', gemEffect.GrantedEffect.Id, '",\n')
			if gemEffect.GrantedEffect.AdditionalStatSets then
				for count, additionalGrantedEffect in ipairs(gemEffect.GrantedEffect.AdditionalStatSets) do
					out:write('\t\tadditionalStatSet' .. tostring(count) .. ' = "', additionalGrantedEffect.Id, '",\n')
				end
			end
			if gemEffect.AdditionalGrantedEffects then
				for count, additionalGrantedEffect in ipairs(gemEffect.AdditionalGrantedEffects) do
					out:write('\t\tadditionalGrantedEffectId' .. tostring(count) .. ' = "', additionalGrantedEffect.Id, '",\n')
					if not exportedSkills[additionalGrantedEffect.Id] then
						ConPrintf("Gem %s grants %s, which has no #skill in the skill templates", gemEffect.Id, additionalGrantedEffect.Id)
					end
				end
			end
			if gemEffect.GrantedEffectDisplayOrder then
				local grantedEffectDisplayOrder = { }
				for _, order in ipairs(gemEffect.GrantedEffectDisplayOrder) do
					table.insert(grantedEffectDisplayOrder, order)
				end
				if next(grantedEffectDisplayOrder) then
					out:write('\t\tgrantedEffectDisplayOrder = { ', table.concat(grantedEffectDisplayOrder, ", "), ' },\n')
				end
			end
			if #gemEffect.SecondarySupportName > 0 then
				out:write('\t\tsecondaryEffectName = "', gemEffect.SecondarySupportName, '",\n')
			end
			if skillGem.IsVaalGem then
				out:write('\t\tvaalGem = true,\n')
			end
			local gemType
			local tagNames = { }
			out:write('\t\ttags = {\n')
			for i, tag in ipairs(gemEffect.Tags) do
				out:write('\t\t\t', tag.Id, ' = true,\n')
				if #tag.Name > 0 then
					if not gemType then
						gemType = tag.Name
					else
						table.insert(tagNames, tag.Name)
					end
				end
			end
			out:write('\t\t},\n')
			local weaponRequirement = { }
			if gemEffect.GrantedEffect.ActiveSkill and gemEffect.GrantedEffect.ActiveSkill.WeaponRestrictions then
				if gemEffect.GrantedEffect.ActiveSkill.WeaponRestrictions.String then
					table.insert(weaponRequirement, gemEffect.GrantedEffect.ActiveSkill.WeaponRestrictions.String.Text)
				else
					for _, class in ipairs(gemEffect.GrantedEffect.ActiveSkill.WeaponRestrictions.WeaponClass) do
						if weaponClassMap[class.ItemClass.Id] then
							table.insert(weaponRequirement, class.ItemClass.ItemClassCategory.Name)
						end
					end
				end
			end
			out:write('\t\tgemType = "', gemType, '",\n')
			if skillGem.IsSupport then
				local gemFamily = { }
				local supportGem = dat("SupportGems"):GetRow("SkillGem", dat("SkillGems"):GetRow("BaseItemType", dat("BaseItemTypes"):GetRow("Id", skillGem.BaseItemType.Id)))
				for _, type in ipairs(supportGem.Family) do
					table.insert(gemFamily, type.Name)
				end
				if next(gemFamily) then
					out:write('\t\tgemFamily = "', table.concat(gemFamily, ", "), '",\n')
				end
			end
			out:write('\t\ttagString = "', table.concat(tagNames, ", "), '",\n')
			if next(weaponRequirement) then
				out:write('\t\tweaponRequirements = "', table.concat(weaponRequirement, ", "), '",\n')
			end
			out:write('\t\treqStr = ', skillGem.Str, ',\n')
			out:write('\t\treqDex = ', skillGem.Dex, ',\n')
			out:write('\t\treqInt = ', skillGem.Int, ',\n')
			out:write('\t\tTier = ', skillGem.Tier, ',\n')
			-- overriding level to 1 if support because dat currently has incorrect progression for most supports
			local naturalMaxLevel = skillGem.IsSupport and 1 or #dat("ItemExperiencePerLevel"):GetRowList("ItemExperienceType", skillGem.GemLevelProgression)
			out:write('\t\tnaturalMaxLevel = ', naturalMaxLevel > 0 and naturalMaxLevel or 1, ',\n')
			out:write('\t},\n')
		end
	end
end
out:write('}')
out:close()

print("Skill data exported.")
