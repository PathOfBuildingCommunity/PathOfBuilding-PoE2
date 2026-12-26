-- Runs in one isolated Lua state. The helper never draws on the desktop.
local id, scriptPath, runtimePath, version = ...
local open, send, receive = io.open, PowerReportWorkerMessage, PowerReportWorkerRequest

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

	-- The headless test wrapper and _SimpleGraphic.def.lua are not shipped.
	-- Supply only the bindings used when loading and calculating a build.
	function LoadModule(name, ...)
		if not name:match("%.lua$") then name = name .. ".lua" end
		return assert(loadfile(absolute(name)))(...)
	end

	-- Loading a build runs a frame, even in a worker without a window.
	local function noop() end
	for _, name in ipairs({ "SetWindowTitle", "ConExecute", "SetMainObject", "ConPrintf", "SetDrawLayer",
		"SetViewport", "SetDrawColor", "DrawImage", "DrawImageQuad", "DrawString",
		"IsKeyDown", "MakeDir", "NewFileSearch" }) do
		_G[name] = noop
	end
	function GetScreenSize() return 1920, 1080 end
	function GetCursorPos() return 0, 0 end
	function DrawStringWidth() return 1 end
	function StripEscapes(text)
		return (text:gsub("%^%d", ""):gsub("%^x%x%x%x%x%x%x", ""))
	end
	local image = { }
	image.__index = image
	image.Load = noop
	function image:ImageSize() return 1, 1 end
	function NewImageHandle() return setmetatable({ }, image) end

	-- A host function call waits for the next desktop frame. Use the private
	-- LuaSocket clock for the calculator's own relative times.
	local epoch = socket.gettime()
	function GetTime() return math.floor((socket.gettime() - epoch) * 1000) end
	function GetScriptPath() return scriptPath end
	arg = {}

	POB_POWER_REPORT_CALCULATOR = true
	LoadModule("Launch")
	launch.devMode = true
	launch.startTime = GetTime()
	launch.versionNumber = version

	local app = LoadModule("Modules/Main")
	-- The helper gets all build inputs from the desktop snapshot.
	function app:ChangeUserPath() end
	app:Init()
	app.disableDevAutoSave = true
	-- A rejected snapshot has no build list to return to in a helper.
	function app.modes.BUILD:CloseBuild()
		error("Power Report snapshot failed to load", 0)
	end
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
		-- Shutdown clears this flag. Only a complete Init sets it to false.
		assert(app.mode == "BUILD" and build.abortSave == false, "Power Report snapshot failed to load")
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

		local function score(value)
			if metric.requiresEHP and math.abs(value) == math.huge then
				return value > 0 and "unbounded" or "-unbounded"
			end
			assert(value == value and math.abs(value) ~= math.huge, "non-finite Power Report score")
			return string.format("%.17g", value)
		end
		local spec, clusters = build.spec, { }
		for _, node in pairs(spec.tree.clusterNodeMap) do
			clusters[node.id] = node
		end
		local function restore(ids)
			if not ids or #ids == 0 then
				return
			end
			local restored = {}
			for _, nodeId in ipairs(ids) do
				restored[assert(spec.nodes[nodeId] or clusters[nodeId], "Power Report node missing")] = true
			end
			return restored
		end

		local initial = metric.combinedOffDef and dkjson.encode(comparisonStats(baseline)) or score(baseline)
		return initial, function(job, tooltip)
			local override = { addNodes = restore(job.add), removeNodes = restore(job.remove) }
			if tooltip then
				if job.granted then
					override.removeNodes = { [job.granted] = true }
				end
				-- Stat differences need the complete player and minion outputs.
				return comparisonStats(compare(override))
			end
			local output = calculate(override)
			return metric.combinedOffDef and comparisonStats(output) or score(output)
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
		assert(generation == request.generation, "Power Report generation mismatch")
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
				response = "failed:" .. tostring(response):sub(1, 1000)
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
