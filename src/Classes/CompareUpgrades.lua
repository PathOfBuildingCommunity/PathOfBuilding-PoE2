-- Measure one target change at a time on a temporary copy of the current build.
local snapshot = LoadModule("Classes/CompareSnapshot")
local skills = LoadModule("Classes/CompareSkills")
local upgrades = {}

local function collect(build, target)
	local candidates = {}
	local items = build.itemsTab
	local weaponSet = build.calcsTab.mainEnv.weaponSet
	local targetSet = target.calcsTab.mainEnv.weaponSet
	for _, slot in ipairs(items.orderedSlots) do
		local slotName = slot.slotName
		local sourceName = slot.weaponSet and weaponSetSlotName(slotName, targetSet) or slotName
		local source = target.itemsTab.slots[sourceName]
		local item = source and target.itemsTab.items[source.selItemId]
		local current = items.items[slot.selItemId]
		if item and item.base and (slot.weaponSet and slot.weaponSet == weaponSet or not slot.weaponSet and slot:IsShown())
			and (not slot.nodeId or build.spec.allocNodes[slot.nodeId])
			and items:IsItemValidForSlot(item, slotName) and (not current or item:BuildRaw() ~= current:BuildRaw()) then
			table.insert(candidates, {
				kind = "Item", name = slotName .. "   " .. item.name,
				override = { repSlotName = slotName, repItem = item },
			})
		end
	end
	for id in pairs(target.spec.allocNodes) do
		local node = build.spec.nodes[id]
		if node and id < 65536 and not build.spec.allocNodes[id] and not node.ascendancyName
			and (node.type == "Normal" or node.type == "Notable" or node.type == "Keystone")
			and node.modKey and node.modKey ~= "" then
			table.insert(candidates, {
				kind = "Passive", name = node.dn .. "   #" .. id,
				override = { addNodes = { [node] = true } },
				note = "Node alone. Travel cost and connecting nodes are excluded.",
			})
		end
	end
	local preview = { primaryBuild = build }
	for _, change in ipairs(skills.differences(preview, target)) do
		-- Moving the DPS counter to another skill isn't an upgrade.
		if change.kind ~= "main" and change.kind ~= "includeInFullDPS" and change.kind ~= "groupCount" and change.kind ~= "count" then
			local values = change.current .. " -> " .. change.target
			table.insert(candidates, {
				kind = "Gem", name = change.section .. "   " .. change.label .. "   " .. values:gsub("\n", " + "),
				change = change, note = "Tested with the other gems unchanged. Check socket and support limits.",
			})
		end
	end
	return candidates
end

local function changeIn(a, b)
	if a == b then return 0 end
	return b - a
end

local function evaluate(job, tab, entry)
	local build = new("CompareEntry"):CompareEntry(assert(snapshot.xml(tab.primaryBuild)), "Upgrades")
	wipeGlobalCache()
	local target = new("CompareEntry"):CompareEntry(assert(snapshot.xml(entry)), "Target")
	wipeGlobalCache()
	local calc, base = tab.calcs.getMiscCalculator(build)
	local full = (base.FullDPS or 0) > 0
	local function dps(output)
		if full then return output.FullDPS or 0 end
		if base.Minion then return output.Minion and output.Minion.CombinedDPS or 0 end
		return output.CombinedDPS or 0
	end
	job.dpsLabel = full and "Full DPS" or (base.Minion and "Minion DPS" or "Combined DPS")
	job.baseDPS, job.baseEHP = dps(base), base.TotalEHP or 0
	local candidates = collect(build, target)
	job.total = #candidates
	for i, candidate in ipairs(candidates) do
		local output
		if candidate.change then
			local state = build.skillsTab:CreateUndoState()
			local ok, reason = skills.apply({ primaryBuild = build }, target, { candidate.change }, true)
			assert(ok, reason)
			wipeGlobalCache()
			local _, changed = tab.calcs.getMiscCalculator(build)
			output = changed
			build.skillsTab:RestoreUndoState(state)
		else
			output = calc(candidate.override, full)
		end
		local damage = changeIn(job.baseDPS, dps(output))
		local health = changeIn(job.baseEHP, output.TotalEHP or 0)
		if math.abs(damage) >= 0.05 or math.abs(health) >= 0.05 then
			table.insert(job.rows, {
				kind = candidate.kind, name = candidate.name, note = candidate.note, dps = damage, ehp = health,
			})
		end
		job.done = i
		if GetTime() - job.frameStart >= 35 or i % 8 == 0 then coroutine.yield() end
	end
end

-- The popup owns the calculation. Closing it stops the work. Restore the live
-- cache at every yield, including failures and early closes.
function upgrades.start(tab, entry)
	local job = { rows = {}, total = 0, done = 0 }
	local worker = coroutine.wrap(function()
		evaluate(job, tab, entry)
		return true
	end)
	local cache = { MAIN = {}, CALCS = {}, CALCULATOR = {} }
	function job:step()
		if self.finished then return end
		self.frameStart = GetTime()
		local ok, finished = snapshot.run(worker, cache)
		if not ok then self.error = tostring(finished) end
		if not ok or finished then
			self.finished = true
			cache, worker = nil, nil
		end
	end
	return job
end

local function formatDelta(delta, base)
	if math.abs(delta) < 0.05 then return "^8-" end
	local color = delta > 0 and colorCodes.POSITIVE or colorCodes.NEGATIVE
	if math.abs(delta) == math.huge then return color .. (delta > 0 and "Unlimited" or "Lost unlimited") end
	local text = formatNumSep(string.format("%+.1f", delta))
	if base > 0 then text = text .. formatNumSep(string.format(" (%+.1f%%)", 100 * delta / base)) end
	return color .. text
end

function upgrades.open(tab, entry)
	local job = upgrades.start(tab, entry)
	local width = math.min(1020, main.screenW - 40)
	local height = math.min(620, main.screenH - 60)
	local controls = {}
	local list = new("ListControl"):ListControl(nil, { 0, 63, width - 24, height - 145 }, 20, "VERTICAL", false)
	controls.upgrades = list
	local available = width - 44
	local valueWidth = math.floor(available * .24)
	list.colLabels, list.showRowSeparators = true, true
	list.colList = {
		{ width = 80, label = "Type" },
		{ width = available - 80 - valueWidth * 2, label = "Target change" },
		{ width = valueWidth, label = "DPS change", sortable = true },
		{ width = valueWidth, label = "Effective hit pool change", sortable = true },
	}
	function list:GetRowValue(col, index, row)
		if col == 1 then return " " .. row.kind end
		if col == 2 then return " " .. row.name end
		if col == 3 then return " " .. formatDelta(row.dps, job.baseDPS) end
		return " " .. formatDelta(row.ehp, job.baseEHP)
	end
	function list:AddValueTooltip(tooltip, index, row)
		tooltip:Clear()
		tooltip:AddLine(16, row.name)
		tooltip:AddLine(14, job.dpsLabel .. "  " .. formatDelta(row.dps, job.baseDPS))
		tooltip:AddLine(14, "Effective hit pool  " .. formatDelta(row.ehp, job.baseEHP))
		if row.note then tooltip:AddLine(14, "^8" .. row.note) end
	end
	local sortCol = 3
	function list:ReSort(col)
		sortCol = col
		local key, tie = col == 3 and "dps" or "ehp", col == 3 and "ehp" or "dps"
		table.sort(self.list, function(a, b)
			if a[key] ~= b[key] then return a[key] > b[key] end
			if a[tie] ~= b[tie] then return a[tie] > b[tie] end
			return a.name < b.name
		end)
		self.controls.scrollBarV:SetOffset(0)
	end

	local function refresh()
		list.list = {}
		for _, row in ipairs(job.rows) do
			if row.dps >= 0.05 or row.ehp >= 0.05 or controls.losses.state then
				table.insert(list.list, row)
			end
		end
		list:ReSort(sortCol)
	end
	local left = { "TOPLEFT", nil, "TOPLEFT" }
	controls.damage = new("ButtonControl"):ButtonControl(left, { 12, 26, 145, 22 }, "Rank by DPS", function() list:ReSort(3) end)
	controls.damage.locked = function() return sortCol == 3 end
	controls.defence = new("ButtonControl"):ButtonControl(left, { 164, 26, 190, 22 }, "Rank by effective HP", function() list:ReSort(4) end)
	controls.defence.locked = function() return sortCol == 4 end
	controls.losses = new("CheckBoxControl"):CheckBoxControl(left, { 375, 28, 18 }, "Include losses", refresh)
	controls.losses.labelRight = true
	controls.status = new("LabelControl"):LabelControl(left, { 14, height - 70, 0, 15 }, function()
		if job.error then return colorCodes.NEGATIVE .. "Calculation stopped. " .. job.error:sub(1, 78) end
		if not job.finished then return "Testing changes individually... " .. job.done .. " / " .. job.total end
		if #list.list == 0 then return "No matching changes to show. Tested " .. job.total .. " changes." end
		return string.format("%d shown of %d tested     Starting %s  %s     Effective hit pool  %s",
			#list.list, job.total, job.dpsLabel, formatNumSep(tostring(round(job.baseDPS, 1))), formatNumSep(tostring(round(job.baseEHP, 1))))
	end)
	controls.hint = new("LabelControl"):LabelControl(left, { 14, height - 36, 0, 14 },
		"^8One change at a time. Passive travel costs and socket availability are excluded.")
	controls.close = new("ButtonControl"):ButtonControl(left, { width - 106, height - 40, 94, 24 }, "Close", function() main:ClosePopup() end)
	local function update()
		if job.finished then return end
		job:step()
		if job.finished and not job.error then
			list.colList[3].label = job.dpsLabel .. " change"
			refresh()
		end
	end
	return main:OpenPopup(width, height, "Rank upgrades", controls, nil, nil, "close", nil, update)
end

return upgrades
