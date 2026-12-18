-- Path of Building
--
-- Class: Calc Breakdown Control
-- Calculation breakdown control used in the Calcs tab
--
local t_insert = table.insert
local m_max = math.max
local m_min = math.min
local m_ceil = math.ceil
local m_floor = math.floor
local m_sin = math.sin
local m_cos = math.cos
local m_pi = math.pi
local band = AND64  -- bit.band

local tableRowHeight = 16
local tableTextSize = 14
local sourceColours = {
	Base = "^xD6D6D6",
	Config = "^xB5B1A8",
	Item = "^xC8AE9B",
	Skill = "^xC2B3D4",
	Tree = "^xA1C6C8",
}

---@class CalcBreakdownControl: Control, ControlHost
local CalcBreakdownClass = newClass("CalcBreakdownControl", "Control", "ControlHost")

---@param calcsTab CalcsTab
function CalcBreakdownClass:CalcBreakdownControl(calcsTab)
	self:Control()
	self:ControlHost()
	self.calcsTab = calcsTab
	self.shown = false
	self.tooltip = new("Tooltip"):Tooltip()
	self.nodeViewer = new("PassiveTreeView"):PassiveTreeView()
	self.rangeGuide = NewImageHandle()
	self.rangeGuide:Load("Assets/range_guide.png")
	self.uiOverlay = NewImageHandle()
	self.uiOverlay:Load("Assets/game_ui_small.png")
	self.borderThickness = 2
	self.controls.scrollBar = new("ScrollBarControl"):ScrollBarControl({ "RIGHT", self, "RIGHT" }, { -2, 0, 18, 0 }, 80, "VERTICAL", true)
	self.controls.scrollBar.x = function()
		return -self.borderThickness
	end
	self.pinnedColour = { 0.25, 1, 0.25 }
	self.borderColour = { 0.33, 0.66, 0.33 }
	return self
end

function CalcBreakdownClass:IsMouseOver()
	if not self:IsShown() then
		return
	end
	return self:IsMouseInBounds() or self:GetMouseOverControl()
end

function CalcBreakdownClass:GetActor()
	local env = self.calcsTab[self.envName or "calcsEnv"]
	local actor = self.calcsTab.input.showMinion and env.minion or env.player
	if self.forceActor then
		actor = env[self.forceActor]
	end
	return actor, env
end

-- Measure each side of the decimal separately so whole numbers and ranges share the same anchors.
local function measureNumber(column, size, integer, fraction, unit)
	if #fraction > 3 then
		-- Round before measuring since the whole number can gain a digit.
		local value = round(tonumber(integer..fraction), 2)
		local format = integer:sub(1, 1) == "+" and "%+.2f" or "%.2f"
		integer, fraction = string.format(format, value):match("^([+-]?%d+)%.(%d+)$")
	else
		fraction = (fraction:sub(2).."00"):sub(1, 2)
	end
	integer = formatNumSep(integer)
	local separator = main.decimalSeparator ~= "" and main.decimalSeparator or "."
	local text = integer..separator..fraction..(unit or "")
	local width = DrawStringWidth(size, "VAR", integer)
	column.integer = m_max(column.integer, width)
	column.fraction = m_max(column.fraction, DrawStringWidth(size, "VAR", text) - width)
	return text, width
end

-- Write one step per line, e.g. "x 1.25 ^8(multiplier)" or "= 25 to 50".
-- Space operators ("- 3"), attach signs ("-3%"), and end headings with a colon.
-- Use an empty line between groups. The layout supplies all column padding.
local function parseBreakdownLine(line, previous, size, first, last)
	local operator, space, integer, fraction, unit, description = string.match(line, "^%s*([x*/+=%-]?)( *)([+-]?%d+)(%.?%d*)([%%ms]?) *(.*)$")
	if not integer then
		return
	end
	local upper, upperFraction
	if unit == "" and description:match("^to ") then
		upper, upperFraction, description = description:match("^to +([+-]?%d+)(%.?%d*) *(.*)$")
		if not upper then
			return
		end
	end
	-- Older breakdowns also write adjustments as signed amounts after a subtotal.
	local adjustment = previous and previous.operator == "=" and unit == "" and not upper
	if (operator == "-" or operator == "+") and space == "" and not adjustment then
		if integer:match("^[+-]") then
			return
		end
		integer, operator = operator..integer, ""
	end
	if unit == "" and (description == "m" or description:match("^m +%^8")) then
		unit, description = " m", description:gsub("^m *", "")
	end
	if description ~= "" and not description:match("^%^[%dx]") and not description:match("^%(") then
		-- Some steps use plain labels such as "per second" or "incoming damage".
		if not description:match("^%a%a+ ") or description:match("^to ") then
			return
		end
	end
	local row = { }
	row.value, row.integerWidth = measureNumber(first, size, integer, fraction, unit)
	if upper then
		row.to = "to"
		row.upper, row.upperIntegerWidth = measureNumber(last, size, upper, upperFraction)
	end
	if operator ~= "" then
		row.operator = operator
	end
	if description ~= "" then
		row.description = formatNumSep(description)
	end
	return row
end

-- Search a row as it reads on screen, even when its parts are drawn in separate columns.
-- The search control collects the plain text. Only the visible Calcs control adds colour.
local function searchLine(self, ...)
	if not self.searchText and not self.layoutSearch then
		return ...
	end
	local count = select("#", ...)
	local line = ...
	if count > 1 then
		local parts = { }
		for i = 1, count do
			parts[#parts + 1] = select(i, ...)
		end
		line = table.concat(parts, " ")
	end
	local plain = StripEscapes(line):lower()
	if self.searchText then
		t_insert(self.searchText, plain)
		return ...
	end
	local first, last = plain:find(self.layoutSearch, 1, true)
	if not first then
		return ...
	end
	-- Track positions in the visible text. Inline colours still apply after a match ends.
	local pos = 1
	local function highlight(text)
		local out, colour, i = { }, "^7", 1
		if pos > first then
			t_insert(out, colorCodes.WARNING) -- Match continues from the preceding column
		end
		while i <= #text and first do
			local char = text:sub(i, i)
			local code = char == "^" and (text:match("^%^%d", i) or text:match("^%^x%x%x%x%x%x%x", i))
			if code then
				colour = code
				if pos <= first then
					t_insert(out, code)
				end
				i = i + #code
			else
				if pos == first then
					t_insert(out, colorCodes.WARNING)
				end
				t_insert(out, char)
				if pos == last then
					t_insert(out, colour)
					first, last = plain:find(self.layoutSearch, last + 1, true)
				end
				pos = pos + 1
				i = i + 1
			end
		end
		return table.concat(out)..text:sub(i)
	end
	local fields = { ... }
	for index = 1, count do
		if fields[index] and first then
			fields[index] = highlight(fields[index])
			-- Adjacent columns are separated by one space in the searchable line.
			if pos == last then
				first, last = plain:find(self.layoutSearch, last + 1, true)
			end
			pos = pos + 1
		end
	end
	return unpack(fields, 1, count)
end

-- Align simple arithmetic without changing the breakdown strings shared with other views.
local function layoutTextSection(self, section)
	local size = section.textSize
	local first = { integer = 0, fraction = 0 }
	local last = { integer = 0, fraction = 0 }
	local operatorWidth, descriptionWidth, width, height = 0, 0, 0, 0
	local gap = false
	section.rows = { }
	local function addLine(line)
		if string.match(line, "^%s*$") then
			gap = true
			return
		end
		local previous = section.rows[#section.rows]
		local heading = string.match(line, ":%s*$")
		-- A heading after arithmetic starts a new group. Keep consecutive headings together.
		if previous and (gap or previous.value and heading) then
			height = height + size
			previous = nil
		end
		gap = false
		local row = parseBreakdownLine(line, previous, size, first, last)
		if not row then
			row = { text = (heading and colorCodes.CUSTOM or "")..formatNumSep(line) }
			width = m_max(width, DrawStringWidth(size, "VAR", row.text))
		end
		if row.operator then
			operatorWidth = m_max(operatorWidth, DrawStringWidth(size, "VAR", row.operator))
		end
		if row.operator == "=" and previous then
			row.separator = true
			height = height + 4
		end
		if row.description then
			descriptionWidth = m_max(descriptionWidth, DrawStringWidth(size, "VAR", row.description))
		end
		row.offset = height
		t_insert(section.rows, row)
		height = height + size
	end
	for _, line in ipairs(section.lines) do
		if string.match(line, "^\n") then
			gap = true
			line = line:gsub("^\n+", "")
		end
		-- Only split a standalone sum. A product inside a sum must keep its grouping.
		local left, right = string.match(line, "^([+-]?%d+%.?%d*) (%+ [+-]?%d+%.?%d*)$")
		if left then
			addLine(left)
		end
		addLine(right or line)
	end
	-- Finish parsing first, since a signed step can depend on the previous operator.
	if self.searchText or self.layoutSearch then
		for _, row in ipairs(section.rows) do
			if row.text then
				row.text = searchLine(self, row.text)
			else
				row.operator, row.value, row.to, row.upper, row.description = searchLine(self, row.operator, row.value, row.to, row.upper, row.description)
			end
		end
	end
	section.operatorX = operatorWidth / 2
	section.decimalX = (operatorWidth > 0 and operatorWidth + 6 or 0) + first.integer
	section.valueWidth = section.decimalX + first.fraction
	if last.integer > 0 then
		section.toX = section.valueWidth + 4
		section.upperDecimalX = section.toX + DrawStringWidth(size, "VAR", "to") + 4 + last.integer
		section.valueWidth = section.upperDecimalX + last.fraction
	end
	section.descriptionX = section.valueWidth + 8
	section.width = m_max(width, section.valueWidth, descriptionWidth > 0 and section.descriptionX + descriptionWidth or 0) + 8
	section.height = height
end

---@param displayData any
---@param pinned any
---@param forceActor "player"|"minion"|nil
function CalcBreakdownClass:SetBreakdownData(displayData, pinned, forceActor)
	self.pinned = pinned
	if displayData == self.sourceData then
		return
	end
	self.sourceData = displayData
	self.forceActor = forceActor
	self.shown = false
	if not displayData then
		return
	end

	-- Build list of sections
	local actor, env = self:GetActor()
	self.sectionList = wipeTable(self.sectionList)
	for _, sectionData in ipairs(displayData) do
		if self.calcsTab:CheckFlag(sectionData, actor, env.player) then
			if sectionData.breakdown then
				self:AddBreakdownSection(sectionData)
			elseif sectionData.modName then
				self:AddModSection(sectionData)
			end
		end
	end
	if #self.sectionList == 0 then
		if self.clearDisplayFunc then
			self.clearDisplayFunc()
		else
			self.calcsTab:ClearDisplayStat()
		end
		return
	end

	self.shown = true
	self:LayoutSections()
end

local function getLayoutSearch(self)
	local source = self.sourceData.calcSection
	if not (source and source.isOverlay) then
		return self.searchStr
	end
end

function CalcBreakdownClass:LayoutSections()
	self.layoutSearch = getLayoutSearch(self)
	self.showThousandsSeparators = main.showThousandsSeparators
	self.thousandsSeparator = main.thousandsSeparator
	self.decimalSeparator = main.decimalSeparator
	self.contentWidth = 0
	local offset = self.sectionList[1].type == "TEXT" and 4 or 2
	for i, section in ipairs(self.sectionList) do
		if i > 1 then
			offset = offset + 16 -- One empty text row between sections
		end
		if section.type == "TEXT" then
			layoutTextSection(self, section)
		elseif section.type == "TABLE" then
			-- This also calculates the width of each column in the table
			section.width = 4
			section.rowHeights = { }
			for _, col in pairs(section.colList) do
				col.width = nil
				col.cells = { }
				local isSource = col.key == "source" and col.label == "Source"
				for i, row in ipairs(section.rowList) do
					if row[col.key] then
						local value = tostring(row[col.key])
						local numeric = not value:find("%a") or value:find(" to ") or value:find("%b()")
						if numeric then
							value = formatNumSep(value)
						end
						if isSource then
							value = (sourceColours[value] or "^xB9B9B9")..value
						end
						local cell
						if col.wrap and #value > col.wrap then
							-- Search the lines together so a phrase can span a wrap.
							cell = { searchLine(self, unpack(wrapCalcText(value, col.wrap))) }
							section.rowHeights[i] = #cell * tableRowHeight
						else
							cell = { searchLine(self, value) }
						end
						cell.right = numeric and col.right
						col.cells[i] = cell
						for _, line in ipairs(cell) do
							col.width = m_max(col.width or 0, DrawStringWidth(tableTextSize, "VAR", line) + 6)
						end
					end
				end
				if col.width then
					col.width = m_max(col.width, DrawStringWidth(16, "VAR", col.label) + 6)
					col.title = searchLine(self, col.label)
					section.width = section.width + col.width
				end
			end
			section.height = 20
			for i = 1, #section.rowList do
				section.height = section.height + (section.rowHeights[i] or tableRowHeight)
			end
			if section.label then
				section.title = searchLine(self, colorCodes.CUSTOM..section.label..":")
				self.contentWidth = m_max(self.contentWidth, 6 + DrawStringWidth(16, "VAR", section.label..":"))
				section.height = section.height + 16
			end
			if section.footer then
				section.footerText = searchLine(self, section.footer)
				self.contentWidth = m_max(self.contentWidth, 6 + DrawStringWidth(12, "VAR", section.footer))
				local _, lines = string.gsub(section.footer, "\n", "\n") -- counts newlines in the string
				section.height = section.height + 12 * (lines + 1)
			end
		end
		self.contentWidth = m_max(self.contentWidth, section.width)
		section.offset = offset
		offset = offset + section.height
	end
	self.contentHeight = offset + (self.sectionList[#self.sectionList].type == "TEXT" and 4 or 2)
end

-- Add sections based on the breakdown data generated by the Calcs module
function CalcBreakdownClass:AddBreakdownSection(sectionData)
	local actor = self:GetActor()
	local breakdown
	local ns, name = sectionData.breakdown:match("^(%a+)%.(%a+)$")
	if ns then
		breakdown = actor.breakdown[ns] and actor.breakdown[ns][name]
	else
		breakdown = actor.breakdown[sectionData.breakdown]
	end
	if not breakdown then
		return
	end

	if #breakdown > 0 then
		-- Text lines
		t_insert(self.sectionList, {
			type = "TEXT",
			lines = breakdown,
			textSize = 16
		})
	end

	if breakdown.radius then
		-- Radius visualiser
		t_insert(self.sectionList, {
			type = "RADIUS",
			radius = breakdown.radius,
			width = 8 + 1920/4,
			height = 4 + 1080/4,
		})
	end

	if breakdown.rowList and #breakdown.rowList > 0 then
		-- sort by the first column (the value)
		local rowList = copyTable(breakdown.rowList, true)
		local colKey = breakdown.colList[1].key
		-- avoid sorting ailment breakdowns
		if breakdown.source then
			table.sort(rowList, function(a, b)
				if a.reqNum then
					return a.reqNum > b.reqNum
				end
				return a[colKey] > b[colKey]
			end)
		end
		-- Generic table
		local section = {
			type = "TABLE",
			label = breakdown.label,
			footer = breakdown.footer,
			rowList = rowList,
			colList = copyTable(breakdown.colList),
		}
		t_insert(self.sectionList, section)
	end

	if breakdown.reservations and #breakdown.reservations > 0 then
		-- Reservations table, used for life/mana reservation breakdowns
		local section = {
			type = "TABLE",
			rowList = breakdown.reservations,
			colList = {
				{ label = "Skill", key = "skillName" },
				{ label = "Base", key = "base" },
				{ label = "MCM", key = "mult" },
				{ label = "More/less", key = "more" },
				{ label = "Inc/red", key = "inc" },
				{ label = "Efficiency", key = "efficiency" },
				{ label = "Efficiency More/less", key = "efficiencyMore" },
				{ label = "Count", key = "count" },
				{ label = "Reservation", key = "total" },
			}
		}
		t_insert(self.sectionList, section)
	end

	if breakdown.damageTypes and #breakdown.damageTypes > 0 then
		local section = {
			type = "TABLE",
			rowList = breakdown.damageTypes,
			colList = {
				{ label = "From", key = "source", right = true },
				{ label = "Base", key = "base" },
				{ label = "Inc/red", key = "inc" },
				{ label = "More/less", key = "more" },
				{ label = "Converted Damage", key = "convSrc" },
				{ label = "Total", key = "total" },
				{ label = "Conversion", key = "convDst" },
			}
		}
		t_insert(self.sectionList, section)
	end

	if breakdown.slots and #breakdown.slots > 0 then
		-- Slots table, used for armour/evasion/ES total breakdowns
		local colList
		if (sectionData.gearOnly) then
			-- Only show basic table for gear and base ES/Armour/Evasion value
			colList = {
				{ label = "Value", key = "base", right = true },
				{ label = "Source", key = "source" },
				{ label = "Name", key = "sourceLabel" },
			}
		else
			colList = {
				{ label = "Base", key = "base", right = true },
				{ label = "Inc/red", key = "inc" },
				{ label = "More/less", key = "more" },
				{ label = "Total", key = "total", right = true },
				{ label = "Source", key = "source" },
				{ label = "Name", key = "sourceLabel" },
			}
		end

		-- Deep Search builds a second table. Keep its sort order and tooltips local to that view.
		local rowList = { }
		for _, row in ipairs(breakdown.slots) do
			if not sectionData.gearOnly or (row.item and row.item.armourData) then
				t_insert(rowList, copyTable(row, true))
			end
		end
		table.sort(rowList, function(a, b)
			return a['base'] > b['base']
		end)

		local section = {
			type = "TABLE",
			rowList = rowList,
			colList = colList,
		}
		t_insert(self.sectionList, section)
		for _, row in pairs(section.rowList) do
			if row.item then
				row.sourceLabel = colorCodes[row.item.rarity]..row.item.name
				row.sourceLabelTooltip = function(tooltip)
					self.calcsTab.build.itemsTab:AddItemTooltip(tooltip, row.item, row.source)
				end
			else
				row.sourceLabel = row.sourceName
			end
		end
	end

	if breakdown.modList and #breakdown.modList > 0 then
		-- Provided mod list
		self:AddModSection(sectionData, breakdown.modList)
	end
end

local function compareModRows(a, b)
	if a.sortSource ~= b.sortSource then
		return a.sortSource < b.sortSource
	end

	local aNumeric, bNumeric = type(a.value) == "number", type(b.value) == "number"
	if aNumeric ~= bNumeric then
		return aNumeric
	elseif aNumeric and a.value ~= b.value then
		return a.value > b.value
	elseif not aNumeric and a.displayValue ~= b.displayValue then
		return tostring(a.displayValue) < tostring(b.displayValue)
	elseif a.sortSourceName ~= b.sortSourceName then
		return a.sortSourceName < b.sortSourceName
	elseif a.sortFlags ~= b.sortFlags then
		return a.sortFlags < b.sortFlags
	elseif a.sortNotes ~= b.sortNotes then
		return a.sortNotes < b.sortNotes
	elseif a.mod.name ~= b.mod.name then
		return a.mod.name < b.mod.name
	end
	return a.mod.type < b.mod.type
end

-- Add a table section showing a list of modifiers
function CalcBreakdownClass:AddModSection(sectionData, modList)
	local actor = self:GetActor()
	local build = self.calcsTab.build

	-- Build list of modifiers to display
	local cfg = (sectionData.cfg and actor.mainSkill[sectionData.cfg.."Cfg"] and copyTable(actor.mainSkill[sectionData.cfg.."Cfg"], true)) or { }
	cfg.source = sectionData.modSource
	cfg.ignoreSourceInCheckConditions = true
	cfg.actor = sectionData.actor
	local rowList
	local modStore = (sectionData.enemy and actor.enemy.modDB) or (sectionData.cfg and actor.mainSkill.skillModList) or actor.modDB
	if modList then
		rowList = copyTable(modList)
	else
		if type(sectionData.modName) == "table" then
			rowList = {}
			for _, mod in ipairs(sectionData.modName) do
				local mods = modStore:Tabulate(sectionData.modType, cfg, mod)
				for _, mod in ipairs(mods) do
					table.insert(rowList, mod)
				end
			end
		else
			rowList = modStore:Tabulate(sectionData.modType, cfg, sectionData.modName)
		end
	end
	if #rowList == 0 then
		return
	end

	-- Create section data
	local section = {
		type = "TABLE",
		label = sectionData.label,
		rowList = rowList,
		colList = {
			{ label = "Value", key = "displayValue" },
			{ label = "Stat", key = "name" },
			{ label = "Skill types", key = "flags" },
			{ label = "Notes", key = "tags", wrap = 80 },
			{ label = "Source", key = "source" },
			{ label = "Source Name", key = "sourceName" },
		},
	}
	t_insert(self.sectionList, section)

	local modActor = sectionData.enemy and actor.enemy or actor
	local breakdown = sectionData.breakdown or (self.sourceData and self.sourceData[1] and self.sourceData[1].breakdown)
	local sourceTotals = { }
	if not modList and not sectionData.modSource then
		-- Build list of totals from each modifier source
		local types = { }
		local typeList = { }
		for i, row in ipairs(rowList) do
			-- Find all the modifier types and source types that are present in the modifier list
			if not types[row.mod.type] then
				types[row.mod.type] = true
				t_insert(typeList, row.mod.type)
			end
			local sourceType = modLib.getSourceType(row.mod, modActor, breakdown or row.mod.name)
			if not sourceTotals[sourceType] then
				sourceTotals[sourceType] = { }
			end
		end
		table.sort(typeList)
		for sourceType, lines in pairs(sourceTotals) do
			cfg.source = sourceType
			for _, modType in ipairs(typeList) do
				if type(sectionData.modName) == "table" then
					-- Multiple stats, show each separately
					for _, modName in ipairs(sectionData.modName) do
						local total = modStore:Combine(modType, cfg, modName)
						if modType == "MORE" then
							total = round((total - 1) * 100)
						end
						if total and total ~= 0 then
							t_insert(lines, self:FormatModValue(total, modType) .. " " .. modName:gsub("(%l)(%u)","%1 %2"))
						end
					end
				else
					local total = modStore:Combine(modType, cfg, sectionData.modName)
					if modType == "MORE" then
						total = round((total - 1) * 100)
					end
					if total and total ~= 0 then
						t_insert(lines, self:FormatModValue(total, modType))
					end
				end
			end
		end
	end

	-- Process modifier data
	for _, row in ipairs(rowList) do
		if not sectionData.modType then
			-- No modifier type specified, so format the value to convey type
			row.displayValue = self:FormatModValue(row.value, row.mod.type)
		else
			section.colList[1].right = true
			row.displayValue = formatRound(row.value, 2)
		end
		if modList or type(sectionData.modName) == "table" then
			-- Multiple stat names specified, add this modifier's stat to the table
			row.name = self:FormatModName(row.mod.name)
		end
		local sourceType = modLib.getSourceType(row.mod, modActor, breakdown or row.mod.name)
		row.source = sourceType
		if not modList and not sectionData.modSource then
			-- No modifier source specified, add the source type to the table
			row.sourceTooltip = function(tooltip)
				tooltip:AddLine(16, "Total from "..sourceType..":")
				for _, line in ipairs(sourceTotals[sourceType]) do
					tooltip:AddLine(14, line)
				end
			end
		end
		if sourceType == "Item" then
			-- Modifier is from an item, add item name and tooltip
			local itemId = row.mod.source:match("Item:(%d+):.+")
			local item = build.itemsTab.items[tonumber(itemId)]
			if item then
				row.sourceName = colorCodes[item.rarity]..item.name
				row.sourceNameTooltip = function(tooltip)
					local args = row.mod.sourceSlot
					if row.mod.sourceSlot == "Jewel" and row.mod.sourceSlotNum ~= nil and build.spec.nodes[row.mod.sourceSlotNum] and build.spec.nodes[row.mod.sourceSlotNum].containJewelSocket then
						args = build.itemsTab.sockets[row.mod.sourceSlotNum]
					end
					build.itemsTab:AddItemTooltip(tooltip, item, args)
				end
			end
		elseif sourceType == "Tree" then
			-- Modifier is from a passive node, add node name, and add node ID (used to show node location)
			local nodeId = row.mod.source:match("Tree:(%d+)")
			if nodeId then
				local nodeIdNumber = tonumber(nodeId)
				local node = build.spec.nodes[nodeIdNumber] or build.spec.switchableNodes[nodeIdNumber] or build.spec.tree.nodes[nodeIdNumber]
				row.sourceName = node.dn
				row.sourceNameNode = node
			end
		elseif sourceType == "Many Sources" then
			row.sourceName = row.mod.source:match("Many Sources:(.+)")
		elseif sourceType == "Skill" then
			-- Extract skill name
			row.sourceName = build.data.skills[row.mod.source:match("Skill:(.+)")].name
		elseif sourceType == "Pantheon" then
			row.sourceName = row.mod.source:match("Pantheon:(.+)")
		elseif sourceType == "Spectre" then
			row.sourceName = row.mod.source:match("Spectre:(.+)")
		elseif sourceType == "Quest" then
			row.sourceName = row.mod.source:match("Quest:(.+)")
		elseif sourceType == "Custom" then
			row.sourceName = row.mod.source:match("Custom:(.+)")
		elseif sourceType == "Rune" then
			row.sourceName = row.mod.source:match("Rune:(.+)")
		end

		if row.mod.flags ~= 0 or row.mod.keywordFlags ~= 0 then
			-- Combine, sort and format modifier flags
			local flagNames = { }
			for flags, src in pairs({[row.mod.flags] = ModFlag, [row.mod.keywordFlags] = KeywordFlag}) do
				for name, val in pairs(src) do
					if band(flags, val) == val then
						t_insert(flagNames, name)
					end
				end
			end
			table.sort(flagNames)
			row.flags = table.concat(flagNames, ", ")
		end
		row.tags = nil
		if row.mod[1] then
			-- Format modifier tags
			local baseVal = type(row.mod.value) == "number" and (self:FormatModBase(row.mod, row.mod.value) .. " ")
			for _, tag in ipairs(row.mod) do
				local desc
				if tag.type == "Condition" or tag.type == "ActorCondition" then
					local cond = (tag.var or tag.varList) and ": "..(tag.neg and "Not " or "")..self:FormatVarNameOrList(tag.var, tag.varList) or ""
					desc = (tag.actor and (tag.actor:sub(1,1):upper()..tag.actor:sub(2).." ") or "").."Condition"..cond
				elseif tag.type == "Multiplier" then
					local base = tag.base and (self:FormatModBase(row.mod, tag.base).." + "..math.abs(row.mod.value).." ") or baseVal
					desc = base.."per "..(tag.div and (tag.div.." ") or "")..self:FormatVarNameOrList(tag.var, tag.varList)
					baseVal = ""
				elseif tag.type == "PerStat" then
					local base = tag.base and (self:FormatModBase(row.mod, tag.base).." + "..math.abs(row.mod.value).." ") or baseVal
					desc = base.."per "..(tag.div or 1).." "..(tag.actor and (tag.actor.." ") or "")..self:FormatVarNameOrList(tag.stat, tag.statList)
					baseVal = ""
				elseif tag.type == "PercentStat" then
					local finalPercent = (row.mod.value * ((tag.percent or 1) / 100)) * 100
					local base = tag.base and (self:FormatModBase(row.mod, tag.base).." + "..math.abs(finalPercent).." ") or self:FormatModBase(row.mod, finalPercent)
					desc = base.."% of "..(tag.actor and (tag.actor.." ") or "")..self:FormatVarNameOrList(tag.percentVar or tag.stat, tag.statList)
					baseVal = ""
				elseif tag.type == "MultiplierThreshold" or tag.type == "StatThreshold" then
					desc = "If "..self:FormatVarNameOrList(tag.var or tag.stat, tag.varList or tag.statList)..(tag.upper and " <= " or " >= ")..(tag.thresholdPercent and tag.thresholdPercent.."% " or "")..(tag.threshold or self:FormatModName(tag.thresholdVar or tag.thresholdStat))
				elseif tag.type == "SkillName" then
					desc = "Skill: "..(tag.skillNameList and table.concat(tag.skillNameList, " / ") or tag.skillName)
				elseif tag.type == "SkillId" then
					desc = "Skill: "..build.data.skills[tag.skillId].name
				elseif tag.type == "SkillType" then
					if tag.skillTypeList then
						local typeNames = { }
						for _, skillType in ipairs(tag.skillTypeList) do
							local formattedSkillType = self:FormatModName(SkillTypeName[skillType] or tostring(skillType))
							t_insert(typeNames, formattedSkillType)
						end
						desc = "Skill type: "..(tag.neg and "Not " or "")..table.concat(typeNames, " / ")
					else
						desc = "Skill type: "..(tag.neg and "Not " or "")..self:FormatModName(SkillTypeName[tag.skillType])
					end
				elseif tag.type == "GemTag" then
					desc = "Gem tag: "..(tag.neg and "Not " or "")..self:FormatVarNameOrList(tag.gemTag, tag.gemTagList)
				elseif tag.type == "BaseFlag" then
					desc = "Base flag: "..(tag.neg and "Not " or "")..self:FormatModName(tostring(tag.baseFlag))
				elseif tag.type == "SlotNumber" then
					desc = "When in slot #"..tag.num
				elseif tag.type == "GlobalEffect" then
					desc = self:FormatModName(tag.effectType)
				elseif tag.type == "Limit" then
					if tag.neg then
						desc = "Limited to "..(tag.limitVar and "-"..self:FormatModName(tag.limitVar) or self:FormatModBase(row.mod, -tag.limit))
					else
						desc = "Limited to "..(tag.limitVar and self:FormatModName(tag.limitVar) or self:FormatModBase(row.mod, tag.limit))
					end
				elseif tag.type == "MonsterTag" then
					desc = "Monster Tag: "..(tag.monsterTagList and table.concat(tag.monsterTagList, "/") or tag.monsterTag)
				else
					desc = self:FormatModName(tag.type)
				end
				if desc then
					row.tags = (row.tags and row.tags .. ", " or "") .. desc
				end
			end
		end

		-- Pin the Base source first and ignore item rarity colours when sorting by name.
		row.sortSource = sourceType == "Base" and "" or sourceType:lower()
		row.sortSourceName = row.sourceName and StripEscapes(row.sourceName):lower() or ""
		row.sortFlags = (row.flags or ""):lower()
		row.sortNotes = (row.tags or ""):lower()
	end
	table.sort(rowList, compareModRows)
end

function CalcBreakdownClass:FormatModName(modName)
	return modName:gsub("([%l%d]:?)(%u)","%1 %2"):gsub("(%l)(%d)","%1 %2")
end

function CalcBreakdownClass:FormatVarNameOrList(var, varList)
	return var and self:FormatModName(var) or self:FormatModName(table.concat(varList, " / "))
end

function CalcBreakdownClass:FormatModBase(mod, base)
	return mod.type == "BASE" and string.format("%+g", math.abs(base)) or math.abs(base).."%"
end

function CalcBreakdownClass:FormatModValue(value, modType)
	if modType == "BASE" then
		return string.format("%+g base", value)
	elseif modType == "INC" then
		if value >= 0 then
			return value.."% increased"
		else
			return -value.."% reduced"
		end
	elseif modType == "MORE" then
		if value >= 0 then
			return value.."% more"
		else
			return -value.."% less"
		end
	elseif modType == "OVERRIDE" then
		return "Override: "..value
	elseif modType == "FLAG" then
		return value and "True" or "False"
	elseif modType == "LIST" then
		if value.mod then
			return "Modifier: "..self:FormatModName(value.mod.name)
		else
			return "?"
		end
	else
		return value
	end
end

local function drawBreakdownText(x, y, section)
	for _, row in ipairs(section.rows) do
		local rowY = y + row.offset
		if row.separator then
			SetDrawColor(0.5, 0.5, 0.5)
			DrawImage(nil, x, rowY - 2, section.valueWidth, 1)
		end
		SetDrawColor(1, 1, 1)
		if row.text then
			DrawString(x, rowY, "LEFT", section.textSize, "VAR", row.text)
		else
			if row.operator then
				DrawString(x + section.operatorX, rowY, "CENTER_X", section.textSize, "VAR", row.operator)
			end
			DrawString(x + section.decimalX - row.integerWidth, rowY, "LEFT", section.textSize, "VAR", row.value)
			if row.upper then
				DrawString(x + section.toX, rowY, "LEFT", section.textSize, "VAR", row.to)
				DrawString(x + section.upperDecimalX - row.upperIntegerWidth, rowY, "LEFT", section.textSize, "VAR", row.upper)
			end
			if row.description then
				DrawString(x + section.descriptionX, rowY, "LEFT", section.textSize, "VAR", row.description)
			end
		end
	end
end

function CalcBreakdownClass:DrawBreakdownTable(viewPort, x, y, section)
	local cursorX, cursorY = GetCursorPos()
	if section.label then
		-- Draw table label if able
		DrawString(x + 2, y, "LEFT", 16, "VAR", section.title)
		y = y + 16
	end
	local colX = x + 4
	for index, col in ipairs(section.colList) do
		if col.width then
			-- Column is present, draw the separator and label
			col.x = colX
			if index > 1 then
				-- Skip the separator for the first column
				SetDrawColor(0.5, 0.5, 0.5)
				DrawImage(nil, colX - 2, y, 1, section.height - (section.label and 16 or 0) - (section.footer and 12 or 0))
			end
			SetDrawColor(1, 1, 1)
			DrawString(colX, y + 2, "LEFT", 16, "VAR", col.title)
			colX = colX + col.width
		end
	end
	local rowY = y + 20
	for i, row in ipairs(section.rowList) do
		local rowHeight = section.rowHeights[i] or tableRowHeight
		-- Draw row separator
		SetDrawColor(0.5, 0.5, 0.5)
		DrawImage(nil, x + 2, rowY - 1, section.width - 4, 1)
		for _, col in ipairs(section.colList) do
			local cell = col.cells[i]
			if cell then
				-- This row has an entry for this column, draw it
				for lineIndex, line in ipairs(cell) do
					local lineY = rowY + (lineIndex - 1) * tableRowHeight + 1
					DrawString(cell.right and col.x + col.width - 4 or col.x, lineY, cell.right and "RIGHT_X" or "LEFT", tableTextSize, "VAR", "^7"..line)
				end
				local ttFunc = row[col.key.."Tooltip"]
				local ttNode = row[col.key.."Node"]
				if (ttFunc or ttNode) and cursorY >= viewPort.y + 2 and cursorY < viewPort.y + viewPort.height - 2 and cursorX >= col.x and cursorY >= rowY and cursorX < col.x + col.width and cursorY < rowY + rowHeight then
					-- Mouse is over the cell, draw highlighting lines and show the tooltip/node location
					SetDrawLayer(nil, 15)
					SetDrawColor(0, 1, 0)
					DrawImage(nil, col.x - 2, rowY - 1, col.width, 1)
					DrawImage(nil, col.x - 2, rowY + rowHeight - 1, col.width, 1)
					if ttFunc then
						self.tooltip:Clear()
						ttFunc(self.tooltip)
						self.tooltip:Draw(col.x, rowY, col.width, rowHeight, viewPort)
					elseif ttNode and ttNode.x and ttNode.y then -- The source "node" from cluster jewels don't know their location because it's the abstract node in tree.lua rather than the generated node from the cluster jewel.
						local viewerX = col.x + col.width + 5
						if viewPort.x + viewPort.width < viewerX + 304 then
							viewerX = col.x - 309
						end
						local viewerY = m_min(rowY, viewPort.y + viewPort.height - 304)
						SetDrawColor(1, 1, 1)
						DrawImage(nil, viewerX, viewerY, 304, 304)
						local viewer = self.nodeViewer
						viewer.zoom = 20
						local scale = self.calcsTab.build.spec.tree.size / 6000
						viewer.zoomX = -ttNode.x / scale
						viewer.zoomY = -ttNode.y / scale
						SetViewport(viewerX + 2, viewerY + 2, 300, 300)
						viewer:Draw(self.calcsTab.build, { x = 0, y = 0, width = 300, height = 300 }, { })
						SetDrawLayer(nil, 30)
						SetDrawColor(1, 0, 0)
						DrawImage(viewer.highlightRing, 135, 135, 30, 30)
						SetViewport()
					end
					SetDrawLayer(nil, 10)
				end
			end
		end
		rowY = rowY + rowHeight
	end
	if section.footer then
		-- Draw table footer if able
		DrawString(x + 2, rowY, "LEFT", 12, "VAR", "^7"..section.footerText)
	end
end

function CalcBreakdownClass:DrawRadiusVisual(x, y, width, height, radius)
	SetDrawColor(0.75, 0.75, 0.75)
	DrawImage(self.rangeGuide, x, y, width, height)
	--SetDrawColor(0, 0, 0)
	--DrawImage(nil, x, y, width, height)
	--[[SetDrawColor(0.5, 0.5, 0.75)
	for r = 10, 130, 20 do
		main:RenderRing(x, y, width, height, 0, 0, r, 3)
	end
	SetDrawColor(1, 1, 1)
	for r = 20, 120, 20 do
		main:RenderRing(x, y, width, height, 0, 0, r, 3)
	end
	main:RenderCircle(x, y, width, height, 0, 0, 2)]]
	SetDrawColor(0.5, 1, 0.5, 0.33)
	main:RenderCircle(x, y, width, height, 0, 0, radius)
	--[[SetDrawColor(1, 0.5, 0.5, 0.33)
	if not self.foo1 then
		self.foo1, self.foo2 = 0, 0
	end
	if IsKeyDown("LEFT") then
		self.foo1 = self.foo1 - 0.3
	elseif IsKeyDown("RIGHT") then
		self.foo1 = self.foo1 + 0.3
	end
	if IsKeyDown("UP") then
		self.foo2 = self.foo2 + 0.3
	elseif IsKeyDown("DOWN") then
		self.foo2 = self.foo2 - 0.3
	end
	main:RenderCircle(x, y, width, height, self.foo1, self.foo2, 30)]]
	SetDrawColor(1, 1, 1)
	DrawImage(self.uiOverlay, x, y, width, height)
end

function CalcBreakdownClass:Draw(viewPort)
	-- A pinned breakdown can stay open while the query or number formatting changes.
	if self.layoutSearch ~= getLayoutSearch(self) or self.showThousandsSeparators ~= main.showThousandsSeparators or self.thousandsSeparator ~= main.thousandsSeparator or self.decimalSeparator ~= main.decimalSeparator then
		self:LayoutSections()
	end
	local sourceData = self.sourceData
	local scrollBar = self.controls.scrollBar
	local width = self.contentWidth
	local height = self.contentHeight
	local borderThickness = self.borderThickness
	if self.contentHeight > viewPort.height then
		-- Content won't fit the screen height, so set the scrollbar
		width = self.contentWidth + scrollBar.width
		height = viewPort.height
		scrollBar.height = height - borderThickness * 2
		scrollBar:SetContentDimension(self.contentHeight - borderThickness * 2, viewPort.height - borderThickness * 2)
	else
		scrollBar:SetContentDimension(0, 0)
	end
	self.width = width
	self.height = height
	-- Calculate position based on the source cell
	local x = sourceData.x + sourceData.width + 5
	local y = m_min(sourceData.y, viewPort.y + viewPort.height - height)
	if x + width > viewPort.x + viewPort.width then
		x = m_max(viewPort.x, sourceData.x - 5 - width)
	end
	self.x = x
	self.y = y
	-- Draw background
	SetDrawLayer(nil, 10)
	SetDrawColor(0, 0, 0, 0.95)
	DrawImage(nil, x + borderThickness, y + borderThickness, width - borderThickness * 2, height - borderThickness * 2)
	-- Draw border (this is put in sub layer 11 so it draws over the contents, in case they don't fit the screen)
	SetDrawLayer(nil, 11)
	if self.pinned then
		SetDrawColor(unpack(self.pinnedColour))
	else
		SetDrawColor(unpack(self.borderColour))
	end
	DrawImage(nil, x, y, width, borderThickness)
	DrawImage(nil, x, y + height - borderThickness, width, borderThickness)
	DrawImage(nil, x, y, borderThickness, height)
	DrawImage(nil, x + width - borderThickness, y, borderThickness, height)
	SetDrawLayer(nil, 10)
	self:DrawControls(viewPort)
	-- Draw the sections
	y = y - scrollBar.offset
	for i, section in ipairs(self.sectionList) do
		local sectionY = y + section.offset
		if section.type == "TEXT" then
			drawBreakdownText(x + 4, sectionY, section)
		elseif section.type == "TABLE" then
			self:DrawBreakdownTable(viewPort, x, sectionY, section)
		elseif section.type == "RADIUS" then
			SetDrawColor(1, 1, 1)
			DrawImage(nil, x + 2, sectionY, section.width - 4, section.height)
			self:DrawRadiusVisual(x + 4, sectionY + 2, section.width - 8, section.height - 4, section.radius)
		end
	end
	SetDrawLayer(nil, 0)
end

function CalcBreakdownClass:OnKeyDown(key, doubleClick)
	if not self:IsShown() or not self:IsEnabled() then
		return
	end
	local mOverControl = self:GetMouseOverControl()
	if mOverControl and mOverControl.OnKeyDown then
		return mOverControl:OnKeyDown(key)
	end
	local mOver = self:IsMouseOver()
	if key:match("BUTTON") then
		if not mOver then
			-- Mouse click outside the control, hide the breakdown
			if self.clearDisplayFunc then
				self.clearDisplayFunc()
			else
				self.calcsTab:ClearDisplayStat()
			end
			self.shown = false
			return
		end
	end
	return self
end

function CalcBreakdownClass:OnKeyUp(key)
	if not self:IsShown() or not self:IsEnabled() then
		return
	end
	if self.controls.scrollBar:IsScrollDownKey(key) then
		self.controls.scrollBar:Scroll(1)
	elseif self.controls.scrollBar:IsScrollUpKey(key) then
		self.controls.scrollBar:Scroll(-1)
	end
	return self
end
