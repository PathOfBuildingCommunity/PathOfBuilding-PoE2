-- Path of Building PoE2 — headless JSON bridge for the MCP server.
--
-- Run from the `src` directory:  luajit /path/to/bridge.lua
-- Protocol: one JSON request per stdin line  {"id":1,"cmd":"stats","args":{...}}
--           one JSON response per stdout line, prefixed with "@@POB@@"
--           {"id":1,"ok":true,"result":...} or {"id":1,"ok":false,"error":"..."}
-- Anything else PoB prints is redirected to stderr so stdout stays clean.

package.path = "../runtime/lua/?.lua;../runtime/lua/?/init.lua;" .. package.path

local stdout = io.stdout
local PREFIX = "@@POB@@"

-- Route all print() output (PoB logs, ConPrintf) to stderr
print = function(...)
	local parts = { }
	for i = 1, select("#", ...) do
		parts[i] = tostring(select(i, ...))
	end
	io.stderr:write(table.concat(parts, "\t"), "\n")
end

dofile("HeadlessWrapper.lua")

local json = require("dkjson")

---------------------------------------------------------------------------
-- Helpers
---------------------------------------------------------------------------

local function stripColours(s)
	if type(s) ~= "string" then return s end
	return (s:gsub("%^x%x%x%x%x%x%x", ""):gsub("%^%d", ""))
end

local function recalc()
	build.buildFlag = true
	runCallback("OnFrame")
end

local KEY_STATS = {
	-- offence
	"FullDPS", "CombinedDPS", "TotalDPS", "TotalDot", "AverageHit", "AverageDamage", "Speed",
	"HitChance", "CritChance", "CritMultiplier", "BleedDPS", "IgniteDPS", "PoisonDPS",
	"ManaCost", "LifeCost",
	-- pools
	"Life", "LifeUnreserved", "EnergyShield", "Mana", "ManaUnreserved", "Spirit", "SpiritUnreserved",
	"Str", "Dex", "Int",
	-- defence
	"Armour", "Evasion", "EvadeChance", "DeflectChance", "BlockChance", "SpellBlockChance",
	"FireResist", "ColdResist", "LightningResist", "ChaosResist",
	"FireResistOverCap", "ColdResistOverCap", "LightningResistOverCap",
	"TotalEHP", "PhysicalMaximumHitTaken", "FireMaximumHitTaken", "ColdMaximumHitTaken",
	"LightningMaximumHitTaken", "ChaosMaximumHitTaken",
	-- recovery / misc
	"LifeRegenRecovery", "EnergyShieldRegenRecovery", "ManaRegenRecovery", "LifeLeechGainRate",
	"EffectiveMovementSpeedMod",
}

local function output()
	return build.calcsTab.mainOutput or { }
end

local function snapshot()
	local out, snap = output(), { }
	for _, k in ipairs(KEY_STATS) do
		if type(out[k]) == "number" then
			snap[k] = out[k]
		end
	end
	if type(out.Minion) == "table" then
		for _, k in ipairs({ "CombinedDPS", "TotalDPS", "Life", "EnergyShield" }) do
			if type(out.Minion[k]) == "number" then
				snap["Minion" .. k] = out.Minion[k]
			end
		end
	end
	return snap
end

local function round(v, places)
	local m = 10 ^ (places or 2)
	return math.floor(v * m + 0.5) / m
end

local function diff(before, after)
	local changes = { }
	for k, v in pairs(after) do
		local b = before[k] or 0
		if math.abs(v - b) > 1e-6 then
			changes[k] = { before = round(b), after = round(v), change = round(v - b),
				percent = b ~= 0 and round((v - b) / math.abs(b) * 100, 1) or json.null }
		end
	end
	return changes
end

-- Run a mutation and report how key stats changed
local function mutate(fn)
	local before = snapshot()
	local result = fn() or { }
	recalc()
	result.statChanges = diff(before, snapshot())
	return result
end

local function lower(s) return (s or ""):lower() end

local function mainSkillName()
	local env = build.calcsTab.mainEnv
	local skill = env and env.player and env.player.mainSkill
	if skill and skill.activeEffect and skill.activeEffect.grantedEffect then
		return skill.activeEffect.grantedEffect.name
	end
end

local function nodeInfo(node)
	return {
		id = node.id,
		name = node.dn,
		type = node.type,
		stats = node.sd,
		allocated = node.alloc or false,
		pathCost = node.pathDist ~= 1000 and node.pathDist or json.null,
		ascendancy = node.ascendancyName,
	}
end

local function findNode(ref)
	local nodes = build.spec.nodes
	if type(ref) == "number" or tonumber(ref) then
		return nodes[tonumber(ref)]
	end
	-- by name: prefer an unallocated, reachable match with the shortest path
	local best
	local target = lower(ref)
	for _, node in pairs(nodes) do
		if node.dn and lower(node.dn) == target then
			if not best
				or (best.alloc and not node.alloc)
				or ((node.pathDist or 1000) < (best.pathDist or 1000) and not node.alloc) then
				best = node
			end
		end
	end
	return best
end

local function itemSummary(item)
	if not item then return nil end
	local function lines(list)
		local out = { }
		for _, ml in ipairs(list or { }) do
			local text = stripColours(ml.line)
			if ml.extra then
				text = text .. "  [UNSUPPORTED]"
			end
			table.insert(out, text)
		end
		return out
	end
	return {
		id = item.id,
		name = item.name,
		base = item.baseName,
		rarity = item.rarity,
		implicits = lines(item.implicitModLines),
		explicits = lines(item.explicitModLines),
		enchants = lines(item.enchantModLines),
		runes = lines(item.runeModLines),
	}
end

local function equippedSlots()
	local slots = { }
	for name, slot in pairs(build.itemsTab.slots) do
		if slot.selItemId and slot.selItemId ~= 0 then
			slots[name] = build.itemsTab.items[slot.selItemId]
		end
	end
	return slots
end

local function equipToSlot(slotName, itemId)
	local slot = build.itemsTab.slots[slotName]
	if not slot then
		error("Unknown slot '" .. tostring(slotName) .. "'")
	end
	slot:SetSelItemId(itemId)
	build.itemsTab:PopulateSlots()
	build.itemsTab:AddUndoState()
end

local configOptions
local function getConfigOptions()
	configOptions = configOptions or LoadModule("Modules/ConfigOptions")
	return configOptions
end

local function sanitise(value, depth, seen)
	depth = depth or 0
	seen = seen or { }
	local t = type(value)
	if t == "string" then return stripColours(value) end
	if t == "number" or t == "boolean" then return value end
	if t ~= "table" or depth > 5 or seen[value] then return nil end
	seen[value] = true
	local out, isArray = { }, #value > 0
	if isArray then
		for i, v in ipairs(value) do out[i] = sanitise(v, depth + 1, seen) end
	else
		local n = 0
		for k, v in pairs(value) do
			if type(k) == "string" or type(k) == "number" then
				local s = sanitise(v, depth + 1, seen)
				if s ~= nil then
					out[tostring(k)] = s
					n = n + 1
					if n > 200 then break end
				end
			end
		end
	end
	seen[value] = nil
	return out
end

---------------------------------------------------------------------------
-- Commands
---------------------------------------------------------------------------

local commands = { }

function commands.ping()
	return { pong = true, treeVersion = build.spec and build.spec.treeVersion }
end

function commands.new_build(args)
	newBuild()
	if args.class then
		commands.set_class(args)
	end
	if args.level then
		commands.set_level(args)
	end
	recalc()
	return commands.info()
end

function commands.load_xml(args)
	loadBuildFromXML(args.xml, args.name or "Imported build")
	recalc()
	return commands.info()
end

function commands.save_xml()
	local xml = build:SaveDB("mcp")
	if not xml then error("Failed to serialise build") end
	return { xml = xml }
end

function commands.set_level(args)
	return mutate(function()
		local level = math.min(math.max(tonumber(args.level) or 1, 1), 100)
		build.characterLevel = level
		build.characterLevelAutoMode = false
		if build.controls.characterLevel then
			build.controls.characterLevel:SetText(tostring(level))
		end
		return { level = level }
	end)
end

function commands.set_class(args)
	return mutate(function()
		local spec = build.spec
		local tree = spec.tree
		local warnings = { }
		if args.class then
			local classId
			for id, class in pairs(tree.classes) do
				if lower(class.name) == lower(args.class) then classId = id end
			end
			if not classId then
				local names = { }
				for _, class in pairs(tree.classes) do table.insert(names, class.name) end
				error("Unknown class '" .. args.class .. "'. Classes: " .. table.concat(names, ", "))
			end
			if classId ~= spec.curClassId then
				if spec:CountAllocNodes() > 0 and not spec:IsClassConnected(classId) then
					spec:ResetNodes()
					table.insert(warnings, "Passive tree was reset because the new class start is not connected to the allocated nodes")
				end
				spec:SelectClass(classId)
			end
		end
		if args.ascendancy then
			local ascendId
			for id, asc in pairs(spec.curClass.classes) do
				if lower(asc.name) == lower(args.ascendancy) or lower(asc.id) == lower(args.ascendancy) then ascendId = id end
			end
			if not ascendId then
				local names = { }
				for id, asc in pairs(spec.curClass.classes) do if id ~= 0 then table.insert(names, asc.name) end end
				error("Unknown ascendancy '" .. args.ascendancy .. "' for " .. spec.curClassName .. ". Options: " .. table.concat(names, ", "))
			end
			spec:SelectAscendClass(ascendId)
		end
		spec:AddUndoState()
		return { class = spec.curClassName, ascendancy = spec.curAscendClassName, warnings = warnings }
	end)
end

function commands.info()
	local spec = build.spec
	local used, ascUsed, secondaryAscUsed = spec:CountAllocNodes()
	local keyNodes = { }
	for _, node in pairs(spec.allocNodes) do
		if node.type == "Notable" or node.type == "Keystone" or (node.ascendancyName and node.type ~= "AscendClassStart") then
			table.insert(keyNodes, { id = node.id, name = node.dn, type = node.type, ascendancy = node.ascendancyName })
		end
	end
	table.sort(keyNodes, function(a, b) return a.name < b.name end)

	local groups = { }
	for i, group in ipairs(build.skillsTab.socketGroupList) do
		local gems = { }
		for _, gem in ipairs(group.gemList) do
			table.insert(gems, {
				name = gem.gemData and gem.gemData.name or gem.nameSpec,
				level = gem.level, quality = gem.quality, enabled = gem.enabled,
				support = gem.gemData and gem.gemData.grantedEffect and gem.gemData.grantedEffect.support or false,
				error = gem.errMsg,
			})
		end
		table.insert(groups, {
			index = i, label = group.label ~= "" and group.label or nil, slot = group.slot,
			enabled = group.enabled, includeInFullDPS = group.includeInFullDPS or false,
			source = group.source, isMain = (i == build.mainSocketGroup), gems = gems,
		})
	end

	local items = { }
	for slotName, item in pairs(equippedSlots()) do
		items[slotName] = { name = item.name, base = item.baseName, rarity = item.rarity }
	end

	return {
		name = build.buildName,
		class = spec.curClassName,
		ascendancy = spec.curAscendClassName,
		level = build.characterLevel,
		treeVersion = spec.treeVersion,
		passivePointsUsed = used,
		ascendancyPointsUsed = ascUsed,
		secondaryAscendancyPointsUsed = secondaryAscUsed,
		keyPassives = keyNodes,
		mainSkill = mainSkillName(),
		mainSocketGroup = build.mainSocketGroup,
		skillGroups = groups,
		equipped = items,
		stats = snapshot(),
	}
end

function commands.stats(args)
	local out = output()
	local result = { mainSkill = mainSkillName() }
	if args.all then
		local all = { }
		for k, v in pairs(out) do
			if type(v) == "number" or type(v) == "boolean" then all[k] = v end
		end
		result.stats = all
	elseif args.keys then
		local sel = { }
		for _, k in ipairs(args.keys) do sel[k] = sanitise(out[k]) end
		result.stats = sel
	else
		result.stats = snapshot()
	end
	return result
end

function commands.breakdown(args)
	local env = build.calcsTab.mainEnv
	local actor = args.minion and env.minion or env.player
	if not actor then error("No such actor") end
	local bd = actor.breakdown and actor.breakdown[args.stat]
	return { stat = args.stat, value = sanitise(actor.output[args.stat]), breakdown = sanitise(bd) or json.null }
end

-- Passive tree --------------------------------------------------------------

function commands.search_nodes(args)
	local query = lower(args.query)
	local typeFilter = args.type and lower(args.type)
	local results = { }
	for _, node in pairs(build.spec.nodes) do
		if node.dn and node.type ~= "ClassStart" and node.type ~= "AscendClassStart" and node.type ~= "OnlyImage" then
			local hay = lower(node.dn) .. "\n" .. lower(table.concat(node.sd or { }, "\n"))
			local typeOk = not typeFilter or lower(node.type) == typeFilter
			local reachOk = not args.reachableOnly or (node.path ~= nil and not node.alloc)
			if typeOk and reachOk and (query == "" or hay:find(query, 1, true)) then
				table.insert(results, node)
			end
		end
	end
	table.sort(results, function(a, b)
		if (a.alloc or false) ~= (b.alloc or false) then return not a.alloc end
		return (a.pathDist or 1000) < (b.pathDist or 1000)
	end)
	local out = { }
	for i = 1, math.min(#results, args.limit or 25) do
		table.insert(out, nodeInfo(results[i]))
	end
	return { total = #results, nodes = out }
end

function commands.allocate(args)
	return mutate(function()
		local done, failed = { }, { }
		for _, ref in ipairs(args.nodes or { }) do
			local node = findNode(ref)
			if not node then
				table.insert(failed, { node = ref, reason = "not found" })
			elseif node.alloc then
				table.insert(failed, { node = ref, reason = "already allocated" })
			elseif not node.path then
				table.insert(failed, { node = ref, reason = "no path from the allocated tree (wrong class/ascendancy?)" })
			else
				local cost = #node.path
				build.spec:AllocNode(node)
				table.insert(done, { id = node.id, name = node.dn, pointsSpent = cost })
			end
		end
		build.spec:AddUndoState()
		local used, ascUsed = build.spec:CountAllocNodes()
		return { allocated = done, failed = failed, passivePointsUsed = used, ascendancyPointsUsed = ascUsed }
	end)
end

function commands.deallocate(args)
	return mutate(function()
		local done, failed = { }, { }
		for _, ref in ipairs(args.nodes or { }) do
			local node = findNode(ref)
			if node and node.alloc then
				build.spec:DeallocNode(node)
				table.insert(done, { id = node.id, name = node.dn })
			else
				table.insert(failed, { node = ref, reason = node and "not allocated" or "not found" })
			end
		end
		build.spec:AddUndoState()
		local used, ascUsed = build.spec:CountAllocNodes()
		return { deallocated = done, failed = failed, passivePointsUsed = used, ascendancyPointsUsed = ascUsed }
	end)
end

local EHP_STATS = { TotalEHP = true, PhysicalMaximumHitTaken = true, FireMaximumHitTaken = true,
	ColdMaximumHitTaken = true, LightningMaximumHitTaken = true, ChaosMaximumHitTaken = true }

local function statValue(out, stat)
	if stat:match("^Minion") and type(out.Minion) == "table" then
		return out.Minion[stat:sub(7)] or 0
	end
	return type(out[stat]) == "number" and out[stat] or 0
end

function commands.rank_nodes(args)
	local stat = args.stat or "CombinedDPS"
	local maxCost = args.maxCost or 5
	local types = { }
	for _, t in ipairs(args.types or { "Notable", "Keystone" }) do types[lower(t)] = true end
	local calcFunc, base = build.calcsTab:GetMiscCalculator()
	local useFullDPS = stat == "FullDPS"
	local skipEHP = not EHP_STATS[stat]
	local baseValue = statValue(base, stat)
	local results = { }
	local evaluated = 0
	for _, node in pairs(build.spec.nodes) do
		if not node.alloc and node.path and node.modKey ~= "" and node.pathDist and node.pathDist <= maxCost
			and (types.all or types[lower(node.type)]) and node.type ~= "ClassStart" and node.type ~= "AscendClassStart" then
			local addNodes = { }
			for _, n in ipairs(node.path) do addNodes[n] = true end
			local out = calcFunc({ addNodes = addNodes }, useFullDPS, nil, skipEHP)
			evaluated = evaluated + 1
			local delta = statValue(out, stat) - baseValue
			table.insert(results, {
				id = node.id, name = node.dn, type = node.type, stats = node.sd,
				pathCost = #node.path, gain = round(delta),
				gainPercent = baseValue ~= 0 and round(delta / math.abs(baseValue) * 100, 2) or json.null,
				gainPerPoint = round(delta / #node.path),
			})
		end
	end
	table.sort(results, function(a, b) return a.gainPerPoint > b.gainPerPoint end)
	local out = { }
	for i = 1, math.min(#results, args.limit or 15) do out[i] = results[i] end
	return { stat = stat, baseValue = round(baseValue), evaluated = evaluated, nodes = out }
end

-- Items -----------------------------------------------------------------------

function commands.list_items()
	local out = { }
	for slotName, item in pairs(equippedSlots()) do
		out[slotName] = itemSummary(item)
	end
	return out
end

function commands.get_item_text(args)
	local item = equippedSlots()[args.slot]
	if not item then error("Nothing equipped in '" .. tostring(args.slot) .. "'") end
	return { slot = args.slot, text = stripColours(item:BuildRaw()) }
end

function commands.equip_item(args)
	return mutate(function()
		local itemsTab = build.itemsTab
		itemsTab:CreateDisplayItemFromRaw(args.text, true)
		local item = itemsTab.displayItem
		if not item or not item.base then
			itemsTab:SetDisplayItem()
			error("Could not parse the item text (unknown base type?)")
		end
		local slotName = args.slot or item:GetPrimarySlot()
		if slotName and not itemsTab:IsItemValidForSlot(item, slotName) then
			itemsTab:SetDisplayItem()
			error("Item '" .. item.name .. "' cannot go in slot '" .. slotName .. "'")
		end
		itemsTab:AddDisplayItem(true)
		if slotName then
			equipToSlot(slotName, item.id)
		end
		return { slot = slotName, item = itemSummary(item) }
	end)
end

function commands.unequip_item(args)
	return mutate(function()
		equipToSlot(args.slot, 0)
		return { slot = args.slot }
	end)
end

function commands.list_slots()
	local out = { }
	for name, slot in pairs(build.itemsTab.slots) do
		if not slot.nodeId then table.insert(out, name) end
	end
	table.sort(out)
	return out
end

-- Skills ------------------------------------------------------------------------

function commands.add_skill_group(args)
	return mutate(function()
		local skillsTab = build.skillsTab
		local group = { label = args.label or "", enabled = true, gemList = { }, slot = args.slot,
			includeInFullDPS = args.includeInFullDPS ~= false }
		for _, g in ipairs(args.gems or { }) do
			table.insert(group.gemList, {
				nameSpec = g.name, level = g.level or 20, quality = g.quality or 0,
				enabled = true, enableGlobal1 = true, enableGlobal2 = true, count = 1,
			})
		end
		skillsTab:ProcessSocketGroup(group)
		local errors = { }
		for _, gem in ipairs(group.gemList) do
			if not gem.gemData then
				table.insert(errors, { gem = gem.nameSpec, error = gem.errMsg or "Unrecognised gem" })
			end
		end
		if #errors > 0 and not args.allowErrors then
			error("Gem errors: " .. json.encode(errors))
		end
		table.insert(skillsTab.socketGroupList, group)
		local index = #skillsTab.socketGroupList
		if args.setMain ~= false then
			build.mainSocketGroup = index
		end
		skillsTab:AddUndoState()
		return { index = index, errors = errors }
	end)
end

function commands.remove_skill_group(args)
	return mutate(function()
		local list = build.skillsTab.socketGroupList
		local idx = tonumber(args.index)
		if not list[idx] then error("No skill group at index " .. tostring(args.index)) end
		table.remove(list, idx)
		if build.mainSocketGroup > #list then build.mainSocketGroup = math.max(#list, 1) end
		build.skillsTab:AddUndoState()
		return { removed = idx }
	end)
end

function commands.set_main_skill(args)
	return mutate(function()
		local list = build.skillsTab.socketGroupList
		local idx = tonumber(args.index)
		if not list[idx] then error("No skill group at index " .. tostring(args.index)) end
		build.mainSocketGroup = idx
		if args.skillPart then list[idx].mainActiveSkill = tonumber(args.skillPart) end
		return { mainSocketGroup = idx }
	end)
end

function commands.set_gem(args)
	-- Change level/quality/enabled of a gem, or replace it by name
	return mutate(function()
		local group = build.skillsTab.socketGroupList[tonumber(args.group)]
		if not group then error("No skill group " .. tostring(args.group)) end
		local gem = group.gemList[tonumber(args.gem)]
		if args.remove then
			table.remove(group.gemList, tonumber(args.gem))
		elseif not gem then
			gem = { nameSpec = args.name, level = args.level or 20, quality = args.quality or 0, enabled = true,
				enableGlobal1 = true, enableGlobal2 = true, count = 1 }
			table.insert(group.gemList, gem)
		else
			if args.name then gem.nameSpec = args.name; gem.gemId = nil; gem.skillId = nil end
			if args.level then gem.level = args.level end
			if args.quality then gem.quality = args.quality end
			if args.enabled ~= nil then gem.enabled = args.enabled end
		end
		build.skillsTab:ProcessSocketGroup(group)
		build.skillsTab:AddUndoState()
		return { gemError = gem and not args.remove and gem.errMsg or json.null }
	end)
end

function commands.rank_supports(args)
	local skillsTab = build.skillsTab
	local group = skillsTab.socketGroupList[tonumber(args.group or build.mainSocketGroup)]
	if not group then error("No skill group " .. tostring(args.group)) end
	local stat = args.stat or "CombinedDPS"
	local useFullDPS = stat == "FullDPS"
	local skipEHP = not EHP_STATS[stat]

	-- Find the active skill built from this group (for support compatibility checks)
	local activeSkill
	for _, skill in ipairs(build.calcsTab.mainEnv.player.activeSkillList) do
		if skill.socketGroup == group and not skill.activeEffect.grantedEffect.support then
			activeSkill = skill
			break
		end
	end
	if not activeSkill then error("Skill group has no active skill in the current calculation") end

	local presentFamilies = { }
	for _, gem in ipairs(group.gemList) do
		if gem.gemData then presentFamilies[gem.gemData.gemFamily or gem.gemData.name] = true end
	end

	local calcFunc, base = build.calcsTab:GetMiscCalculator()
	local baseValue = statValue(base, stat)
	local results, evaluated = { }, 0
	local newGem = { level = args.level or 20, quality = 0, enabled = true, enableGlobal1 = true, enableGlobal2 = true, count = 1 }
	table.insert(group.gemList, newGem)
	local ok, err = pcall(function()
		for gemId, gemData in pairs(build.data.gems) do
			local ge = gemData.grantedEffect
			if ge and ge.support and not gemData.uniqueTriggered and not ge.fromItem
				and not presentFamilies[gemData.gemFamily or gemData.name]
				and calcLib.canGrantedEffectSupportActiveSkill(ge, activeSkill) then
				newGem.gemId = gemId
				newGem.nameSpec = gemData.name
				skillsTab:ProcessSocketGroup(group)
				local out = calcFunc({}, useFullDPS, nil, skipEHP)
				evaluated = evaluated + 1
				local delta = statValue(out, stat) - baseValue
				table.insert(results, { name = gemData.name, family = gemData.gemFamily, gain = round(delta),
					gainPercent = baseValue ~= 0 and round(delta / math.abs(baseValue) * 100, 2) or json.null })
			end
		end
	end)
	table.remove(group.gemList)
	skillsTab:ProcessSocketGroup(group)
	recalc()
	if not ok then error(err) end
	table.sort(results, function(a, b) return a.gain > b.gain end)
	local out = { }
	for i = 1, math.min(#results, args.limit or 15) do out[i] = results[i] end
	return { stat = stat, skill = activeSkill.activeEffect.grantedEffect.name, baseValue = round(baseValue), evaluated = evaluated, supports = out }
end

-- Config ------------------------------------------------------------------------

function commands.list_config(args)
	local query = lower(args.query)
	local out = { }
	local input = build.configTab.input
	for _, opt in ipairs(getConfigOptions()) do
		if opt.var and (query == "" or lower(opt.var):find(query, 1, true) or lower(opt.label):find(query, 1, true)) then
			local entry = { var = opt.var, type = opt.type, label = stripColours(opt.label), value = input[opt.var] }
			if opt.list then
				entry.options = { }
				for _, o in ipairs(opt.list) do table.insert(entry.options, { val = o.val, label = stripColours(o.label) }) end
			end
			table.insert(out, entry)
			if #out >= (args.limit or 40) then break end
		end
	end
	return out
end

function commands.set_config(args)
	return mutate(function()
		local opt
		for _, o in ipairs(getConfigOptions()) do
			if o.var == args.var then opt = o break end
		end
		if not opt then error("Unknown config var '" .. tostring(args.var) .. "' (use list_config)") end
		local value = args.value
		if opt.type == "check" then
			value = value == true or value == "true" or value == 1
		elseif opt.type == "count" or opt.type == "integer" or opt.type == "countAllowZero" or opt.type == "float" then
			value = tonumber(value)
		elseif opt.type == "list" then
			local okVal = false
			for _, o in ipairs(opt.list) do if o.val == value then okVal = true end end
			if not okVal then error("Invalid value for " .. opt.var .. "; see list_config options") end
		end
		build.configTab.input[opt.var] = value
		build.configTab:BuildModList()
		return { var = opt.var, value = value }
	end)
end

-- Data lookups -----------------------------------------------------------------

function commands.search_gems(args)
	local query = lower(args.query)
	local out = { }
	for _, gem in pairs(build.data.gems) do
		local ge = gem.grantedEffect
		if ge and not ge.fromItem and not gem.uniqueTriggered then
			local isSupport = ge.support or false
			local hay = lower(gem.name) .. " " .. lower(gem.tagString) .. " " .. lower(ge.description)
			if (query == "" or hay:find(query, 1, true))
				and (args.support == nil or args.support == isSupport) then
				table.insert(out, { name = gem.name, type = gem.gemType, support = isSupport, tags = gem.tagString,
					weaponRequirements = gem.weaponRequirements, tier = gem.Tier,
					description = args.withDescription and stripColours(ge.description) or nil })
			end
		end
	end
	table.sort(out, function(a, b) return a.name < b.name end)
	local limited = { }
	for i = 1, math.min(#out, args.limit or 30) do limited[i] = out[i] end
	return { total = #out, gems = limited }
end

function commands.search_uniques(args)
	local query = lower(args.query)
	local out = { }
	for category, list in pairs(build.data.uniques) do
		if type(list) == "table" and (not args.category or lower(args.category) == lower(category)) then
			for _, raw in ipairs(list) do
				if type(raw) == "string" and (query == "" or lower(raw):find(query, 1, true)) then
					local name, base = raw:match("^%s*([^\n]+)\n([^\n]+)")
					table.insert(out, { name = name, base = base, category = category, text = args.withText and raw or nil })
				end
			end
		end
	end
	table.sort(out, function(a, b) return (a.name or "") < (b.name or "") end)
	local limited = { }
	for i = 1, math.min(#out, args.limit or 20) do limited[i] = out[i] end
	return { total = #out, uniques = limited }
end

function commands.search_bases(args)
	local query = lower(args.query)
	local out = { }
	for id, base in pairs(build.data.itemBases) do
		if not base.hidden and (query == "" or lower(base.name):find(query, 1, true))
			and (not args.type or lower(base.type) == lower(args.type)) then
			table.insert(out, { name = base.name, type = base.type, subType = base.subType, implicit = base.implicit,
				level = base.req and base.req.level or 1, weapon = base.weapon, armour = base.armour })
		end
	end
	table.sort(out, function(a, b) return a.level < b.level end)
	local limited = { }
	for i = 1, math.min(#out, args.limit or 30) do limited[i] = out[i] end
	return { total = #out, bases = limited }
end

---------------------------------------------------------------------------
-- Main loop
---------------------------------------------------------------------------

local function respond(tbl)
	stdout:write(PREFIX, json.encode(tbl), "\n")
	stdout:flush()
end

respond({ id = 0, ok = true, result = { ready = true } })

for line in io.stdin:lines() do
	local req = json.decode(line)
	if type(req) ~= "table" then
		respond({ id = json.null, ok = false, error = "Invalid JSON request" })
	else
		local fn = commands[req.cmd]
		if not fn then
			respond({ id = req.id, ok = false, error = "Unknown command '" .. tostring(req.cmd) .. "'" })
		else
			local ok, result = xpcall(function() return fn(req.args or { }) end, debug.traceback)
			if ok then
				respond({ id = req.id, ok = true, result = result })
			else
				local msg = tostring(result):gsub("\n.*", "")
				io.stderr:write(tostring(result), "\n")
				respond({ id = req.id, ok = false, error = stripColours(msg) })
			end
		end
	end
end
