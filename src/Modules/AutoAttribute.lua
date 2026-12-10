-- Path of Building
--
-- Module: Auto Attribute
-- Automatic attribute allocation configuration, calculation, persistence, and UI.
--
local t_insert = table.insert
local t_sort = table.sort
local m_max = math.max
local m_min = math.min
local m_floor = math.floor

local M = { }

local ATTRIBUTE_LIST = { "str", "dex", "int" }
local ATTRIBUTE_INFO = {
	str = { stat = "Str", name = "Strength", colorKey = "STRENGTH", reqKey = "ReqStr", defaultId = 1 },
	dex = { stat = "Dex", name = "Dexterity", colorKey = "DEXTERITY", reqKey = "ReqDex", defaultId = 2 },
	int = { stat = "Int", name = "Intelligence", colorKey = "INTELLIGENCE", reqKey = "ReqInt", defaultId = 3 },
}
local ATTRIBUTE_NAME_TO_KEY = {
	Strength = "str",
	Dexterity = "dex",
	Intelligence = "int",
}
local WEAPON_SET_LABEL = { [1] = "I", [2] = "II", [3] = "III" }

-- Return the display label for a weapon set index ("I", "II", "III", or numeric fallback)
---@param setIdx number | nil
---@return string
local function getWeaponSetLabel(setIdx)
	return WEAPON_SET_LABEL[setIdx] or tostring(setIdx or "")
end

-- Return the first weapon set index (within `1..maxSets`) with `useForAllSets` enabled, or `nil`
---@param configs table | nil
---@param maxSets number
---@return number | nil
local function findOverrideSet(configs, maxSets)
	if not configs then
		return nil
	end
	local limit = m_min(#configs, maxSets)
	for idx = 1, limit do
		if configs[idx] and configs[idx].useForAllSets then
			return idx
		end
	end
	return nil
end

-- Create a default config table for a single weapon set
---@return table defaultSet
local function createDefaultSetConfig()
	return {
		enabled = false,
		ignoreEquipmentMods = false, -- Whether to calculate player totals without attribute effects from equipment/runes
		ignoreJewelMods = false, -- Whether to calculate player totals without attribute effects from socketed jewels
		useAttrReq = false, -- Whether to satisfy current attribute requirements first before applying configured weights
		useForAllSets = false, -- Whether config from this weapon set is used for all weapon sets
		dex = { weight = nil, max = nil, useMaxVal = false }, -- "weight" and "max" determined by user
		int = { weight = nil, max = nil, useMaxVal = false },
		str = { weight = nil, max = nil, useMaxVal = false },
	}
end

-- Return the number of weapon sets available for `build` (supports 2+ weapon sets)
---@param build table | nil
---@return number setCount
function M.GetWeaponSetCount(build)
	if build and build.itemsTab and build.itemsTab.GetWeaponSetCount then
		local count = build.itemsTab:GetWeaponSetCount()
		if type(count) == "number" and count >= 1 then
			return count
		end
	end
	return 2
end

-- Create the default autoAttributeConfigs in case the popup is opened for the first time
---@param setCount number | nil number of weapon sets to initialize (defaults to 2)
---@return table defaultConfigs @returns table indexed `1..setCount`
function M.CreateDefaultConfigs(setCount)
	local count = (type(setCount) == "number" and setCount >= 2) and setCount or 2
	local configs = { }
	for i = 1, count do
		configs[i] = createDefaultSetConfig()
	end
	return configs
end

-- Copy autoAttributeConfigs from one PassiveSpec to another (if present)
---@param sourceSpec table
---@param targetSpec table
function M.CopyConfigs(sourceSpec, targetSpec)
	if sourceSpec and sourceSpec.autoAttributeConfigs then
		targetSpec.autoAttributeConfigs = copyTable(sourceSpec.autoAttributeConfigs)
		targetSpec.autoAttributeConfigsSaved = copyTable(sourceSpec.autoAttributeConfigs) -- assume copied config is saved
	end
end

-- Resolve the option index for an attribute on a passive tree node by name (not dependent on hard-coded index values 1,2,3)
---@param treeNode table | nil passive tree node from `spec.tree.nodes`
---@param attrKey "str" | "dex" | "int"
---@return number optionIndex
function M.GetOptionIndex(treeNode, attrKey)
	local info = ATTRIBUTE_INFO[attrKey]
	if not info then
		return 1
	end
	if treeNode and treeNode.options then
		for index, option in ipairs(treeNode.options) do
			if option.dn == info.name or option.name == info.name then
				return index
			end
		end
	end
	return info.defaultId
end

-- Load `<AutoAttributeConfigs>` XML node into a config table
-- Skips malformed/unrecognized sub-nodes and falls back to defaults to prevent blocking a build from loading
---@param node table XML node for `AutoAttributeConfigs`
---@return table autoAttributeConfigs
function M.LoadFromXML(node)
	local autoAttributeConfigs = M.CreateDefaultConfigs()
	if type(node) ~= "table" then
		return autoAttributeConfigs
	end
	-- loop over "WeaponSet1", "WeaponSet2", "WeaponSet3", ...
	for _, weaponSetNode in ipairs(node) do
		if type(weaponSetNode) == "table" and type(weaponSetNode.elem) == "string" then
			local weaponSetIdx = tonumber(weaponSetNode.elem:match("^WeaponSet(%d+)$"))
			if weaponSetIdx and weaponSetIdx >= 1 then
				for i = #autoAttributeConfigs + 1, weaponSetIdx do
					autoAttributeConfigs[i] = createDefaultSetConfig()
				end
				if type(weaponSetNode.attrib) == "table" then
					autoAttributeConfigs[weaponSetIdx].enabled = weaponSetNode.attrib.enabled == "true"
					if weaponSetNode.attrib.ignoreEquipmentMods ~= nil or weaponSetNode.attrib.ignoreJewelMods ~= nil then
						autoAttributeConfigs[weaponSetIdx].ignoreEquipmentMods = weaponSetNode.attrib.ignoreEquipmentMods == "true"
						autoAttributeConfigs[weaponSetIdx].ignoreJewelMods = weaponSetNode.attrib.ignoreJewelMods == "true"
					elseif weaponSetNode.attrib.ignoreItemMods == "true" then
						-- Backwards compatibility with older builds that used the combined ignoreItemMods flag
						autoAttributeConfigs[weaponSetIdx].ignoreEquipmentMods = true
						autoAttributeConfigs[weaponSetIdx].ignoreJewelMods = true
					end
					autoAttributeConfigs[weaponSetIdx].useAttrReq = weaponSetNode.attrib.useAttrReq == "true"
					autoAttributeConfigs[weaponSetIdx].useForAllSets = weaponSetNode.attrib.useForAllSets == "true"
						or weaponSetNode.attrib.useForBothSets == "true"
				end
				for _, attrEntry in ipairs(weaponSetNode) do
					if type(attrEntry) == "table" and attrEntry.elem and type(attrEntry.attrib) == "table" and ATTRIBUTE_INFO[attrEntry.elem] then
						autoAttributeConfigs[weaponSetIdx][attrEntry.elem] = {
							max = attrEntry.attrib.max ~= "nil" and tonumber(attrEntry.attrib.max) or nil,
							weight = attrEntry.attrib.weight ~= "nil" and tonumber(attrEntry.attrib.weight) or nil,
							useMaxVal = attrEntry.attrib.useMaxVal == "true",
						}
					end
				end
			end
		end
	end
	return autoAttributeConfigs
end

-- Convert `autoAttributeConfigs` into `<AutoAttributeConfigs>` XML element for saving
---@param configs table | nil
---@param maxWeaponSets number | nil optional upper bound on weapon sets to save (prunes inactive sets above this count)
---@return table | nil xmlElem
function M.SaveToXML(configs, maxWeaponSets)
	if not (configs and configs[1]) then
		return nil
	end
	local autoAttributeConfigs = {
		elem = "AutoAttributeConfigs"
	}
	local setLimit = (type(maxWeaponSets) == "number" and maxWeaponSets >= 1) and m_min(#configs, maxWeaponSets) or #configs
	-- Loop through active configured weapon sets
	for weaponSet = 1, setLimit do
		local configSet = configs[weaponSet]
		if configSet then
			local weaponSetEntry = {
				elem = "WeaponSet" .. weaponSet,
				attrib = {
					enabled = tostring(configSet.enabled),
					ignoreEquipmentMods = tostring(configSet.ignoreEquipmentMods),
					ignoreJewelMods = tostring(configSet.ignoreJewelMods),
					useAttrReq = tostring(configSet.useAttrReq),
					useForAllSets = tostring(configSet.useForAllSets),
				}
			}
			-- Save attribute entries for this weapon set
			for _, attr in ipairs(ATTRIBUTE_LIST) do
				local attrAttrib = {
					useMaxVal = tostring(configSet[attr].useMaxVal),
				}
				if configSet[attr].weight ~= nil then
					attrAttrib.weight = tostring(configSet[attr].weight)
				end
				if configSet[attr].max ~= nil then
					attrAttrib.max = tostring(configSet[attr].max)
				end
				local attrEntry = {
					elem = tostring(attr),
					attrib = attrAttrib,
				}
				t_insert(weaponSetEntry, attrEntry)
			end
			t_insert(autoAttributeConfigs, weaponSetEntry)
		end
	end
	return autoAttributeConfigs
end

-- Return the currently active weapon set
---@param build table
---@return number weaponSet
function M.GetActiveWeaponSet(build)
	local mainEnv = build and build.calcsTab and build.calcsTab.mainEnv
	if mainEnv and mainEnv.weaponSet then
		return mainEnv.weaponSet
	end
	local activeItemSet = build and build.itemsTab and build.itemsTab.activeItemSet
	if activeItemSet then
		if activeItemSet.weaponSet then
			return activeItemSet.weaponSet
		end
		if activeItemSet.useSecondWeaponSet then
			return 2
		end
	end
	return 1
end

-- Return which weapon set a given allocation mode targets
---@param build table
---@param allocMode number | nil
---@return number weaponSet
function M.ResolveTargetWeaponSet(build, allocMode)
	allocMode = allocMode or 0 -- nil check
	-- use allocMode directly when allocating weapon-set passives, otherwise fall back to active weapon set
	if allocMode >= 1 then
		return allocMode
	end
	return M.GetActiveWeaponSet(build)
end

-- Return index of autoAttributeConfigs set that is supposed to be used for next allocation.
---@param build table
---@param allocMode number | nil number that specifies if allocating generic passives (`0`), or weapon set specific passives (`1..N`)
---@param autoAttributeConfigs table | nil the autoAttributeConfigs you want to access
---@return number @returns index of the autoAttributeConfigs set that should be used
function M.ActiveAutoAttributeSetIdx(build, allocMode, autoAttributeConfigs)
	local targetWeaponSet = M.ResolveTargetWeaponSet(build, allocMode)
	local overrideIdx = findOverrideSet(autoAttributeConfigs, M.GetWeaponSetCount(build))

	return overrideIdx or targetWeaponSet
end

-- Return true if automatic attribute allocation is currently enabled for the given allocMode
---@param build table
---@param allocMode number | nil
---@return boolean
function M.IsEnabledForAllocMode(build, allocMode)
	local configs = build and build.spec and build.spec.autoAttributeConfigs
	if not configs then
		return false
	end
	local attrConfigIdx = M.ActiveAutoAttributeSetIdx(build, allocMode, configs)
	local autoAttributeSet = configs[attrConfigIdx]
	return autoAttributeSet ~= nil and autoAttributeSet.enabled == true
end

-- Return a calc env for `targetSet`, reusing `mainEnv` when matching or calculate new one if not
---@param build table
---@param targetSet number
---@param envCache table | nil optional cache keyed by weapon set index
---@return table | nil env
function M.GetWeaponSetEnv(build, targetSet, envCache)
	local mainEnv = build and build.calcsTab and build.calcsTab.mainEnv
	if mainEnv and mainEnv.weaponSet == targetSet then
		return mainEnv
	end
	if envCache and envCache[targetSet] then
		return envCache[targetSet]
	end
	if build and build.calcsTab and build.calcsTab.calcs then
		local env = build.calcsTab.calcs.initEnv(build, "CALCULATOR", { weaponSet = targetSet })
		build.calcsTab.calcs.perform(env)
		if envCache then
			envCache[targetSet] = env
		end
		return env
	end
	return mainEnv
end

-- Return current attribute requirements from a weapon-set calculation environment
---@param env table | nil
---@return table reqs `{ str = number, dex = number, int = number }`
function M.GetAttributeRequirements(env)
	local output = env and env.player and env.player.output
	local reqs = { }
	for _, attr in ipairs(ATTRIBUTE_LIST) do
		reqs[attr] = (output and output[ATTRIBUTE_INFO[attr].reqKey]) or 0
	end
	return reqs
end

-- Return effective attribute weights for `autoAttributeSet`
---@param autoAttributeSet table
---@param env table | nil
---@return table weights `{ str = number, dex = number, int = number }`
function M.GetEffectiveWeights(autoAttributeSet, env)
	local weights = { }
	for _, attr in ipairs(ATTRIBUTE_LIST) do
		weights[attr] = autoAttributeSet[attr].weight or 0
	end
	return weights
end

-- Analyzes a node's ModList from a path with respect to effects on dex / int / str for use in GetAutoAttribute
---@param modList table
---@param cachedAttrResults table | nil
---@return table attrResults
function M.GetTempPathAttributeResults(modList, cachedAttrResults)
	local attrResults = cachedAttrResults or { dex = { }, int = { }, str = { } }
	for _, attr in ipairs(ATTRIBUTE_LIST) do
		local attrUpper = ATTRIBUTE_INFO[attr].stat
		attrResults[attr].base = (attrResults[attr].base or 0) + modList:Sum("BASE", nil, attrUpper)
		attrResults[attr].inc = (attrResults[attr].inc or 0) + modList:Sum("INC", nil, attrUpper)
		attrResults[attr].more = (attrResults[attr].more or 1) * modList:More(nil, attrUpper)
	end

	return attrResults
end

-- Precalculate effects on attributes from unallocated passives along the path (including radius jewel effects), if necessary
---@param build table
---@param env table | nil
---@param path table
---@return table | nil cachedPathAttrResults
function M.PrecalcPathAttrResults(build, env, path)
	if not (env and path and #path > 1) then
		return nil
	end
	local cachedPathAttrResults = nil
	local playerModDB = env.player and env.player.modDB
	local incSmallPassive = playerModDB and playerModDB:Sum("INC", nil, "SmallPassiveSkillEffect") or 0
	local hasRadiusJewels = env.radiusJewelList and #env.radiusJewelList > 0
	local useFullNodeBuild = (hasRadiusJewels or incSmallPassive ~= 0)
		and build and build.calcsTab and build.calcsTab.calcs and build.calcsTab.calcs.buildModListForNode
	local reuseModList = useFullNodeBuild and new("ModList"):ModList() or nil
	local safeEnv = useFullNodeBuild and setmetatable({ explodeSources = { } }, { __index = env }) or nil

	for _, pathNode in ipairs(path) do
		if not pathNode.alloc then
			local nodeModList
			if useFullNodeBuild then
				nodeModList = build.calcsTab.calcs.buildModListForNode(safeEnv, pathNode, reuseModList, incSmallPassive)
			else
				nodeModList = pathNode.modList
			end
			if nodeModList and #nodeModList > 0 then
				-- Choosing a function to return results, rather than passing the ModList itself because I don't want to modify the playerModDB later
				cachedPathAttrResults = M.GetTempPathAttributeResults(nodeModList, cachedPathAttrResults)
			end
		end
	end

	return cachedPathAttrResults
end

-- Build a filtered view of `itemModDB` containing only attribute mods from ignored categories (equipment and/or jewels)
---@param env table
---@param ignoreEquipmentMods boolean
---@param ignoreJewelMods boolean
---@return table | nil ignoredModDB
local function getIgnoredItemModDB(env, ignoreEquipmentMods, ignoreJewelMods)
	local itemModDB = env.itemModDB
	if not itemModDB or (not ignoreEquipmentMods and not ignoreJewelMods) then
		return nil
	end
	if ignoreEquipmentMods and ignoreJewelMods then
		return itemModDB
	end

	local items = env.build and env.build.itemsTab and env.build.itemsTab.items
	local filteredModDB = new("ModDB"):ModDB()
	filteredModDB.conditions = itemModDB.conditions
	filteredModDB.multipliers = itemModDB.multipliers

	for _, attr in ipairs(ATTRIBUTE_LIST) do
		local attrUpper = ATTRIBUTE_INFO[attr].stat
		local modList = itemModDB.mods and itemModDB.mods[attrUpper]
		if modList then
			for _, mod in ipairs(modList) do
				local itemId = type(mod.source) == "string" and tonumber(mod.source:match("^Item:(%d+):"))
				local item = itemId and items and items[itemId]
				local isJewel = item and item.type == "Jewel"
				if (isJewel and ignoreJewelMods) or (not isJewel and ignoreEquipmentMods) then
					filteredModDB:AddMod(mod)
				end
			end
		end
	end

	return filteredModDB
end

-- Calculates initial total effects of player attribute mods, which is cached to avoid parsing mods on each pass
---@param env table calculation environment containing `player.modDB` and `itemModDB`
---@param ignoreConfig table | boolean | nil autoAttributeSet config (`ignoreEquipmentMods`/`ignoreJewelMods`), or legacy boolean to ignore all item mods
---@param attrOffset table | nil optional table `{str/dex/int = { base = number, inc = number, more = number } }`. Used to manually offset certain stats, e.g. when re-allocating entire tree. Ignored if `nil`
---@return table playerAttr table with sub-table for each attribute: `{str/dex/int = {base = number, inc = number, more = number, itemBase = number, itemInc = number, itemMore = number, mult = number, total = number} }`
function M.InitAutoAttributePlayerCache(env, ignoreConfig, attrOffset)
	local playerModDB = env and env.player and env.player.modDB
	local ignoreEquipmentMods, ignoreJewelMods
	if type(ignoreConfig) == "table" then
		ignoreEquipmentMods = ignoreConfig.ignoreEquipmentMods and true or false
		ignoreJewelMods = ignoreConfig.ignoreJewelMods and true or false
	else
		ignoreEquipmentMods = ignoreConfig and true or false
		ignoreJewelMods = ignoreConfig and true or false
	end
	local ignoredModDB = env and getIgnoredItemModDB(env, ignoreEquipmentMods, ignoreJewelMods) or nil

	-- Initialize player attribute values
	local playerAttr = { }
	for _, attr in ipairs(ATTRIBUTE_LIST) do
		local attrUpper = ATTRIBUTE_INFO[attr].stat
		playerAttr[attr] = { }

		-- Calculating individual factor values instead of just using `mainOutput` because they are used to "simulate" effects for multi-node allocation
		playerAttr[attr].base = playerModDB and playerModDB:Sum("BASE", nil, attrUpper) or 0
		playerAttr[attr].inc = playerModDB and playerModDB:Sum("INC", nil, attrUpper) or 0
		playerAttr[attr].more = playerModDB and playerModDB:More(nil, attrUpper) or 1

		-- Remove item/jewel effects if configured
		-- NOTE: I believe this currently wouldn't work with "override" mods or "Omniscience", but I don't think those exist in PoE2 atm
		if ignoredModDB then
			playerAttr[attr].itemBase = ignoredModDB:Sum("BASE", nil, attrUpper)
			playerAttr[attr].itemInc = ignoredModDB:Sum("INC", nil, attrUpper)
			playerAttr[attr].itemMore = ignoredModDB:More(nil, attrUpper)
			playerAttr[attr].base = playerAttr[attr].base - playerAttr[attr].itemBase
			playerAttr[attr].inc = playerAttr[attr].inc - playerAttr[attr].itemInc
			playerAttr[attr].more = playerAttr[attr].itemMore ~= 0 and (playerAttr[attr].more / playerAttr[attr].itemMore) or 0
		end

		-- Apply offset if provided
		if attrOffset and attrOffset[attr] then
			playerAttr[attr].base = playerAttr[attr].base + (attrOffset[attr].base or 0)
			playerAttr[attr].inc = playerAttr[attr].inc + (attrOffset[attr].inc or 0)
			playerAttr[attr].more = playerAttr[attr].more * (attrOffset[attr].more or 1)
		end

		playerAttr[attr].mult = (1 + (playerAttr[attr].inc / 100)) * playerAttr[attr].more
		playerAttr[attr].total = playerAttr[attr].base * playerAttr[attr].mult
	end

	return playerAttr
end

-- Function to auto calculate which attribute to allocate based on desired user weights
-- Should only be called if `autoAttributeSet.enabled`
---@param autoAttributeSet table Active autoAttributeSet that is to be used for the calculation
---@param env table calculation environment for the targeted weapon set
---@param cachedPlayerAttr table | nil optional table with cached playerAttribute values. Used when iterating over multiple attribute nodes without having to recalculate each time. Ignored if `nil`
---@param cachedPathAttrResults table | nil optional table that contains cumulative effects from unallocated nodes on the path that need to be taken into account for attribute total estimation
---@param effectiveWeights table | nil optional pre-resolved weights table `{ str, dex, int }`
---@return "str" | "dex" | "int" attrKey, table playerAttr returns the chosen attribute key and the `playerAttr` table for future iterations
function M.GetAutoAttribute(autoAttributeSet, env, cachedPlayerAttr, cachedPathAttrResults, effectiveWeights)
	local defaultAttrNodeValue = data.misc.DefaultAttrNodeValue
	local playerAttr

	-- Mod-based analysis is only performed once per path to reduce performance impact, otherwise cachedPlayerAttr is used
	if cachedPlayerAttr ~= nil then
		playerAttr = cachedPlayerAttr
	else
		playerAttr = M.InitAutoAttributePlayerCache(env, autoAttributeSet, cachedPathAttrResults)
	end

	local weights = effectiveWeights or M.GetEffectiveWeights(autoAttributeSet, env)

	-- Mark attributes ineligible if the max value is set and already exceeded.
	local effConfigWeightTotal = 0
	local eligibleCount = 0
	for _, attr in ipairs(ATTRIBUTE_LIST) do
		if autoAttributeSet[attr].max ~= nil and autoAttributeSet[attr].useMaxVal and (playerAttr[attr].total >= autoAttributeSet[attr].max) then
			playerAttr[attr].eligible = false
			playerAttr[attr].effTotal = 0
		else
			playerAttr[attr].eligible = true
			playerAttr[attr].effTotal = playerAttr[attr].total
			effConfigWeightTotal = effConfigWeightTotal + (weights[attr] or 0)
			eligibleCount = eligibleCount + 1
		end
	end

	-- Calculating effective totals and ratios that exclude attributes that already exceed max
	-- use m_max to protect against division by 0 (e.g. in "Omniscience"-like scenarios)
	playerAttr.effSumTotal = m_max(1, playerAttr.dex.effTotal + playerAttr.int.effTotal + playerAttr.str.effTotal)
	playerAttr.dex.effRatio = playerAttr.dex.effTotal / playerAttr.effSumTotal
	playerAttr.int.effRatio = playerAttr.int.effTotal / playerAttr.effSumTotal
	playerAttr.str.effRatio = playerAttr.str.effTotal / playerAttr.effSumTotal

	local neededAttr = nil

	-- First: check if there is an absolute deficit in attribute requirements (manual Max Value still takes priority)
	if autoAttributeSet.useAttrReq then
		local reqs = M.GetAttributeRequirements(env)
		local maxDeficit = 0 -- based on absolute value
		for _, attr in ipairs(ATTRIBUTE_LIST) do
			if playerAttr[attr].eligible then
				local currentDeficit = (reqs[attr] or 0) - playerAttr[attr].effTotal
				if currentDeficit > maxDeficit then
					maxDeficit = currentDeficit
					neededAttr = attr
				end
			end
		end
	end

	-- Second: if no deficit found, find attribute with greatest diff relative from effective target ratio
	if neededAttr == nil then
		local maxDiff = nil -- based on relative values
		for _, attr in ipairs(ATTRIBUTE_LIST) do
			if playerAttr[attr].eligible then
				local effConfigRatio = effConfigWeightTotal == 0 and (1 / m_max(eligibleCount, 1)) or ((weights[attr] or 0) / effConfigWeightTotal)
				local diff = effConfigRatio - playerAttr[attr].effRatio
				if (maxDiff == nil) or (diff > maxDiff) then
					maxDiff = diff
					neededAttr = attr
				end
			end
		end
	end

	-- Add effect of new attribute node to `playerAttr` for further iterations
	if neededAttr ~= nil then
		playerAttr[neededAttr].base = playerAttr[neededAttr].base + defaultAttrNodeValue
		playerAttr[neededAttr].total = playerAttr[neededAttr].base * playerAttr[neededAttr].mult
	end

	return neededAttr or "str", playerAttr
end

-- Prepare auto-allocation state for a path in `PassiveSpec:AllocNode` and return a callback to assign each attribute node
---@param spec table PassiveSpec instance
---@param path table array of nodes along the allocation path (must be passed before `pathNode.alloc` is mutated)
---@return fun(attrNode: table) | nil allocateNode
function M.CreatePathAllocator(spec, path)
	local build = spec.build
	local configs = spec.autoAttributeConfigs
	if not (configs and path) then
		return nil
	end

	local targetSet = M.ResolveTargetWeaponSet(build, spec.allocMode)
	local autoAttrIdx = findOverrideSet(configs, M.GetWeaponSetCount(build)) or targetSet
	local autoAttributeSet = configs[autoAttrIdx]
	if not (autoAttributeSet and autoAttributeSet.enabled) then
		return nil
	end

	-- Snapshot unallocated nodes before AllocNode sets `pathNode.alloc = true`
	local unallocatedPath = { }
	local hasUnallocatedAttr = false
	for _, pathNode in ipairs(path) do
		if not pathNode.alloc then
			t_insert(unallocatedPath, pathNode)
			if pathNode.isAttribute then
				hasUnallocatedAttr = true
			end
		end
	end
	if not hasUnallocatedAttr then
		return nil
	end

	-- re-used local vars for automatic attribute allocation
	local env = M.GetWeaponSetEnv(build, targetSet)
	if not (env and env.player and env.player.modDB) then
		return nil
	end
	local weights = M.GetEffectiveWeights(autoAttributeSet, env)
	local cachedPlayerAttr = nil -- Used for iterative, automatic determination of desired attribute nodes
	-- Precalculate effects on attributes from unallocated passives along the path (including radius jewel effects), if necessary
	-- Used for temp storage of mod effects gained from the nodes, which are not yet included in the playerModDb until after allocation
	local cachedPathAttrResults = M.PrecalcPathAttrResults(build, env, unallocatedPath)

	return function(attrNode)
		if not attrNode.isAttribute then
			return
		end
		local attrKey
		-- NOTE: cachedPathAttrResults is passed every time, but only used if `cachedPlayerAttr == nil`
		attrKey, cachedPlayerAttr = M.GetAutoAttribute(autoAttributeSet, env, cachedPlayerAttr, cachedPathAttrResults, weights)
		spec.attributeIndex = M.GetOptionIndex(spec.tree.nodes[attrNode.id], attrKey)
		spec:SwitchAttributeNode(attrNode.id, spec.attributeIndex)
	end
end

-- Collect allocated basic Str/Dex/Int attribute nodes eligible for reallocation, sorted deterministically by node ID
---@param spec table PassiveSpec instance
---@param targetWeaponSet number
---@param includeShared boolean whether generic (`allocMode == 0`) attribute nodes should also be included
---@return table attrNodes sorted array of nodes
---@return table attrModOffsets `{ str = { base = ... }, dex = { base = ... }, int = { base = ... } }`
function M.GetEligibleAttributeNodes(spec, targetWeaponSet, includeShared)
	local defaultAttrValue = data.misc.DefaultAttrNodeValue
	local allNodes = spec.allocNodes
	local attrModOffsets = {
		str = { base = 0 },
		dex = { base = 0 },
		int = { base = 0 },
	} -- only contains offsets for 'base' values
	local attrNodes = { }

	-- Check for currently allocated base attribute nodes and record their effects
	for _, node in pairs(allNodes) do
		if node.isAttribute then
			-- Affects targeted weapon set passives by default, shared passives only affected if `includeShared` is true
			local nodeMode = node.allocMode or 0
			local isAffectedAttr = (nodeMode == targetWeaponSet) or (includeShared and nodeMode == 0)
			local attrKey = ATTRIBUTE_NAME_TO_KEY[node.dn]
			if not attrKey then
				-- isAttribute in current set, but not set to str/dex/int likely means something like Pathfinder's "Traveler's Wisdom" or otherwise modified
				isAffectedAttr = false
			end

			-- add to list for re-allocation
			if isAffectedAttr then
				attrModOffsets[attrKey].base = attrModOffsets[attrKey].base - defaultAttrValue
				t_insert(attrNodes, node)
			end
		end
	end

	t_sort(attrNodes, function(a, b)
		return a.id < b.id
	end)

	return attrNodes, attrModOffsets
end

-- Check whether any allocated basic attribute nodes belong specifically to `targetWeaponSet`
---@param spec table PassiveSpec instance
---@param targetWeaponSet number
---@return boolean
function M.HasWeaponSetAttributeNodes(spec, targetWeaponSet)
	for _, node in pairs(spec.allocNodes) do
		if node.isAttribute and node.allocMode == targetWeaponSet and ATTRIBUTE_NAME_TO_KEY[node.dn] then
			return true
		end
	end
	return false
end

-- Create an empty reallocation summary
---@return table
local function createReallocateSummary()
	return {
		nodeCount = 0,
		changed = 0,
		before = { str = 0, dex = 0, int = 0 },
		after = { str = 0, dex = 0, int = 0 },
		transitions = {
			str = { str = 0, dex = 0, int = 0 },
			dex = { str = 0, dex = 0, int = 0 },
			int = { str = 0, dex = 0, int = 0 },
		},
	}
end

-- Reallocates all basic attribute nodes, based on desired user weights
---@param spec table PassiveSpec instance
---@param targetWeaponSet number weapon set to reallocate for
---@param includeShared boolean | nil whether generic (`allocMode == 0`) attribute nodes should also be re-allocated (defaults to `true`)
---@param envCache table | nil optional env cache
---@return table | nil summary reallocation summary table (or `nil` if disabled/unavailable)
function M.AutoReallocAllAttributeNodes(spec, targetWeaponSet, includeShared, envCache)
	if includeShared == nil then
		includeShared = true
	end
	local configs = spec.autoAttributeConfigs
	local autoAttrIdx = M.ActiveAutoAttributeSetIdx(spec.build, targetWeaponSet, configs)
	local autoAttributeSet = configs and configs[autoAttrIdx]
	if not autoAttributeSet or not autoAttributeSet.enabled then
		return nil
	end

	-- init player attribute cache with current tree, items, and config
	local env = M.GetWeaponSetEnv(spec.build, targetWeaponSet, envCache)
	if not (env and env.player and env.player.modDB) then
		return nil
	end
	local beforeOutput = env.player and env.player.output
	local beforeAttrs = {
		str = (beforeOutput and beforeOutput.Str) or 0,
		dex = (beforeOutput and beforeOutput.Dex) or 0,
		int = (beforeOutput and beforeOutput.Int) or 0,
	}
	local hasWeaponSetNodes = M.HasWeaponSetAttributeNodes(spec, targetWeaponSet)
	local weights = M.GetEffectiveWeights(autoAttributeSet, env)
	local attrNodes, attrModOffsets = M.GetEligibleAttributeNodes(spec, targetWeaponSet, includeShared)

	-- Initialise "corrected" playerAttrCache, i.e. player stats, but with attributes from base attribute passives subtracted
	local playerAttrCache = M.InitAutoAttributePlayerCache(env, autoAttributeSet, attrModOffsets)

	-- Pass 1: Determine target attribute counts across all eligible nodes
	local targetCounts = { str = 0, dex = 0, int = 0 }
	for _ = 1, #attrNodes do
		local attrKey
		attrKey, playerAttrCache = M.GetAutoAttribute(autoAttributeSet, env, playerAttrCache, nil, weights)
		targetCounts[attrKey] = targetCounts[attrKey] + 1
	end

	-- Order Shared nodes before Weapon Set N nodes so Shared nodes are preserved preferentially
	local orderedNodes = { }
	for _, attrNode in ipairs(attrNodes) do
		if (attrNode.allocMode or 0) == 0 then
			t_insert(orderedNodes, attrNode)
		end
	end
	for _, attrNode in ipairs(attrNodes) do
		if (attrNode.allocMode or 0) == targetWeaponSet then
			t_insert(orderedNodes, attrNode)
		end
	end

	-- Pass 2: Preserve nodes whose current attribute is still needed, and collect excess nodes for reassignment
	local remaining = { str = targetCounts.str, dex = targetCounts.dex, int = targetCounts.int }
	local nodesToReassign = { }
	local sharedReallocated = createReallocateSummary()
	local weaponSetReallocated = createReallocateSummary()

	for _, attrNode in ipairs(orderedNodes) do
		local oldKey = ATTRIBUTE_NAME_TO_KEY[attrNode.dn]
		local scope = (attrNode.allocMode or 0) == targetWeaponSet and weaponSetReallocated or sharedReallocated
		scope.nodeCount = scope.nodeCount + 1
		scope.before[oldKey] = scope.before[oldKey] + 1
		if remaining[oldKey] > 0 then
			remaining[oldKey] = remaining[oldKey] - 1
			scope.after[oldKey] = scope.after[oldKey] + 1
		else
			t_insert(nodesToReassign, { node = attrNode, oldKey = oldKey, scope = scope })
		end
	end

	-- Do actual re-allocation only for excess nodes
	local totalChanged = #nodesToReassign
	local afterAttrs
	if totalChanged > 0 then
		local nextAttrIdx = 1
		for _, entry in ipairs(nodesToReassign) do
			while nextAttrIdx <= #ATTRIBUTE_LIST and remaining[ATTRIBUTE_LIST[nextAttrIdx]] <= 0 do
				nextAttrIdx = nextAttrIdx + 1
			end
			local newKey = ATTRIBUTE_LIST[nextAttrIdx]
			if not newKey then
				break
			end
			remaining[newKey] = remaining[newKey] - 1

			local attrIndex = M.GetOptionIndex(spec.tree.nodes[entry.node.id], newKey)
			spec:SwitchAttributeNode(entry.node.id, attrIndex)

			entry.scope.after[newKey] = entry.scope.after[newKey] + 1
			entry.scope.changed = entry.scope.changed + 1
			entry.scope.transitions[entry.oldKey][newKey] = entry.scope.transitions[entry.oldKey][newKey] + 1
		end

		-- Rebuild/refresh paths and update stats
		if spec.build.treeTab and spec.build.treeTab.viewer then
			spec.build.treeTab.viewer.searchStrCached = ""
		end
		spec:BuildAllDependsAndPaths()
		spec:AddUndoState()
		spec.build.buildFlag = true

		if envCache then
			envCache[targetWeaponSet] = nil
		end
		local calcs = spec.build.calcsTab and spec.build.calcsTab.calcs
		local afterOutput
		if calcs then
			local afterEnv = calcs.initEnv(spec.build, "CALCULATOR", { weaponSet = targetWeaponSet })
			calcs.perform(afterEnv)
			afterOutput = afterEnv and afterEnv.player and afterEnv.player.output
		end
		afterAttrs = {
			str = (afterOutput and afterOutput.Str) or 0,
			dex = (afterOutput and afterOutput.Dex) or 0,
			int = (afterOutput and afterOutput.Int) or 0,
		}
	else
		afterAttrs = copyTable(beforeAttrs)
	end

	return {
		targetWeaponSet = targetWeaponSet,
		includeShared = includeShared,
		hasWeaponSetNodes = hasWeaponSetNodes,
		totalChanged = totalChanged,
		attributes = {
			before = beforeAttrs,
			after = afterAttrs,
		},
		scopes = {
			shared = sharedReallocated,
			weaponSet = weaponSetReallocated,
		},
	}
end

-- Show a post-reallocation summary popup with total attribute changes and shared/set-specific node transition tables
---@param treeTab table TreeTab instance
---@param summary table | nil summary returned by `AutoReallocAllAttributeNodes`
function M.ShowReallocateSummaryPopup(treeTab, summary)
	if not summary or summary.totalChanged == 0 then
		main:OpenMessagePopup("Re-Allocation Summary", "No attribute travel nodes needed to be changed.")
		return
	end

	local build = treeTab.build
	local spec = build.spec
	local controls = { }
	local ctrlIdx = 0

	local function addLabel(x, y, height, text, point)
		ctrlIdx = ctrlIdx + 1
		controls["lbl" .. ctrlIdx] = new("LabelControl"):LabelControl({ point or "TOPLEFT", nil, "TOPLEFT" }, { x, y, 0, height }, text)
	end

	local function formatDelta(delta)
		if delta > 0 then
			return colorCodes.POSITIVE .. "+" .. delta .. "^7"
		elseif delta < 0 then
			return colorCodes.NEGATIVE .. tostring(delta) .. "^7"
		end
		return "^80^7"
	end

	local colX = {
		attr = 20,
		-- Right edges for right-aligned Total Attributes columns
		before = 165,
		after = 235,
		change = 310,
		-- Centers for centered Node Changes columns
		toStr = 146,
		toDex = 216,
		toInt = 288,
	}
	local targetColKeys = { str = "toStr", dex = "toDex", int = "toInt" }
	local windowWidth = 350
	local y = 24

	local weaponSetRoman = getWeaponSetLabel(summary.targetWeaponSet)
	local nodeWord = summary.totalChanged == 1 and "node" or "nodes"
	addLabel(
		colX.attr, y, 16,
		"^7Re-allocated " .. summary.totalChanged .. " attribute " .. nodeWord .. " for Weapon Set " .. weaponSetRoman .. "."
	)
	y = y + 26

	-- Section 1: Total character attributes for target weapon set
	addLabel(colX.attr, y, 16, "^7Total Attributes (Weapon Set " .. weaponSetRoman .. ")")
	y = y + 20
	addLabel(colX.before, y, 14, "^8Before", "TOPRIGHT")
	addLabel(colX.after, y, 14, "^8After", "TOPRIGHT")
	addLabel(colX.change, y, 14, "^8Change", "TOPRIGHT")
	y = y + 18

	for _, attr in ipairs(ATTRIBUTE_LIST) do
		local info = ATTRIBUTE_INFO[attr]
		local beforeVal = summary.attributes.before[attr] or 0
		local afterVal = summary.attributes.after[attr] or 0
		addLabel(colX.attr, y, 14, colorCodes[info.colorKey] .. info.name)
		addLabel(colX.before, y, 14, "^7" .. beforeVal, "TOPRIGHT")
		addLabel(colX.after, y, 14, "^7" .. afterVal, "TOPRIGHT")
		addLabel(colX.change, y, 14, formatDelta(afterVal - beforeVal), "TOPRIGHT")
		y = y + 18
	end

	-- Horizontal separator between Total Attributes and Individual Node Changes
	y = y + 6
	local separator = new("Control"):Control({ "TOPLEFT", nil, "TOPLEFT" }, { colX.attr, y, windowWidth - (colX.attr * 2), 1 })
	separator.Draw = function(self)
		local x, yPos = self:GetPos()
		local w, h = self:GetSize()
		SetDrawColor(0.5, 0.5, 0.5)
		DrawImage(nil, x, yPos, w, h)
	end
	controls.separator = separator
	y = y + 12

	-- Section 2+: Individual node change tables
	addLabel(colX.attr, y, 16, "^7Individual Node Changes ^8(for in-game respec)")
	y = y + 22

	local scopeTables = { }
	if summary.hasWeaponSetNodes then
		if summary.includeShared then
			t_insert(scopeTables, {
				title = "Shared - [" .. summary.scopes.shared.changed .. "]",
				data = summary.scopes.shared,
			})
		end
		t_insert(scopeTables, {
			title = "Set " .. weaponSetRoman .. " - [" .. summary.scopes.weaponSet.changed .. "]",
			data = summary.scopes.weaponSet,
		})
	else
		t_insert(scopeTables, {
			title = "Shared - [" .. summary.scopes.shared.changed .. "]",
			data = summary.scopes.shared,
		})
	end

	for _, tableSpec in ipairs(scopeTables) do
		local scope = tableSpec.data
		addLabel(colX.attr, y, 14, "^7" .. tableSpec.title)
		addLabel(colX.toStr, y, 14, "^8to " .. colorCodes.STRENGTH .. "Str", "TOP")
		addLabel(colX.toDex, y, 14, "^8to " .. colorCodes.DEXTERITY .. "Dex", "TOP")
		addLabel(colX.toInt, y, 14, "^8to " .. colorCodes.INTELLIGENCE .. "Int", "TOP")
		y = y + 18

		for _, sourceAttr in ipairs(ATTRIBUTE_LIST) do
			local info = ATTRIBUTE_INFO[sourceAttr]
			addLabel(colX.attr, y, 14, colorCodes[info.colorKey] .. info.name)

			for _, targetAttr in ipairs(ATTRIBUTE_LIST) do
				local cellText
				if targetAttr == sourceAttr then
					cellText = "^8X"
				else
					local count = scope.transitions[sourceAttr][targetAttr] or 0
					cellText = count > 0 and ("^7" .. count) or "^80"
				end
				addLabel(colX[targetColKeys[targetAttr]], y, 14, cellText, "TOP")
			end
			y = y + 18
		end
		y = y + 12
	end

	y = y + 6
	controls.ok = new("ButtonControl"):ButtonControl(nil, { -45, y, 80, 20 }, "OK", function()
		main:ClosePopup()
	end)
	controls.undo = new("ButtonControl"):ButtonControl(nil, { 45, y, 80, 20 }, "Undo", function()
		spec:Undo()
		build.buildFlag = true
		main:ClosePopup()
		M.ConfigureAutoAttributePopup(treeTab, summary.targetWeaponSet)
	end)

	main:OpenPopup(windowWidth, y + 36, "Re-Allocation Summary", controls, "ok", nil, "ok")
end

-- Helper function to add information about currently active auto attribute allocation config
---@param tooltip table
---@param node table
---@param build table
function M.AddAutoAttributeConfigHintToTooltip(tooltip, node, build)
	local configs = build and build.spec and build.spec.autoAttributeConfigs
	if not (node and node.isAttribute and configs) then
		return
	end
	local targetSet = M.ResolveTargetWeaponSet(build, build.spec.allocMode)
	local attrConfigIdx = M.ActiveAutoAttributeSetIdx(build, build.spec.allocMode, configs)
	local autoAttributeSet = configs[attrConfigIdx]

	if autoAttributeSet and autoAttributeSet.enabled then
		local hintTxt = colorCodes.TIP .. "Automatic Attribute Allocation is " .. colorCodes.POSITIVE .. "enabled^7"
		local weights = M.GetEffectiveWeights(autoAttributeSet)
		local parts = { }
		for _, attr in ipairs(ATTRIBUTE_LIST) do
			local info = ATTRIBUTE_INFO[attr]
			local maxStr = autoAttributeSet[attr].useMaxVal and (" ^8[max: " .. (autoAttributeSet[attr].max or "0") .. "]") or ""
			t_insert(parts, colorCodes[info.colorKey] .. info.stat .. ": ^7" .. (weights[attr] or 0) .. maxStr)
		end
		local configTxt = "^7Weights: " .. table.concat(parts, " ^7| ") .. "^7"
		tooltip:AddSeparator(14)
		tooltip:AddLine(14, hintTxt)
		tooltip:AddLine(14, configTxt)
		if autoAttributeSet.useAttrReq then
			local setLabel = getWeaponSetLabel(targetSet)
			tooltip:AddLine(14, "^8Prioritising Weapon Set " .. setLabel .. " Attribute Requirements^7")
		end
		tooltip:AddSeparator(14)
	end
end

-- Popup for configuration of automatic attribute allocation
---@param treeTab table TreeTab instance
---@param initialSet number | nil optional weapon set tab to open on (defaults to active weapon set)
function M.ConfigureAutoAttributePopup(treeTab, initialSet)
	local build = treeTab.build
	local spec = build.spec
	local setCount = M.GetWeaponSetCount(build)
	local selectedSet = (type(initialSet) == "number" and initialSet >= 1 and initialSet <= setCount)
		and initialSet or M.GetActiveWeaponSet(build)
	if selectedSet < 1 or selectedSet > setCount then
		selectedSet = 1
	end
	local envCache = { }

	-- returns currently active set of the attribute config
	---@return number
	local function cfgSet()
		return selectedSet
	end

	local controls = { }
	local configs = spec.autoAttributeConfigs and copyTable(spec.autoAttributeConfigs) or M.CreateDefaultConfigs(setCount) -- will initialize if not yet set
	for i = 1, setCount do
		if not configs[i] then
			configs[i] = createDefaultSetConfig()
		end
	end
	local backupConfigs = { } -- stores backups to restore values after set gets "overridden" via `useForAllSets`
	local currentReqs = { str = 0, dex = 0, int = 0 }

	-- Check if one set takes priority for all weapon sets (only across currently available sets)
	---@return number | nil
	local function getOverrideSet()
		return findOverrideSet(configs, setCount)
	end

	-- Highlight Max Value fields in red when an active Max limit is below the current attribute requirement
	local function updateMaxValHighlights()
		local currentSet = configs[cfgSet()]
		for _, attr in ipairs(ATTRIBUTE_LIST) do
			local maxCtrl = controls[attr .. "MaxVal"]
			if maxCtrl then
				local attrCfg = currentSet[attr]
				local isConflict = currentSet.enabled and currentSet.useAttrReq
					and attrCfg.useMaxVal and attrCfg.max ~= nil and attrCfg.max < (currentReqs[attr] or 0)
				maxCtrl.textCol = isConflict and colorCodes.NEGATIVE or "^7"
				maxCtrl.inactiveCol = isConflict and colorCodes.NEGATIVE or "^8"
			end
		end
	end

	-- used to disable/enable config fields when main option is set
	local function toggleOptions(state)
		local overrideSet = getOverrideSet()
		local isOverriden = overrideSet and overrideSet ~= cfgSet()

		-- loop over all controls and switch all except always active ones like "save" and "cancel" or special conditions
		for key, control in pairs(controls) do
			if not (key:find("enabled") or key:find("apply") or key:find("cancel") or key:find("weaponSwap") or key:find("reallocateAll")) then
				control.enabled = state
			elseif key:find("enabled") then
				-- always disable overall `enabled` checkbox if set is overridden, otherwise always enable
				if isOverriden then
					control.enabled = false
				else
					control.enabled = true
				end
			elseif key:find("reallocateAll") then
				-- reallocation still possible from overriden set based on values from other set
				if isOverriden then
					control.enabled = configs[overrideSet].enabled
				else
					control.enabled = state
				end
			end
		end
		updateMaxValHighlights()
	end

	local function updateControlValues()
		local nominalSetIdx = cfgSet()
		local effectiveSetIdx = getOverrideSet() or nominalSetIdx
		local isOverride = effectiveSetIdx ~= nominalSetIdx

		if isOverride then
			-- copy a backup of overriden set
			if not backupConfigs[nominalSetIdx] then
				backupConfigs[nominalSetIdx] = configs[nominalSetIdx]
			end
			-- populate UI with copied stats from effective set, except `useForAllSets`
			configs[nominalSetIdx] = copyTable(configs[effectiveSetIdx])
			configs[nominalSetIdx].useForAllSets = false -- set to false, as this is just the "clone"
		else
			-- if no longer overriden, retrieve and delete stored backup
			if backupConfigs[nominalSetIdx] then
				configs[nominalSetIdx] = backupConfigs[nominalSetIdx]
				backupConfigs[nominalSetIdx] = nil
			end
		end

		local currentSet = configs[nominalSetIdx]
		local env = currentSet.useAttrReq and M.GetWeaponSetEnv(build, nominalSetIdx, envCache) or nil
		currentReqs = M.GetAttributeRequirements(env)

		-- Update general toggle controls
		controls.enabledCheck.state = currentSet.enabled
		controls.useAttrReqCheck.state = currentSet.useAttrReq
		controls.ignoreEquipmentModsCheck.state = currentSet.ignoreEquipmentMods
		controls.ignoreJewelModsCheck.state = currentSet.ignoreJewelMods
		controls.useForAllSetsCheck.state = currentSet.useForAllSets

		-- Update dynamically generated attribute rows
		for _, attr in ipairs(ATTRIBUTE_LIST) do
			controls[attr .. "Weight"]:SetText(tostring(currentSet[attr].weight or ""), false)
			controls[attr .. "MaxVal"]:SetText(tostring(currentSet[attr].max or ""), false)
			controls[attr .. "UseMaxVal"].state = currentSet[attr].useMaxVal
		end

		-- Correctly toggle controls based on whether the current set is not overridden & enabled
		toggleOptions((not isOverride) and currentSet.enabled)
	end

	-- UI dimensions
	-- Main popup window
	local window = {
		width = 450,
		height = 350,
	}
	-- 'save' and 'cancel' buttons
	local mainButton = {
		width = 100,
		height = 20,
		x = { }, -- left/right/center button x values assigned after
		y = 310,
	}
	mainButton.x.center = 0
	mainButton.x.left = m_floor(-mainButton.width - (mainButton.width * 0.1))
	mainButton.x.right = m_floor(mainButton.width + (mainButton.width * 0.1))

	-- config settings
	local settingsSection = {
		width = 400,
		height = 165,
		gapTop = 80,
		marginX = 45,
		marginY = 20,
	}
	local settingsColumns = {
		[1] = {
			id = "attribute",
			header = "Attribute",
			width = 110,
			height = 16,
		},
		[2] = {
			id = "weight",
			header = "Weight",
			width = 65,
			height = 16,
		},
		[3] = {
			id = "maxVal",
			header = "Max Value",
			width = 65,
			height = 16,
		},
		[4] = {
			id = "useMaxVal",
			header = "Limit to Max?",
			width = 65,
			height = 16,
		},
	}

	-- Actual control elements
	-- Main Checkbox (for generally enabling auto config)
	controls.enabledLabel = new("LabelControl"):LabelControl(nil, { -90, 35, 135, 16 }, "^7Enable Automatic Allocation")
	controls.enabledCheck = new("CheckBoxControl"):CheckBoxControl(
		{ "LEFT", controls.enabledLabel, "RIGHT" }, { 10, 0, 18 }, "",
		function(value)
			configs[cfgSet()].enabled = value
			toggleOptions(value)
		end,
		"^7Automatically decides which attribute to allocate on travel nodes,\n"
			.. "according to your configured weights and current total attributes.",
		configs[cfgSet()].enabled
	)

	-- Weapon Set swap controls (dynamically supports 2+ weapon sets)
	controls.weaponSwapLabel = new("LabelControl"):LabelControl(nil, { 165, 14, 80, 16 }, "^7Weapon Set")
	local swapBtnWidth = 22
	local swapBtnGap = 2
	local totalSwapWidth = (setCount * swapBtnWidth) + ((setCount - 1) * swapBtnGap)
	local firstSwapOffsetX = -m_floor((totalSwapWidth - swapBtnWidth) / 2)
	for setIdx = 1, setCount do
		local btnAnchor = setIdx == 1
			and { "TOP", controls.weaponSwapLabel, "BOTTOM" }
			or { "LEFT", controls["weaponSwapButton" .. (setIdx - 1)], "RIGHT" }
		local btnPos = setIdx == 1
			and { firstSwapOffsetX, 4, swapBtnWidth, 18 }
			or { swapBtnGap, 0, swapBtnWidth, 18 }
		local btn = new("ButtonControl"):ButtonControl(
			btnAnchor, btnPos, getWeaponSetLabel(setIdx),
			function()
				selectedSet = setIdx
				updateControlValues()
			end
		)
		btn.overSizeText = 2
		btn.locked = function() return cfgSet() == setIdx end
		controls["weaponSwapButton" .. setIdx] = btn
	end

	controls.weaponSetHint = new("LabelControl"):LabelControl({ "TOP", controls.weaponSwapLabel, "BOTTOM" }, { 0, 30, 80, 16 },
		function()
			return colorCodes.TIP .. "Using Set " .. getWeaponSetLabel(getOverrideSet())
		end
	)
	controls.weaponSetHint.shown = function()
		local override = getOverrideSet()
		return override and override ~= cfgSet()
	end

	-- Section for config settings
	-- Header columns
	controls.settingsSection = new("SectionControl"):SectionControl(
		nil, { 0, settingsSection.gapTop, settingsSection.width, settingsSection.height }, "^8Allocation Settings"
	)
	for i, column in ipairs(settingsColumns) do
		local anchor = i == 1
			and { "TOPLEFT", controls.settingsSection, "TOPLEFT" }
			or { "LEFT", controls[settingsColumns[i - 1].id .. "Label"], "RIGHT" }
		local marginY = i == 1 and settingsSection.marginY or 0
		controls[column.id .. "Label"] = new("LabelControl"):LabelControl(
			anchor, { i ~= 1 and settingsSection.marginX or 8, marginY, column.width, column.height }, "^7" .. column.header
		)
	end
	-- Attribute settings
	local attrEditTabGroup = { }
	for i, attr in ipairs(ATTRIBUTE_LIST) do
		local attrInfo = ATTRIBUTE_INFO[attr]
		local prevLabel = i == 1 and controls.attributeLabel or controls[ATTRIBUTE_LIST[i - 1] .. "Label"]
		controls[attr .. "Label"] = new("LabelControl"):LabelControl(
			{ "TOPLEFT", prevLabel, "BOTTOMLEFT" },
			{ 0, settingsSection.marginY / 2, settingsColumns[1].width, settingsColumns[1].height - 2 },
			colorCodes[attrInfo.colorKey] .. attrInfo.name .. ":^7"
		)
		controls[attr .. "Weight"] = new("EditControl"):EditControl(
			{ "LEFT", controls[attr .. "Label"], "LEFT" },
			{ settingsSection.marginX + controls.attributeLabel.width(), 0, settingsColumns[2].width, settingsColumns[2].height },
			configs[cfgSet()][attr].weight, nil, "%D", nil,
			function(value)
				configs[cfgSet()][attr].weight = tonumber(value)
			end,
			nil, nil, true
		)
		controls[attr .. "Weight"]:AddToTabGroup(attrEditTabGroup)
		controls[attr .. "MaxVal"] = new("EditControl"):EditControl(
			{ "LEFT", controls[attr .. "Weight"], "LEFT" },
			{ settingsSection.marginX + controls.weightLabel.width(), 0, settingsColumns[3].width, settingsColumns[3].height },
			configs[cfgSet()][attr].max, nil, "%D", nil,
			function(value)
				configs[cfgSet()][attr].max = tonumber(value)
				updateMaxValHighlights()
			end,
			nil, nil, true
		)
		controls[attr .. "MaxVal"].tooltipFunc = function(tooltip)
			tooltip:Clear()
			local currentSet = configs[cfgSet()]
			local attrCfg = currentSet[attr]
			local reqVal = currentReqs[attr] or 0
			if currentSet.enabled and currentSet.useAttrReq and attrCfg.useMaxVal
				and attrCfg.max ~= nil and attrCfg.max < reqVal then
				local setLabel = getWeaponSetLabel(cfgSet())
				tooltip:AddLine(16, colorCodes.NEGATIVE .. string.format(
					"Max Value (%d) is below the current %s requirement (%d) for Weapon Set %s.",
					attrCfg.max, attrInfo.name, reqVal, setLabel
				))
				tooltip:AddLine(16, "^7Manual Max Value takes priority and will stop allocating\n"
					.. attrInfo.name .. " before the requirement is met.")
			end
		end
		controls[attr .. "MaxVal"]:AddToTabGroup(attrEditTabGroup)
		controls[attr .. "UseMaxVal"] = new("CheckBoxControl"):CheckBoxControl(
			{ "LEFT", controls[attr .. "MaxVal"], "LEFT" },
			{ settingsSection.marginX + controls.maxValLabel.width(), 0, settingsColumns[4].height },
			"",
			function(state)
				if state then -- If box is switched to 'checked', only allow change if less than two boxes are checked
					local cur = configs[cfgSet()]
					local maxCheckCount = (cur.str.useMaxVal and 1 or 0)
						+ (cur.dex.useMaxVal and 1 or 0)
						+ (cur.int.useMaxVal and 1 or 0)
					if maxCheckCount < 2 then
						cur[attr].useMaxVal = state
					else
						controls[attr .. "UseMaxVal"].state = false
					end
				else
					configs[cfgSet()][attr].useMaxVal = state
				end
				updateMaxValHighlights()
			end,
			"^7Ignores the weight and stops allocating this attribute\nonce the Max Value threshold is reached.\n"
				.. "^8(No more than two attributes can be limited this way)^7",
			configs[cfgSet()][attr].useMaxVal
		)
	end

	-- Extra Options Section
	-- Sum of dynamic widths and margins
	local extraOptionsXOffset = controls[settingsColumns[1].id .. "Label"].width()
		+ controls[settingsColumns[2].id .. "Label"].width()
		+ (2 * settingsSection.marginX)

	-- Meet Attribute Requirements First option
	controls.useAttrReqLabel = new("LabelControl"):LabelControl(
		{ "TOPLEFT", controls.intLabel, "BOTTOMLEFT" },
		{ 0, settingsSection.marginY, settingsColumns[1].width, settingsColumns[1].height },
		"^7Meet Requirements First"
	)
	controls.useAttrReqCheck = new("CheckBoxControl"):CheckBoxControl(
		{ "LEFT", controls.useAttrReqLabel, "LEFT" }, { extraOptionsXOffset, 0, 18 }, "",
		function(state)
			configs[cfgSet()].useAttrReq = state
			updateControlValues()
		end,
		"^7Prioritises satisfying current attribute requirements (Str/Dex/Int)\n"
			.. "before distributing remaining nodes using your configured Weights.\n"
			.. "^8(Manual \"Max Value\" limits still take priority over requirements)^7",
		configs[cfgSet()].useAttrReq
	)
	controls.attrReqHint = new("LabelControl"):LabelControl(
		{ "LEFT", controls.useAttrReqCheck, "RIGHT" }, { 8, 0, 0, 16 },
		function()
			return "^8(Req: "
				.. colorCodes.STRENGTH .. (currentReqs.str or 0) .. "^8 / "
				.. colorCodes.DEXTERITY .. (currentReqs.dex or 0) .. "^8 / "
				.. colorCodes.INTELLIGENCE .. (currentReqs.int or 0) .. "^8)"
		end
	)
	controls.attrReqHint.shown = function()
		return configs[cfgSet()].useAttrReq
	end

	-- Ignore Mods options (Equipment / Jewels)
	controls.ignoreModsLabel = new("LabelControl"):LabelControl(
		{ "TOPLEFT", controls.useAttrReqLabel, "BOTTOMLEFT" },
		{ 0, 10, settingsColumns[1].width, settingsColumns[1].height },
		"^7Ignore Item Mods"
	)
	controls.ignoreEquipmentModsCheck = new("CheckBoxControl"):CheckBoxControl(
		{ "LEFT", controls.ignoreModsLabel, "LEFT" }, { extraOptionsXOffset, 0, 18 }, "",
		function(value)
			configs[cfgSet()].ignoreEquipmentMods = value
		end,
		"^7Ignores attribute modifiers gained from equipped gear,\nflasks/charms, and runes when calculating total attributes.\n"
			.. "^8(Includes both flat and percentage modifiers)^7",
		configs[cfgSet()].ignoreEquipmentMods
	)
	controls.ignoreEquipmentModsLabel = new("LabelControl"):LabelControl(
		{ "LEFT", controls.ignoreEquipmentModsCheck, "RIGHT" }, { 5, 0, 0, 14 }, "^7Equipment"
	)
	controls.ignoreJewelModsCheck = new("CheckBoxControl"):CheckBoxControl(
		{ "LEFT", controls.ignoreEquipmentModsLabel, "RIGHT" }, { 14, 0, 18 }, "",
		function(value)
			configs[cfgSet()].ignoreJewelMods = value
		end,
		"^7Ignores attribute modifiers gained from socketed jewels\nwhen calculating total player attributes.\n"
			.. "^8(Includes both flat and percentage modifiers)^7",
		configs[cfgSet()].ignoreJewelMods
	)
	controls.ignoreJewelModsLabel = new("LabelControl"):LabelControl(
		{ "LEFT", controls.ignoreJewelModsCheck, "RIGHT" }, { 5, 0, 0, 14 }, "^7Jewels"
	)

	-- Use for all weapon sets option
	controls.useForAllSetsLabel = new("LabelControl"):LabelControl(
		{ "TOPLEFT", controls.ignoreModsLabel, "BOTTOMLEFT" },
		{ 0, 10, settingsColumns[1].width, settingsColumns[1].height },
		"^7Use for all Weapon Sets"
	)
	controls.useForAllSetsCheck = new("CheckBoxControl"):CheckBoxControl(
		{ "LEFT", controls.useForAllSetsLabel, "LEFT" }, { extraOptionsXOffset, 0, 18 }, "",
		function(value)
			local activeSet = cfgSet()
			configs[activeSet].useForAllSets = value
			-- make sure setting isn't true for multiple sets
			if value then
				for idx, configSet in ipairs(configs) do
					if idx ~= activeSet then
						configSet.useForAllSets = false
					end
				end
			end
		end,
		"^7Uses the settings from this set regardless of active weapon set.\n"
			.. "^8(Attribute requirements will still be based on each respective weapon set)^7",
		configs[cfgSet()].useForAllSets
	)

	-- function to make sure changes are saved
	local function applyChanges()
		-- restore backups if any exist
		for idx, backup in pairs(backupConfigs) do
			configs[idx] = backup
		end

		spec.autoAttributeConfigs = copyTable(configs)

		-- Enable "Save" build button, if autoAttributeConfig changed
		if not tableDeepEquals(spec.autoAttributeConfigs, spec.autoAttributeConfigsSaved) then
			treeTab.autoAttrFlag = true
		end
	end

	-- Apply changes button
	controls.apply = new("ButtonControl"):ButtonControl(
		nil, { mainButton.x.left, mainButton.y, mainButton.width, mainButton.height }, "Save Config",
		function()
			applyChanges()
			main:ClosePopup()
		end
	)

	-- Re-allocate all button
	controls.reallocateAll = new("ButtonControl"):ButtonControl(
		nil, { mainButton.x.center, mainButton.y, mainButton.width, mainButton.height }, "Re-Allocate All",
		function()
			local targetSet = cfgSet()
			local function runRealloc(includeShared)
				applyChanges() -- save changes first
				local summary = M.AutoReallocAllAttributeNodes(spec, targetSet, includeShared, envCache)
				main:ClosePopup() -- close main popup
				M.ShowReallocateSummaryPopup(treeTab, summary)
			end
			-- Open confirmation popup first
			local targetSetLabel = getWeaponSetLabel(targetSet)
			if M.HasWeaponSetAttributeNodes(spec, targetSet) then
				main:OpenConfirmPopup(
					"Confirm Re-Allocation",
					"Re-allocate attribute travel nodes based on your Auto Attribute settings for Weapon Set "
						.. targetSetLabel .. ".\n\n"
						.. "Choose whether to re-allocate both shared and Weapon Set " .. targetSetLabel
						.. " nodes, or only Weapon Set " .. targetSetLabel .. " nodes.",
					"Shared + Set " .. targetSetLabel,
					function()
						runRealloc(true)
					end,
					"Set " .. targetSetLabel .. " Only",
					function()
						runRealloc(false)
					end
				)
			else
				main:OpenConfirmPopup(
					"Confirm Re-Allocation",
					"This will re-allocate all attribute travel nodes based on your Auto Attribute settings\n"
						.. "for Weapon Set " .. targetSetLabel .. ".\n\nContinue?",
					"Confirm",
					function()
						runRealloc(true)
					end
				)
			end
		end
	)

	-- Cancel button
	controls.cancel = new("ButtonControl"):ButtonControl(
		nil, { mainButton.x.right, mainButton.y, mainButton.width, mainButton.height }, "Cancel",
		function()
			main:ClosePopup()
		end
	)

	main:OpenPopup(window.width, window.height, "Auto Attribute Config", controls, "apply", nil, "cancel")

	-- do an initial update upon first opening
	updateControlValues()
end

return M
