-- The application owns the helper states. Each report owns its own scores.
local dkjson = require("dkjson")
local stats = LoadModule("Modules/PowerReportStats")
local Pool = { }
local Report = { }
Report.__index = Report
local live = { }
local nextId, generation = 0, 0

function Report:IsCurrent()
	return not self.stopped and self.generation == generation
end

local function stop(worker, message)
	worker.stopped = true
	worker.error = message
	worker.pending = nil
	worker.command = nil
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
		stop(worker, "Power Report helper stopped unexpectedly")
		live[worker.id] = nil
	end
	return not worker.stopped
end

-- Only one command may be outstanding per helper. A cancelled report can
-- release its scores immediately even if the last batch is still running.
local function send(worker, state, command, phase, first)
	worker.seq = worker.seq + 1
	command.generation = state.report.generation
	command.seq = worker.seq
	worker.command = dkjson.encode(command)
	worker.pending = { state = state, phase = phase, first = first, count = command.jobs and #command.jobs, time = GetTime() }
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
	if payload == "failed" then
		state.failed = true
		return
	end
	if pending.hover then
		-- A hover may have changed several times since this batch started.
		if state.report.hover == pending.hover then
			pending.hover.pending = nil
			local outputs = dkjson.decode(payload)
			if type(outputs) ~= "table" or #outputs ~= pending.count then
				return
			end
			for _, output in ipairs(outputs) do
				if not decodeStats(output) then
					return
				end
			end
			pending.hover.outputs = outputs
		end
		return
	end
	local phase = pending.phase
	if not phase then
		state.ready = payload == state.report.baseline
		state.failed = not state.ready
		if state.failed then
			ConPrintf("Power Report worker %d rejected a mismatched baseline", id)
		end
		return
	end
	local values = dkjson.decode(payload)
	if type(values) ~= "table" or #values ~= pending.count then
		state.failed = true
		return
	end
	for index = 1, pending.count do
		local score = stats.decode(values[index], state.report.stat)
		if not score then
			state.failed = true
			return
		end
		values[index] = score
	end
	for index, score in ipairs(values) do
		phase.scores[pending.first + index - 1] = score
	end
	phase.completed = phase.completed + pending.count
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
	local slots = count
	for _, worker in pairs(live) do
		if running(worker) then
			slots = slots - 1
		end
	end
	if slots < 1 then
		return
	end
	local scriptPath, runtimePath = GetScriptPath(), GetRuntimePath()
	local script = io.open(scriptPath .. "/Modules/PowerReportWorkerRuntime.lua", "rb")
	if not script then
		return
	end
	local scriptText = script:read("*a")
	script:close()
	for _ = 1, slots do
		nextId = nextId + 1
		local id = nextId
		local worker = { id = id, seq = 0 }
		local subscript = LaunchSubScript(scriptText, "Inflate,Deflate,PowerReportWorkerRequest", "PowerReportWorkerMessage",
			id, scriptPath, runtimePath, launch.versionNumber)
		if not subscript then
			stop(worker)
			break
		end
		worker.subscript = subscript
		live[id] = worker
		launch:RegisterSubScript(subscript, function(ok, message)
			stop(worker, not ok and message or nil)
			live[id] = nil
		end)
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
	if state.failed or not state.report:IsCurrent() or not running(worker) then
		state.failed = true
		return false
	end
	-- A dedicated UI must also be able to recover if startup never acknowledges.
	if not worker.warm and GetTime() - state.report.started > 15000 then
		state.failed = true
		return false
	end
	if worker.pending and GetTime() - worker.pending.time > 15000 then
		stop(worker, "Power Report helper timed out")
		state.failed = true
		return false
	end
	if not worker.pending and worker.warm and not state.ready then
		send(worker, state, { snapshot = state.report.snapshot, stat = state.report.stat })
	end
	return state.ready and not worker.pending
end

function Pool.Start(count, snapshot, stat, baseline, optimizerMetric)
	generation = generation + 1
	local report = setmetatable({
		workers = { }, generation = generation, snapshot = snapshot, stat = stat, baseline = tostring(baseline),
		started = GetTime(), backgroundOnly = count >= 3 and not optimizerMetric, optimizerMetric = optimizerMetric,
	}, Report)
	for _, worker in pairs(live) do
		if #report.workers < count and running(worker) then
			local state = { worker = worker, report = report, used = 0 }
			report.workers[#report.workers + 1] = state
			available(state)
		end
	end
	if report.workers[1] then
		return report
	end
end

function Report:Stop()
	self.stopped = true
	self.hover = nil
	self.snapshot = nil
end

local function serializeNodes(nodes)
	local ids = { }
	for node in pairs(nodes or { }) do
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
	send(state.worker, state, { jobs = jobs, tooltip = true })
	state.worker.pending.hover = hover
	hover.pending = state
	hover.tried[state] = true
end

function Report:Evaluator(jobs, calculate, completed)
	local phase = { scores = { }, completed = 0 }
	local owners = { }
	-- The optimizer submits many short batches. Keep working from the front
	-- while helpers start up or load a new build, and retry rejected jobs locally.
	local optimizerMetric = self.optimizerMetric
	local localCount = completed or 0
	local ordinal, first, last = localCount, localCount + 1, #jobs
	local function dispatch()
		local liveHelpers = false
		local chunk = optimizerMetric and math.min(48, math.ceil((last - ordinal) / (#self.workers + 1)))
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
				if self.backgroundOnly and owners[ordinal] and owners[ordinal].failed then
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
					send(state.worker, state, { jobs = batch }, phase, start)
				end
			end
			liveHelpers = liveHelpers or not state.failed
		end
		return liveHelpers
	end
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
		if phase.scores[ordinal] and not (optimizerMetric and owners[ordinal].failed) then
			local state = owners[ordinal]
			-- A matching baseline alone doesn't prove the restored build reacts
			-- to passive changes the same way. Check each helper's first result.
			if optimizerMetric and state.used == 0 then
				local sample = calculate(override)
				if stats.encode(sample, optimizerMetric) ~= stats.encode(phase.scores[ordinal], optimizerMetric) then
					state.failed = true
					ConPrintf("Optimizer worker %d returned a mismatched score, using local calculations", state.worker.id)
					return sample
				end
			end
			state.used = state.used + 1
			return phase.scores[ordinal]
		end
		if self.backgroundOnly then
			error("No Power Report workers are available.", 0)
		end
		localCount = localCount + 1
		return calculate(override)
	end
	return evaluate, function() return localCount + phase.completed end
end

return Pool
