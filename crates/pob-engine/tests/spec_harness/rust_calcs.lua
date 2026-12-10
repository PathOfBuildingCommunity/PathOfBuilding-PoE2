-- Runs busted specs against the Rust calculations.
--
-- After every CalcsTab:BuildOutput the build is saved and recalculated by the Rust port
-- (`__rs_calc`). When spec code reads calcsTab.mainEnv / mainOutput / calcsEnv /
-- calcsOutput it gets proxies over the Rust results, so its assertions check Rust values;
-- the Lua UI code keeps reading the Lua results. Every value a proxy hands out is also
-- compared with the Lua value at the same path, and differences are collected in
-- `H.mismatches`.

local H = { }

local SHADOWED = { mainEnv = "env", mainOutput = "output", calcsEnv = "env", calcsOutput = "output" }
local ENV_OF = { mainEnv = "main", mainOutput = "main", calcsEnv = "calcs", calcsOutput = "calcs" }

local proxyState = setmetatable({ }, { __mode = "k" })
local proxyMeta = { }
local shadows = setmetatable({ }, { __mode = "k" })

function H.reset()
	H.mismatches = { }
	H.rustReads = 0
	H.calcErrors = { }
	H.proxies = { }
end
H.reset()

local function show(v, depth)
	if type(v) == "string" then return string.format("%q", v) end
	if type(v) == "table" then
		depth = (depth or 0) + 1
		if depth > 3 then return "{...}" end
		local parts = { }
		for k, val in pairs(v) do
			parts[#parts + 1] = tostring(k) .. "=" .. show(val, depth)
			if #parts > 8 then parts[#parts + 1] = "..."; break end
		end
		return "{" .. table.concat(parts, ", ") .. "}"
	end
	return tostring(v)
end

local function sameNumber(a, b)
	if a == b or (a ~= a and b ~= b) then return true end
	return math.abs(a - b) <= 1e-6 * math.max(1, math.abs(a), math.abs(b))
end

-- Lua fields Rust keeps outside the mod: `sourceSlot`, stamped on item mods by Item.lua.
local LUA_ONLY_KEYS = { sourceSlot = true }

local function same(a, b, depth)
	if type(a) == "number" and type(b) == "number" then return sameNumber(a, b) end
	if type(a) ~= "table" or type(b) ~= "table" then return a == b end
	depth = (depth or 0) + 1
	if depth > 4 then return true end
	for k, v in pairs(a) do
		if not same(v, b[k], depth) then return false end
	end
	for k, v in pairs(b) do
		if a[k] == nil and type(v) ~= "table" and type(v) ~= "function" and not LUA_ONLY_KEYS[k] then return false end
	end
	return true
end

local function record(path, rustValue, luaValue, hasTwin)
	H.rustReads = H.rustReads + 1
	if hasTwin and not same(rustValue, luaValue) then
		table.insert(H.mismatches, path .. ": rust " .. show(rustValue) .. ", lua " .. show(luaValue))
	end
end

local function wrap(handle, twin, path)
	local cached = H.proxies[handle.__rs]
	if cached then return cached end
	local p = setmetatable({ }, proxyMeta)
	proxyState[p] = { id = handle.__rs, kind = handle.__kind, twin = twin, path = path }
	H.proxies[handle.__rs] = p
	return p
end

local function isHandle(v)
	return type(v) == "table" and rawget(v, "__rs") ~= nil
end

local function twinField(twin, key)
	if type(twin) ~= "table" then return nil end
	return twin[key]
end

local function readOnly()
	error("rust harness: Rust calculation results are read-only")
end

local convert

-- A keyed table whose entries are converted (and compared) when read. `presence` tables
-- stand for Lua tables whose values specs only test against nil (the `*Used` tables).
local function lazyMap(raw, twin, hasTwin, path, presence)
	return setmetatable({ }, {
		__index = function(_, key)
			local value = raw[key]
			local twinValue = twinField(twin, key)
			local keyPath = path .. "." .. tostring(key)
			if presence then
				record(keyPath, value ~= nil, twinValue ~= nil, hasTwin)
				return value
			end
			return convert(value, twinValue, hasTwin, keyPath)
		end,
		__newindex = readOnly,
	})
end

-- Converts a value from `__rs_get` for spec code: handles become proxies, lists are
-- copied with their elements converted, keyed tables become lazy views, and leaf values
-- are compared with the Lua twin.
function convert(value, twin, hasTwin, path)
	if isHandle(value) then
		if hasTwin and twin == nil then
			table.insert(H.mismatches, path .. ": rust has a value, lua nil")
		end
		return wrap(value, twin, path)
	end
	if type(value) ~= "table" then
		record(path, value, twin, hasTwin)
		return value
	end
	local twinIsTable = hasTwin and type(twin) == "table"
	if hasTwin and not twinIsTable then
		table.insert(H.mismatches, path .. ": rust table, lua " .. show(twin))
	end
	if rawget(value, "__presence") then
		value.__presence = nil
		return lazyMap(value, twin, twinIsTable, path, true)
	end
	if value[1] == nil then
		return lazyMap(value, twin, twinIsTable, path)
	end
	local out = { }
	for i, v in ipairs(value) do
		out[i] = convert(v, twinField(twin, i), twinIsTable, path .. "[" .. i .. "]")
	end
	if twinIsTable and #twin ~= #value then
		table.insert(H.mismatches, path .. ": rust has " .. #value .. " entries, lua " .. #twin)
	end
	return out
end

local function rustArg(v)
	local st = type(v) == "table" and proxyState[v]
	if st then return st.id end
	return v
end

local function luaArg(v)
	local st = type(v) == "table" and proxyState[v]
	if st then return st.twin end
	return v
end

local function storeMethod(st, method)
	return function(_, ...)
		local args = { ... }
		local rustArgs, luaArgs = { }, { }
		local hasTwin = st.twin ~= nil
		for i = 1, select("#", ...) do
			rustArgs[i] = rustArg(args[i])
			luaArgs[i] = luaArg(args[i])
			local argState = type(args[i]) == "table" and proxyState[args[i]]
			if argState and argState.twin == nil then hasTwin = false end
		end
		local n = select("#", ...)
		local result = __rs_call(st.id, method, unpack(rustArgs, 1, n))
		local luaResult
		if hasTwin then
			luaResult = st.twin[method](st.twin, unpack(luaArgs, 1, n))
		end
		local path = st.path .. ":" .. method .. "(" .. table.concat((function()
			local parts = { }
			for i = 1, n do parts[i] = show(args[i]) end
			return parts
		end)(), ", ") .. ")"
		-- An empty list converts to a view that records nothing, so its length is the read.
		if type(result) == "table" and not isHandle(result) then
			record(path .. "#", #result, type(luaResult) == "table" and #luaResult or nil, hasTwin)
		end
		return convert(result, luaResult, hasTwin, path)
	end
end

-- `store.conditions` / `store.multipliers`: read-only views of the Rust tables.
local function storeTable(st, name)
	return setmetatable({ }, {
		__index = function(_, key)
			local value = __rs_call(st.id, name, key)
			local twin = st.twin and st.twin[name] and st.twin[name][key]
			record(st.path .. "." .. name .. "." .. tostring(key), value, twin, st.twin ~= nil)
			return value
		end,
		__newindex = readOnly,
	})
end

-- Fields that hold game data or UI state rather than calculation results; spec code
-- reads (and may write) the Lua tables themselves.
local LUA_FIELDS = {
	env = { data = true, outputRevision = true },
	actor = { minionData = true },
	effect = { srcInstance = true },
}

proxyMeta.__index = function(p, key)
	local st = proxyState[p]
	if LUA_FIELDS[st.kind] and LUA_FIELDS[st.kind][key] then
		return twinField(st.twin, key)
	end
	local value = __rs_get(st.id, key)
	if type(value) == "table" and rawget(value, "__method") then
		return storeMethod(st, value.__method)
	end
	if type(value) == "table" and rawget(value, "__storeTable") then
		return storeTable(st, value.__storeTable)
	end
	return convert(value, twinField(st.twin, key), st.twin ~= nil, st.path .. "." .. tostring(key))
end
proxyMeta.__newindex = function(p, key)
	error("rust harness: Rust calculation results are read-only (writing " .. proxyState[p].path .. "." .. tostring(key) .. ")")
end

local function fromSpec(level)
	local info = debug.getinfo(level + 1, "S")
	return info ~= nil and info.source:find("_spec%.lua$") ~= nil
end

-- The value spec code sees for calcsTab[key].
local function rustView(tab, key)
	local shadow = shadows[tab]
	local handles = shadow.rust
	if not handles then
		error("rust harness: no Rust calculation for this build" .. (shadow.rustError and (": " .. shadow.rustError) or ""))
	end
	local envKey = ENV_OF[key] == "main" and "mainEnv" or "calcsEnv"
	local env = wrap(handles[ENV_OF[key]], shadow[envKey], ENV_OF[key] == "main" and "mainEnv" or "calcsEnv")
	if SHADOWED[key] == "env" then
		return env
	end
	return env.player.output
end

-- calcs.takenHitFromDamage / calcs.reducePoolsByDamage / calcs.actionSpeedMod called by spec code with a Rust
-- actor run the Rust functions, and their results are compared with the Lua functions
-- run on the Lua actor.
local function patchCalcs(calcs)
	if rawget(calcs, "__rsPatched") then return end
	rawset(calcs, "__rsPatched", true)
	local luaTakenHit, luaReducePools, luaActionSpeedMod = calcs.takenHitFromDamage, calcs.reducePoolsByDamage, calcs.actionSpeedMod
	calcs.actionSpeedMod = function(actor)
		local st = type(actor) == "table" and proxyState[actor]
		if not st then return luaActionSpeedMod(actor) end
		local value = __rs_action_speed_mod(st.id)
		record(st.path .. ":actionSpeedMod()", value, st.twin and luaActionSpeedMod(st.twin), st.twin ~= nil)
		return value
	end
	calcs.takenHitFromDamage = function(rawDamage, damageType, actor)
		local st = type(actor) == "table" and proxyState[actor]
		if not st then return luaTakenHit(rawDamage, damageType, actor) end
		local total, damages = __rs_taken_hit(st.id, rawDamage, damageType)
		local path = st.path .. ":takenHitFromDamage(" .. tostring(rawDamage) .. ", " .. damageType .. ")"
		local luaTotal, luaDamages
		if st.twin then luaTotal, luaDamages = luaTakenHit(rawDamage, damageType, st.twin) end
		record(path, total, luaTotal, st.twin ~= nil)
		for _, dmgType in ipairs({ "Physical", "Lightning", "Cold", "Fire", "Chaos" }) do
			record(path .. "[2]." .. dmgType, damages[dmgType], luaDamages and luaDamages[dmgType], st.twin ~= nil)
		end
		return total, damages
	end
	calcs.reducePoolsByDamage = function(poolTable, damageTable, actor)
		local st = type(actor) == "table" and proxyState[actor]
		if not st then return luaReducePools(poolTable, damageTable, actor) end
		if poolTable ~= nil then error("rust harness: reducePoolsByDamage with a pool table is not supported") end
		local pools = __rs_reduce_pools(st.id, damageTable)
		local luaPools = st.twin and luaReducePools(nil, damageTable, st.twin)
		return lazyMap(pools, luaPools, luaPools ~= nil, st.path .. ":reducePoolsByDamage()")
	end
end

local function instrument(tab)
	if shadows[tab] then return end
	patchCalcs(tab.calcs)
	local shadow = { }
	shadows[tab] = shadow
	for key in pairs(SHADOWED) do
		shadow[key] = rawget(tab, key)
		rawset(tab, key, nil)
	end
	local classMeta = getmetatable(tab)
	local classIndex = classMeta and classMeta.__index
	setmetatable(tab, {
		__index = function(t, key)
			if SHADOWED[key] then
				if fromSpec(2) then
					return rustView(t, key)
				end
				return shadow[key]
			end
			if type(classIndex) == "function" then return classIndex(t, key) end
			return classIndex and classIndex[key]
		end,
		__newindex = function(t, key, value)
			if SHADOWED[key] then
				shadow[key] = value
			else
				rawset(t, key, value)
			end
		end,
	})
end

-- Mods spec code adds straight to the config mod lists after ConfigTab:BuildModList are
-- not in the saved build, so they are handed to the Rust calculation separately.
local builtCount = setmetatable({ }, { __mode = "k" })
local ConfigTab = common.classes.ConfigTab
local luaBuildModList = ConfigTab.BuildModList
function ConfigTab:BuildModList(...)
	luaBuildModList(self, ...)
	builtCount[self.modList] = #self.modList
	builtCount[self.enemyModList] = #self.enemyModList
end

local function specMods(modList)
	local mods = { }
	for i = (builtCount[modList] or #modList) + 1, #modList do
		table.insert(mods, modList[i])
	end
	return mods
end

-- modLib.parseMod called by spec code parses with the Rust parser.
local luaParseMod = modLib.parseMod
modLib.parseMod = function(line, ...)
	if not fromSpec(2) then return luaParseMod(line, ...) end
	local mods, extra = __rs_parse_mod(line)
	local luaMods, luaExtra = luaParseMod(line, ...)
	record("modLib.parseMod(" .. show(line) .. ")", mods, luaMods, true)
	record("modLib.parseMod(" .. show(line) .. ")[2]", extra, luaExtra, true)
	return mods, extra
end

-- GlobalGemAssignments.GemGroupCount, when spec code asks the skills tab for it, is the
-- Rust count of the saved build.
local SkillsTab = common.classes.SkillsTab
local luaUpdateGemCounts = SkillsTab.UpdateGlobalGemCountAssignments
function SkillsTab:UpdateGlobalGemCountAssignments(...)
	luaUpdateGemCounts(self, ...)
	if not fromSpec(2) or not self.build then return end
	local xml = self.build:SaveDB("spec")
	local luaCount = GlobalGemAssignments["GemGroupCount"]
	GlobalGemAssignments["GemGroupCount"] = __rs_gem_group_count(xml)
	record("GlobalGemAssignments.GemGroupCount", GlobalGemAssignments["GemGroupCount"], luaCount, true)
end

-- The calculations read flask/charm activation from the live slots, but the saved item
-- set keeps its own copy, refreshed only when sets switch; specs toggle the slot.
local function syncSlotActivation(itemsTab)
	local itemSet = itemsTab.activeItemSet
	if not itemSet then return end
	for slotName, slot in pairs(itemsTab.slots) do
		if itemSet[slotName] and slot.active ~= nil then
			itemSet[slotName].active = slot.active
		end
	end
end

local CalcsTab = common.classes.CalcsTab
local luaBuildOutput = CalcsTab.BuildOutput

-- The misc calculator spec code gets runs the Rust MiscCalculator on the build as saved
-- at each call (the Lua calculator reads the live build); its outputs are compared with
-- the Lua calculator's.
local luaGetMiscCalculator = CalcsTab.GetMiscCalculator
function CalcsTab:GetMiscCalculator(...)
	local luaCalc, luaBase = luaGetMiscCalculator(self, ...)
	if not fromSpec(2) then return luaCalc, luaBase end
	local build = self.build
	return function(override, useFullDPS, fastCalcOptions)
		local configTab = build.configTab
		local calculator = __rs_misc_calculator(build:SaveDB("spec"), specMods(configTab.modList), specMods(configTab.enemyModList))
		local repItem = override and override.repItem
		local output = __rs_misc_calc(calculator.__rs, override and override.repSlotName, repItem and repItem:BuildRaw())
		local luaOutput = luaCalc(override, useFullDPS, fastCalcOptions)
		return wrap(output, luaOutput, "miscCalculator(" .. tostring(override and override.repSlotName) .. ")")
	end, luaBase
end

function CalcsTab:BuildOutput(...)
	instrument(self)
	luaBuildOutput(self, ...)
	local shadow = shadows[self]
	shadow.rust = nil
	shadow.rustError = nil
	syncSlotActivation(self.build.itemsTab)
	-- Compare-tab entries can't save; they are calculated from the build text they loaded.
	local ok, xml = true, self.build.xmlText
	if self.build.SaveDB then
		ok, xml = pcall(self.build.SaveDB, self.build, "spec")
	end
	if not ok or not xml then
		shadow.rustError = "saving the build failed: " .. tostring(xml)
		return
	end
	-- SPEC_DUMP_XML=<absolute path> keeps the last saved build, to replay a failing case
	-- against a plain Lua load. Relative paths resolve against the oracle's working directory.
	local dumpPath = os.getenv("SPEC_DUMP_XML")
	if dumpPath then
		local f = io.open(dumpPath, "w")
		f:write(xml)
		f:close()
	end
	local configTab = self.build.configTab
	local allocNodes = { }
	for id, node in pairs(self.build.spec.allocNodes) do
		table.insert(allocNodes, { id, node.allocMode or 0 })
	end
	local okCalc, main, calcs = pcall(__rs_calc, xml, specMods(configTab.modList), specMods(configTab.enemyModList), allocNodes)
	if not okCalc then
		shadow.rustError = tostring(main)
		table.insert(H.calcErrors, shadow.rustError)
		return
	end
	shadow.rust = { main = main, calcs = calcs }
end

return H
