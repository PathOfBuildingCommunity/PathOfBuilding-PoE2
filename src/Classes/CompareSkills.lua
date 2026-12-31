-- Compare editable skill gems in the active skill sets. Use saved gem data
-- for additions so support links and cached skill objects stay in their build.
local review = LoadModule("Classes/CompareConfig")
local skills = { }

local function effect(gem)
	return gem.gemData and gem.gemData.grantedEffect or gem.grantedEffect
end

local function gemKey(gem)
	local id = gem.gemId or gem.skillId or gem.nameSpec
	if not id or id == "" or gem.errMsg then return end
	return id .. "\0" .. (gem.skillMinion or "")
end

local function gemText(gem)
	return (gem.nameSpec or "?") .. " " .. (gem.level or 1) .. "/" .. (gem.quality or 0)
		.. (gem.enabled == false and " (off)" or "")
end

local function groups(build)
	local result = { }
	for index, group in ipairs(build.skillsTab.socketGroupList) do
		local source = group.source or group.sourceItem or group.sourceNode
		local names, active = { }
		for i, gem in ipairs(group.gemList) do
			local key = gemKey(gem)
			if key then
				names[key] = true
				if not active and effect(gem) and not effect(gem).support then
					active = i
				end
			end
		end
		if active then
			local gem = group.gemList[active]
			local name = group.label and group.label:match("%S") and group.label or gem.nameSpec
			result[index] = {
				index = index, group = group, names = names, active = active, generated = not not source,
				key = gemKey(gem) .. (source and "\0source:" .. (group.slot or "") or ""),
				label = "#" .. index .. " " .. name,
			}
		end
	end
	return result
end

-- Never pair unrelated active skills just because they share supports. For
-- repeated skills, match the closest links first and break ties by position.
local function pairGroups(primary, target)
	local candidates, used, matches = { }, { }, { }
	for pi, p in pairs(primary) do
		for ti, t in pairs(target) do
			if p.key == t.key then
				local score = 0
				for key in pairs(p.names) do score = score + (t.names[key] and 2 or -1) end
				for key in pairs(t.names) do if not p.names[key] then score = score - 1 end end
				if p.group.label and p.group.label ~= "" and p.group.label == t.group.label then score = score + 3 end
				table.insert(candidates, { p = pi, t = ti, score = score })
			end
		end
	end
	table.sort(candidates, function(a, b)
		if a.score ~= b.score then return a.score > b.score end
		if a.p ~= b.p then return a.p < b.p end
		return a.t < b.t
	end)
	for _, c in ipairs(candidates) do
		if not used[c.p] and not matches[c.t] then
			matches[c.t], used[c.p] = primary[c.p], true
		end
	end
	return matches
end

local function text(value)
	if type(value) == "boolean" then return value and "On" or "Off" end
	return tostring(value)
end

local function compareGroup(rows, p, t)
	local function change(kind, label, current, target, index, targetIndex)
		if current == target then return end
		table.insert(rows, {
			kind = kind, label = label, section = p.label, group = p.index, targetGroup = t.index,
			gem = index, targetGem = targetIndex, current = text(current), target = text(target),
		})
	end
	change("enabled", "Skill group enabled", p.group.enabled, t.group.enabled)
	change("includeInFullDPS", "Include in Full DPS", not not p.group.includeInFullDPS, not not t.group.includeInFullDPS)
	change("groupCount", "Group count", p.group.groupCount or 1, t.group.groupCount or 1)

	local used = { }
	for ti, gem in ipairs(t.group.gemList) do
		local key = gemKey(gem)
		if key and not (t.generated and ti == 1) then
			local index
			for i, candidate in ipairs(p.group.gemList) do
				if not used[i] and not (p.generated and i == 1) and gemKey(candidate) == key then
					index = i
					break
				end
			end
			if index then
				used[index] = true
				local old = p.group.gemList[index]
				local name = gem.nameSpec
				change("level", name .. " level", old.level, gem.level, index, ti)
				change("quality", name .. " quality", (old.quality or 0) .. "%", (gem.quality or 0) .. "%", index, ti)
				change("enabled", name .. " enabled", old.enabled, gem.enabled, index, ti)
				change("count", name .. " count", old.count or 1, gem.count or 1, index, ti)
				local function corruption(g)
					return g.corrupted and string.format("Corrupted (%+d)", g.corruptLevel or 0) or "None"
				end
				change("corruption", name .. " corruption", corruption(old), corruption(gem), index, ti)
			else
				change("addGem", effect(gem) and effect(gem).support and "Add support" or "Add gem", "-", gemText(gem), nil, ti)
			end
		end
	end
	-- Remove in reverse order after editing existing gems. Original indices
	-- remain valid even when only a subset of removals is checked.
	for i = #p.group.gemList, 1, -1 do
		local gem = p.group.gemList[i]
		if not used[i] and gemKey(gem) and i ~= p.active and not (p.generated and i == 1) then
			change("removeGem", effect(gem) and effect(gem).support and "Remove support" or "Remove gem", gemText(gem), "-", i)
		end
	end
end

function skills.differences(tab, entry)
	local primary, target = groups(tab.primaryBuild), groups(entry)
	local matches = pairGroups(primary, target)
	local rows = { }
	for i = 1, #entry.skillsTab.socketGroupList do
		local t, p = target[i], matches[i]
		if p then
			compareGroup(rows, p, t)
		elseif t and not t.generated then
			local names = { }
			for _, gem in ipairs(t.group.gemList) do
				table.insert(names, gemText(gem))
			end
			table.insert(rows, {
				kind = "addGroup", section = t.label, targetGroup = i, label = "Add skill group",
				current = "-", target = table.concat(names, "\n"),
			})
		end
	end
	local mainIndex = entry.mainSocketGroup
	local old, match, wanted = primary[tab.primaryBuild.mainSocketGroup], matches[mainIndex], target[mainIndex]
	if wanted and (match or not wanted.generated) and (not match or match ~= old) then
		table.insert(rows, {
			kind = "main", section = "Main skill", label = "Use target's main group", group = match and match.index,
			targetGroup = mainIndex, current = old and old.label or "(none)", target = wanted.label,
		})
	end
	return rows
end

-- Only copy serialized data. A generated gem belongs to its source item or
-- passive, so it can receive support changes but is never created here.
local function savedGroups(entry)
	local xml = { }
	entry.skillsTab:Save(xml)
	for _, node in ipairs(xml) do
		if tonumber(node.attrib.id) == entry.skillsTab.activeSkillSetId then return node end
	end
end

function skills.apply(tab, entry, rows, preview)
	local build = tab.primaryBuild
	local dest = build.skillsTab
	local list = dest.socketGroupList
	local selected, added, changed = { }, { }, { }
	local source, mainRow
	for _, row in ipairs(rows) do
		if not row.check or row.check.state then
			table.insert(selected, row)
			if row.kind == "main" then mainRow = row end
			if row.kind == "addGroup" then added[row.targetGroup] = true end
		end
	end
	if mainRow and not mainRow.group and not added[mainRow.targetGroup] then
		return nil, "Select Add skill group for " .. mainRow.target .. " or uncheck Use target's main group."
	end
	if #selected == 0 then return true end
	if not preview then
		local last = dest.undo[1]
		if not last or last.activeSkillSetId ~= dest.activeSkillSetId or last.activeSocketGroup ~= build.mainSocketGroup
			or last.activeSocketGroup2 ~= build.calcsTab.input.skill_number then
			dest:AddUndoState()
		end
	end
	for _, row in ipairs(selected) do
		local group = list[row.group]
		local target = entry.skillsTab.socketGroupList[row.targetGroup]
		if row.kind == "addGroup" or row.kind == "addGem" then
			source = source or savedGroups(entry)
			local node = source[row.targetGroup]
			if row.kind == "addGroup" then
				dest:LoadSkill(node, dest.activeSkillSetId)
				added[row.targetGroup] = #list
			else
				-- Load a single gem through the normal importer in an isolated list.
				local temp = { socketGroupList = { } }
				local loader = setmetatable({ skillSets = { temp } }, { __index = dest })
				loader:LoadSkill({ elem = "Skill", attrib = { enabled = "true" }, node[row.targetGem] }, 1)
				table.insert(group.gemList, temp.socketGroupList[1].gemList[1])
			end
		elseif row.kind == "removeGem" then
			table.remove(group.gemList, row.gem)
		elseif row.gem then
			local gem, other = group.gemList[row.gem], target.gemList[row.targetGem]
			if row.kind == "corruption" then
				gem.corrupted, gem.corruptLevel = other.corrupted, other.corruptLevel
			else
				gem[row.kind] = other[row.kind]
			end
		elseif row.kind ~= "main" then
			group[row.kind] = target[row.kind]
		end
		if group and row.kind ~= "main" then changed[group] = true end
	end
	if mainRow then
		build.mainSocketGroup = mainRow.group or added[mainRow.targetGroup]
		build.calcsTab.input.skill_number = build.mainSocketGroup
	end
	for group in pairs(changed) do dest:ProcessSocketGroup(group) end
	if not preview then
		-- Simulation uses a temporary build. Its gem counts must stay out
		-- of the shared inventory used by the real Skills tab.
		if not tab.simulation then
			if changed[dest.displayGroup] then
				dest:SetDisplayGroup(dest.displayGroup)
			else
				dest:UpdateGlobalGemCountAssignments()
			end
		end
		dest:AddUndoState()
		tab.comparePowerDirty = true
	end
	build.buildFlag = true
	return true
end

function skills.open(tab, entry)
	local rows = skills.differences(tab, entry)
	if #rows == 0 then
		return main:OpenMessagePopup("Match skills", "All editable target skills already match.")
	end
	return review.review(rows, "Match skills", "Apply checked changes to your active skill set. Your other groups stay in place.", function(changes)
		local ok, reason = skills.apply(tab, entry, changes)
		if ok then
			main:ClosePopup()
		else
			main:OpenMessagePopup("Match skills", reason)
		end
	end)
end

return skills
