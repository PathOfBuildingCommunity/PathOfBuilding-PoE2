-- Path of Building
--
-- Module: Item Tools
-- Various functions for dealing with items.
--
local t_insert = table.insert
local t_remove = table.remove
local m_min = math.min
local m_max = math.max
local m_floor = math.floor

itemLib = { }

-- Squires can only equip shields and non-talisman melee weapons
function itemLib.canEquipMinionWeapon(minionType, item)
	if minionType ~= "Squire" or item.base.tags.shield then
		return true
	end
	local info = data.weaponTypeInfo[item.type]
	return item.base.weapon and info and info.melee and item.type ~= "Talisman"
end

local function getCharacterMeleeSkillClass(item)
	local base = item and item.base
	if base and base.type == "Buckler" then
		return "Buckler"
	elseif base and base.type == "Targe" then
		return "Targe"
	elseif base and base.type == "Crest Shield" then
		return "CrestShield"
	elseif base and base.type == "Tower Shield" then
		return "TowerShield"
	elseif base and base.type == "Quarterstaff" then
		return "Warstaff"
	elseif base and base.type == "Trap" then
		-- CharacterMeleeSkills uses the game's item class ID for traps.
		return "TrapTool"
	elseif base and base.weapon then
		return base.subType or base.type
	end
	return "Unarmed"
end

-- The weapon set owns one implicit. Additional distinct grants stay on the item.
function itemLib.getImplicitDisplaySkill(item, skills)
	for _, modLine in ipairs(item.implicitModLines) do
		local display = skills[modLine.line:lower()]
		if display and item:CheckModLineVariant(modLine) then
			return display, modLine.disabled
		end
	end
end

local function getDisplaySkill(item)
	local skills = item and item.base and data.characterSkillDisplayMods[item.base.type]
	if not skills then return end
	-- Keep a distinct implicit, but never add the same skill twice or infer a
	-- missing base grant when a custom item already supplies a replacement.
	local implicit, disabled = itemLib.getImplicitDisplaySkill(item, skills)
	for _, skill in ipairs(item.grantedSkills) do
		local effect = data.skills[skill.skillId]
		local display = effect and skills["grants skill: " .. effect.name:lower()]
		if display and (not implicit or display == implicit) then
			return display, true, true
		end
	end
	if implicit then return implicit, disabled end
	-- Imports and saved items may omit the built-in skill.
	for _, line in ipairs(item.base.implicitLines) do
		local display = skills[line:lower()]
		if display then return display end
	end
end

local noDefaultSkills = { }

-- Never edit the shared lists from CharacterMeleeSkills. A display mod can
-- suppress a disabled grant or add a skill specific to an individual base.
local function applyDisplaySkill(skills, display, disabled)
	if not display.gem then return skills end
	if disabled then
		local index = isValueInArray(skills, display.gem)
		if index then
			skills = copyTable(skills, true)
			t_remove(skills, index)
		end
	elseif not display.fromWeaponPair then
		skills = copyTable(skills, true)
		t_insert(skills, display.gem)
	end
	return skills
end

-- A specific weapon pair replaces the main-hand fallback. The off-hand skill is independent.
function itemLib.getDefaultSkills(mainItem, offItem)
	local mainType = getCharacterMeleeSkillClass(mainItem)
	local offType = getCharacterMeleeSkillClass(offItem)
	local skills = data.characterMeleeSkills[mainType]
	local mainSkills = skills and (skills[offType] or skills.Any) or noDefaultSkills
	local offSkills = data.characterMeleeSkills.Any[offType] or noDefaultSkills
	local mainDisplay, mainDisabled, mainGranted = getDisplaySkill(mainItem)
	local offDisplay, offDisabled = getDisplaySkill(offItem)
	if mainDisplay and (not mainDisplay.offHandOnly or mainGranted) then
		mainSkills = applyDisplaySkill(mainSkills, mainDisplay, mainDisabled)
	end
	if offItem and offItem.base.tags.shield then
		-- Legacy and runemastered shields can override their class's grant.
		if not offDisplay or offDisabled then
			offSkills = noDefaultSkills
		elseif offDisplay.gem ~= offSkills[1] then
			offSkills = { offDisplay.gem }
		end
	elseif offDisplay then
		-- Dual-wield skills can belong to the main-hand pair despite appearing on the off hand.
		if offDisplay.offHandOnly and offDisplay.fromWeaponPair and isValueInArray(mainSkills, offDisplay.gem) then
			mainSkills = applyDisplaySkill(mainSkills, offDisplay, offDisabled)
		else
			offSkills = applyDisplaySkill(offSkills, offDisplay, offDisabled)
		end
	end
	return mainSkills, offSkills, mainDisplay, offDisplay
end

local runeforgedPrefixes = { "Runeforged", "Runemastered", "Runefather's" }
function itemLib.getRuneforgedPrefix(baseName)
	for _, prefix in ipairs(runeforgedPrefixes) do
		if baseName:sub(1, #prefix + 1) == prefix .. " " then
			return prefix
		end
	end
end

local function addRuneforgingBaseMappings(item, bases)
	-- Older records can omit the current variant's base tag and rely on the header.
	-- Make that fallback explicit so switching back from a crafted base is stable.
	local currentBaseLine = item.baseLines[item.baseName]
	if item.variantList and not item:UsesVersionedOrGroupedVariants() and currentBaseLine.variantList then
		for variantId in ipairs(item.variantList) do
			local hasBase = false
			for _, baseLine in pairs(item.baseLines) do
				if not baseLine.variantList or baseLine.variantList[variantId] then
					hasBase = true
					break
				end
			end
			if not hasBase then
				currentBaseLine.variantList[variantId] = true
			end
		end
	end
	for _, baseLine in pairs(item.baseLines) do
		baseLine.baseVariantList = { [1] = true }
	end
	item.baseList = { }
	item.baseTypeIds = { }
	for baseId, base in ipairs(bases) do
		t_insert(item.baseList, base.variantName)
		item.baseTypeIds[baseId] = base.base.id
		if baseId > 1 then
			-- Same name crafts share one base line. Parsing resolves them from their implicits
			item.baseLines[base.name] = item.baseLines[base.name] or { line = base.name, baseVariantList = {} }
			item.baseLines[base.name].baseVariantList[baseId] = true
		end
	end
end

local function addRuneforgingImplicits(item, bases)
	local originalBaseImplicits = { }
	for line in (item.base.implicit or ""):gmatch("[^\n]+") do
		originalBaseImplicits[line] = true
	end
	-- A legacy implicit can match a craft that still needs the line on newer versions.
	-- An empty set means the item already supplies it on every version.
	local missingVersions = { }
	for _, modLine in ipairs(item.implicitModLines) do
		local missing = missingVersions[modLine.line]
		if not modLine.versionList then
			missingVersions[modLine.line] = { }
		else
			if not missing then
				missing = { }
				for version in ipairs(item.versionList) do
					missing[version] = true
				end
				missingVersions[modLine.line] = missing
			end
			for version in pairs(modLine.versionList) do
				missing[version] = nil
			end
		end
	end
	-- Only update original lines below, not the crafted implicits appended here.
	local originalImplicitCount = #item.implicitModLines
	for baseId = 2, #bases do
		local baseData = bases[baseId].base
		local craftImplicits = { }
		local implicitIndex = 0
		for line in (baseData.implicit or ""):gmatch("[^\n]+") do
			implicitIndex += 1
			craftImplicits[line] = true
			-- Add only new base implicits; keep existing unique overrides intact.
			local versions = missingVersions[line]
			if not originalBaseImplicits[line] and (not versions or next(versions)) then
				t_insert(item.implicitModLines, {
					line = line,
					versionList = versions,
					range = 1,
					modTags = baseData.implicitModTypes and baseData.implicitModTypes[implicitIndex],
					baseVariantList = { [baseId] = true },
				})
			end
		end
		-- Original base implicits apply only to choices that still include them.
		-- Other unique implicits retain their existing selection tags and rolls.
		for modIndex = 1, originalImplicitCount do
			local modLine = item.implicitModLines[modIndex]
			if originalBaseImplicits[modLine.line] then
				modLine.baseVariantList = modLine.baseVariantList or { [1] = true }
				modLine.baseVariantList[baseId] = craftImplicits[modLine.line]
			end
		end
	end
end

-- Add database crafting choices without discarding legacy bases or unique implicits.
function itemLib.addRuneforgingBaseVariants(item)
	if item.rarity ~= "UNIQUE" or not item.base or (item.baseList and next(item.baseList)) then
		return
	end
	-- Choice 1 always represents the original item, including its legacy bases.
	local bases = { { name = item.baseName, base = item.base, variantName = "Regular Base" } }
	local seenBases = { [item.base.id] = true }
	local craftBases = {}
	for _, craft in ipairs(data.runeforgingCrafts[item.baseName] or { }) do
		local base = data.itemBases[craft.baseTypeId]
		if base and not seenBases[base.id] then
			seenBases[base.id] = true
			t_insert(craftBases, base)
		end
	end
	for _, base in ipairs(craftBases) do
		local variantName = itemLib.getRuneforgedPrefix(base.name) or base.name
		local sameName = {}
		for _, other in ipairs(craftBases) do
			if other.name == base.name then
				t_insert(sameName, other)
			end
		end
		if #sameName > 1 then
			variantName = variantName .. ": " .. data.getItemBaseDistinction(base, sameName)
		end
		t_insert(bases, { name = base.name, base = base, variantName = variantName })
	end
	if #bases == 1 then
		return
	end

	addRuneforgingBaseMappings(item, bases)
	addRuneforgingImplicits(item, bases)
	item.selectedBase = 1
	item:BuildAndParseRaw()
end

-- Apply a value scalar to the first n of any numbers present
function itemLib.applyValueScalar(line, valueScalar, baseValueScalar, numbers, precision)
	if not (valueScalar and type(valueScalar) == "number") then
		valueScalar = 1
	end
	if valueScalar ~= 1 or (baseValueScalar and baseValueScalar ~= 1) then
		if precision then
			return line:gsub("(%d+%.?%d*)", function(num)
				local power = 10 ^ precision
				local numVal = tonumber(num)
				if baseValueScalar then
					numVal = round(numVal * baseValueScalar * power) / power
				end
				numVal = m_floor(numVal * valueScalar * power) / power
				return tostring(numVal)
			end, numbers)
		else
			return line:gsub("(%d+)([^%.])", function(num, suffix)
				local numVal = tonumber(num)
				if baseValueScalar then
					numVal = round(num * baseValueScalar)
				end
				numVal = m_floor(numVal * valueScalar + 0.001)
				return tostring(numVal)..suffix
			end, numbers)
		end
	end
	return line
end

-- precision is express a multiplier/divide and displayPrecision is expressed as decimal precision on rounding.
-- ifRequired determines whether trailing zeros are displayed or not.
function itemLib.formatValue(value, baseValueScalar, valueScalar, precision, displayPrecision, ifRequired)
	value = roundSymmetric(value * precision) -- resolve range to internal value
	if baseValueScalar and baseValueScalar ~= 1 then value = alwaysPositiveRound(value * baseValueScalar) end -- apply corrupted mult
	if valueScalar and valueScalar ~= 1 then value = floorSymmetric(value * valueScalar) end -- apply modifier magnitude
	value = value / precision -- convert back to display space
	if displayPrecision then value = roundSymmetric(value, displayPrecision) end -- presentation
	if displayPrecision and not ifRequired then -- whitespace is needed
		return string.format("%."..displayPrecision.."f", value)
	elseif displayPrecision then
		return tostring(value, displayPrecision)
	else
		return tostring(roundSymmetric(value,  precision and m_min(2, m_floor(math.log(precision, 10) + 0.001)) or 2)) -- max decimals ingame is 2
	end
end

local antonyms = {
	["increased"] = "reduced",
	["reduced"] = "increased",
	["more"] = "less",
	["less"] = "more",
}

local function antonymFunc(num, word)
	local antonym = antonyms[word]
	return antonym and (num.." "..antonym) or ("-"..num.." "..word)
end

function itemLib.isZeroValueLine(line)
	return line:match("^%+?0%%? ") or (line:match(" %+?0%%? ") and not line:match("0 to [1-9]") and not line:match("0%% to %d+%%")) or line:match(" 0%-0 ") or line:match(" 0 to 0 ")
end

local function replaceNthInstance(input, pattern, replacement, n)
	local count = 0
	return input:gsub(pattern, function(match)
		count = count + 1
		if count == n then
			return replacement
		else
			return match
		end
	end)
end
-- check combinations recursively largest to smallest
local function checkSubstitutionCombinations(i, numSubstitutions, indices, line, values)
	if #indices == numSubstitutions then
		local modifiedLine = line
		local substituted = 0
		for _, i in ipairs(indices) do
			modifiedLine = replaceNthInstance(modifiedLine, "#", values[i], i - substituted)
			substituted = substituted + 1
		end

		-- Check if the modified line matches any scalability data
		local key = modifiedLine:gsub("+#", "#")
		if data.modScalability[key] then
			-- Return modified line and remaining values (those not substituted)
			local remainingValues = {}
			local used = {}
			for _, index in ipairs(indices) do
				used[index] = true
			end
			for i, value in ipairs(values) do
				if not used[i] then
					table.insert(remainingValues, value)
				end
			end
			return modifiedLine, remainingValues
		end
		return
	end
	for j = i, #values do
		table.insert(indices, j)
		local modifiedLine, remainingValues = checkSubstitutionCombinations(j + 1, numSubstitutions, indices, line, values)
		if modifiedLine then
			return modifiedLine, remainingValues
		end
		table.remove(indices)
	end
end

-- A number such as 5, -5 or 1.5
itemLib.numberPattern = "%-?%d+%.?%d*"
-- A range such as (5-8) or (-10--5)
itemLib.rangePattern = "%(" .. itemLib.numberPattern .. "%-" .. itemLib.numberPattern .. "%)"
-- Line flags that are kept on crafted affixes
itemLib.affixFlags = { "fractured", "desecrated", "crafted" }

-- Returns where a value rolled within its range, from 0 to 1
function itemLib.getRollRange(value, min, max)
	value, min, max = tonumber(value), tonumber(min), tonumber(max)
	return max > min and round((value - min) / (max - min), 6) or 0.5
end

-- Returns the range of each line of a mod, and the number of values that roll in the mod
-- A single range applies to every value, while a list of ranges has one range for each value, continuing across the lines
function itemLib.getModLineRanges(mod, range)
	local lineRanges = { }
	local rollCount = 0
	for i, line in ipairs(mod) do
		local _, lineRollCount = line:gsub(itemLib.rangePattern, "")
		if type(range) == "table" then
			lineRanges[i] = { unpack(range, rollCount + 1, rollCount + lineRollCount) }
		else
			lineRanges[i] = range
		end
		rollCount = rollCount + lineRollCount
	end
	return lineRanges, rollCount
end

-- Returns the mods that can be crafted on items of a base
function itemLib.getAffixPool(base)
	return data.itemMods[base.type] or data.itemMods.Item
end

-- Returns the lines that a mod line can roll as when its value is shown as a name, e.g. "Legacy of (1-14)"
-- Each option has the value as index and the line with the name filled in
function itemLib.getLookupOptions(line)
	local key = line:gsub(itemLib.rangePattern, "#"):gsub("%d+", "#")
	local _, count = key:gsub("#", "")
	local scalability = count == 1 and data.modScalability[key]
	local formats = scalability and scalability[1] and scalability[1].formats
	local lookup = formats and data.statLookups[formats[1]]
	if not lookup then
		return
	end
	local min, max = line:match("%((%d+)%-(%d+)%)")
	min = tonumber(min or line:match("%d+"))
	local options = { }
	for index = min, tonumber(max) or min do
		local name = lookup[index]
		if name then
			t_insert(options, { index = index, line = key:gsub("#", function() return name end) })
		end
	end
	return options
end

-- Creates a mod line for line number index of a mod
function itemLib.newModLine(mod, index, line)
	local modLine = { line = line, order = mod.statOrder[index], type = mod.type, modTags = mod.modTags or { }, unscalable = mod.unscalable }
	if mod.type == "Prefix" or mod.type == "Suffix" then
		modLine[mod.type:lower()] = true
	end
	return modLine
end

-- Apply range value (0 to 1) to a modifier that has a range: "(x-x)" or "(x-x) to (x-x)"
---@param line string
---@param range number|number[]
---@param valueScalar number?
---@param baseValueScalar number?
function itemLib.applyRange(line, range, valueScalar, baseValueScalar)
	-- stripLines down to # in place of any number and store numbers inside values also remove all + signs are kept if value is positive
	local values = {}
	local rangeIndex = 0
	local ranges = type(range) == "table" and range
	local strippedLine = line:gsub("([%+-]?)%((%-?%d+%.?%d*)%-(%-?%d+%.?%d*)%)", function(sign, min, max)
			rangeIndex = rangeIndex + 1
			local valueRange = ranges and (ranges[rangeIndex] or 0.5) or range
			local value = min + valueRange * (tonumber(max) - min)
			if sign == "-" then value = value * -1 end
			return (sign == "+" and value > 0) and sign .. tostring(value) or tostring(value)
		end)
		:gsub("%-(%d+%.?%d*%%) (%a+)", antonymFunc)
		:gsub("(%-?%d+%.?%d*)", function(value)
			t_insert(values, value)
			return "#"
		end)

	--- Takes a completely strippedLine where all values and ranges are replaced with a # + signs are kept for consistency upon re-substitution.
	--- This will then substitute back in the values until a line in scalabilityData is found this start with substituting everything and until none.
	--- This means if there is a more generic mod that might be scalable on both parameters but their is a narrower one that isn't it won't be scaled.
	---@param line the modLine stripped of all values and ranges replaced by #
	---@param values all values present in the modLine
	---@return scalableLine line with only scalableValues replaced with #
	---@return scalableValues values which can be scaled and added into scalableLine in place of a #
	local function findScalableLine(line, values)
		local indices
		for i = #values, 1, -1 do
			indices = wipeTable(indices)
			local modifiedLine, remainingValues = checkSubstitutionCombinations(1, i, indices, line, values)
			if modifiedLine then
				return modifiedLine, remainingValues
			end
		end

		-- Check scalability with 0 substitutions
		local key = line:gsub("+#", "#")
		if data.modScalability[key] then
			return line, values
		end

		return
	end

	local scalableLine, scalableValues = findScalableLine(strippedLine, values)

	if scalableLine then -- found scalability data
		for i, scalability in ipairs(data.modScalability[scalableLine:gsub("+#", "#")]) do
			local precision
			local displayPrecision
			local ifRequired
			if scalability.formats then
				for _, format in ipairs(scalability.formats) do
					if format == "divide_by_two_0dp" then
						precision = 2
						displayPrecision = 0
						ifRequired = true
					elseif format == "divide_by_three" then
						precision = 3
					elseif format == "divide_by_four" then
						precision = 4
					elseif format == "divide_by_five" then
						precision = 5
					elseif format == "divide_by_six" then
						precision = 6
					elseif format == "divide_by_ten_0dp" then
						precision = 10
						displayPrecision = 0
					elseif format == "divide_by_ten_1dp" then
						precision = 10
						displayPrecision = 1
					elseif format == "divide_by_ten_1dp_if_required" then
						precision = 10
						displayPrecision = 1
						ifRequired = true
					elseif format == "divide_by_twelve" then
						precision = 12
					elseif format == "divide_by_fifteen_0dp" then
						precision = 15
						displayPrecision = 0
					elseif format == "divide_by_twenty" then
						precision = 20
					elseif format == "divide_by_twenty_then_double_0dp" then -- might be incorrect?
						precision = 10
						displayPrecision = 0
					elseif format == "divide_by_one_hundred" or format == "divide_by_one_hundred_and_negate" then
						precision = 100
					elseif format == "divide_by_one_hundred_0dp" then
						precision = 100
						displayPrecision = 0
					elseif format == "divide_by_one_hundred_1dp" then
						precision = 100
						displayPrecision = 1
					elseif format == "divide_by_one_hundred_2dp" then
						precision = 100
						displayPrecision = 2
					elseif format == "divide_by_one_hundred_2dp_if_required" then
						precision = 100
						displayPrecision = 2
						ifRequired = true
					elseif format == "divide_by_one_thousand" then
						precision = 1000
					elseif format == "divide_by_ten_thousand_1dp" then
						precision = 10000
						displayPrecision = 1
					elseif format == "per_minute_to_per_second" then
						precision = 60
					elseif format == "per_minute_to_per_second_0dp" then
						precision = 60
						displayPrecision = 0
					elseif format == "per_minute_to_per_second_1dp" then
						precision = 60
						displayPrecision = 1
					elseif format == "per_minute_to_per_second_2dp" then
						precision = 60
						displayPrecision = 2
					elseif format == "per_minute_to_per_second_2dp_if_required" then
						precision = 60
						displayPrecision = 2
						ifRequired = true
					elseif format == "milliseconds_to_seconds" then
						precision = 1000
					elseif format == "milliseconds_to_seconds_halved" then
						precision = 1000
					elseif format == "milliseconds_to_seconds_0dp" then
						precision = 1000
						displayPrecision = 0
					elseif format == "milliseconds_to_seconds_1dp" then
						precision = 1000
						displayPrecision = 1
					elseif format == "milliseconds_to_seconds_2dp" then
						precision = 1000
						displayPrecision = 2
					elseif format == "locations_to_metres" then
						precision = 10
						displayPrecision = 1
					elseif format == "milliseconds_to_seconds_2dp_if_required" then
						precision = 1000
						displayPrecision = 2
						ifRequired = true
					elseif format == "deciseconds_to_seconds" then
						precision = 10
					end
				end
			end
			if scalability.isScalable and ((baseValueScalar and baseValueScalar ~= 1) or (valueScalar and valueScalar ~= 1)) then
				scalableValues[i] = itemLib.formatValue(scalableValues[i], baseValueScalar, valueScalar, precision or 1, displayPrecision, ifRequired)
			else
				scalableValues[i] = itemLib.formatValue(scalableValues[i], 1, 1, precision or 1, displayPrecision, ifRequired)
			end
		end
		for _, replacement in ipairs(scalableValues) do
			scalableLine = scalableLine:gsub("#", replacement, 1)
		end
		return scalableLine
	else -- fallback to old method for determining scalability
		-- ConPrintf("Couldn't find scalability data falling back to old implementation: %s", strippedLine)
		local precisionSame = true
		-- Create a line with ranges removed to check if the mod is a high precision mod.
		local testLine = not line:find("-", 1, true) and line or
			line:gsub("(%+?)%((%-?%d+%.?%d*)%-(%-?%d+%.?%d*)%)",
			function(plus, min, max)
				min = tonumber(min)
				local maxPrecision = min + range * (tonumber(max) - min)
				local minPrecision = m_floor(maxPrecision + 0.5)
				if minPrecision ~= maxPrecision then
					precisionSame = false
				end
				return (minPrecision < 0 and "" or plus) .. tostring(minPrecision)
			end)
			:gsub("%-(%d+%%) (%a+)", antonymFunc)

		if precisionSame and (not valueScalar or valueScalar == 1) and (not baseValueScalar or baseValueScalar == 1)then
			return testLine
		end

		local precision = nil
		local modList, extra = modLib.parseMod(testLine)
		if modList and not extra then
			for _, mod in pairs(modList) do
				local subMod = mod
				if type(mod.value) == "table" and mod.value.mod then
					subMod = mod.value.mod
				end
				if type(subMod.value) == "number" and data.highPrecisionMods[subMod.name] and data.highPrecisionMods[subMod.name][subMod.type] then
					precision = data.highPrecisionMods[subMod.name][subMod.type]
				end
			end
		end
		if not precision and line:match("(%d+%.%d*)") then
			precision = data.defaultHighPrecision
		end
		local numbers = 0
		line = line:gsub("(%+?)%((%-?%d+%.?%d*)%-(%-?%d+%.?%d*)%)",
			function(plus, min, max)
				numbers = numbers + 1
				local power = 10 ^ (precision or 0)
				local numVal = m_floor((tonumber(min) + range * (tonumber(max) - tonumber(min))) * power + 0.5) / power
				return (numVal < 0 and "" or plus) .. tostring(numVal)
			end)
			:gsub("%-(%d+%%) (%a+)", antonymFunc)

		if numbers == 0 and line:match("(%d+%.?%d*)%%? ") then --If a mod contains x or x% and is not already a ranged value, then assume only the first number will be scalable.
			numbers = 1
		end

		return itemLib.applyValueScalar(line, valueScalar, baseValueScalar, numbers, precision)
	end
end

function itemLib.formatModLine(modLine, dbMode, skipUnsupported)
	local valueScalar = modLine.displayValueScalar and (modLine.valueScalar or 1) * modLine.displayValueScalar or modLine.valueScalar
	local line = (not dbMode and (modLine.range or modLine.displayValueScalar) and itemLib.applyRange(modLine.line, modLine.range or main.defaultItemAffixQuality, valueScalar, modLine.corruptedRange)) or modLine.line
	if itemLib.isZeroValueLine(line) then -- Hack to hide 0-value modifiers
		return
	end
	if modLine.disabled then
		return colorCodes.DISABLED .. line
	end
	local colorCode
	if modLine.extra and not skipUnsupported then
		colorCode = colorCodes.UNSUPPORTED
		line = main.notSupportedModTooltips and (line .. main.notSupportedTooltipText) or line
		if launch.devModeAlt then
			line = line .. "   ^1'" .. modLine.extra .. "'"
		end
	else
		colorCode = (modLine.fractured and colorCodes.FRACTURED) or (modLine.crafted and colorCodes.CRAFTED) or (modLine.enchant and colorCodes.ENCHANTED) or (modLine.mutated and colorCodes.MUTATED) or (modLine.custom and (not modLine.desecrated and colorCodes.CUSTOM)) or colorCodes.MAGIC
	end
	return colorCode..line
end

itemLib.wiki = {
	key = "F1",
	openGem = function(gemData)
		local name
		if gemData.name then -- skill
			name = gemData.name
			if gemData.tags.support then
				name = name .. " Support"
			end
		else -- grantedEffect from item/passive
			name = gemData;
		end

		itemLib.wiki.open(name)
	end,
	openItem = function(item)
		local name = (item.rarity == "UNIQUE" or item.rarity == "RELIC") and item.title or item.baseName

		itemLib.wiki.open(name)
	end,
	open = function(name)
		local route = string.gsub(name, " ", "_")

		OpenURL("https://www.poe2wiki.net/wiki/" .. route)
		itemLib.wiki.triggered = true
	end,
	matchesKey = function(key)
		return key == itemLib.wiki.key
	end,
	triggered = false
}
