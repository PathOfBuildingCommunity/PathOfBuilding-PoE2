-- Path of Building
--
-- Module: Gem Tooltip
-- Shared renderer for gem-style tooltips.

local m_max = math.max
local m_min = math.min

local GemTooltip = { }

local function getFontSizes()
	return main.showFlavourText and 18 or 16, main.showFlavourText and 24 or 20
end

local function addDescriptionLine(tooltip, build, statSet, line, stat, index, colorCode)
	local fontSizeBig = getFontSizes()
	local source = statSet.statMap[stat] or build.data.skillStatMap[stat]
	local bg = (index % 2 == 0) and "GemHoverModBg" or nil
	if source then
		if launch.devModeAlt then
			local devText = stat
			local sourceMod = source[1] and copyTable(source[1].name and source[1] or source[1][1])
			if sourceMod then
				sourceMod.value = sourceMod.value or stat
				devText = modLib.formatMod(sourceMod)
			end
			line = line .. " ^2" .. devText
		end
		tooltip:AddLine(fontSizeBig, (colorCode or colorCodes.MAGIC) .. line, "FONTIN SC", bg)
	else
		if launch.devModeAlt then
			line = line .. " ^1" .. stat
		end
		line = colorCodes.UNSUPPORTED .. line
		line = main.notSupportedModTooltips and (line .. main.notSupportedTooltipText) or line
		tooltip:AddLine(fontSizeBig, line, "FONTIN SC", bg)
	end
end

local function getDisplayInstance(gemInstance)
	return gemInstance.displayEffect or gemInstance
end

local function addGrantedEffectInfo(tooltip, build, gemInstance, grantedEffect, addReq, levelRange, hideAttackDamage)
	local fontSizeBig = getFontSizes()
	local displayInstance = getDisplayInstance(gemInstance)
	local levelStats = grantedEffect.levels[levelRange and 1 or displayInstance.level] or { }
	local maxStats = levelRange and (grantedEffect.levels[20] or levelStats) or levelStats

	-- Passive tree tooltips need level 1-20 ranges; normal gem tooltips keep the current level value.
	local function valueOrRange(keyName, formatter, add, div, mul)
		local firstValue = levelStats[keyName]
		if not firstValue then
			return nil
		end
		local lastValue = levelRange and ((maxStats and maxStats[keyName]) or firstValue) or firstValue
		local numFormat = formatter or "%d"
		local first = (mul or 1) * (firstValue + (add or 0)) / (div or 1)
		local last = (mul or 1) * (lastValue + (add or 0)) / (div or 1)
		if first == last then
			return string.format(numFormat, first)
		end
		return string.format("(" .. numFormat .. "-" .. numFormat .. ")", first, last)
	end

	if not levelRange and gemInstance.gemData.Tier and gemInstance.gemData.Tier > 0 and not grantedEffect.isLineage and not grantedEffect.hidden then
		tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. string.format("   Tier: ^7%d", gemInstance.gemData.Tier), "FONTIN SC")
	end
	if not levelRange and addReq and not grantedEffect.support then
		local totalGlobalLevels = 0
		if displayInstance.gemPropertyInfo then
			for i, prop in ipairs(displayInstance.gemPropertyInfo) do
				if prop.value and prop.value.key == "level" and prop.value.value then
					totalGlobalLevels = totalGlobalLevels + prop.value.value
				end
			end
		end
		local totalLevel
		local corruptLevel = displayInstance.corruptLevel or 0
		totalLevel = m_max(displayInstance.level, (gemInstance.level + corruptLevel)) -- Needed for tooltip comparison for dropdown gems. Otherwise they only show level 20 when corrupted.
		if corruptLevel ~= 0 or
		totalGlobalLevels > 0 or
		(displayInstance.level - gemInstance.level - corruptLevel > 0)
		then
			tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. string.format("   Level: ^7" .. colorCodes.MAGIC .. totalLevel), "FONTIN SC")
			tooltip:AddLine(fontSizeBig, "   ^7" .. gemInstance.level .. " Levels from Gem" .. ((gemInstance.level >= gemInstance.gemData.naturalMaxLevel) and " (Max)" or ""), "FONTIN SC")
		else
			tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. string.format("   Level: ^7" .. totalLevel .. ((gemInstance.level >= gemInstance.gemData.naturalMaxLevel) and " (Max)" or "")), "FONTIN SC")
		end
		if corruptLevel > 0 then
			tooltip:AddLine(fontSizeBig, colorCodes.MAGIC .. "   +" .. corruptLevel .. " Level from Corruption", "FONTIN SC")
		elseif corruptLevel < 0 then
			tooltip:AddLine(fontSizeBig, colorCodes.MAGIC .. "   " .. corruptLevel .. " Level from Corruption", "FONTIN SC")
		end
		if totalGlobalLevels > 0 then
			tooltip:AddLine(fontSizeBig, colorCodes.MAGIC .. "   +" .. totalGlobalLevels .. " Levels from Global Modifiers", "FONTIN SC")
			if totalLevel - gemInstance.level - corruptLevel - totalGlobalLevels > 0 then
				tooltip:AddLine(fontSizeBig, colorCodes.MAGIC .. "   +" .. totalLevel - gemInstance.level - corruptLevel - totalGlobalLevels .. " Levels from Supports", "FONTIN SC")
			end
		elseif totalLevel - gemInstance.level - corruptLevel > 0 then
			tooltip:AddLine(fontSizeBig, colorCodes.MAGIC .. "   +" .. totalLevel - gemInstance.level - corruptLevel .. " Levels from Supports", "FONTIN SC")
		end
	end
	-- gem quality by type
	local isSupport = displayInstance.gemData?.gemType == "Support"
	if not levelRange and addReq and displayInstance.quality > 0 and not isSupport then
		local totalGlobalQuality = 0
		if displayInstance.gemPropertyInfo then
			for i, prop in ipairs(displayInstance.gemPropertyInfo) do
				if prop.value and prop.value.key == "quality" and prop.value.value then
					totalGlobalQuality = totalGlobalQuality + prop.value.value
				end
			end
		end
		totalGlobalQuality = math.floor(totalGlobalQuality)
		local gemQuality = gemInstance.quality
		if gemQuality > 0
		then
			tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. "   Quality: ^7" .. colorCodes.MAGIC .. "+".. gemQuality .. "%", "FONTIN SC")
		end
		if totalGlobalQuality > 0 then
			tooltip:AddLine(fontSizeBig, colorCodes.MAGIC .. "   +" .. totalGlobalQuality .. "% Quality from Global Modifiers", "FONTIN SC")
		end
		local supportQuality = math.floor(displayInstance.quality) - totalGlobalQuality - gemQuality
		if supportQuality > 0 then
			tooltip:AddLine(fontSizeBig, colorCodes.MAGIC .. "   +" .. supportQuality .. "% Quality from Supports", "FONTIN SC")
		end
	end
	if not levelRange and grantedEffect.support then
		if levelStats.manaMultiplier and levelStats.reservationMultiplier and levelStats.manaMultiplier == levelStats.reservationMultiplier then
			tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. string.format("   Cost & Reservation Multiplier: ^7%d%%", levelStats.manaMultiplier + 100), "FONTIN SC")
		elseif levelStats.reservationMultiplier then
			tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. string.format("   Reservation Multiplier: ^7%d%%", levelStats.reservationMultiplier + 100), "FONTIN SC")
		elseif levelStats.manaMultiplier then
			tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. string.format("   Cost Multiplier: ^7%d%%", levelStats.manaMultiplier + 100), "FONTIN SC")
		end
		if levelStats.spiritReservationFlat then
			tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. string.format("   Additional Reservation: ^7%d Spirit", levelStats.spiritReservationFlat), "FONTIN SC")
		end
	else
		if gemInstance.skillMinion and not levelRange then
			if gemInstance.nameSpec:match("^Spectre:") then
				levelStats.spiritReservationFlat = data.spectres[gemInstance.skillMinion].spectreReservation
			elseif gemInstance.nameSpec:match("^Companion:") then
				levelStats.spiritReservationPercent = data.spectres[gemInstance.skillMinion].companionReservation
			end
		end
		if levelStats.spiritReservationFlat then
			tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. string.format("   Reservation: ^7%s Spirit", valueOrRange("spiritReservationFlat")), "FONTIN SC")
		end
		if levelStats.spiritReservationPercent then
			tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. string.format("   Reservation: ^7%s%% Spirit", valueOrRange("spiritReservationPercent", "%.1f")), "FONTIN SC")
		end
		local cost
		for _, res in ipairs(data.costs) do
			if levelStats.cost and levelStats.cost[res.Resource] then
				local first = round(levelStats.cost[res.Resource] / res.Divisor, 2)
				local last = first
				if levelRange and maxStats.cost and maxStats.cost[res.Resource] then
					last = round(maxStats.cost[res.Resource] / res.Divisor, 2)
				end
				local value = first == last and string.format("%g", first) or string.format("(%g-%g)", first, last)
				cost = (cost and (cost .. ", ") or "") .. res.ResourceString:gsub("{0}", value)
			end
		end
		if cost then
			tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. "   Cost: ^7" .. cost, "FONTIN SC")
		end
	end

	if levelStats.cooldown then
		local line = colorCodes.GEMINFO .. string.format("   Cooldown Time: ^7%ss", valueOrRange("cooldown", "%.2f"))
		if levelStats.storedUses and levelStats.storedUses > 1 then
			line = line .. string.format(" (%s uses)", valueOrRange("storedUses"))
		end
		tooltip:AddLine(fontSizeBig, line, "FONTIN SC")
	end
	if levelStats.vaalStoredUses then
		tooltip:AddLine(fontSizeBig, string.format("^x7F7F7FCan Store ^7%d ^x7F7F7FUse (%d Souls)", levelStats.vaalStoredUses, levelStats.vaalStoredUses * levelStats.cost.Soul), "FONTIN SC")
	end
	if levelStats.soulPreventionDuration then
		tooltip:AddLine(fontSizeBig, string.format("^x7F7F7FSoul Gain Prevention: ^7%s sec", valueOrRange("soulPreventionDuration")), "FONTIN SC")
	end
	if gemInstance.gemData.tags.attack then
		if levelStats.attackSpeedMultiplier then
			tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. string.format("   Attack Speed: ^7%s%% of base", valueOrRange("attackSpeedMultiplier", nil, 100)), "FONTIN SC")
		end
		if levelStats.attackTime then
			tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. string.format("   Attack Time: ^7%ss", valueOrRange("attackTime", "%.2f", nil, 1000)), "FONTIN SC")
		end
		if levelStats.baseMultiplier and not hideAttackDamage then
			tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. string.format("   Attack Damage: ^7%s%% of base", valueOrRange("baseMultiplier", "%g", nil, nil, 100)), "FONTIN SC")
		end
	elseif not grantedEffect.hidden then
		if (grantedEffect.castTime or 0) > 0 then
			tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. string.format("   Cast Time: ^7%.2fs", grantedEffect.castTime), "FONTIN SC")
		else
			tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. "   Cast Time: ^7Instant", "FONTIN SC")
		end
	end
	if levelStats.critChance then
		tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. string.format("   Critical Hit Chance: ^7%s%%", valueOrRange("critChance", "%.2f")), "FONTIN SC")
	end
	if not levelRange and addReq then
		local reqLevel = grantedEffect.levels[gemInstance.level] and grantedEffect.levels[gemInstance.level].levelRequirement or 1
		build:AddRequirementsToTooltip(tooltip, reqLevel,
			calcLib.getGemStatRequirement(reqLevel, gemInstance.gemData.reqStr, grantedEffect.support),
			calcLib.getGemStatRequirement(reqLevel, gemInstance.gemData.reqDex, grantedEffect.support),
			calcLib.getGemStatRequirement(reqLevel, gemInstance.gemData.reqInt, grantedEffect.support))
	end
	if gemInstance.gemData.weaponRequirements and not grantedEffect.hidden then
		tooltip:AddLine(fontSizeBig, "   ^x7F7F7FRequires: ^7" .. gemInstance.gemData.weaponRequirements, "FONTIN SC")
	end
	tooltip.center = true
	if grantedEffect.description then
		tooltip:AddSeparator(10)
		tooltip:AddLine(fontSizeBig, colorCodes.GEMDESCRIPTION .. grantedEffect.description, "FONTIN ITALIC")
	end
	if displayInstance.corrupted == true then
		tooltip:AddSeparator(10)
		tooltip:AddLine(fontSizeBig, colorCodes.NEGATIVE .. "Corrupted", "FONTIN SC")
	end
end

local function addAttackDamage(tooltip, levels, level, levelRange)
	local fontSizeBig = getFontSizes()
	local first = (levels[level] or levels[1] or { }).baseMultiplier
	if first then
		local last = levelRange and levels[20] and levels[20].baseMultiplier or first
		local value = first == last and string.format("%g", first * 100) or string.format("(%g-%g)", first * 100, last * 100)
		tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. "Attack Damage: ^7" .. value .. "%", "FONTIN SC")
	end
end

local function addStatSetInfo(tooltip, build, gemInstance, grantedEffect, statSet, noLabel, index, levelRange)
	local fontSizeBig, fontSizeTitle = getFontSizes()
	local displayInstance = getDisplayInstance(gemInstance)
	local includeAltQualityStats = build.calcsTab.mainEnv.modDB:Flag(nil, "GemlingQuality")
	local statSetLevel = statSet.levels[levelRange and gemInstance.level or displayInstance.level] or statSet.levels[1] or { }
	if not (index == 1 and statSet.label == grantedEffect.name) and statSet.label ~= "" and not noLabel then
		tooltip:AddSeparator(10)
		tooltip:AddLine(fontSizeTitle, colorCodes.GEM .. statSet.label, "FONTIN SC")
		tooltip:AddSeparator(10)
	end
	if statSetLevel.critChance then
		tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. string.format("Critical Hit Chance: ^7%.2f%%", statSetLevel.critChance), "FONTIN SC")
	end
	addAttackDamage(tooltip, statSet.levels, levelRange and gemInstance.level or displayInstance.level, levelRange)
	if build.data.describeStats then
		if not noLabel then tooltip:AddSeparator(10) end
		local stats
		if levelRange then
			-- Passive tree granted skills are not real gem instances, so show how their stats scale from level 1 to 20.
			local copiedInstance = copyTable(gemInstance, true)
			copiedInstance.quality = 0
			copiedInstance.level = 20
			local statsLevel20 = calcLib.buildSkillInstanceStats(copiedInstance, grantedEffect, statSet, includeAltQualityStats)
			copiedInstance.level = 1
			stats = calcLib.buildSkillInstanceStats(copiedInstance, grantedEffect, statSet, includeAltQualityStats)
			for statName, min in pairs(stats) do
				stats[statName] = { min = min, max = statsLevel20[statName] or min }
			end
		else
			stats = calcLib.buildSkillInstanceStats(displayInstance, grantedEffect, statSet, includeAltQualityStats)
		end
		local descriptions, lineMap = build.data.describeStats(stats, statSet.statDescriptionScope)
		local altQualityStatColor = { }
		if includeAltQualityStats then
			for _, stat in ipairs(grantedEffect.altQualityStats or { }) do
				altQualityStatColor[stat[1]] = colorCodes.ENCHANTED
			end
		end
		for i, line in ipairs(descriptions) do
			local stat = lineMap[line]
			addDescriptionLine(tooltip, build, statSet, line, stat, i, stat and altQualityStatColor[stat])
		end
	end
end

local function addEffectStats(tooltip, build, gemInstance, grantedEffect, noLabel, levelRange)
	for idx, statSet in ipairs(grantedEffect.statSets) do
		addStatSetInfo(tooltip, build, gemInstance, grantedEffect, statSet, noLabel, idx, levelRange)
	end
end

local function isSupportEmpty(build, gemInstance, grantedEffect)
	for _, statSet in ipairs(grantedEffect.statSets) do
		local stats = calcLib.buildSkillInstanceStats(getDisplayInstance(gemInstance), grantedEffect, statSet)
		if build.data.describeStats(stats, statSet.statDescriptionScope)[1] then
			return false
		end
	end
	return true
end

local function getSkillTabs(build, gemInstance)
	local gemData = gemInstance.gemData
	local skillTabs = { }
	for _, effect in ipairs(gemData.grantedEffectList) do
		local isMain = effect == gemData.grantedEffect
		if effect.statSets[1] and (isMain and not (effect.support and isSupportEmpty(build, gemInstance, effect)) or not isMain and not effect.support) then
			local context = effect.supportContext and " (" .. effect.supportContext:gsub("^%l", string.upper) .. ")" or ""
			local setLabels = { }
			for index, statSet in ipairs(effect.statSets) do
				local label = effect.supportContext and statSet.label:gsub("%s*%b()$", "") or statSet.label
				setLabels[index] = label ~= "" and label or gemData.name
			end
			local label = setLabels[2] and effect.name ~= "" and effect.name or setLabels[1]
			if isMain and effect.support then
				label = "Support"
			end
			skillTabs[#skillTabs + 1] = { label = label .. context, effect = effect, setLabels = setLabels }
		end
	end
	return skillTabs
end

local function addSkillTabs(tooltip, build, gemInstance, skillTabs, levelRange)
	local gemData = gemInstance.gemData
	tooltip:AddSeparator(10)
	if skillTabs[2] then
		local labels = { }
		for i, skillTab in ipairs(skillTabs) do
			labels[i] = skillTab.label
		end
		tooltip:AddTabs(labels, gemData)
	end
	for i, skillTab in ipairs(skillTabs) do
		local effect = skillTab.effect
		local hasSubTabs = skillTab.setLabels[2] ~= nil
		tooltip.tab = i
		if effect ~= gemData.grantedEffect then
			addGrantedEffectInfo(tooltip, build, gemInstance, effect, nil, levelRange, hasSubTabs)
			tooltip:AddSeparator(10)
		end
		if hasSubTabs then
			tooltip:AddTabs(skillTab.setLabels, gemData)
		end
		for index, statSet in ipairs(effect.statSets) do
			if hasSubTabs then
				tooltip.subTab = index
				if index == 1 and gemData.tags.attack then
					addAttackDamage(tooltip, effect.levels, levelRange and 1 or getDisplayInstance(gemInstance).level, levelRange)
				end
			end
			addStatSetInfo(tooltip, build, gemInstance, effect, statSet, true, index, levelRange)
		end
		tooltip.subTab = nil
	end
	tooltip.tab = nil
	for _, additional in ipairs(gemData.additionalGrantedEffects) do
		if additional.support then
			tooltip:AddSeparator(10)
			addEffectStats(tooltip, build, gemInstance, additional, true, levelRange)
		end
	end
end

local function addQualityRangeInfo(tooltip, build, grantedEffect, addedHeader, includeAltQualityStats)
	-- Quality ranges are tree-only. SkillsTab shows the 20 quality value separately, but tree nodes need the 0-20 range inline.
	local qualityStats = { }
	for _, stat in ipairs(grantedEffect.qualityStats or { }) do
		qualityStats[#qualityStats + 1] = { stat = stat[1], value = stat[2], statSetIndexes = stat[3], color = colorCodes.MAGIC }
	end
	if includeAltQualityStats then
		for _, stat in ipairs(grantedEffect.altQualityStats or { }) do
			qualityStats[#qualityStats + 1] = { stat = stat[1], value = stat[2], statSetIndexes = stat[3], color = colorCodes.ENCHANTED }
		end
	end
	if #qualityStats == 0 then
		return addedHeader
	end
	local fontSizeBig = getFontSizes()
	local lineIndex = 1
	for _, stat in ipairs(qualityStats) do
		if stat.stat and stat.value then
			local stats = { [stat.stat] = 20 * stat.value }
			local statSet = grantedEffect.statSets[(stat.statSetIndexes[1] or 0) + 1] or grantedEffect.statSets[1]
			local descriptions, lineMap = build.data.describeStats(stats, statSet.statDescriptionScope, true)
			for _, line in ipairs(descriptions) do
				local statName = lineMap[line] or stat.stat
				if not addedHeader then
					tooltip:AddLine(fontSizeBig, "\n^7Additional Effects From Quality:", "FONTIN SC")
					addedHeader = true
				end
				-- Let StatDescriber format the real 20 quality value, then turn only the displayed value into a 0-20 quality range.
				line = line:gsub("([%+%-]?%d+%.?%d*)", function(value)
					local sign = value:sub(1, 1)
					if sign == "+" or sign == "-" then
						return sign .. "(0-" .. value:sub(2) .. ")"
					end
					return "(0-" .. value .. ")"
				end, 1)
				addDescriptionLine(tooltip, build, statSet, line, statName, lineIndex, stat.color)
				lineIndex = lineIndex + 1
			end
		end
	end
	return addedHeader
end

function GemTooltip.AddGemTooltip(tooltip, build, gemInstance, options)
	options = options or { }
	local fontSizeBig, fontSizeTitle = getFontSizes()
	local levelRange = options.levelRange
	tooltip.center = false
	tooltip.color = colorCodes.GEM
	tooltip.minWidth = 600
	tooltip.maxWidth = m_min(tooltip.maxWidth or 600, 600)
	tooltip.tooltipHeader = "GEM"
	tooltip.gemIcon = gemInstance.gemData.grantedEffect.icon
	tooltip.gemBackground = gemInstance.gemData.grantedEffect.id

	local grantedEffect = gemInstance.gemData.grantedEffect
	local additionalEffects = gemInstance.gemData.additionalGrantedEffects

	if grantedEffect.isLineage then
		tooltip.isUniqueGem = true
	end

	local iconNameIndent = "            "
	local iconTagIndent = "                  "
	if grantedEffect.support then
		iconNameIndent = "    "
	 	iconTagIndent = "      "
	end

	if grantedEffect.name:match("^Spectre:") or grantedEffect.name:match("^Companion:") then
		tooltip:AddLine(fontSizeTitle, colorCodes.GEM .. iconNameIndent .. (gemInstance.displayEffect and gemInstance.displayEffect.nameSpec or gemInstance.gemData.name), "FONTIN SC")
	else
		tooltip:AddLine(fontSizeTitle, colorCodes.GEM .. iconNameIndent .. gemInstance.gemData.name, "FONTIN SC")
	end
	tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. iconTagIndent .. gemInstance.gemData.gemType, "FONTIN SC")
	tooltip:AddSeparator(8)
	if grantedEffect.legacy then
		tooltip:AddLine(fontSizeBig, colorCodes.WARNING .. "   Legacy Gem", "FONTIN SC")
		tooltip:AddLine(fontSizeBig, colorCodes.WARNING .. "   Gem only exists in Standard League", "FONTIN SC")
	end
	if gemInstance.gemData.tagString ~= "" then
		tooltip:AddLine(fontSizeBig, "   ^x7F7F7F" .. gemInstance.gemData.tagString, "FONTIN")
	end
	if gemInstance.gemData.gemFamily then
		tooltip:AddLine(fontSizeBig, colorCodes.GEMINFO .. "   Category: ^7" .. gemInstance.gemData.gemFamily, "FONTIN SC")
	end
	-- Default mode preserves the old GemSelectControl tooltip. levelRange is only for passive-tree granted skills.
	local skillTabs = options.showTabs and getSkillTabs(build, gemInstance) or { }
	local showTabs = #skillTabs > 1 or skillTabs[1] and skillTabs[1].setLabels[2] ~= nil
	addGrantedEffectInfo(tooltip, build, gemInstance, grantedEffect, true, levelRange, showTabs and grantedEffect.statSets[2] ~= nil)
	if showTabs then
		addSkillTabs(tooltip, build, gemInstance, skillTabs, levelRange)
	else
		addEffectStats(tooltip, build, gemInstance, grantedEffect, nil, levelRange)

		for _, additional in ipairs(additionalEffects or { }) do
			if not additional.support then
				if additional.name ~= "" then
					tooltip:AddSeparator(10)
					tooltip:AddLine(fontSizeTitle, colorCodes.GEM .. additional.name, "FONTIN SC")
				end
				tooltip:AddSeparator(10)
				addGrantedEffectInfo(tooltip, build, gemInstance, additional, nil, levelRange)
				addEffectStats(tooltip, build, gemInstance, additional, nil, levelRange)
			else
				addEffectStats(tooltip, build, gemInstance, additional, true, levelRange)
			end
		end
	end

	if options.includeQualityRange then
		local addedHeader
		local includeAltQualityStats = build.calcsTab.mainEnv.modDB:Flag(nil, "GemlingQuality")
		addedHeader = addQualityRangeInfo(tooltip, build, grantedEffect, addedHeader, includeAltQualityStats)
		for _, effect in ipairs(additionalEffects or { }) do
			addedHeader = addQualityRangeInfo(tooltip, build, effect, addedHeader, includeAltQualityStats)
		end
	end

	if grantedEffect.flavourText and main.showFlavourText then
		tooltip:AddSeparator(10)
		for _, line in ipairs(grantedEffect.flavourText) do
			tooltip:AddLine(fontSizeBig, colorCodes.UNIQUE .. line, "FONTIN SC ITALIC")
		end
	end
	if showTabs then
		tooltip:AddSeparator(10)
		tooltip:AddLine(14, colorCodes.TIP .. "Tip: Hold Alt and click a tab to see that part of the skill.")
	end
	if options.includeBuildPlannerNote then
		tooltip:AddSeparator(10)
		tooltip:AddLine(14, colorCodes.TIP .. "Shift + Right-Click to add a build note (PoE2 .build export)")
		if gemInstance.note and gemInstance.note ~= "" then
			tooltip:AddBuildPlannerNote(14, gemInstance.note, "^7Note: ")
		end
	end
end

return GemTooltip
