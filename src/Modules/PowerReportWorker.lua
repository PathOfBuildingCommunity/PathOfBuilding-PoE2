-- The application owns the helper states. Each report owns its own scores.
local dkjson = require("dkjson")
local Pool = { }
local Report = { }
Report.__index = Report
local live = { }
local nextId, generation = 0, 0

function Report:IsCurrent()
	return not self.stopped and self.generation == generation
end

local launchError

-- A traceback can contain absolute paths and build text. Keep only a Lua
-- location and a known error category, including for native subscript errors.
local function describe(message)
	local line = tostring(message):match("[^\r\n]+") or ""
	local file, num, reason = line:match("([%w_%-]+%.lua):(%d+): (.*)")
	if not file then
		num, reason = line:match("^%[string .-%]:(%d+): (.*)")
		file = num and "PowerReportWorkerRuntime.lua"
	end
	local location = file and (file:sub(-48) .. ":" .. num:sub(1, 8) .. ": ") or ""
	for _, pattern in ipairs({
		"^attempt to %a+", "^bad argument #%d+", "^not enough memory", "^stack overflow",
		"^assertion failed", "^module '[%w_%.]+' not found", "^cannot open", "^syntax error",
		"^Power Report snapshot failed to load", "^Unknown Power Report metric", "^Power Report node missing",
		"^non%-finite Power Report score", "^Power Report generation mismatch",
	}) do
		local cause = (reason or line):match(pattern)
		if cause then
			-- A loadfile error may have no location. Keep just the missing script name.
			local script = cause == "cannot open" and (reason or line):match(".*[/\\]([%w_%-%.]+%.lua)")
			return location .. cause:sub(1, 80) .. (script and " " .. script:sub(-48) or "")
		end
	end
	return location .. "calculation failed"
end

local function diagnostic(worker, pending, reason)
	local phase = not worker.warm and "startup" or not pending and "idle"
		or pending.hover and "tooltip" or pending.phase and "scoring" or "snapshot"
	local message = string.format("Power Report worker %d (%s): %s", worker.id, phase, reason)
	ConPrintf("%s", message)
	return message
end

local function stop(worker, reason)
	if reason and not worker.stopped then
		worker.error = diagnostic(worker, worker.pending, reason)
		launchError = launchError or worker.error
	end
	worker.stopped = true
	worker.pending = nil
	worker.command = nil
end

local function reject(pending, reason, reload)
	local state = pending.state
	local message = diagnostic(state.worker, pending, reason)
	if pending.hover then
		-- A failed comparison invalidates this calculator, even if the cursor
		-- moved. Reload it for scoring and let another helper try the hover.
		if reload then state.ready = false end
		pending.hover.pending = nil
	else
		state.failed = true
		state.report.error = state.report.error or message
	end
end

-- A synchronous host call copies a string into the helper's private Lua state.
-- An empty inbox differs from a retired worker, which must leave its loop.
function PowerReportWorkerRequest(id)
	local worker = live[id]
	-- A preview can be cancelled by discarding its coroutine. The next
	-- request also catches that case without a timer on preloaded workers.
	if main.useLessRAM and worker and not worker.stopped then
		main:ReleaseIdlePowerReportWorkers()
	end
	if not worker or worker.stopped then
		return "stop"
	end
	local command = worker.command
	worker.command = nil
	return command
end

local function running(worker)
	if not launch.subScripts[worker.subscript] then
		stop(worker, "exited unexpectedly")
		live[worker.id] = nil
	end
	return not worker.stopped
end

-- Only one command may be outstanding per helper. A cancelled report can
-- release its scores immediately even if the last batch is still running.
local function send(state, command, phase, first)
	local worker = state.worker
	worker.seq = worker.seq + 1
	command.generation = state.report.generation
	command.seq = worker.seq
	worker.command = dkjson.encode(command)
	worker.pending = { state = state, phase = phase, first = first, count = command.jobs and #command.jobs, time = GetTime() }
end

local function number(value)
	if value == "unbounded" then return math.huge end
	if value == "-unbounded" then return -math.huge end
	local n = tonumber(value)
	if n and n == n and math.abs(n) ~= math.huge then
		return n
	end
end

-- Combined heat maps need every field, even when only one score changes.
local function decodeHeatMap(stats, baseline, checkBaseline)
	if type(stats) ~= "table" then
		return
	end
	for key, expected in pairs(baseline) do
		local value = number(stats[key])
		if not value or (checkBaseline and value ~= expected) then
			return
		end
		stats[key] = value
	end
	return stats
end

-- The worker sends only scalar output fields used for stat comparisons.
-- Preserve floating point precision across the JSON boundary as for scores.
local function decodeStats(output)
	if type(output) ~= "table" then
		return false
	end
	for key, value in pairs(output) do
		if key == "Minion" then
			if not decodeStats(value) then
				return false
			end
		elseif type(value) ~= "boolean" then
			output[key] = tonumber(value)
			if not output[key] then
				return false
			end
		end
	end
	return true
end

function PowerReportWorkerMessage(id, reportId, seq, payload)
	local worker = live[id]
	if not worker or worker.stopped then
		return
	end
	if reportId == 0 and seq == 0 then
		worker.warm = true
		return
	end
	local pending = worker.pending
	if not pending or seq ~= worker.seq or reportId ~= pending.state.report.generation then
		return
	end
	worker.pending = nil
	local state = pending.state
	if not state.report:IsCurrent() then
		return
	end
	if type(payload) ~= "string" then
		return reject(pending, "invalid reply")
	end
	if payload:sub(1, 7) == "failed:" then
		return reject(pending, describe(payload:sub(8)), true)
	end
	local phase = pending.phase
	if not phase and not pending.hover then
		if state.report.stat then
			state.ready = number(payload) == state.report.baseline
		else
			local stats, pos = dkjson.decode(payload)
			state.ready = pos == #payload + 1 and decodeHeatMap(stats, state.report.baseline, true) ~= nil
		end
		if not state.ready then
			return reject(pending, "mismatched baseline")
		end
		return
	end
	-- A hover may have changed several times since this batch started.
	if pending.hover and state.report.hover ~= pending.hover then
		return
	end
	local values, pos = dkjson.decode(payload)
	if type(values) ~= "table" or pos ~= #payload + 1 or #values ~= pending.count then
		return reject(pending, "invalid or incomplete batch")
	end
	if pending.hover then
		for _, output in ipairs(values) do
			if not decodeStats(output) then
				return reject(pending, "invalid comparison stats")
			end
		end
		pending.hover.pending = nil
		pending.hover.outputs = values
		return
	end
	for index = 1, pending.count do
		local score
		if state.report.stat then
			score = number(values[index])
		else
			score = decodeHeatMap(values[index], state.report.baseline)
		end
		if not score then
			return reject(pending, "invalid score")
		end
		values[index] = score
	end
	for index, score in ipairs(values) do
		phase.scores[pending.first + index - 1] = score
	end
	phase.completed = phase.completed + pending.count
	-- Refill before the helper polls again, even if the UI awaits an earlier score.
	if phase.dispatch then phase.dispatch() end
end

-- Shutdown is asynchronous. Let the old Lua states exit before allocating
-- another pool, even when a cancelled report is restarted immediately.
function Pool.IsStopping()
	for _, worker in pairs(live) do
		if worker.stopped and launch.subScripts[worker.subscript] then
			return true
		end
	end
	return false
end

function Pool.Warm(count)
	launchError = nil
	local slots = count
	for _, worker in pairs(live) do
		if running(worker) then
			slots = slots - 1
		end
	end
	if slots < 1 then
		return
	end
	local scriptPath, scriptFallback = GetScriptPath()
	local runtimePath, runtimeFallback = GetRuntimePath()
	scriptPath = scriptPath or scriptFallback
	runtimePath = runtimePath or runtimeFallback
	local script = scriptPath and runtimePath and io.open(scriptPath .. "/Modules/PowerReportWorkerRuntime.lua", "rb")
	local scriptText = script and script:read("*a")
	if script then script:close() end
	if not scriptText then
		launchError = "Could not read PowerReportWorkerRuntime.lua."
		ConPrintf("%s", launchError)
		return
	end
	for _ = 1, slots do
		nextId = nextId + 1
		local id = nextId
		local worker = { id = id, seq = 0 }
		local subscript = LaunchSubScript(scriptText, "PowerReportWorkerRequest", "PowerReportWorkerMessage",
			id, scriptPath, runtimePath, launch.versionNumber)
		if not subscript then
			stop(worker, "could not launch subscript")
			break
		end
		worker.subscript = subscript
		live[id] = worker
		local function finished(message)
			stop(worker, message and describe(message) or "exited unexpectedly")
			live[id] = nil
		end
		launch:RegisterSubScript(subscript, function(ok, message)
			finished(not ok and message or nil)
		end, finished)
	end
end

function Pool.Ready()
	local count = 0
	for _, worker in pairs(live) do
		if worker.warm and running(worker) then
			count = count + 1
		end
	end
	return count
end

function Pool.Shutdown()
	generation = generation + 1
	for _, worker in pairs(live) do
		stop(worker)
		running(worker)
	end
	return next(live) == nil
end

local function available(state)
	local worker = state.worker
	if state.failed or not state.report:IsCurrent() then
		state.failed = true
		return false
	end
	if not running(worker) then
		state.failed = true
	-- A helper can still finish warming up for a later report.
	elseif not worker.warm and GetTime() - state.report.started > 15000 then
		state.failed = true
		state.report.error = state.report.error or diagnostic(worker, nil, "timed out")
	elseif worker.pending and GetTime() - worker.pending.time > 15000 then
		local count = worker.pending.count
		stop(worker, count and ("timed out on " .. count .. " jobs") or "timed out")
		state.failed = true
	end
	if state.failed then
		state.report.error = state.report.error or worker.error
		return false
	end
	if not worker.pending and worker.warm and not state.ready then
		send(state, { snapshot = state.report.snapshot, stat = state.report.stat })
	end
	return state.ready and not worker.pending
end

function Pool.Start(count, snapshot, stat, baseline, optimizer)
	generation = generation + 1
	local reason
	local report = setmetatable({
		workers = { }, generation = generation, snapshot = snapshot, stat = stat, baseline = baseline,
		started = GetTime(), backgroundOnly = count >= 3 and not optimizer, optimizer = optimizer,
	}, Report)
	for _, worker in pairs(live) do
		if #report.workers < count and running(worker) then
			local state = { worker = worker, report = report, used = 0 }
			report.workers[#report.workers + 1] = state
			available(state)
		else
			reason = reason or worker.error
		end
	end
	if report.workers[1] then
		return report
	end
	return nil, launchError or reason or "No helper is running."
end

function Report:Stop()
	self.stopped = true
	self.hover = nil
	self.snapshot = nil
end

local function serializeNodes(nodes)
	if not nodes then return end
	local ids = { }
	for node in pairs(nodes) do
		ids[#ids + 1] = node.id
	end
	table.sort(ids)
	return ids
end

local function serializeJob(override)
	local removed = override.removeNodes and next(override.removeNodes)
	if type(removed) == "number" then
		return { granted = removed }
	end
	return { add = serializeNodes(override.addNodes), remove = serializeNodes(override.removeNodes) }
end

local function sendHover(state, hover)
	local jobs = { }
	for index, override in ipairs(hover.jobs) do
		jobs[index] = serializeJob(override)
	end
	send(state, { jobs = jobs, tooltip = true })
	state.worker.pending.hover = hover
	hover.pending = state
	hover.tried[state] = true
end

local function sameScore(sample, score)
	if type(sample) ~= "table" then return sample == score end
	for field, value in pairs(sample) do
		if score[field] ~= value then return false end
	end
	return true
end

function Report:Evaluator(jobs, calculate, completed)
	completed = completed or 0
	local phase = { scores = { }, completed = completed }
	local owners = { }
	-- The optimizer submits many short batches. Keep working from the front
	-- while helpers start up or load a new build, and retry rejected jobs locally.
	local optimizer = self.optimizer
	local ordinal, first, last = completed, completed + 1, #jobs
	local function dispatch()
		local liveHelpers = false
		local chunk = optimizer and math.min(48, math.ceil((last - ordinal) / (#self.workers + 1)))
		for _, state in ipairs(self.workers) do
			local ready = available(state)
			local hover = self.hover
			if ready and hover and not hover.outputs and not hover.tried[state]
				and (not hover.pending or hover.pending.failed) then
				-- Give the next available helper one comparison before more scores.
				sendHover(state, hover)
			elseif ready then
				-- One helper checks back more often so a stable hover need not
				-- wait for three full batches. It still scores normal jobs.
				local limit = state == self.workers[1] and 5 or 24
				local start, size
				if self.backgroundOnly and not phase.scores[ordinal] and owners[ordinal] and owners[ordinal].failed then
					-- A failed batch produced no scores. Let a surviving helper take it.
					start, size = ordinal, 1
					while size < limit and owners[start + size] == owners[start] and not phase.scores[start + size] do
						size = size + 1
					end
				elseif self.backgroundOnly and first <= last then
					-- Give helpers the earliest unclaimed jobs so
					-- the heat map can still be populated in traversal order.
					size = math.min(limit, math.ceil((last - first + 1) / #self.workers))
					start = first
					first = first + size
				elseif not self.backgroundOnly and last > ordinal then
					-- Divide short optimizer batches evenly among available cores.
					-- The desktop takes jobs from the head while helpers take the tail.
					size = chunk and math.min(chunk, last - ordinal) or math.min(limit, math.ceil((last - ordinal) / 4))
					start = last - size + 1
					last = start - 1
				end
				if start then
					local batch = { }
					for i = start, start + size - 1 do
						batch[#batch + 1] = serializeJob(jobs[i].override)
						owners[i] = state
					end
					send(state, { jobs = batch }, phase, start)
				end
			end
			liveHelpers = liveHelpers or not state.failed
		end
		self.exhausted = not liveHelpers
		return liveHelpers
	end
	if self.backgroundOnly then phase.dispatch = dispatch end
	local function evaluate(override)
		ordinal = ordinal + 1
		assert(override == jobs[ordinal].override, "Power Report worker job order changed")
		-- Pump every helper while waiting for this score. A slow batch must
		-- not leave the other helpers idle or force foreground work.
		while not phase.scores[ordinal] and dispatch() do
			if not self.backgroundOnly and (not owners[ordinal] or owners[ordinal].failed) then
				break
			end
			coroutine.yield()
		end
		if phase.scores[ordinal] and not (optimizer and owners[ordinal].failed) then
			local state = owners[ordinal]
			-- A matching baseline alone doesn't prove the restored build reacts
			-- to passive changes the same way. Check each helper's first result.
			if optimizer and state.used == 0 then
				local sample = calculate(override)
				if not sameScore(sample, phase.scores[ordinal]) then
					state.failed = true
					ConPrintf("Optimizer worker %d returned a mismatched score, using local calculations", state.worker.id)
					return sample
				end
			end
			state.used = state.used + 1
			return phase.scores[ordinal]
		end
		if self.backgroundOnly then
			error("No Power Report workers are available.\n" .. (self.error or "No reason was reported."), 0)
		end
		phase.completed = phase.completed + 1
		return calculate(override)
	end
	return evaluate, function() return phase.completed end
end

return Pool
