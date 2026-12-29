-- Path of Building
--
-- Module: Calc Passive Reuse
-- Reuses the Full DPS result when no changed passive can affect it.
--
-- One pass over the current build is calculated with the modifiers of every passive attached
-- as probes. Each modifier query also evaluates the probes it would have matched, without
-- adding them to its result. Setup also reads some modifiers and node IDs directly.
-- Passives with those dependencies fall back to a fresh calculation.
--
local ipairs = ipairs
local pairs = pairs
local select = select
local t_insert = table.insert
local band = AND64

---@class Calcs
local calcs = require("Modules.CalcBase")

---@class PassiveRecorder
---@field nodes table<Node, table> Passives with equivalent modifiers share a group
---@field positions table<integer, boolean> Node IDs with effects beyond their modifiers
---@field fullDPS table? Complete result after recording
---@field probes table<string, table[]>? Only needed during recording
---@field paused boolean?

-- Setup reads these names from the modifier tables directly instead of querying them
local setupMods = {
	AllocatedPassiveSkillHasNoEffect = true,
	CanExplode = true,
	ExtraSkill = true,
	JewelNotablePassiveSkillEffect = true,
	JewelSmallPassiveSkillEffect = true,
	Keystone = true,
	NodeModifier = true,
	PassiveSkillEffect = true,
	PassiveSkillHasNoEffect = true,
	PassiveSkillHasOtherEffect = true,
}

local function addProbe(recorder, mod, group)
	if setupMods[mod.name] or band(mod.flags, ModFlag.Thorns) ~= 0 then
		group.used = true
	end
	recorder.probes[mod.name] = recorder.probes[mod.name] or { }
	t_insert(recorder.probes[mod.name], { mod = mod, group = group })
end

-- Passives are only added to the player. Enemies and minions receive their modifiers through player queries.
local function holdsPassives(store)
	local actor = store.actor
	return not actor or not (actor.parent or actor.minionData or (actor.player and actor.player ~= actor))
end

local function evaluateProbes(recorder, store, modType, cfg, existsOnly, ...)
	if recorder.paused or not holdsPassives(store) then
		return
	end
	local flags = cfg and cfg.flags or 0
	local keywordFlags = cfg and cfg.keywordFlags or 0
	for i = 1, select("#", ...) do
		local modName = select(i, ...)
		local probes = modName and recorder.probes[modName]
		for j = 1, probes and #probes or 0 do
			local probe = probes[j]
			local mod = probe.mod
			if (not modType or mod.type == modType) and band(flags, mod.flags) == mod.flags and MatchKeywordFlags(keywordFlags, mod.keywordFlags) then
				local changes = existsOnly
				if not changes then
					-- Evaluate every match, since the conditions and multipliers it reads can come from other passives
					local value = mod.value
					if mod[1] then
						value = store:EvalMod(mod, cfg, { })
					end
					-- A multiplier can affect how its query is rounded even when it has no value
					local precision = mod.type == "MORE" and data.highPrecisionMods[mod.name]
					changes = value and (value ~= 0 or mod.type == "OVERRIDE") or (precision and precision.MORE)
				end
				if changes then
					probe.group.used = true
				end
			end
		end
	end
end

local queries = {
	Sum = function(recorder, store, modType, cfg, ...) evaluateProbes(recorder, store, modType, cfg, false, ...) end,
	HasMod = function(recorder, store, modType, cfg, ...) evaluateProbes(recorder, store, modType, cfg, true, ...) end,
	Tabulate = function(recorder, store, modType, cfg, ...) evaluateProbes(recorder, store, modType, cfg, false, ...) end,
	More = function(recorder, store, cfg, ...) evaluateProbes(recorder, store, "MORE", cfg, false, ...) end,
	Flag = function(recorder, store, cfg, ...) evaluateProbes(recorder, store, "FLAG", cfg, false, ...) end,
	Override = function(recorder, store, cfg, ...) evaluateProbes(recorder, store, "OVERRIDE", cfg, false, ...) end,
	List = function(recorder, store, cfg, ...) evaluateProbes(recorder, store, "LIST", cfg, false, ...) end,
}

-- newClass copies inherited methods, so each class needs its own query wrappers.
local probeClasses = { "ModStore", "ModDB", "ModList" }

local function installProbes(recorder, originals)
	local function replace(owner, name, func)
		t_insert(originals, { owner = owner, name = name, func = owner[name] })
		owner[name] = func
	end
	for _, className in ipairs(probeClasses) do
		local class = common.classes[className]
		for name, evaluate in pairs(queries) do
			local query = class[name]
			replace(class, name, function(store, ...)
				evaluate(recorder, store, ...)
				return query(store, ...)
			end)
		end
	end
	local buildModListForNode = calcs.buildModListForNode
	replace(calcs, "buildModListForNode", function(...)
		-- These queries only read the modifiers of the node being built
		recorder.paused = true
		local modList = buildModListForNode(...)
		recorder.paused = false
		return modList
	end)
end

-- Passives with equal keys have the same modifiers. Their positions are tracked by node.
local function groupKey(node)
	return node.modKey .. "|" .. node.type .. (node.isAttribute and "|attribute" or "")
		.. (node.ascendancyName and "|ascendancy" or "") .. (node.isQuestReward and "|quest" or "")
		.. (node.applyToArmour and "|armour" or "") .. "|" .. (node.allocMode or 0)
end

local function addCandidates(recorder, env)
	local spec = env.spec
	local smallPassiveInc = calcs.getSmallPassiveSkillEffect(env.allocNodes)
	local groups = { }
	local function add(node)
		local allocated = env.allocNodes[node.id] ~= nil
		if not node.modList or not node.modKey or (node.type ~= "Normal" and node.type ~= "Notable") or recorder.positions[node.id] then
			return
		elseif allocated and (node.ascendancyName or env.grantedPassives[node.id]) then
			-- Setup looks up ascendancy passives by ID, and passives granted by items aren't removed with their node
			return
		end
		local key = groupKey(node) .. (allocated and "|allocated" or "")
		for index, rad in ipairs(env.radiusJewelList) do
			if rad.nodes[node.id] then
				key = key .. "|" .. index
			end
		end
		local group = groups[key]
		if not group then
			group = { allocated = allocated, allocMode = node.allocMode or 0 }
			groups[key] = group
			-- Building a node rewrites weapon set conditions and its granted skills.
			-- Keep those writes off the tree while inspecting unallocated nodes.
			local probeNode = setmetatable({ allocMode = group.allocMode, grantedSkills = { }, modList = { } }, { __index = node })
			for i, mod in ipairs(node.modList) do
				probeNode.modList[i] = copyTable(mod)
			end
			for _, mod in ipairs(calcs.buildModListForNode(env, probeNode, nil, smallPassiveInc)) do
				addProbe(recorder, mod, group)
			end
			if node.type == "Notable" then
				addProbe(recorder, modLib.createMod("Multiplier:AllocatedNotable", "BASE", 1), group)
				if node.applyToArmour then
					addProbe(recorder, modLib.createMod("Multiplier:AllocatedConnectedNotable", "BASE", 1), group)
				end
			end
		end
		recorder.nodes[node] = group
	end
	for _, node in pairs(spec.nodes) do
		add(node)
	end
	for _, node in pairs(spec.tree.clusterNodeMap) do
		add(node)
	end
end

local function recordPositions(recorder, env)
	for _, rad in ipairs(env.radiusJewelList) do
		if not calcs.isSimpleRadiusJewel(rad) then
			for nodeId in pairs(rad.nodes) do
				recorder.positions[nodeId] = true
			end
		end
	end
end

---Calculates Full DPS once and records which passives could change it.
---@param build Build
---@param specEnv table Full DPS options for this calculator
---@return PassiveRecorder?
function calcs.recordPassiveReuse(build, specEnv)
	---@type PassiveRecorder
	local recorder = {
		probes = { },
		nodes = { },
		positions = { },
	}
	-- Setup looks up unallocated IDs for jewel sockets and special cases
	local override = { addNodes = { }, onUnallocatedLookup = function(_, nodeId)
		if not recorder.paused then
			recorder.positions[nodeId] = true
		end
	end }
	-- Query methods are shared by the whole Lua state. Never yield here, and
	-- restore every method even when installation or calculation fails.
	local originals = { }
	local ok, fullDPS = pcall(function()
		local env = calcs.initEnv(build, "CALCULATOR", { addNodes = { } })
		recordPositions(recorder, env)
		for _, setEnv in pairs(env.weaponSetEnvs or { }) do
			recordPositions(recorder, setEnv)
		end
		addCandidates(recorder, env)
		installProbes(recorder, originals)
		return calcs.calcFullDPS(build, "CALCULATOR", override, specEnv)
	end)
	for i = #originals, 1, -1 do
		local original = originals[i]
		original.owner[original.name] = original.func
	end
	if not ok then
		ConPrintf("Could not record passive reuse: %s", tostring(fullDPS))
		return
	end
	recorder.probes = nil
	recorder.fullDPS = fullDPS
	return recorder
end

-- Recalculate if any node is unknown, affects a queried modifier or has position-dependent effects.
function calcs.getPassiveReuse(recorder, override)
	for key, nodes in pairs(override) do
		if key ~= "addNodes" and key ~= "removeNodes" then
			return
		end
		for node in pairs(nodes) do
			local group = recorder.nodes[node]
			if not group or group.used or recorder.positions[node.id] or group.allocated ~= (key == "removeNodes") or (node.allocMode or 0) ~= group.allocMode then
				return
			end
		end
	end
	return recorder.fullDPS
end
