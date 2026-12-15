-- Path of Building
--
-- Module: Trade Query Options
-- Pure helpers for Trader Query Options snapshots and trade filter merging.
--

local M = {}

local augmentBehaviourOptions = { "Copy Current", "Keep", "Remove" }
local jewelTypeOptions = { "Base", "Radius" }

---@class TradeQueryOptionsState
---@field includeCorrupted boolean
---@field includeMirrored boolean
---@field augmentBehaviourIdx number?
---@field augmentBehaviour string?
---@field anointBehaviourIdx number?
---@field anointBehaviour string?
---@field jewelTypeIdx number?
---@field jewelSlotNodeId number?
---@field maxPrice string
---@field maxPriceTypeIdx number
---@field maxLevel string
---@field sockets string
---@field requiredMods table[]
---@field blockedMods table[]
---@field preservedAffixKeys table<string, boolean>

local function clampIndex(value, fallback)
	if type(value) == "number" and value >= 1 then
		return math.floor(value)
	end
	if type(value) == "string" then
		local number = tonumber(value)
		if number and number >= 1 then
			return math.floor(number)
		end
	end
	return fallback
end

local function toEditBuffer(value)
	if type(value) == "string" then
		return value
	elseif type(value) == "number" then
		return tostring(value)
	end
	return ""
end

local function normalizeChoice(options, index, label, fallbackIndex)
	local selectedIndex = nil
	local selectedLabel = nil
	if type(label) == "string" then
		for i, optionLabel in ipairs(options) do
			if optionLabel == label then
				selectedIndex = i
				selectedLabel = optionLabel
				break
			end
		end
	end
	if not selectedLabel then
		selectedIndex = clampIndex(index, nil)
		selectedLabel = selectedIndex and options[selectedIndex] or nil
	end
	if not selectedLabel then
		selectedIndex = fallbackIndex
		selectedLabel = options[fallbackIndex]
	end
	return selectedIndex, selectedLabel
end

local function copyModList(list)
	local out = { }
	if type(list) ~= "table" then
		return out
	end
	for _, entry in ipairs(list) do
		if type(entry) == "table" then
			out[#out + 1] = {
				label = type(entry.label) == "string" and entry.label or "",
				tradeId = type(entry.tradeId) == "string" and entry.tradeId or nil,
				value = type(entry.value) == "number" and entry.value or nil,
			}
		end
	end
	return out
end

local function copyAffixKeys(keys)
	local out = { }
	if type(keys) ~= "table" then
		return out
	end
	for key, value in pairs(keys) do
		if type(key) == "string" and value then
			out[key] = true
		end
	end
	return out
end

---Returns the stable storage key for a Trader slot row.
---@param slotTbl table?
---@return string
function M.getSlotKey(slotTbl)
	if not slotTbl then
		return ""
	end
	if slotTbl.unique then
		return "unique:" .. tostring(slotTbl.slotName)
	end
	if slotTbl.nodeId then
		return "node:" .. tostring(slotTbl.nodeId)
	end
	return "slot:" .. tostring(slotTbl.fullName or slotTbl.slotName)
end

---Returns a fresh default Query Options state for the given slot.
---@param slotTbl table?
---@return TradeQueryOptionsState
function M.getDefaults(slotTbl)
	return {
		includeCorrupted = not (slotTbl and slotTbl.alreadyCorrupted),
		includeMirrored = true,
		augmentBehaviourIdx = 1,
		augmentBehaviour = augmentBehaviourOptions[1],
		anointBehaviourIdx = 1,
		anointBehaviour = augmentBehaviourOptions[1],
		jewelTypeIdx = 1,
		jewelSlotNodeId = nil,
		maxPrice = "",
		maxPriceTypeIdx = 1,
		maxLevel = "",
		sockets = "",
		requiredMods = { },
		blockedMods = { },
		preservedAffixKeys = { },
	}
end

---Normalizes a saved Query Options snapshot against the current slot defaults.
---@param saved table?
---@param slotTbl table?
---@return TradeQueryOptionsState
function M.normalize(saved, slotTbl)
	local defaults = M.getDefaults(slotTbl)
	local out = M.getDefaults(slotTbl)
	if type(saved) ~= "table" then
		return out
	end
	if type(saved.includeCorrupted) == "boolean" then
		out.includeCorrupted = saved.includeCorrupted
	end
	if type(saved.includeMirrored) == "boolean" then
		out.includeMirrored = saved.includeMirrored
	end
	if slotTbl and slotTbl.alreadyCorrupted then
		out.includeCorrupted = false
	end
	out.augmentBehaviourIdx, out.augmentBehaviour = normalizeChoice(augmentBehaviourOptions, saved.augmentBehaviourIdx, saved.augmentBehaviour, defaults.augmentBehaviourIdx)
	out.anointBehaviourIdx, out.anointBehaviour = normalizeChoice(augmentBehaviourOptions, saved.anointBehaviourIdx, saved.anointBehaviour, defaults.anointBehaviourIdx)
	out.jewelTypeIdx = normalizeChoice(jewelTypeOptions, saved.jewelTypeIdx, nil, defaults.jewelTypeIdx)
	if type(saved.jewelSlotNodeId) == "number" then
		out.jewelSlotNodeId = saved.jewelSlotNodeId
	elseif type(saved.jewelSlotNodeId) == "string" and tonumber(saved.jewelSlotNodeId) then
		out.jewelSlotNodeId = tonumber(saved.jewelSlotNodeId)
	end
	out.maxPrice = toEditBuffer(saved.maxPrice)
	out.maxPriceTypeIdx = clampIndex(saved.maxPriceTypeIdx, defaults.maxPriceTypeIdx)
	out.maxLevel = toEditBuffer(saved.maxLevel)
	out.sockets = toEditBuffer(saved.sockets)
	out.requiredMods = copyModList(saved.requiredMods)
	out.blockedMods = copyModList(saved.blockedMods)
	out.preservedAffixKeys = copyAffixKeys(saved.preservedAffixKeys)
	return out
end

---Keeps saved mod selections that still exist in the current mod list.
---@param savedList table?
---@param modList table?
---@return table[]
function M.validateModSelections(savedList, modList)
	local out = { }
	if type(savedList) ~= "table" or type(modList) ~= "table" then
		return out
	end
	local byTradeId = { }
	for _, entry in ipairs(modList) do
		if type(entry) == "table" and type(entry.tradeId) == "string" and not byTradeId[entry.tradeId] then
			byTradeId[entry.tradeId] = entry
		end
	end
	for _, saved in ipairs(savedList) do
		if type(saved) == "table" and type(saved.tradeId) == "string" then
			local match = byTradeId[saved.tradeId]
			if match then
				out[#out + 1] = {
					label = match.label or saved.label or "",
					tradeId = saved.tradeId,
					value = type(saved.value) == "number" and saved.value or nil,
				}
			end
		end
	end
	return out
end

local function mergeFilterValue(target, source)
	if type(source) ~= "table" then
		return
	end
	if type(source.min) == "number" then
		if type(target.min) ~= "number" or source.min > target.min then
			target.min = source.min
		end
	end
	if type(source.max) == "number" then
		if type(target.max) ~= "number" or source.max < target.max then
			target.max = source.max
		end
	end
end

---Merges trade filters with the same id, keeping the strictest value bounds.
---@param filters table[]?
---@return table[]
function M.mergeFilters(filters)
	local merged = { }
	local byId = { }
	if type(filters) ~= "table" then
		return merged
	end
	for _, filter in ipairs(filters) do
		if type(filter) == "table" and type(filter.id) == "string" then
			local existing = byId[filter.id]
			if not existing then
				existing = { id = filter.id }
				if type(filter.value) == "table" then
					local value = { }
					mergeFilterValue(value, filter.value)
					if value.min ~= nil or value.max ~= nil then
						existing.value = value
					end
				end
				byId[filter.id] = existing
				merged[#merged + 1] = existing
			elseif type(filter.value) == "table" then
				existing.value = existing.value or { }
				mergeFilterValue(existing.value, filter.value)
			end
		end
	end
	return merged
end

return M
