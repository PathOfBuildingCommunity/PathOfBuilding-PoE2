-- Path of Building
--
-- Module: Trade Affix Helpers
-- Collects selectable affixes for an item and builds trade query filters for them.
--

local tradeHelpers = LoadModule("Classes/TradeHelpers")
local tradeQueryOptions = LoadModule("Classes/TradeQueryOptions")

local t_insert = table.insert
local s_format = string.format

local EPSILON = 0.0001

local M = { }

---@class TradeAffixEntry
---@field key string Stable key for snapshot and checkbox identity
---@field affixType string "Prefix" | "Suffix" | "Explicit"
---@field name? string Affix name when known
---@field modId? string Matched mod definition id when known
---@field group? string Matched mod group when known
---@field lines string[] Resolved concrete mod lines
---@field templates string[] Normalized templates used for matching
---@field tradeEntries table[] Resolved trade stat entries
---@field canSearch boolean Whether at least one valid trade stat resolved

local validTradeStatIds

local function getValidTradeStatIds()
	if validTradeStatIds then
		return validTradeStatIds
	end
	validTradeStatIds = { }
	for _, category in ipairs(tradeHelpers.getTradeStats() or { }) do
		for _, entry in ipairs(category.entries or { }) do
			validTradeStatIds[entry.id] = true
		end
	end
	return validTradeStatIds
end

-- Converts a mod template or concrete line into a shape-only key while preserving the
-- surrounding text and signs that are outside numeric values/ranges.
---@param line string?
---@return string
local function normalizeModTemplate(line)
	if not line then
		return ""
	end
	return (line:lower()
		:gsub("[%+%-]?%(%s*[%+%-]?%d+%.?%d*%s*%-%s*[%+%-]?%d+%.?%d*%s*%)", "#")
		:gsub("[%+%-]?%d+%.?%d*", "#")
		:gsub("%s+", " ")
		:gsub("^%s+", "")
		:gsub("%s+$", ""))
end

---@param value string
---@return number?
local function toNumber(value)
	if not value then
		return nil
	end
	value = value:gsub("^%+", "")
	return tonumber(value)
end

---@param template string
---@return table[]
local function tokenizeTemplateNumbers(template)
	local tokens = { }
	local i = 1
	local len = #template
	while i <= len do
		local s, e, minStr, maxStr = template:find("%(%s*([%+%-]?%d+%.?%d*)%s*%-%s*([%+%-]?%d+%.?%d*)%s*%)", i)
		if s == i then
			t_insert(tokens, { min = toNumber(minStr), max = toNumber(maxStr) })
			i = e + 1
		else
			local numberStart, numberEnd, numberStr = template:find("([%+%-]?%d+%.?%d*)", i)
			if numberStart == i then
				t_insert(tokens, { value = toNumber(numberStr) })
				i = numberEnd + 1
			else
				i = i + 1
			end
		end
	end
	return tokens
end

---@param line string
---@return number[]
local function getLineNumbers(line)
	local numbers = { }
	for value in line:gmatch("[%+%-]?%d+%.?%d*") do
		t_insert(numbers, toNumber(value))
	end
	return numbers
end

---@param template string
---@param line string
---@return boolean
local function templateMatchesLine(template, line)
	local tokens = tokenizeTemplateNumbers(template)
	local numbers = getLineNumbers(line)
	if #tokens ~= #numbers then
		return false
	end
	for index, token in ipairs(tokens) do
		local number = numbers[index]
		if not number then
			return false
		end
		if token.min then
			if number < token.min - EPSILON or number > token.max + EPSILON then
				return false
			end
		elseif math.abs(number - token.value) > EPSILON then
			return false
		end
	end
	return true
end

local templateIndexCache = setmetatable({ }, { __mode = "k" })

---@param affixTable table
---@return table<string, table[]>
local function getTemplateIndex(affixTable)
	local index = templateIndexCache[affixTable]
	if index then
		return index
	end
	index = { }
	for modId, mod in pairs(affixTable) do
		if type(mod) == "table" and (mod.type == "Prefix" or mod.type == "Suffix") then
			for lineIndex = 1, #mod do
				local template = mod[lineIndex]
				if type(template) == "string" then
					local key = normalizeModTemplate(template)
					local bucket = index[key]
					if not bucket then
						bucket = { }
						index[key] = bucket
					end
					t_insert(bucket, {
						modId = modId,
						mod = mod,
						lineIndex = lineIndex,
						template = template,
					})
				end
			end
		end
	end
	templateIndexCache[affixTable] = index
	return index
end

---@param modLine table
---@return string
local function resolveModLine(modLine)
	if modLine.range then
		return itemLib.applyRange(modLine.line, modLine.range, modLine.valueScalar)
	end
	return modLine.line
end

---@param resolvedLine string
---@return table[]
local function resolveTradeEntries(resolvedLine)
	local optionId, optionValue = tradeHelpers.findTradeIdOption(resolvedLine, "explicit")
	if optionId then
		return { {
			tradeIds = { optionId },
			value = optionValue,
			invert = false,
			isOption = true,
		} }
	end
	local hashes, value, shouldNegate = tradeHelpers.findTradeHash(resolvedLine)
	if not hashes or #hashes == 0 then
		return { }
	end
	local validIds = { }
	local validTradeIds = getValidTradeStatIds()
	for _, hash in ipairs(hashes) do
		local tradeId = "explicit.stat_" .. tostring(hash)
		if validTradeIds[tradeId] then
			t_insert(validIds, tradeId)
		end
	end
	if #validIds == 0 then
		return { }
	end
	return { {
		tradeIds = validIds,
		value = value,
		invert = shouldNegate == true,
		isOption = false,
	} }
end

---@param tradeEntries table[]
---@param newEntry table
local function insertOrAggregateTradeEntry(tradeEntries, newEntry)
	for _, existing in ipairs(tradeEntries) do
		if existing.isOption == newEntry.isOption and #existing.tradeIds == #newEntry.tradeIds then
			local sameIds = true
			for index = 1, #existing.tradeIds do
				if existing.tradeIds[index] ~= newEntry.tradeIds[index] then
					sameIds = false
					break
				end
			end
			if sameIds then
				if type(newEntry.value) == "number" then
					local value = newEntry.invert ~= existing.invert and -newEntry.value or newEntry.value
					existing.value = (existing.value or 0) + value
				end
				return
			end
		end
	end
	t_insert(tradeEntries, newEntry)
end

---@param entry TradeAffixEntry
---@param resolvedLines string[]
---@return TradeAffixEntry
local function finishEntry(entry, resolvedLines)
	entry.lines = resolvedLines
	entry.tradeEntries = { }
	for _, line in ipairs(resolvedLines) do
		for _, tradeEntry in ipairs(resolveTradeEntries(line)) do
			insertOrAggregateTradeEntry(entry.tradeEntries, tradeEntry)
		end
	end
	entry.canSearch = #entry.tradeEntries > 0
	return entry
end

---@param item table
---@param mod table
---@return number
local function getSpawnWeight(item, mod)
	if type(mod.weightKey) ~= "table" or type(mod.weightVal) ~= "table" then
		return 0
	end
	return item:GetModSpawnWeight(mod)
end

---Returns true when every line of a multi-line mod can be matched to an unclaimed explicit line
---(or the line currently being classified).
---@param mod table
---@param explicitInfos table[]
---@param claimed table<number, boolean>
---@param currentIndex number?
---@return boolean
local function hybridModLinesPresent(mod, explicitInfos, claimed, currentIndex)
	local used = { }
	for lineIndex = 1, #mod do
		local template = mod[lineIndex]
		if type(template) == "string" then
			local normalized = normalizeModTemplate(template)
			local found
			for _, info in ipairs(explicitInfos) do
				if (info.index == currentIndex or not claimed[info.index]) and not used[info.index]
						and info.normalized == normalized and templateMatchesLine(template, info.resolvedLine) then
					found = info
					break
				end
			end
			if not found then
				return false
			end
			used[found.index] = true
		end
	end
	return true
end

---@param affixType string
---@param group string?
---@param templates string[]
---@return string
function M.makeAffixKey(affixType, group, templates)
	local normalized = { }
	for _, template in ipairs(templates or { }) do
		t_insert(normalized, normalizeModTemplate(template))
	end
	table.sort(normalized)
	return tostring(affixType or "Explicit") .. ":" .. tostring(group or "nogroup") .. ":" .. table.concat(normalized, "|")
end

---Collects selectable affix entries for an item's explicit modifiers.
---@param item table
---@return TradeAffixEntry[]
function M.collectAffixes(item)
	local entries = { }
	if not item or type(item.explicitModLines) ~= "table" or #item.explicitModLines == 0 then
		return entries
	end

	local explicitInfos = { }
	for index, modLine in ipairs(item.explicitModLines) do
		if not modLine.disabled and item:CheckModLineVariant(modLine) then
			local resolvedLine = resolveModLine(modLine)
			t_insert(explicitInfos, {
				index = index,
				modLine = modLine,
				resolvedLine = resolvedLine,
				normalized = normalizeModTemplate(resolvedLine),
			})
		end
	end
	if #explicitInfos == 0 then
		return entries
	end

	local claimed = { }
	local prefixEntries = { }
	local suffixEntries = { }
	local otherEntries = { }

	local function addEntry(entry, typeOrder)
		if typeOrder == "Prefix" then
			t_insert(prefixEntries, entry)
		elseif typeOrder == "Suffix" then
			t_insert(suffixEntries, entry)
		else
			t_insert(otherEntries, entry)
		end
	end

	-- Serialized crafted affixes take precedence when present.
	if type(item.affixes) == "table" then
		local function processSerializedList(affixList, listType)
			if type(affixList) ~= "table" then
				return
			end
			for _, affix in ipairs(affixList) do
				if type(affix) == "table" and affix.modId and affix.modId ~= "None" then
					local mod = item.affixes[affix.modId]
					if type(mod) == "table" and #mod > 0 then
						local templates = { }
						local normalizedTemplates = { }
						for lineIndex = 1, #mod do
							local template = mod[lineIndex]
							if type(template) == "string" then
								t_insert(templates, template)
								t_insert(normalizedTemplates, normalizeModTemplate(template))
							end
						end
						local resolvedLines = { }
						for lineIndex, template in ipairs(templates) do
							local normalized = normalizedTemplates[lineIndex]
							local matchedInfo
							for _, info in ipairs(explicitInfos) do
								if not claimed[info.index] and info.normalized == normalized then
									local lineType = info.modLine.prefix and "Prefix" or info.modLine.suffix and "Suffix" or nil
									local typeMatches = not lineType or lineType == (mod.type or listType)
									if typeMatches and (not matchedInfo or info.modLine.order == (mod.statOrder and mod.statOrder[lineIndex])) then
										matchedInfo = info
										if info.modLine.order == (mod.statOrder and mod.statOrder[lineIndex]) then
											break
										end
									end
								end
							end
							if matchedInfo then
								claimed[matchedInfo.index] = true
								t_insert(resolvedLines, matchedInfo.resolvedLine)
							else
								local range = affix.range or main.defaultItemAffixQuality
								t_insert(resolvedLines, itemLib.applyRange(template, range))
							end
						end
						local affixType = mod.type or listType
						local entry = {
							affixType = affixType,
							name = mod.affix,
							modId = affix.modId,
							group = mod.group,
							templates = normalizedTemplates,
							key = M.makeAffixKey(affixType, mod.group, normalizedTemplates),
						}
						finishEntry(entry, resolvedLines)
						addEntry(entry, affixType)
					end
				end
			end
		end
		processSerializedList(item.prefixes, "Prefix")
		processSerializedList(item.suffixes, "Suffix")
	end

	-- Infer remaining explicit lines from the base item's affix definitions.
	if type(item.affixes) == "table" then
		local templateIndex = getTemplateIndex(item.affixes)
		local inferredByGroup = { }
		local inferredOrder = { }

		local function templatesForMod(mod)
			local templates = { }
			for lineIndex = 1, #mod do
				local template = mod[lineIndex]
				if type(template) == "string" then
					t_insert(templates, normalizeModTemplate(template))
				end
			end
			return templates
		end

		local function createInferredEntry(chosen)
			local groupKey = tostring(chosen.mod.type) .. "|" .. tostring(chosen.mod.group or chosen.modId)
			local groupEntry = inferredByGroup[groupKey]
			if not groupEntry then
				local templates = templatesForMod(chosen.mod)
				groupEntry = {
					affixType = chosen.mod.type,
					name = chosen.mod.affix,
					modId = chosen.modId,
					group = chosen.mod.group,
					templates = templates,
					key = M.makeAffixKey(chosen.mod.type, chosen.mod.group, templates),
					lines = { },
				}
				inferredByGroup[groupKey] = groupEntry
				t_insert(inferredOrder, groupEntry)
			end
			return groupEntry
		end

		local function candidateIsBetter(a, b)
			if a.weight ~= b.weight then
				return a.weight > b.weight
			end
			local aLevel = a.mod.level or 0
			local bLevel = b.mod.level or 0
			if aLevel ~= bLevel then
				return aLevel > bLevel
			end
			return tostring(a.modId) < tostring(b.modId)
		end

		-- Detect multi-line hybrid affixes first so a shared single-line stat does not
		-- split the hybrid into an ambiguous fallback entry.
		local hybridCandidates = { }
		local seenHybridMods = { }
		for _, info in ipairs(explicitInfos) do
			if not claimed[info.index] then
				local bucket = templateIndex[info.normalized]
				for _, candidate in ipairs(bucket or { }) do
					if #candidate.mod >= 2 and not seenHybridMods[candidate.modId] then
						seenHybridMods[candidate.modId] = true
						if templateMatchesLine(candidate.template, info.resolvedLine) then
							local matchedInfos = { }
							local usedInfos = { }
							local matchesAll = true
							for lineIndex = 1, #candidate.mod do
								local template = candidate.mod[lineIndex]
								local normalized = normalizeModTemplate(template)
								local foundInfo
								for _, otherInfo in ipairs(explicitInfos) do
									if not claimed[otherInfo.index] and not usedInfos[otherInfo.index]
											and otherInfo.normalized == normalized and templateMatchesLine(template, otherInfo.resolvedLine) then
										foundInfo = otherInfo
										break
									end
								end
								if not foundInfo then
									matchesAll = false
									break
								end
								usedInfos[foundInfo.index] = true
								t_insert(matchedInfos, foundInfo)
							end
							if matchesAll then
								t_insert(hybridCandidates, {
									candidate = candidate,
									mod = candidate.mod,
									modId = candidate.modId,
									matchedInfos = matchedInfos,
									weight = getSpawnWeight(item, candidate.mod),
								})
							end
						end
					end
				end
			end
		end
		while true do
			local bestByGroup = { }
			local groupCount = 0
			for _, hybrid in ipairs(hybridCandidates) do
				local stillUnclaimed = true
				for _, matchedInfo in ipairs(hybrid.matchedInfos) do
					if claimed[matchedInfo.index] then
						stillUnclaimed = false
						break
					end
				end
				if stillUnclaimed then
					local groupKey = tostring(hybrid.candidate.mod.type) .. "|" .. tostring(hybrid.candidate.mod.group or hybrid.candidate.modId)
					local current = bestByGroup[groupKey]
					if not current then
						bestByGroup[groupKey] = hybrid
						groupCount = groupCount + 1
					elseif candidateIsBetter(hybrid, current) then
						bestByGroup[groupKey] = hybrid
					end
				end
			end
			if groupCount ~= 1 then
				break
			end
			local chosen
			for _, hybrid in pairs(bestByGroup) do
				chosen = hybrid
				break
			end
			local groupEntry = createInferredEntry(chosen.candidate)
			for _, matchedInfo in ipairs(chosen.matchedInfos) do
				t_insert(groupEntry.lines, matchedInfo.resolvedLine)
				claimed[matchedInfo.index] = true
			end
		end

		for _, info in ipairs(explicitInfos) do
			if not claimed[info.index] then
				local bucket = templateIndex[info.normalized]
				local candidates = { }
				if bucket then
					local usablePool = { }
					for _, candidate in ipairs(bucket) do
						-- A multi-line affix requires all of its lines on the item; otherwise a shared
						-- line (e.g. maximum Life on a local Armour/Life hybrid) would make every
						-- single-line candidate ambiguous.
						local candidateUsable = #candidate.mod == 1 or hybridModLinesPresent(candidate.mod, explicitInfos, claimed, info.index)
						if candidateUsable then
							t_insert(usablePool, candidate)
						end
					end
					local rangeMatches = { }
					for _, candidate in ipairs(usablePool) do
						if templateMatchesLine(candidate.template, info.resolvedLine) then
							t_insert(rangeMatches, candidate)
						end
					end
					local pool = #rangeMatches > 0 and rangeMatches or usablePool
					local spawnable = { }
					for _, candidate in ipairs(pool) do
						local weight = getSpawnWeight(item, candidate.mod)
						if weight > 0 then
							t_insert(spawnable, { candidate = candidate, weight = weight })
						end
					end
					if #spawnable > 0 then
						candidates = spawnable
					else
						for _, candidate in ipairs(pool) do
							t_insert(candidates, { candidate = candidate, weight = 0 })
						end
					end
				end
				if #candidates > 0 then
					local distinctTypes = { }
					local distinctGroups = { }
					local distinctCount = 0
					for _, candidateInfo in ipairs(candidates) do
						local candidate = candidateInfo.candidate
						local typeKey = tostring(candidate.mod.type)
						local groupKey = tostring(candidate.mod.group or candidate.modId)
						if not distinctTypes[typeKey] then
							distinctTypes[typeKey] = true
							distinctCount = distinctCount + 1
						end
						if not distinctGroups[typeKey .. "|" .. groupKey] then
							distinctGroups[typeKey .. "|" .. groupKey] = true
						end
					end
					local distinctGroupCount = 0
					for _ in pairs(distinctGroups) do
						distinctGroupCount = distinctGroupCount + 1
					end
					if distinctCount <= 1 and distinctGroupCount == 1 then
						table.sort(candidates, function(a, b)
							local aInfo = { mod = a.candidate.mod, modId = a.candidate.modId, weight = a.weight }
							local bInfo = { mod = b.candidate.mod, modId = b.candidate.modId, weight = b.weight }
							return candidateIsBetter(aInfo, bInfo)
						end)
						local chosen = candidates[1].candidate
						local groupEntry = createInferredEntry(chosen)
						t_insert(groupEntry.lines, info.resolvedLine)
						claimed[info.index] = true
					end
				end
				if not claimed[info.index] then
					local tradeEntries = resolveTradeEntries(info.resolvedLine)
					if #tradeEntries > 0 then
						t_insert(otherEntries, {
							affixType = "Explicit",
							name = nil,
							modId = nil,
							group = nil,
							templates = { info.normalized },
							lines = { info.resolvedLine },
							tradeEntries = tradeEntries,
							canSearch = true,
							key = "explicit:" .. info.normalized,
						})
					end
				end
			end
		end

		for _, groupEntry in ipairs(inferredOrder) do
			finishEntry(groupEntry, groupEntry.lines)
			addEntry(groupEntry, groupEntry.affixType)
		end
	end

	-- Merge entries with identical keys while preserving first-seen order.
	local ordered = { }
	local byKey = { }
	local function appendEntries(list)
		for _, entry in ipairs(list) do
			local existing = byKey[entry.key]
			if existing then
				for _, line in ipairs(entry.lines) do
					t_insert(existing.lines, line)
				end
				for _, tradeEntry in ipairs(entry.tradeEntries or { }) do
					insertOrAggregateTradeEntry(existing.tradeEntries, tradeEntry)
				end
				existing.canSearch = #existing.tradeEntries > 0
			else
				entry.tradeEntries = entry.tradeEntries or { }
				entry.canSearch = #entry.tradeEntries > 0
				byKey[entry.key] = entry
				t_insert(ordered, entry)
			end
		end
	end
	appendEntries(prefixEntries)
	appendEntries(suffixEntries)
	appendEntries(otherEntries)
	return ordered
end

---@param tradeId string
---@param tradeEntry table
---@return table
local function makeFilter(tradeId, tradeEntry)
	local filter = { id = tradeId }
	if type(tradeEntry.value) == "number" then
		if tradeEntry.isOption then
			filter.value = { min = tradeEntry.value, max = tradeEntry.value }
		elseif tradeEntry.invert then
			filter.value = { max = -tradeEntry.value }
		else
			filter.value = { min = tradeEntry.value }
		end
	end
	return filter
end

---Builds trade query filter fragments for selected affix entries.
---@param entries TradeAffixEntry[]?
---@param selectedKeys table<string, boolean>?
---@return { andFilters: table[], countGroups: table[] }
function M.buildQueryFilters(entries, selectedKeys)
	local result = {
		andFilters = { },
		countGroups = { },
	}
	if type(entries) ~= "table" or type(selectedKeys) ~= "table" then
		return result
	end
	for _, entry in ipairs(entries) do
		if selectedKeys[entry.key] then
			for _, tradeEntry in ipairs(entry.tradeEntries or { }) do
				local filters = { }
				for _, tradeId in ipairs(tradeEntry.tradeIds or { }) do
					t_insert(filters, makeFilter(tradeId, tradeEntry))
				end
				if #filters == 1 then
					t_insert(result.andFilters, filters[1])
				elseif #filters > 1 then
					t_insert(result.countGroups, {
						type = "count",
						value = { min = 1 },
						filters = filters,
					})
				end
			end
		end
	end
	result.andFilters = tradeQueryOptions.mergeFilters(result.andFilters)
	return result
end

---Returns human-readable tooltip lines for an affix entry.
---@param entry TradeAffixEntry?
---@return string[]
function M.getEntryTooltipLines(entry)
	local lines = { }
	if not entry then
		return lines
	end
	local header = entry.affixType or "Explicit"
	if entry.name and entry.name ~= "" then
		header = header .. ": " .. entry.name
	end
	t_insert(lines, header)
	for _, line in ipairs(entry.lines or { }) do
		t_insert(lines, line)
	end
	local constraints = { }
	for _, tradeEntry in ipairs(entry.tradeEntries or { }) do
		local description
		if type(tradeEntry.value) == "number" then
			if tradeEntry.isOption then
				description = s_format("exact %s", tostring(tradeEntry.value))
			elseif tradeEntry.invert then
				description = s_format("max %s", tostring(-tradeEntry.value))
			else
				description = s_format("min %s", tostring(tradeEntry.value))
			end
		else
			description = "presence only"
		end
		if #(tradeEntry.tradeIds or { }) > 1 then
			description = description .. s_format(" (one of %d trade stats)", #tradeEntry.tradeIds)
		end
		t_insert(constraints, description)
	end
	if #constraints > 0 then
		t_insert(lines, "Search constraint: " .. table.concat(constraints, ", "))
	end
	if not entry.canSearch then
		t_insert(lines, "No matching trade stat filter found; this affix cannot be preserved.")
	end
	return lines
end

return M
