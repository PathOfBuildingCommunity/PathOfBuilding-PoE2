-- Measure cumulative changes in isolated comparison builds. The order is
-- displayed explicitly because interactions depend on which change came first.
local snapshot = LoadModule("Classes/CompareSnapshot")
local gap = { }

local function readStats(build)
	local env = build.calcsTab.mainEnv
	local output = env.player.output
	return {
		CombinedDPS = output.CombinedDPS or 0,
		FullDPS = output.FullDPS or 0,
		MinionDPS = env.minion and env.minion.output.CombinedDPS or 0,
		skill = env.player.mainSkill.activeEffect.grantedEffect.name,
	}
end

-- Jewel sockets belong to the passive tree, but their item IDs refer to
-- the same inventory as gear. Keep the current jewels through the gear step,
-- assigning fresh IDs so an unrelated target item cannot land in a socket.
local function withCurrentJewels(current, target)
	local items, tree = copyTable(target.Items), copyTable(current.Tree)
	local byId, remapped, maxId = { }, { }, 0
	for _, item in ipairs(items) do
		if item.elem == "Item" then
			maxId = math.max(maxId, tonumber(item.attrib.id))
		end
	end
	for _, item in ipairs(current.Items) do
		if item.elem == "Item" then
			byId[item.attrib.id] = item
		end
	end
	for _, spec in ipairs(tree) do
		for _, group in ipairs(spec) do
			if group.elem == "Sockets" then
				for _, socket in ipairs(group) do
					local id = socket.attrib.itemId
					if not remapped[id] and byId[id] then
						local jewel = copyTable(byId[id])
						maxId = maxId + 1
						jewel.attrib.id = tostring(maxId)
						remapped[id] = jewel.attrib.id
						table.insert(items, jewel)
					end
					socket.attrib.itemId = remapped[id] or "0"
				end
			end
		end
	end
	return items, tree
end

local function measure(primary, target)
	local current, other = snapshot.sections(primary), snapshot.sections(target)
	local stages = { }
	local previousXML, previousStats
	local function step(label, live)
		local stats
		if live then
			stats = readStats(live)
		else
			local xml = assert(snapshot.compose(current))
			if xml ~= previousXML then
				wipeGlobalCache()
				previousStats = readStats(new("CompareEntry"):CompareEntry(xml, "Damage comparison"))
				previousXML = xml
			end
			stats = previousStats
		end
		table.insert(stages, { label = label, stats = stats })
	end

	step("Current build", primary)
	step("Isolated copy")
	current.Config = other.Config
	step("Configuration")
	current.Items, current.Tree = withCurrentJewels(current, other)
	step("Gear")
	current.Items, current.Tree = other.Items, other.Tree
	step("Passive tree + jewels")
	-- Skills carry their main socket group and minion selections in Build.
	-- Keep the original level until the last step.
	local level = current.Build.attrib.level
	current.Skills, current.Calcs, current.Build = other.Skills, other.Calcs, copyTable(other.Build)
	current.Build.attrib.level = level
	step("Skills + supports")
	step("Level + remaining", target)
	return stages
end

function gap.analyse(tab, entry)
	local ok, result = snapshot.run(function() return measure(tab.primaryBuild, entry) end)
	if not ok then
		return nil, result
	end
	return result
end

local function relative(delta, before)
	if before ~= 0 then
		return 100 * delta / math.abs(before)
	end
end

function gap.rows(stages, metric)
	local rows = { }
	local first, prev = stages[1].stats[metric]
	for i, stage in ipairs(stages) do
		local value = stage.stats[metric]
		local change = prev and value - prev
		-- Show any mismatch between the live player and a comparison copy
		-- separately so the first category never takes credit for that change.
		if i ~= 2 or change ~= 0 then
			table.insert(rows, {
				label = stage.label, skill = stage.stats.skill, value = value,
				change = change, percent = change and relative(change, prev),
			})
		end
		prev = value
	end
	return rows, prev - first, relative(prev - first, first)
end

local function number(value, signed)
	if not value then return "^8-" end
	local color = ""
	if signed then
		color = value > 0 and colorCodes.POSITIVE or value < 0 and colorCodes.NEGATIVE or "^8"
	end
	return color .. formatNumSep(string.format(signed and value > 0 and "%+.1f" or "%.1f", value))
end

local function percent(value)
	return value and number(value, true) .. "%" or "^8-"
end

local function clipped(text, width)
	if DrawStringWidth(14, "VAR", text) <= width then return text end
	return text:sub(1, DrawStringCursorIndex(14, "VAR", text, width - 16, 0) - 1) .. "..."
end

function gap.open(tab, entry)
	local stages, err = gap.analyse(tab, entry)
	if not stages then
		ConPrintf("Damage gap calculation failed: %s", tostring(err))
		return main:OpenMessagePopup("Damage gap", "PoB could not calculate one of the intermediate builds.\nThe original builds are unchanged.")
	end
	local start, finish = stages[1].stats, stages[#stages].stats
	local metrics = { }
	if start.FullDPS > 0 and finish.FullDPS > 0 then
		table.insert(metrics, { label = "Full DPS", key = "FullDPS" })
	end
	if start.MinionDPS > 0 and finish.MinionDPS > 0 then
		table.insert(metrics, { label = "Minion DPS", key = "MinionDPS" })
	end
	table.insert(metrics, { label = "Combined DPS", key = "CombinedDPS" })
	local rows, delta, pct
	local function selectMetric(_, option)
		rows, delta, pct = gap.rows(stages, option.key)
	end
	selectMetric(1, metrics[1])

	local controls = { }
	local width = math.min(850, main.screenW - 40)
	local anchor = { "TOPLEFT", nil, "TOPLEFT" }
	controls.metric = new("DropDownControl"):DropDownControl(anchor, { 16, 26, 165, 22 }, metrics, selectMetric)
	controls.metric.enabled = #metrics > 1
	controls.report = new("Control"):Control(anchor, { 16, 62, width - 32, 290 })
	function controls.report:Draw()
		local x, y = self:GetPos()
		local w = self.width
		local function drawRow(offset, label, skill, value, change, percentage, heading)
			local font = heading and "VAR BOLD" or "VAR"
			local shade = heading and 0.22 or offset % 2 == 0 and 0.08 or 0.12
			local top = y + offset * 25
			SetDrawColor(shade, shade, shade)
			DrawImage(nil, x, top, w, 25)
			SetDrawColor(1, 1, 1)
			DrawString(x + 8, top + 5, "LEFT", 14, font, label)
			DrawString(x + w * .26, top + 5, "LEFT", 14, font, clipped(skill, w * .23))
			DrawString(x + w * .66, top + 5, "RIGHT_X", 14, font, value)
			DrawString(x + w * .84, top + 5, "RIGHT_X", 14, font, change)
			DrawString(x + w - 8, top + 5, "RIGHT_X", 14, font, percentage)
		end
		SetDrawColor(1, 1, 1)
		DrawString(x + 180, y - 33, "LEFT", 16, "VAR", "Current  " .. number(start[metrics[controls.metric.selIndex].key])
			.. "     Target  " .. number(finish[metrics[controls.metric.selIndex].key]))
		drawRow(0, "Step", "Main skill", "DPS", "Change", "Change %", true)
		for index, row in ipairs(rows) do
			drawRow(index, row.label, row.skill, number(row.value), number(row.change, true), percent(row.percent))
		end
		drawRow(#rows + 1, "Target - current", "", "", number(delta, true), percent(pct), true)
		local noteY = y + (#rows + 2) * 25 + 12
		DrawString(x, noteY, "LEFT", 14, "VAR", "Each step adds the target's settings to the previous step. Later steps include interactions with earlier ones.")
		DrawString(x, noteY + 19, "LEFT", 14, "VAR", "Level + remaining covers level changes and any difference left after the four swaps.")
		if start.skill ~= finish.skill then
			DrawString(x, noteY + 38, "LEFT", 14, "VAR", colorCodes.WARNING .. "These builds use different main skills. Check the skill at each step.")
		elseif rows[2].label == "Isolated copy" then
			DrawString(x, noteY + 38, "LEFT", 14, "VAR", colorCodes.WARNING .. "The isolated copy excludes party effects and may differ from the live build.")
		end
	end
	controls.close = new("ButtonControl"):ButtonControl(nil, { 0, 368, 95, 22 }, "Close", function() main:ClosePopup() end)
	return main:OpenPopup(width, 402, "Damage gap", controls, "close", nil, "close")
end

return gap
