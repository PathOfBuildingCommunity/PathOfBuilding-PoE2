-- Runs in one isolated Lua state. All drawing functions use the existing host stubs.
local id, scriptPath, runtimePath, version = ...
local inflate, deflate = Inflate, Deflate
local open, load, send, receive = io.open, loadfile, PowerReportWorkerMessage, PowerReportWorkerRequest

local function absolute(name)
	if name:match("^%a:") or name:match("^[/\\]") then
		return name
	end
	return scriptPath .. "/" .. name
end

local function run()
	-- The desktop can change the process working directory while this subscript loads.
	package.path = scriptPath .. "/?.lua;" .. scriptPath .. "/?/init.lua;" .. package.path
	package.cpath = runtimePath .. "/?.dll;" .. package.cpath
	local dkjson = require("dkjson")
	local loaded, socket = pcall(require, "socket.core")
	if not loaded then
		socket = assert(package.loadlib(runtimePath .. "/socket.dll", "luaopen_socket_core"))()
	end
	function io.open(name, ...) return open(absolute(name), ...) end
	function loadfile(name) return load(absolute(name)) end
	function dofile(name) return assert(loadfile(name))() end

	dofile("_SimpleGraphic.def.lua")
	-- A host function call waits for the next desktop frame. Use the private
	-- LuaSocket clock for the calculator's own relative times.
	local epoch = socket.gettime()
	function GetTime() return math.floor((socket.gettime() - epoch) * 1000) end
	-- Keep the NewFileSearch stub. Native search handles cannot cross Lua states.
	Inflate, Deflate = inflate, deflate
	function GetScriptPath() return scriptPath end
	function GetRuntimePath() return runtimePath end
	function GetVirtualScreenSize() return 1920, 1080 end
	function ConPrintf() end
	__callbackTable__ = {}
	arg = {}

	POB_POWER_REPORT_CALCULATOR = true
	dofile("Launch.lua")
	launch.devMode = true
	launch.startTime = GetTime()
	launch.versionNumber = version
	function launch:CheckForUpdate() end

	local app = LoadModule("Modules/Main")
	launch.main = app
	-- The helper gets all build inputs from the desktop snapshot.
	function app:ChangeUserPath() end
	app:Init()
	app.disableDevAutoSave = true
	-- The normal tooltip formatter runs on the desktop. Do not send the
	-- calculator's live environments, modifier lists or skill references.
	local function comparisonStats(output)
		local stats = { }
		for key, value in pairs(output) do
			if type(value) == "number" then
				stats[key] = string.format("%.17g", value)
			elseif type(value) == "boolean" then
				stats[key] = value
			end
		end
		if output.Minion then
			stats.Minion = comparisonStats(output.Minion)
		end
		return stats
	end

	local function loadSnapshot(snapshot, stat)
		wipeGlobalCache()
		app:SetMode("BUILD", false, "Power Report", snapshot)
		app:OnFrame()
		local build = app.modes.BUILD
		local tab = build.calcsTab
		local compare = tab:GetMiscCalculator()
		local metric
		for _, entry in ipairs(build.treeTab.powerStatList) do
			if entry.stat == stat then
				metric = entry
				break
			end
		end
		assert(metric, "Unknown Power Report metric")
		local calculate, baseline = tab:GetPowerCalculator(metric)
		assert(stat ~= "FullDPS" or baseline.FullDPS)

		local function score(output)
			local value = data.powerStatList.GetFromOutput(output, metric)
			assert(value == value and math.abs(value) ~= math.huge, "non-finite Power Report score")
			return string.format("%.17g", value)
		end
		local nodes = {}
		for _, node in pairs(build.spec.tree.clusterNodeMap) do
			nodes[node.id] = node
		end
		for _, node in pairs(build.spec.nodes) do
			nodes[node.id] = node
		end
		local function restore(ids)
			if not ids or #ids == 0 then
				return
			end
			local restored = {}
			for _, nodeId in ipairs(ids) do
				restored[assert(nodes[nodeId], "Power Report node missing")] = true
			end
			return restored
		end

		return score(baseline), function(job, tooltip)
			local override = { addNodes = restore(job.add), removeNodes = restore(job.remove) }
			if tooltip then
				if job.granted then
					override.removeNodes = { [job.granted] = true }
				end
				-- Stat differences need the complete player and minion outputs.
				return comparisonStats(compare(override))
			end
			return score(calculate(override))
		end
	end

	-- Keep the application and game data warm. Always rebuild a private calculator
	-- from the current report, even when the previous build had the same DPS.
	local generation, evaluate
	local function handle(request)
		if request.snapshot then
			local baseline
			baseline, evaluate = loadSnapshot(request.snapshot, request.stat)
			generation = request.generation
			return baseline
		end
		assert(generation == request.generation)
		local results = { }
		for index, job in ipairs(request.jobs) do
			results[index] = evaluate(job, request.tooltip)
		end
		return dkjson.encode(results)
	end

	local idle = GetTime()
	send(id, 0, 0, "warm")
	local collected = true
	while true do
		local body = receive(id)
		if body == "stop" then
			break
		elseif body then
			local request = assert(dkjson.decode(body))
			-- A failed calculation invalidates this snapshot, not the loaded game data.
			local ok, response = pcall(handle, request)
			if not ok then
				generation, evaluate = nil, nil
				response = "failed"
			end
			send(id, request.generation, request.seq, response)
			idle = GetTime()
			collected = false
		elseif not collected and GetTime() - idle > 2000 then
			-- The idle calculator would otherwise retain a report's transient
			-- allocations until the next request advances the collector.
			collectgarbage("collect")
			collected = true
		else
			socket.sleep(GetTime() - idle > 2000 and 0.125 or 0.005)
		end
	end
end

local function captureKeys(entries)
	local keys = {}
	for key in pairs(entries) do
		keys[key] = true
	end
	return keys
end

local function removeAddedEntries(entries, originalKeys)
	for key in pairs(entries) do
		if not originalKeys[key] then
			entries[key] = nil
		end
	end
end

local hostGlobals = captureKeys(_G)
local hostModules = captureKeys(package.loaded)
local ok, err = xpcall(run, debug.traceback)

-- The worker has sent its last scores. Reclaim its private calculator here, before
-- SimpleGraphic closes the Lua state between desktop frames.
jit.flush()
removeAddedEntries(package.loaded, hostModules)
removeAddedEntries(_G, hostGlobals)
collectgarbage("collect")

return ok, err
