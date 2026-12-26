-- Path of Building
--
-- Module: Calcs Tab
-- Calculations breakdown tab for the current build.
--
local pairs = pairs
local ipairs = ipairs
local t_insert = table.insert
local m_max = math.max
local m_floor = math.floor

-- Milliseconds of power calculations per frame before yielding back to the UI
local powerBuilderFrameBudget = 16

local buffModeDropList = {
	{ label = "Unbuffed", buffMode = "UNBUFFED" },
	{ label = "Buffed", buffMode = "BUFFED" },
	{ label = "In Combat", buffMode = "COMBAT" },
	{ label = "Effective DPS", buffMode = "EFFECTIVE" } 
}

---@class CalcsTab: UndoHandler, ControlHost, Control
local CalcsTabClass = newClass("CalcsTab", "UndoHandler", "ControlHost", "Control")

function CalcsTabClass:CalcsTab(build)
	self:UndoHandler()
	self:ControlHost()
	self:Control()

	self.build = build

	self.calcs = LoadModule("Modules/Calcs")

	self.input = { }
	self.input.skill_number = 1
	self.input.misc_buffMode = "EFFECTIVE"

	self.colWidth = 230
	self.sectionList = { }

	self.controls.search = new("EditControl"):EditControl({ "TOPLEFT", self, "TOPLEFT" }, { 4, 5, 260, 20 }, "", "Search", nil, 100, nil, nil, nil, true)
	t_insert(self.controls, self.controls.search)

	-- Special section for skill/mode selection
	self.socketGroupRow = { label = "Socket Group: Both", { controlName = "mainSocketGroup",
		control = new("DropDownControl"):DropDownControl(nil, { 0, 0, 300, 16 }, nil, function(index, value)
			self.input.skill_number = index
			self:AddUndoState()
			self.build.buildFlag = true
		end) {
			tooltipFunc = function(tooltip, mode, index, value)
				local socketGroup = self.build.skillsTab.socketGroupList[index]
				if socketGroup and tooltip:CheckForUpdate(socketGroup, self.build.outputRevision) then
					self.build.skillsTab:AddSocketGroupTooltip(tooltip, socketGroup)
				end
			end
		}
	} }
	self:NewSection(3, "SkillSelect", 1, colorCodes.NORMAL, {{ defaultCollapsed = false, label = "View Skill Details", data = {
		self.socketGroupRow,
		{ label = "Active Skill", { controlName = "mainSkill", 
					control = new("DropDownControl"):DropDownControl(nil, { 0, 0, 300, 16 }, nil, function(index, value)
				local mainSocketGroup = self.build.skillsTab.socketGroupList[self.input.skill_number]
				mainSocketGroup.mainActiveSkillCalcs = index
				self.build.buildFlag = true
			end)
		}, },
		{ label = "Stat Set", { controlName = "statSet", 
					control = new("DropDownControl"):DropDownControl(nil, { 0, 0, 300, 16 }, nil, function(index, value)
				local mainSocketGroup = self.build.skillsTab.socketGroupList[self.input.skill_number]
				local srcInstance = mainSocketGroup.displaySkillListCalcs[mainSocketGroup.mainActiveSkillCalcs].activeEffect.srcInstance
				srcInstance.statSetCalcs = srcInstance.statSetCalcs or { }
				srcInstance.statSetCalcs[value.grantedEffectId] = index
				self:AddUndoState()
				self.build.buildFlag = true
			end)
		}, },
		{ label = "Skill Part", playerFlag = "multiPart", { controlName = "mainSkillPart", 
					control = new("DropDownControl"):DropDownControl(nil, { 0, 0, 250, 16 }, nil, function(index, value)
				local mainSocketGroup = self.build.skillsTab.socketGroupList[self.input.skill_number]
				local srcInstance = mainSocketGroup.displaySkillListCalcs[mainSocketGroup.mainActiveSkillCalcs].activeEffect.srcInstance
				srcInstance.skillPartCalcs = index
				self:AddUndoState()
				self.build.buildFlag = true
			end)
		}, },{ label = "Skill Stages", playerFlag = "multiStage", { controlName = "mainSkillStageCount",
				control = new("EditControl"):EditControl(nil, { 0, 0, 52, 16 }, nil, nil, "%D", nil, function(buf)
				local mainSocketGroup = self.build.skillsTab.socketGroupList[self.input.skill_number]
				local srcInstance = mainSocketGroup.displaySkillListCalcs[mainSocketGroup.mainActiveSkillCalcs].activeEffect.srcInstance
				srcInstance.skillStageCountCalcs = tonumber(buf)
				self:AddUndoState()
				self.build.buildFlag = true
			end)
		}, },
		{ label = "Active Mines", playerFlag = "mine", { controlName = "mainSkillMineCount",
					control = new("EditControl"):EditControl(nil, { 0, 0, 52, 16 }, nil, nil, "%D", nil, function(buf)
				local mainSocketGroup = self.build.skillsTab.socketGroupList[self.input.skill_number]
				local srcInstance = mainSocketGroup.displaySkillListCalcs[mainSocketGroup.mainActiveSkillCalcs].activeEffect.srcInstance
				srcInstance.skillMineCountCalcs = tonumber(buf)
				self:AddUndoState()
				self.build.buildFlag = true
			end)
		}, },
		{ label = "Show Minion Stats", flag = "haveMinion", { controlName = "showMinion", 
					control = new("CheckBoxControl"):CheckBoxControl(nil, { 0, 0, 18 }, nil, function(state)
				self.input.showMinion = state
				self:AddUndoState()
			end, "Show stats for the minion instead of the player.")
		}, },
		{ label = "Minion", flag = "minion", { controlName = "mainSkillMinion",
					control = new("DropDownControl"):DropDownControl(nil, { 0, 0, 160, 16 }, nil, function(index, value)
				local mainSocketGroup = self.build.skillsTab.socketGroupList[self.input.skill_number]
				local srcInstance = mainSocketGroup.displaySkillListCalcs[mainSocketGroup.mainActiveSkillCalcs].activeEffect.srcInstance
				-- Synchronize DropDownControl between CalcActiveSkill and skillMinionCalcs
				if value.itemSetId then
					srcInstance.skillMinionItemSetCalcs = value.itemSetId
					srcInstance.skillMinionItemSet = value.itemSetId
					if srcInstance.nameSpec:match("^Spectre:") then
						srcInstance.nameSpec = "Spectre: ".. value.label
					elseif srcInstance.nameSpec:match("^Companion:") then
						srcInstance.nameSpec = "Companion: ".. value.label
					end
				else
					srcInstance.skillMinionCalcs = value.minionId
					srcInstance.skillMinion = value.minionId
					if srcInstance.nameSpec:match("^Spectre:") then
						srcInstance.nameSpec = "Spectre: ".. value.label
					elseif srcInstance.nameSpec:match("^Companion:") then
						srcInstance.nameSpec = "Companion: ".. value.label
					end
				end
				self:AddUndoState()
				self.build.buildFlag = true
			end)
		} },
		{ label = "Spectre Library", flag = "spectre", { controlName = "mainSkillMinionLibrary",
					control = new("ButtonControl"):ButtonControl(nil, { 0, 0, 100, 16 }, "Manage Spectres...", function()
				self.build:OpenSpectreLibrary("spectre")
			end)
		} },
		{ label = "Beast Library", flag = "summonBeast", { controlName = "mainSkillBeastLibrary",
					control = new("ButtonControl"):ButtonControl(nil, { 0, 0, 100, 16 }, "Manage Beasts...", function()
			self.build:OpenSpectreLibrary("beast")
			end)
		} },
		{ label = "Minion Skill", flag = "haveMinion", { controlName = "mainSkillMinionSkill",
					control = new("DropDownControl"):DropDownControl(nil, { 0, 0, 200, 16 }, nil, function(index, value)
				local mainSocketGroup = self.build.skillsTab.socketGroupList[self.input.skill_number]
				local srcInstance = mainSocketGroup.displaySkillListCalcs[mainSocketGroup.mainActiveSkillCalcs].activeEffect.srcInstance
				srcInstance.skillMinionSkillCalcs = index
				self:AddUndoState()
				self.build.buildFlag = true
			end)
		} },
		{ label = "Minion Skill Stat Set", flag = "minion", { controlName = "mainSkillMinionSkillStatSet",
					control = new("DropDownControl"):DropDownControl(nil, { 0, 0, 200, 16 }, nil, function(index, value)
				local mainSocketGroup = self.build.skillsTab.socketGroupList[self.input.skill_number]
				local srcInstance = mainSocketGroup.displaySkillListCalcs[mainSocketGroup.mainActiveSkillCalcs].activeEffect.srcInstance
				srcInstance.skillMinionSkillStatSetIndexLookupCalcs = srcInstance.skillMinionSkillStatSetIndexLookupCalcs or { }
				srcInstance.skillMinionSkillStatSetIndexLookupCalcs[value.grantedEffectId] = srcInstance.skillMinionSkillStatSetIndexLookupCalcs[value.grantedEffectId] or { }
				srcInstance.skillMinionSkillStatSetIndexLookupCalcs[value.grantedEffectId][srcInstance.skillMinionSkillCalcs] = index
				self:AddUndoState()
				self.build.buildFlag = true
			end)
		} },
		{ label = "Calculation Mode", { 
			controlName = "mode", 
					control = new("DropDownControl"):DropDownControl(nil, { 0, 0, 100, 16 }, buffModeDropList, function(index, value)
				self.input.misc_buffMode = value.buffMode 
				self:AddUndoState()
				self.build.buildFlag = true
			end, [[
This controls the calculation of the stats shown in this tab.
The stats in the sidebar are always shown in Effective DPS mode, regardless of this setting.

Unbuffed: No auras, buffs, or other support skills or effects will apply. This is equivalent to standing in town.
Buffed: Aura and buff skills apply. This is equivalent to standing in your hideout with auras and buffs turned on.
In Combat: Charges and combat buffs such as Onslaught will also apply. This will show your character sheet stats in combat.
Effective DPS: Curses and enemy properties (such as resistances and status conditions) will also apply. This estimates your true DPS.]]) 
		}, },
		{ label = "Aura and Buff Skills", flag = "buffs", textSize = 12, { format = "{output:BuffList}", { breakdown = "SkillBuffs" } }, },
		{ label = "Combat Buffs", flag = "combat", textSize = 12, { format = "{output:CombatList}" }, },
		{ label = "Curses and Debuffs", flag = "effective", textSize = 12, { format = "{output:CurseList}", { breakdown = "SkillDebuffs" } }, },
	}}}, function(section)
		self.build:RefreshSkillSelectControls(section.controls, self.input.skill_number, "Calcs")
		section.controls.showMinion.state = self.input.showMinion
		section.controls.mode:SelByValue(self.input.misc_buffMode, "buffMode")
	end)

	-- Add sections from the CalcSections module
	local sectionData = LoadModule("Modules/CalcSections")
	for _, section in ipairs(sectionData) do
		self:NewSection(unpack(section))
	end

	self.controls.breakdown = new("CalcBreakdownControl"):CalcBreakdownControl(self)

	self.controls.scrollBar = new("ScrollBarControl"):ScrollBarControl({ "TOPRIGHT", self, "TOPRIGHT" }, { 0, 0, 18, 0 }, 50, "VERTICAL", true)
	self.powerBuilderInitialized = nil
	self.nodePowerMaxDepth = 5
	return self
end

function CalcsTabClass:Load(xml, dbFileName)
	for _, node in ipairs(xml) do
		if type(node) == "table" then
			if node.elem == "Input" then
				if not node.attrib.name then
					launch:ShowErrMsg("^1Error parsing '%s': 'Input' element missing name attribute", dbFileName)
					return true
				end
				if node.attrib.number then
					self.input[node.attrib.name] = tonumber(node.attrib.number)
				elseif node.attrib.string then
					self.input[node.attrib.name] = node.attrib.string
				elseif node.attrib.boolean then
					self.input[node.attrib.name] = node.attrib.boolean == "true"
				else
					launch:ShowErrMsg("^1Error parsing '%s': 'Input' element missing number, string or boolean attribute", dbFileName)
					return true
				end
			elseif node.elem == "Section" then
				if not node.attrib.id then
					launch:ShowErrMsg("^1Error parsing '%s': 'Section' element missing id attribute", dbFileName)
					return true
				end
				for _, section in ipairs(self.sectionList) do
					if section.id == node.attrib.id and node.attrib.subsection then
						for _, subsection in ipairs(section.subSection) do
							if subsection.id == node.attrib.subsection then
								subsection.collapsed = node.attrib.collapsed == "true"
								break
							end
						end
						break
					end
				end
			end
		end
	end
	self:ResetUndo()
end

function CalcsTabClass:Save(xml)
	for k, v in pairsSortByKey(self.input) do
		local child = { elem = "Input", attrib = {name = k} }
		if type(v) == "number" then
			child.attrib.number = tostring(v)
		elseif type(v) == "boolean" then
			child.attrib.boolean = tostring(v)
		else
			child.attrib.string = tostring(v)
		end
		t_insert(xml, child)
	end
	for _, section in ipairs(self.sectionList) do
		for _, subSection in ipairs(section.subSection) do
			t_insert(xml, { elem = "Section", attrib = {
				id = section.id,
				subsection = subSection.id,
				collapsed = tostring(subSection.collapsed),
			} })
		end
	end
end

function CalcsTabClass:Draw(viewPort, inputEvents)
	self.x = viewPort.x
	self.y = viewPort.y
	self.width = viewPort.width
	self.height = viewPort.height

	-- Arrange the sections
	local baseX = viewPort.x + 4
	local baseY = viewPort.y + 30
	local maxCol = m_floor(viewPort.width / (self.colWidth + 8))
	if main.portraitMode then maxCol = 3 end
	local colY = { }
	local maxY = 0
	for _, section in ipairs(self.sectionList) do
		section:UpdateSize()
		if section.enabled and not section.isOverlay then
			local col
			if section.group == 1 then
				-- Group 1: Offense or 3 wide sections
				-- This group is put into the first 3 columns, with each section placed into the highest available location
				col = 1
				if section.width == self.colWidth then -- if 1 col wide
					local minY = colY[col] or baseY
					for c = 2, 3 do
						if (colY[c] or baseY) < minY then
							col = c
							minY = colY[c] or baseY
						end
					end
				else
					for c = 2, 3 do
						colY[col] = m_max(colY[col] or baseY, colY[c] or baseY)
					end
				end
			elseif section.group == 2 then
				-- Group 2: Defense (the first 4 sections)
				-- This group is put entirely into the 4th column
				if maxCol >= 4 then
					col = 4
				end
			elseif section.group == 3 then
				-- Group 3: Defense (the remaining sections)
				-- This group is put into a 5th column if there's room for one, otherwise they are handled separately
				if maxCol >= 5 then
					col = 5
				end
			end
			if col then
				section.x = baseX + (self.colWidth + 8) * (col - 1)
				section.y = colY[col] or baseY
				for c = col, col + section.widthCols - 1 do
					colY[c] = section.y + section.height + 8
				end
				maxY = m_max(maxY, colY[col])
			end
		end
	end
	if maxCol < 5 then
		-- There's no room for a 5th column
		-- Each section from group 3 will instead be placed into column 4 if there's room, otherwise they'll be put in columns 1-3
		for c = 1, 3 do
			colY[c] = m_max(colY[1], colY[2], colY[3])
		end
		for _, section in ipairs(self.sectionList) do
			if section.enabled and not section.isOverlay and (main.portraitMode and section.group == 2 or section.group == 3) then
				local col = 3
				if colY[col] + section.height + 4 >= m_max(viewPort.y + viewPort.height, maxY) then
					-- No room in the 4th column, find the highest available location in columns 1-4
					local minY = colY[col]
					for c = 3, 1, -1 do
						if colY[c] < minY then
							col = c
							minY = colY[c]
						end
					end
				end
				section.x = baseX + (self.colWidth + 8) * (col - 1)
				section.y = colY[col]
				colY[col] = section.y + section.height + 8
				maxY = m_max(maxY, colY[col])
			end
		end
	end
	self.controls.scrollBar.height = viewPort.height
	self.controls.scrollBar:SetContentDimension(maxY - (baseY - 26), viewPort.height)
	for _, section in ipairs(self.sectionList) do
		if not section.isOverlay then
			-- Give sections their actual Y position and let them update
			section.y = section.y - self.controls.scrollBar.offset
			section:UpdatePos()
		end
	end
	
	self.controls.search.y = 4 - self.controls.scrollBar.offset

	for _, event in ipairs(inputEvents) do
		if event.type == "KeyDown" then
			if event.key == "z" and IsKeyDown("CTRL") then
				self:Undo()
				self.build.buildFlag = true
			elseif event.key == "y" and IsKeyDown("CTRL") then
				self:Redo()
				self.build.buildFlag = true
			elseif event.key == "f" and IsKeyDown("CTRL") then
				self:SelectControl(self.controls.search)
			end
		end
	end
	self:ProcessControlsInput(inputEvents, viewPort)
	for _, event in ipairs(inputEvents) do
		if event.type == "KeyUp" then
			if self.controls.scrollBar:IsScrollDownKey(event.key) then
				self.controls.scrollBar:Scroll(1)
			elseif self.controls.scrollBar:IsScrollUpKey(event.key) then
				self.controls.scrollBar:Scroll(-1)
			end
		end
	end

	main:DrawBackground(viewPort)

	if not self.displayPinned then
		self.displayData = nil
	end

	local breakdown = self.controls.breakdown
	local overlayBreakdown = breakdown.sourceData and breakdown.sourceData.calcSection and breakdown.sourceData.calcSection.isOverlay
	if overlayBreakdown then
		breakdown.shown = false
	end
	self:DrawControls(viewPort, self.selControl)
	if overlayBreakdown then
		breakdown.shown = true
	end

	if self.displayData then
		if self.displayPinned and not self.selControl then
			self:SelectControl(self.controls.breakdown)
		end
	else
		self.controls.breakdown:SetBreakdownData()
	end
end

function CalcsTabClass:NewSection(width, ...)
	local section = new("CalcSectionControl"):CalcSectionControl(self, width * self.colWidth + 8 * (width - 1), ...)
	section.widthCols = width
	t_insert(self.controls, section)
	t_insert(self.sectionList, section)
end

function CalcsTabClass:ClearDisplayStat()
	self.displayData = nil
	self.displayPinned = nil
	self.controls.breakdown:SetBreakdownData()
end

function CalcsTabClass:SetDisplayStat(displayData, pin)
	if not displayData or (not pin and self.displayPinned) then
		return
	end
	if pin and self.displayPinned and self.displayData == displayData then
		self:ClearDisplayStat()
		return
	end
	self.displayData = displayData
	self.displayPinned = pin
	self.controls.breakdown:SetBreakdownData(displayData, pin)
end

function CalcsTabClass:CheckFlag(obj, actor, player)
	actor = actor or (self.input.showMinion and self.calcsEnv.minion or self.calcsEnv.player)
	local activeEffect = actor.mainSkill.activeEffect
	local skillFlags = (activeEffect.statSetCalcs or activeEffect.statSet).skillFlags or {}
	local skillData = actor.mainSkill.skillData
	if obj.flag and not skillFlags[obj.flag] then
		return
	end
	if obj.skillData and not skillData[obj.skillData] then
		return
	end
	if obj.flagList then
		for _, flag in ipairs(obj.flagList) do
			if not skillFlags[flag] then
				return
			end
		end
	end
	local playerActiveEffect = (player or self.calcsEnv.player).mainSkill.activeEffect
	if obj.playerFlag and not (playerActiveEffect.statSetCalcs or playerActiveEffect.statSet).skillFlags[obj.playerFlag] then
		return
	end
	if obj.notFlag and skillFlags[obj.notFlag] then
		return
	end
	if obj.notSkillData and skillData[obj.notSkillData] then
		return
	end
	if obj.notFlagList then
		for _, flag in ipairs(obj.notFlagList) do
			if skillFlags[flag] then
				return
			end
		end
	end
	if obj.haveOutput then
		local ns, var = obj.haveOutput:match("^(%a+)%.(%a+)$")
		if ns then
			if not actor.output[ns] or not actor.output[ns][var] or actor.output[ns][var] == 0 then
				return
			end
		elseif not actor.output[obj.haveOutput] or actor.output[obj.haveOutput] == 0 then
			return
		end
	end
	return true
end

function CalcsTabClass:SearchMatch(txt)
	local searchStr = self.controls.search.buf:lower()
	return string.len(searchStr) > 0 and txt:lower():find(searchStr)
end

-- Build the calculation output tables
function CalcsTabClass:BuildOutput(validateWeaponSets)
	self:CancelPowerReportWorker()
	self.powerBuildFlag = true

	--[[
	local start = GetTime()
	SetProfiling(true)
	for i = 1, 1000  do
		self.calcs.buildOutput(self.build, "MAIN")
	end
	SetProfiling(false)
	ConPrintf("Calc time: %d ms", GetTime() - start)
	--]]

	for _, node in pairs(self.build.spec.nodes) do
		-- Set default final mod list for all nodes; some may not be set during the main pass
		node.finalModList = node.modList
	end

	self.mainEnv = self.calcs.buildOutput(self.build, "MAIN")
	local charmsChanged = self.build.itemsTab:ReconcileCharmSlots(self.mainEnv.player.output.CharmLimit)
	if self.build.skillsTab:ReconcileSocketGroupWeaponSets(self.mainEnv, validateWeaponSets) or charmsChanged then
		wipeGlobalCache()
		self.mainEnv = self.calcs.buildOutput(self.build, "MAIN")
		self.build.skillsTab:CacheSocketGroupWeaponSetValidity(self.mainEnv)
	end
	self.mainOutput = self.mainEnv.player.output
	self.calcsEnv = self.calcs.buildOutput(self.build, "CALCS")
	self.calcsOutput = self.calcsEnv.player.output
	if self.build.controls.mainSkillLabel then -- Comparison builds have no sidebar.
		self.build.controls.mainSkillLabel.label = "^7Main Skill: " .. self.build.skillsTab:GetSocketGroupWeaponSetLabel(self.build.skillsTab.socketGroupList[self.build.mainSocketGroup])
	end
	self.socketGroupRow.label = "Socket Group: " .. self.build.skillsTab:GetSocketGroupWeaponSetLabel(self.build.skillsTab.socketGroupList[self.input.skill_number])

	if self.displayData then
		self.controls.breakdown:SetBreakdownData()
		self.controls.breakdown:SetBreakdownData(self.displayData, self.displayPinned)
	end
	
	-- Retrieve calculator functions
	local miscCalcFunc, miscCalcBase = self.calcs.getMiscCalculator(self.build)
	self.miscCalculator = { miscCalcFunc, miscCalcBase }
end

function CalcsTabClass:CanUsePowerReportWorkers(metric)
	-- Before the first dropdown selection, nil means the default Offence/Defence heat map.
	return main.powerReportPool and self.miscCalculator and (not metric or metric.combinedOffDef or (metric.stat ~= nil and not metric.ignoreForNodes))
end

-- Estimate the remaining work from real jobs. Count calculator time only,
-- excluding frames spent drawing the tree. Keep every result for the report.
local function samplePowerJobs(jobs, calculate)
	local elapsed, start = 0, GetTime()
	for i, job in ipairs(jobs) do
		job.output = calculate(job.override)
		local slice = GetTime() - start
		if slice >= powerBuilderFrameBudget then
			elapsed = elapsed + slice
			coroutine.yield()
			if elapsed >= 150 then
				return i, elapsed * (#jobs - i) / i
			end
			start = GetTime()
		end
	end
	return #jobs, 0
end

local function createPowerBuilder(self, builder)
	local metric = self.powerStat
	if self.powerReportWorker or not self:CanUsePowerReportWorkers(metric) or coroutine.running() then
		return coroutine.create(builder)
	end
	local helpers = main.activePowerReportWorkers - 1
	local pool = main.powerReportPool
	local function prepareWorker(jobs, calculate, baseline)
		local completed, remaining = samplePowerJobs(jobs, calculate)
		-- Small reports can finish before the helpers load the build. Starting
		-- fresh Lua states also costs more than reusing an existing pool.
		local ready = pool.Ready()
		if remaining < (ready == 0 and 5000 or 2500) then
			return completed
		end
		local start = GetTime()
		while pool.IsStopping() do
			-- Keep the local calculator if a helper fails to exit.
			if GetTime() - start > 15000 then return completed end
			coroutine.yield()
		end
		self.preparingPowerReport = true
		if ready < helpers then
			coroutine.yield("warm")
		end
		start = GetTime()
		local snapshot = self.build:SaveDB("power report", function()
			if GetTime() - start >= 4 then
				coroutine.yield()
				start = GetTime()
			end
		end)
		local reason
		if snapshot then
			self.powerReportWorker, reason = pool.Start(helpers, snapshot, metric and metric.stat, baseline)
		end
		self.preparingPowerReport = nil
		if helpers >= 3 and not self.powerReportWorker then
			error("Could not start Power Report workers.\n" .. (reason or "The build snapshot could not be created."), 0)
		end
		return completed
	end
	return coroutine.create(function()
		return builder(self, prepareWorker)
	end)
end

local function nodeOverride(node)
	return node.alloc and { removeNodes = { [node] = true } } or { addNodes = { [node] = true } }
end

local function pathOverride(node, path)
	local nodes = { }
	for _, pathNode in ipairs(path) do
		nodes[pathNode] = true
	end
	return node.alloc and { removeNodes = nodes } or { addNodes = nodes }
end

-- The tooltip compares an item grant by ID, but allocated passives by node.
function CalcsTabClass:GetNodeComparisonOverrides(node, path)
	local granted = self.mainEnv.grantedPassives[node.id]
	if granted and not node.alloc then
		return { removeNodes = { [node.id] = true } }
	end
	local single = nodeOverride(node)
	if not granted and path and #path > 1 and (node.alloc or #node.intuitiveLeapLikesAffecting == 0) then
		return single, pathOverride(node, path)
	end
	return single
end

-- The timer belongs to one uninterrupted hover on the main tree. Start it
-- even while the report is still preparing its snapshot.
function CalcsTabClass:UpdatePowerReportHover(node, tracePath)
	local report = self.powerReportWorker
	local active = self.powerBuilder or (self.pathPowerWanted and self.pathPowerQueue)
	if not node or not active or (report and report.exhausted) or not (report or self.preparingPowerReport) then
		self.powerReportHover = nil
		if report then
			report.hover = nil
		end
		return
	end
	local hover = self.powerReportHover
	local path = node.alloc and node.depends or tracePath or node.path
	if not hover or hover.node ~= node or hover.path ~= path or hover.allocMode ~= self.build.spec.allocMode then
		hover = { node = node, path = path, allocMode = self.build.spec.allocMode, since = GetTime() }
		self.powerReportHover = hover
		if report then
			report.hover = nil
		end
	end
	if report and not hover.jobs and GetTime() - hover.since >= 50 then
		hover.jobs = { self:GetNodeComparisonOverrides(node, path) }
		hover.tried = { }
		report.hover = hover
	end
	return hover
end

function CalcsTabClass:CancelPowerReportWorker()
	self.preparingPowerReport = nil
	self.powerReportHover = nil
	if self.powerReportWorker then
		self.powerReportWorker:Stop()
		self.powerReportWorker = nil
	end
	-- Compare entries have their own CalcsTab and must not stop the live report.
	if main.useLessRAM and main.powerReportPool and self == main.modes.BUILD.calcsTab then
		main.powerReportPool.Shutdown()
	end
	if self.powerBuilder then
		self.powerBuilder = nil
		self.powerBuilderProgress = nil
		self.powerBuildFlag = true
	end
end

local function emptyPowerMax()
	return { singleStat = 0, offence = 0, offencePerPoint = 0, defence = 0, defencePerPoint = 0 }
end

-- Controls the coroutine that calculates node power
function CalcsTabClass:BuildPower()
	if self.build.buildFlag then
		-- Switching specs and enabling the heat map can occur in the same frame.
		self.powerMax = self.powerMax or emptyPowerMax()
		return
	end
	if self.powerBuildFlag then
		self:CancelPowerReportWorker()
		self.powerBuildFlag = false
		self.powerMax = nil
		self.pathPowerQueue = nil
		self.powerBuilder = createPowerBuilder(self, self.PowerBuilder)
	elseif not self.powerBuilder and self.pathPowerQueue and self.pathPowerWanted then
		self.powerBuilder = createPowerBuilder(self, self.PathPowerBuilder)
	end
	if self.powerBuilder then
		-- The previous resume may have waited several frames for a worker.
		self.powerBuilderFrameStart = GetTime()
		local res, errMsg = coroutine.resume(self.powerBuilder, self)
		if not res then
			-- A failed coroutine is also dead. Never publish a partial report or
			-- restart a failing path queue on every frame.
			self:CancelPowerReportWorker()
			self.pathPowerQueue = nil
			self.build.treeTab:FailPowerReport(errMsg)
			return
		end
		if errMsg == "warm" then
			-- The host can only launch helpers from the main frame.
			main.powerReportPool.Warm(main.activePowerReportWorkers - 1)
		elseif coroutine.status(self.powerBuilder) == "dead" then
			self.powerBuilder = nil
			self.powerBuilderProgress = nil
			local pathsPending = self.pathPowerQueue ~= nil and self.pathPowerWanted == true
			if not pathsPending then
				self:CancelPowerReportWorker()
			end
			if self.build.powerBuilderCallback then
				self.build.powerBuilderCallback(pathsPending)
			end
		elseif self.build.powerBuilderProgressCallback then
			-- A coroutine can yield while waiting for the helpers' results.
			local progress = self.powerBuilderProgress
			self.build.powerBuilderProgressCallback(progress and progress() or 0, self.pathPowerQueue ~= nil)
		end
	end
end

-- Nodes with the same modKey can still calculate differently: radius jewels only apply to the nodes
-- in their radius, small, notable and ascendancy passives are scaled separately, and weapon set nodes add a condition
local function powerCacheKey(env, node)
	local key = node.modKey .. "|" .. node.type .. (node.isAttribute and "|attribute" or "") .. (node.ascendancyName and "|" .. node.ascendancyName or "") .. "|" .. (node.allocMode or 0)
	for index, rad in ipairs(env.radiusJewelList) do
		if rad.nodes[node.id] then
			key = key .. "|" .. index
		end
	end
	return key
end

-- Keep only the inputs to CalculateCombinedOffDefStat. The same fields
-- also verify that each helper loaded the desktop's baseline.
local function combinedPowerStats(output)
	return {
		CombinedDPS = output.CombinedDPS + (output.Minion and output.Minion.CombinedDPS or 0),
		Life = output.Life,
		LifeUnreserved = output.LifeUnreserved,
		Armour = output.Armour,
		EnergyShield = output.EnergyShieldRecoveryCap or output.EnergyShield,
		Evasion = output.Evasion,
		LifeRegenRecovery = output.LifeRegenRecovery,
		EnergyShieldRegenRecovery = output.EnergyShieldRegenRecovery,
	}
end

-- Resolve player, minion and transformed stats once, in the state that ran the calculation.
function CalcsTabClass:GetPowerCalculator(metric)
	local calculate, base = self:GetMiscCalculator()
	local full = metric and metric.stat == "FullDPS"
	local skipEHP = not (metric and metric.requiresEHP)
	if not metric or metric.combinedOffDef then
		return function(override) return combinedPowerStats(calculate(override, full, nil, skipEHP)) end, combinedPowerStats(base)
	end
	local options = full and base.FullDPS and { fullDPSOnly = true, prepareTriggerHits = true, reusePassives = true } or nil
	local get = data.powerStatList.GetFromOutput
	return function(override)
		-- A Full DPS override can retain the actor via extraJewelFuncs.
		return get(calculate(options and copyTable(override, true) or override, full, options, skipEHP), metric)
	end, get(base, metric)
end

-- Preserve traversal order for the heat map and use the first node for each
-- distinct calculation, whether it runs locally or in a worker.
local function planPowerReportNodes(self, distanceList)
	local jobs, entries, cache = { }, { }, { }
	local function add(node, key, distance)
		local job = cache[key]
		if not job then
			job = { override = nodeOverride(node) }
			cache[key] = job
			t_insert(jobs, job)
		end
		t_insert(entries, { node = node, job = job, distance = distance })
	end
	for _, entry in ipairs(distanceList) do
		if self.nodePowerMaxDepth and self.nodePowerMaxDepth < entry[1] then
			break
		end
		for _, node in pairs(entry[2]) do
			if node.alloc or entry[1] ~= 1000 or not node.ascendancyName then
				local key = powerCacheKey(self.mainEnv, node)
				add(node, node.alloc and key .. "_remove" or key, entry[1])
			end
		end
	end
	for _, node in pairs(self.build.spec.tree.clusterNodeMap) do
		node.power = wipeTable(node.power)
		if not node.alloc and node.modKey ~= "" and not self.mainEnv.grantedPassives[node.id] then
			add(node, node.modKey)
		end
	end
	return jobs, entries
end

local function yieldForPowerBudget(self)
	if coroutine.running() and GetTime() - self.powerBuilderFrameStart > powerBuilderFrameBudget then
		coroutine.yield()
		self.powerBuilderFrameStart = GetTime()
	end
end

local function powerEvaluator(self, jobs, calculate, prepareWorker, baseline)
	local completed = prepareWorker and prepareWorker(jobs, calculate, baseline) or 0
	self.powerBuilderFrameStart = GetTime()
	local getCompleted
	if self.powerReportWorker then
		calculate, getCompleted = self.powerReportWorker:Evaluator(jobs, calculate, completed)
	end
	self.powerBuilderProgress = function()
		local count = getCompleted and getCompleted() or completed
		return #jobs > 0 and math.min(99, m_floor(count / #jobs * 100)) or 0
	end
	return function(job)
		if job.output then return job.output end
		local output = calculate(job.override)
		completed = completed + 1
		return output
	end
end

-- Estimate the offensive and defensive power of all unallocated nodes
function CalcsTabClass:PowerBuilder(prepareWorker)
	local calcFunc, calcBase = self:GetPowerCalculator(self.powerStat)
	-- Whole path calculations are only shown in the power report list, so they are deferred to PathPowerBuilder
	local pathQueue = { }
	local distanceMap = { }
	local distanceList = { }
	local newPowerMax = emptyPowerMax()
	if not self.powerMax then
		self.powerMax = newPowerMax
	end
	if coroutine.running() then
		coroutine.yield()
	end
	
	for nodeId, node in pairs(self.build.spec.nodes) do
		wipeTable(node.power)
		if node.modKey ~= "" and not self.mainEnv.grantedPassives[nodeId] then
			local hiddenByLockedAscendancyNode = false
			if node.unlockConstraint then
				for _, unlockNodeId in ipairs(node.unlockConstraint.nodes) do
					local unlockNode = self.build.spec.nodes[unlockNodeId]
					if unlockNode and unlockNode.ascendancyName and not unlockNode.alloc then
						hiddenByLockedAscendancyNode = true
						break
					end
				end
			end
			if not hiddenByLockedAscendancyNode then
				local dist = node.pathDist or 1000
				for _, leap in ipairs(node.intuitiveLeapLikesAffecting or {}) do
					if leap.alloc then
						dist = math.max(math.min(leap.pathDist or 1000, dist), 1)
					end
				end
				distanceMap[dist] = distanceMap[dist] or {}
				distanceMap[dist][nodeId] = node
				node.power.distance = dist
			end
		end
	end
	for distance, nodes in pairs(distanceMap) do
		t_insert(distanceList, { distance, nodes })
	end
	distanceMap = nil
	table.sort(distanceList, function(a, b) return a[1] < b[1] end)
	local jobs, entries = planPowerReportNodes(self, distanceList)
	local evaluate = powerEvaluator(self, jobs, calcFunc, prepareWorker, calcBase)
	for _, entry in ipairs(entries) do
		local node, distance = entry.node, entry.distance
		local job = entry.job
		job.output = evaluate(job)
		local output = job.output
		if self.powerStat and self.powerStat.stat and not self.powerStat.ignoreForNodes then
			node.power.singleStat = output - calcBase
			-- Cluster notables have a standalone score but no tree path.
			if distance and node.alloc then
				if node.depends and self.build.treeTab:IsPowerReportNode(node) then
					node.power.pathPower = node.power.singleStat
					if #node.depends > 1 then
						node.power.pathPowerPending = true
						t_insert(pathQueue, { node = node, override = pathOverride(node, node.depends) })
					end
				end
			elseif distance and node.path and not node.ascendancyName then
				newPowerMax.singleStat = m_max(newPowerMax.singleStat, node.power.singleStat)
				if distance <= 1 then
					node.power.pathPower = node.power.singleStat
				elseif node.power.singleStat > 0 and self.build.treeTab:IsPowerReportNode(node) then
					-- Only positive standalone scores appear in the unallocated report.
					node.power.pathPowerPending = true
					t_insert(pathQueue, { node = node, override = pathOverride(node, node.path) })
				end
			end
		elseif distance and not node.alloc and not (self.powerStat and self.powerStat.ignoreForNodes) then
			node.power.offence, node.power.defence = self:CalculateCombinedOffDefStat(output, calcBase)
			node.power.singleStat = node.power.offence
			if node.path and not node.ascendancyName then
				newPowerMax.offence = m_max(newPowerMax.offence, node.power.offence)
				newPowerMax.defence = m_max(newPowerMax.defence, node.power.defence)
				newPowerMax.offencePerPoint = m_max(newPowerMax.offencePerPoint, node.power.offence / distance)
				newPowerMax.defencePerPoint = m_max(newPowerMax.defencePerPoint, node.power.defence / distance)
			end
		end
		yieldForPowerBudget(self)
	end
	self.powerMax = newPowerMax
	self.powerBuilderInitialized = true
	if pathQueue[1] then
		self.pathPowerQueue = { list = pathQueue, calcFunc = calcFunc, calcBase = calcBase }
	end
end

-- Calculate the power of allocating (or removing) the whole path to each node queued by PowerBuilder
function CalcsTabClass:PathPowerBuilder(prepareWorker)
	local queue = self.pathPowerQueue
	local evaluate = powerEvaluator(self, queue.list, queue.calcFunc, prepareWorker, queue.calcBase)
	for _, entry in ipairs(queue.list) do
		local power = entry.node.power
		power.pathPower = evaluate(entry) - queue.calcBase
		power.pathPowerPending = nil
		yieldForPowerBudget(self)
	end
	self.pathPowerQueue = nil
end

function CalcsTabClass:CalculatePowerStat(selection, original, modified)
	local originalValue = data.powerStatList.GetFromOutput(original, selection)
	local modifiedValue = data.powerStatList.GetFromOutput(modified, selection)
	return originalValue - modifiedValue
end

function CalcsTabClass:CalculateCombinedOffDefStat(original, modified)
	local defence = (original.LifeUnreserved - modified.LifeUnreserved) / m_max(3000, modified.Life) +
					(original.Armour - modified.Armour) / m_max(10000, modified.Armour) +
					(original.EnergyShield - modified.EnergyShield) / m_max(3000, modified.EnergyShield) +
					(original.Evasion - modified.Evasion) / m_max(10000, modified.Evasion) +
					(original.LifeRegenRecovery - modified.LifeRegenRecovery) / 500 +
					(original.EnergyShieldRegenRecovery - modified.EnergyShieldRegenRecovery) / 1000
	return (original.CombinedDPS - modified.CombinedDPS) / modified.CombinedDPS, defence
end

function CalcsTabClass:GetMiscCalculator()
	return self.miscCalculator[1], self.miscCalculator[2]
end

function CalcsTabClass:CreateUndoState()
	return copyTable(self.input)
end

function CalcsTabClass:RestoreUndoState(state)
	wipeTable(self.input)
	for k, v in pairs(state) do
		self.input[k] = v
	end
end
