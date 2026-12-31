-- Review changes to the active config set before matching a comparison build.
local compareConfig = { }

local function displayValue(tab, option, value)
	if option.type == "check" then
		return value and "Yes" or "No"
	elseif value == nil or option.type == "count" and value == 0 then
		if option.type == "list" then
			local default = option.list[option.defaultIndex or 1]
			return "Default (" .. (default.label or tostring(default.val)) .. ")"
		end
		return "Auto"
	end
	return StripEscapes(tab:FormatConfigValue(option, value))
end

local function describeBlock(block)
	if not block then return "(absent)" end
	return (block.enabled == false and "Off" or "On") .. " - " .. (block.title or "Default")
		.. "\n" .. (block.text ~= "" and block.text or "(empty)")
end

local function activeSet(config)
	return config.configSets[config.activeConfigSetId]
end

-- Read all options, regardless of the current search, visibility or scrolling.
-- Keep the raw target value so that accepting Auto removes a manual override.
function compareConfig.differences(tab, entry, include)
	local primary, target = activeSet(tab.primaryBuild.configTab), activeSet(entry.configTab)
	local rows, seen, section = { }, { }, "General"
	for _, option in ipairs(tab.configOptions) do
		local var = option.var
		if option.section then
			section = option.section
		elseif var and var ~= "customMods" and not seen[var] and (not include or include(option, section)) then
			seen[var] = true
			local a, b = primary.input[var], target.input[var]
			local x, y = tab:NormalizeConfigVals(option, a, b)
			if x ~= y then
				local label = StripEscapes(option.label or var):gsub(":$", "")
				if type(option.ifSkill) == "string" then
					label = option.ifSkill .. " - " .. label
				end
				table.insert(rows, {
					var = var, label = label, section = section, value = b,
					current = displayValue(tab, option, a), target = displayValue(tab, option, b),
				})
			end
		end
	end

	if include then return rows end
	local a, b = primary.customModsList, target.customModsList
	for i = 1, math.max(#a, #b) do
		local current, proposed = describeBlock(a[i]), describeBlock(b[i])
		if current ~= proposed then
			table.insert(rows, {
				block = i, label = "Modifier group " .. i, section = "Custom Modifiers",
				value = b[i] and copyTable(b[i]), current = current, target = proposed,
			})
		end
	end
	return rows
end

function compareConfig.apply(tab, rows, title)
	local config = tab.primaryBuild.configTab
	local before = config:CreateUndoState()
	local after = copyTable(before)
	local blocks = after.customModsList
	for _, row in ipairs(rows) do
		if not row.check or row.check.state then
			if row.block then
				blocks[row.block] = row.value
			else
				after.input[row.var] = row.value
			end
		end
	end
	-- Compact after applying by original index so unchecking an earlier group
	-- cannot shift a later change onto the wrong group.
	after.customModsList = { }
	for _, block in pairsSortByKey(blocks) do
		table.insert(after.customModsList, block)
	end

	-- A boss preset can force a damage type. Don't let it silently overwrite
	-- an unchecked setting, or reset a selected type when clearing the preset.
	local preset = data.bossSkills[after.input.presetBossSkills]
	if preset and preset.DamageType and preset.DamageType ~= (after.input.enemyDamageType or "Average") then
		main:OpenMessagePopup(title, "This boss skill requires a different enemy damage type.\nSelect both Boss Skill Preset and Enemy Damage Type, or leave both unchecked.")
		return
	end

	-- Other comparison edits or a config set switch may have left the top
	-- undo entry out of date. Make one Undo restore exactly the reviewed state.
	local last = config.undo[1]
	if not tableDeepEquals(last, before) or not tableDeepEquals(before, last) then
		config:AddUndoState()
	end
	if after.input.presetBossSkills == "None" then
		config.varControls.enemyDamageType.enabled = true
	end
	config:RestoreUndoState(after)
	config:AddUndoState()
	tab.primaryBuild.buildFlag = true
	tab.comparePowerDirty = true
	tab.configNeedsRebuild = true
	return true
end

local function fit(text, width)
	text = text:gsub("[\r\n]+", "  ")
	if DrawStringWidth(14, "VAR", text) <= width then return text end
	local endPos = DrawStringCursorIndex(14, "VAR", text, width - DrawStringWidth(14, "VAR", "..."), 0)
	return text:sub(1, endPos - 1) .. "..."
end

function compareConfig.open(tab, entry, include)
	local rows = compareConfig.differences(tab, entry, include)
	local title = include and "Fair comparison" or "Match config"
	if #rows == 0 then
		return main:OpenMessagePopup(title, include and "The shared combat and enemy settings already match." or "The active config sets already match.")
	end
	local hint = include and "Match shared combat and enemy settings. Your buffs, charges, skills and custom modifiers stay unchanged."
		or "Apply checked target values to your active config set. Uncheck settings you want to keep."
	return compareConfig.review(rows, title, hint, function(changes)
		if compareConfig.apply(tab, changes, title) then main:ClosePopup() end
	end)
end

function compareConfig.review(rows, title, hint, onApply)
	local controls = { }
	local width = math.min(950, main.screenW - 40)
	local rowH, top = 24, 76
	local visible = math.min(#rows, math.max(1, math.floor((main.screenH - top - 100) / rowH)))
	local listH = visible * rowH
	local bottom = top + listH + 12
	local sectionX, currentX, targetX = math.floor(width * .36), math.floor(width * .55), math.floor(width * .76)
	local anchor = { "TOPLEFT", nil, "TOPLEFT" }
	local selected = 0

	controls.hint = new("LabelControl"):LabelControl(anchor, { 14, 24, 0, 14 }, fit(hint, width - 28))
	controls.scrollBar = new("ScrollBarControl"):ScrollBarControl(anchor, { width - 25, top, 16, listH }, rowH * 3, "VERTICAL", true)
	controls.scrollBar:SetContentDimension(#rows * rowH, listH)
	for i, row in ipairs(rows) do
		if row.checked ~= false then selected = selected + 1 end
		local label = fit(row.label, sectionX - 45)
		row.groupText = fit(row.section, currentX - sectionX - 10)
		row.currentText = fit(row.current, targetX - currentX - 10)
		row.targetText = fit(row.target, width - targetX - 35)
		local tooltip
		if label ~= row.label or row.groupText ~= row.section or row.currentText ~= row.current or row.targetText ~= row.target then
			tooltip = row.section .. "  /  " .. row.label .. "\n^8Current  ^7" .. row.current .. "\n^8Target  ^7" .. row.target
		end
		row.check = new("CheckBoxControl"):CheckBoxControl(anchor, { 14, 0, 18 }, label, function(state)
			selected = selected + (state and 1 or -1)
		end, tooltip, row.checked ~= false)
		row.check.labelRight = true
		row.check.labelWidth = width - 60
		controls["change" .. i] = row.check
	end

	local function selectAll(state)
		for _, row in ipairs(rows) do
			row.check.state = state
		end
		selected = state and #rows or 0
	end
	controls.all = new("ButtonControl"):ButtonControl(anchor, { 12, bottom, 88, 22 }, "Select all", function() selectAll(true) end)
	controls.none = new("ButtonControl"):ButtonControl(anchor, { 108, bottom, 100, 22 }, "Select none", function() selectAll(false) end)
	controls.apply = new("ButtonControl"):ButtonControl(anchor, { width - 285, bottom, 175, 22 }, function()
		return "Apply " .. selected .. " of " .. #rows
	end, function() onApply(rows) end)
	controls.apply.enabled = function() return selected > 0 end
	controls.cancel = new("ButtonControl"):ButtonControl(anchor, { width - 102, bottom, 90, 22 }, "Cancel", function() main:ClosePopup() end)

	local popup
	local function drawRows()
		local x, y = popup:GetPos()
		local first = math.floor(controls.scrollBar.offset / rowH) + 1
		SetDrawColor(1, 1, 1)
		DrawString(x + 14, y + 52, "LEFT", 14, "VAR BOLD", "Setting")
		DrawString(x + sectionX, y + 52, "LEFT", 14, "VAR BOLD", "Section")
		DrawString(x + currentX, y + 52, "LEFT", 14, "VAR", colorCodes.POSITIVE .. "Current")
		DrawString(x + targetX, y + 52, "LEFT", 14, "VAR", colorCodes.WARNING .. "Target")
		for i, row in ipairs(rows) do
			local check = row.check
			check.shown = i >= first and i < first + visible
			if check.shown then
				local rowY = top + (i - first) * rowH
				check.y = rowY + 3
				if check:IsMouseOver() then
					SetDrawColor(.24, .24, .24)
				elseif check.state then
					SetDrawColor(.19, .14, .08)
				else
					SetDrawColor(.07, .07, .07)
				end
				DrawImage(nil, x + 10, y + rowY, width - 39, rowH - 1)
				SetDrawColor(1, 1, 1)
				DrawString(x + sectionX, y + rowY + 5, "LEFT", 14, "VAR", "^8" .. row.groupText)
				DrawString(x + currentX, y + rowY + 5, "LEFT", 14, "VAR", row.currentText)
				DrawString(x + targetX, y + rowY + 5, "LEFT", 14, "VAR", (check.state and colorCodes.WARNING or "^8") .. row.targetText)
			end
		end
	end
	popup = main:OpenPopup(width, bottom + 34, title, controls, "apply", nil, "cancel", drawRows)
	return popup
end

return compareConfig
