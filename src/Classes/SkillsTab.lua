-- Path of Building
--
-- Module: Skills Tab
-- Skills tab for the current build.
--
local pairs = pairs
local ipairs = ipairs
local t_insert = table.insert
local t_remove = table.remove
local m_min = math.min
local m_max = math.max

local defaultGemLevelList = {
	{
		label = "Normal Maximum",
		description = "All gems default to their highest valid non-corrupted gem level.",
		gemLevel = "normalMaximum",
	},
	{
		label = "Corrupted Maximum",
		description = [[Normal gems default to their highest valid corrupted gem level.
Awakened gems default to their highest valid non-corrupted gem level.]],
		gemLevel = "corruptedMaximum",
	},
	--{
	--	label = "Awakened Maximum",
	--	description = "All gems default to their highest valid corrupted gem level.",
	--	gemLevel = "awakenedMaximum",
	--},
	{
		label = "Match Character Level",
		description = [[All gems default to their highest valid non-corrupted gem level that your character meets the level requirement for.
This hides gems with a minimum level requirement above your character level, preventing them from showing up in the dropdown list.]],
		gemLevel = "characterLevel",
	},
}

local showSupportGemTypeList = {
	{ label = "All", show = "ALL" },
	{ label = "Lineage", show = "LINEAGE" },
	{ label = "Non-Lineage", show = "NORMAL" },
}

local corruptOption = {
	{ label = "Not Corrupted", level = 0 },
	{ label = "+1 to Gem Level", level = 1 },
	{ label = "Corrupted", level = 0 },
	{ label = "-1 to Gem Level", level = -1 },
}

local sortGemTypeList = {
	{ label = "Full DPS", type = "FullDPS" },
	{ label = "Combined DPS", type = "CombinedDPS" },
	{ label = "Hit DPS", type = "TotalDPS" },
	{ label = "Average Hit", type = "AverageDamage" },
	{ label = "DoT DPS", type = "TotalDot" },
	{ label = "Bleed DPS", type = "BleedDPS" },
	{ label = "Ignite DPS", type = "IgniteDPS" },
	{ label = "Poison DPS", type = "TotalPoisonDPS" },
	{ label = "Effective Hit Pool", type = "TotalEHP" },
}

---@class SkillsTab: UndoHandler, ControlHost, Control
local SkillsTabClass = newClass("SkillsTab", "UndoHandler", "ControlHost", "Control")

function SkillsTabClass:SkillsTab(build)
	self:UndoHandler()
	self:ControlHost()
	self:Control()

	self.build = build

	self.socketGroupList = { }
	self.lastSocketGroupId = 0

	self.sortGemsByDPS = true
	self.sortGemsByDPSField = "CombinedDPS"
	self.showSupportGemTypes = "ALL"
	self.showLegacyGems = false
	self.defaultGemLevel = "normalMaximum"
	self.defaultGemQuality = main.defaultGemQuality
	self.defaultCorruptionLevel = 0
	self.defaultCorruptionState = false

	-- Set selector
	self.controls.setSelect = new("DropDownControl"):DropDownControl({ "TOPLEFT", self, "TOPLEFT" }, { 76, 8, 210, 20 }, nil, function(index, value)
		self:SetActiveSkillSet(self.skillSetOrderList[index])
		self:AddUndoState()
	end)
	self.controls.setSelect.enableDroppedWidth = true
	self.controls.setSelect.enabled = function()
		return #self.skillSetOrderList > 1
	end
	self.controls.setLabel = new("LabelControl"):LabelControl({ "RIGHT", self.controls.setSelect, "LEFT" }, { -2, 0, 0, 16 }, "^7Skill set:")
	self.controls.setManage = new("ButtonControl"):ButtonControl({ "LEFT", self.controls.setSelect, "RIGHT" }, { 4, 0, 90, 20 }, "Manage...", function()
		self:OpenSkillSetManagePopup()
	end)

	-- Socket group list
	self.controls.groupList = new("SkillListControl"):SkillListControl({ "TOPLEFT", self, "TOPLEFT" }, { 20, 54, 360, 300 }, self)
	self.controls.groupTip = new("LabelControl"):LabelControl({ "TOPLEFT", self.controls.groupList, "BOTTOMLEFT" }, { 0, 8, 0, 14 },
[[
^7Usage Tips:
- You can copy/paste socket groups using Ctrl+C and Ctrl+V.
- Ctrl + Click to enable/disable socket groups.
- Ctrl + Right click to include/exclude in FullDPS calculations.
- Right click to set as the Main skill group.
]]
	)

	-- Gem options
	local optionInputsX = 170
	local optionInputsY = 45
	self.controls.optionSection = new("SectionControl"):SectionControl({ "TOPLEFT", self.controls.groupList, "BOTTOMLEFT" }, { 0, optionInputsY + 50, 360, 150 }, "Gem Options")
	self.controls.sortGemsByDPS = new("CheckBoxControl"):CheckBoxControl({ "TOPLEFT", self.controls.groupList, "BOTTOMLEFT" }, { optionInputsX, optionInputsY + 70, 20 }, "Sort gems by DPS:", function(state)
		self.sortGemsByDPS = state
	end, nil, true)
	self.controls.sortGemsByDPSFieldControl = new("DropDownControl"):DropDownControl({ "LEFT", self.controls.sortGemsByDPS, "RIGHT" }, { 10, 0, 140, 20 }, sortGemTypeList, function(index, value)
		self.sortGemsByDPSField = value.type
	end)
	self.controls.defaultLevel = new("DropDownControl"):DropDownControl({ "TOPLEFT", self.controls.groupList, "BOTTOMLEFT" }, { optionInputsX, optionInputsY + 94, 170, 20 }, defaultGemLevelList, function(index, value)
		self.defaultGemLevel = value.gemLevel
	end)
	self.controls.defaultLevel.tooltipFunc = function(tooltip, mode, index, value)
		tooltip:Clear()
		if mode ~= "OUT" and value.description then
			tooltip:AddLine(16, "^7" .. value.description)
		end
	end
	self.controls.defaultLevelLabel = new("LabelControl"):LabelControl({ "RIGHT", self.controls.defaultLevel, "LEFT" }, { -4, 0, 0, 16 }, "^7Default gem level:")
	self.controls.defaultQuality = new("EditControl"):EditControl({ "TOPLEFT", self.controls.groupList, "BOTTOMLEFT" }, { optionInputsX, optionInputsY + 118, 60, 20 }, nil, nil, "%D", 2, function(buf)
		self.defaultGemQuality = m_min(tonumber(buf) or 0, 23)
	end)
	self.controls.defaultQualityLabel = new("LabelControl"):LabelControl({ "RIGHT", self.controls.defaultQuality, "LEFT" }, { -4, 0, 0, 16 }, "^7Default gem quality:")
	self.controls.showSupportGemTypes = new("DropDownControl"):DropDownControl({ "TOPLEFT", self.controls.groupList, "BOTTOMLEFT" }, { optionInputsX, optionInputsY + 142, 170, 20 }, showSupportGemTypeList, function(index, value)
		self.showSupportGemTypes = value.show
	end)
	self.controls.showSupportGemTypesLabel = new("LabelControl"):LabelControl({ "RIGHT", self.controls.showSupportGemTypes, "LEFT" }, { -4, 0, 0, 16 }, "^7Show support gems:")
	self.controls.showLegacyGems = new("CheckBoxControl"):CheckBoxControl({ "TOPLEFT", self.controls.groupList, "BOTTOMLEFT" }, { optionInputsX, optionInputsY + 166, 20 }, "^7Show legacy gems:", function(state)
		self.showLegacyGems = state
	end)

	-- Socket group details
	if main.portraitMode then
		self.anchorGroupDetail = new("Control"):Control({ "TOPLEFT", self.controls.optionSection, "BOTTOMLEFT" }, { 0, 20, 0, 0 })
	else
		self.anchorGroupDetail = new("Control"):Control({ "TOPLEFT", self.controls.groupList, "TOPRIGHT" }, { 20, 0, 0, 0 })
	end
	self.anchorGroupDetail.shown = function()
		return self.displayGroup ~= nil
	end
	self.controls.groupLabel = new("EditControl"):EditControl({ "TOPLEFT", self.anchorGroupDetail, "TOPLEFT" }, { 0, 0, 380, 20 }, nil, "Label", "%c", 50, function(buf)
		self.displayGroup.label = buf
		self:ProcessSocketGroup(self.displayGroup)
		self:AddUndoState()
		self.build.buildFlag = true
	end)
	local function updateWeaponSet(set, state)
		if not state then
			local otherSetEnabled = false
			for otherSet = 1, self.build.itemsTab:GetWeaponSetCount() do
				otherSetEnabled = otherSetEnabled or otherSet ~= set and self.displayGroup["set" .. otherSet] ~= false
			end
			if not otherSetEnabled then
				self.controls["set" .. set .. "Enabled"].state = true
				return
			end
		end
		self.displayGroup["set" .. set] = state
		self:AddUndoState()
		self.build.buildFlag = true
	end
	local prevSetControl = self.anchorGroupDetail
	for set = 1, 3 do
		local anchor = set == 1 and { "TOPLEFT", prevSetControl, "TOPLEFT" } or { "LEFT", prevSetControl, "RIGHT" }
		local control = new("CheckBoxControl"):CheckBoxControl(anchor, set == 1 and { 42, 30, 20 } or { 50, 0, 20 }, "Set " .. set .. ":", function(state)
			updateWeaponSet(set, state)
		end)
		self.controls["set" .. set .. "Enabled"] = control
		prevSetControl = control
		control.label = function()
			local valid = true
			if self.displayGroup then
				if self:IsSocketGroupWeaponSetLocked(self.displayGroup) then
					valid = self.displayGroup["set" .. set]
				elseif not self.displayGroup.forcedBoth then
					valid = self:IsSocketGroupWeaponSetValid(self.displayGroup, set)
				end
			end
			return (valid and "" or colorCodes.NEGATIVE) .. "Set " .. set .. ":"
		end
		control.enabled = function()
			return self.displayGroup and not self:IsSocketGroupWeaponSetLocked(self.displayGroup) and not self.displayGroup.forcedBoth and self:IsSocketGroupWeaponSetValid(self.displayGroup, set)
		end
		control.tooltipFunc = function(tooltip)
			if self.displayGroup and self.displayGroup.forcedBoth then
				tooltip:Clear()
				tooltip:AddLine(16, "This skill reserves Spirit in all weapon sets and must be enabled in all sets.")
			elseif self.displayGroup and self:IsSocketGroupWeaponSetLocked(self.displayGroup) then
				tooltip:Clear()
				tooltip:AddLine(16, self.displayGroup.source == "Default Attack"
					and "Default attack skills can only be used in the weapon set that grants them."
					or "Skills granted by items in weapon slots can only be used in that item's weapon set.")
			elseif self.displayGroup and not self:IsSocketGroupWeaponSetValid(self.displayGroup, set) then
				tooltip:Clear()
				tooltip:AddLine(16, colorCodes.NEGATIVE .. "This skill cannot be used with the weapons equipped in Set " .. set .. ".")
			end
		end
	end
	self.controls.set3Enabled.shown = function()
		return self.build.itemsTab:GetWeaponSetCount() == 3
	end
	local function groupEnabledX()
		return self.controls.set3Enabled:IsShown() and 140 or 70
	end
	self.controls.groupEnabled = new("CheckBoxControl"):CheckBoxControl({ "LEFT", self.controls.set2Enabled, "RIGHT" }, { groupEnabledX, 0, 20 }, "Enabled:", function(state)
		self.displayGroup.enabled = state
		self:AddUndoState()
		self.build.buildFlag = true
	end)
	self.controls.groupEnabled.tooltipFunc = function(tooltip)
		if tooltip:CheckForUpdate(self.build.outputRevision, self.displayGroup) then
			if self.displayGroup then
				local calcFunc, calcBase = self.build.calcsTab:GetMiscCalculator(self.build)
				if calcFunc then
					self.displayGroup.enabled = not self.displayGroup.enabled
					local output = calcFunc()
					self.displayGroup.enabled = not self.displayGroup.enabled
					self.build:AddStatComparesToTooltip(tooltip, calcBase, output, self.displayGroup.enabled and "^7Disabling this group will give you:" or "^7Enabling this group will give you:")
				end
			end
		end
	end
	self.controls.includeInFullDPS = new("CheckBoxControl"):CheckBoxControl({ "LEFT", self.controls.groupEnabled, "RIGHT" }, { 145, 0, 20 }, "Include in Full DPS:", function(state)
		self.displayGroup.includeInFullDPS = state
		self:AddUndoState()
		self.build.buildFlag = true
	end)
	self.controls.groupCountLabel = new("LabelControl"):LabelControl({ "LEFT", self.controls.includeInFullDPS, "RIGHT" }, { 16, 0, 0, 16 }, "Count:")
	self.controls.groupCountLabel.shown = function()
		return self.displayGroup.source ~= nil
	end
	self.controls.groupCount = new("EditControl"):EditControl({ "LEFT", self.controls.groupCountLabel, "RIGHT" }, { 4, 0, 80, 20 }, nil, nil, "^%d.", 6, function(buf)
		self.displayGroup.groupCount = tonumber(buf) or 1
		self:AddUndoState()
		self.build.buildFlag = true
	end)
	self.controls.groupCount.shown = function()
		return self.displayGroup.source ~= nil
	end
	self.controls.sourceNote = new("LabelControl"):LabelControl({ "TOPLEFT", self.controls.groupLabel, "TOPLEFT" }, { 0, 58, 0, 16 })
	self.controls.sourceNote.shown = function()
		return self.displayGroup.explodeSources ~= nil
	end
	self.controls.sourceNote.label = function()
		local label
		if self.displayGroup.explodeSources then
			label = [[^7This is a special group created for the enemy explosion effect,
which comes from the following sources:]]
			for _, source in ipairs(self.displayGroup.explodeSources) do
				label = label .. "\n\t" .. colorCodes[source.rarity or "NORMAL"] .. (source.name or source.dn or "???")
			end
			label = label .. "^7\nYou cannot delete this group, but it will disappear if you lose the above sources."
		end
		return label
	end

	-- Scroll bar
	self.controls.scrollBarH = new("ScrollBarControl"):ScrollBarControl(nil, { 0, 0, 0, 18 }, 100, "HORIZONTAL", true)

	-- Initialise skill sets
	self.skillSets = { }
	self.skillSetOrderList = { 1 }
	self:CreateSkillSet(1)
	self:SetActiveSkillSet(1)

	-- Skill gem slots
	self.anchorGemSlots = new("Control"):Control({ "TOPLEFT", self.anchorGroupDetail, "TOPLEFT" }, { 0, 28 + 28 + 16, 0, 0 })
	self.gemSlots = { }
	self:CreateGemSlot(1)
	self.controls.gemNameHeader = new("LabelControl"):LabelControl({ "BOTTOMLEFT", self.gemSlots[1].nameSpec, "TOPLEFT" }, { 0, -2, 0, 16 }, "^7Gem name:")
	self.controls.gemLevelHeader = new("LabelControl"):LabelControl({ "BOTTOMLEFT", self.gemSlots[1].level, "TOPLEFT" }, { 0, -2, 0, 16 }, "^7Level:")
	self.controls.gemQualityHeader = new("LabelControl"):LabelControl({ "BOTTOMLEFT", self.gemSlots[1].quality, "TOPLEFT" }, { 0, -2, 0, 16 }, "^7Quality:")
	self.controls.gemCorruptHeader = new("LabelControl"):LabelControl({ "BOTTOMLEFT", self.gemSlots[1].corruptLevel, "TOPLEFT" }, { 0, -2, 0, 16 }, "^7Corrupt:")
	self.controls.gemEnableHeader = new("LabelControl"):LabelControl({ "BOTTOMLEFT", self.gemSlots[1].enabled, "TOPLEFT" }, { -16, -2, 0, 16 }, "^7Enabled:")
	self.controls.gemCountHeader = new("LabelControl"):LabelControl({ "BOTTOMLEFT", self.gemSlots[1].count, "TOPLEFT" }, { 18, -2, 0, 16 }, "^7Count:")
	return self
end

function SkillsTabClass:GetCorruptIndex(gemInstance)
	if gemInstance.corruptLevel == 1 then
		return 2  -- +1 to Gem Level
	elseif gemInstance.corruptLevel == -1 then
		return 4  -- -1 to Gem Level
	elseif gemInstance.corrupted == true then
		return 3  -- Corrupted
	else
		return 1  -- Not Corrupted
	end
end

-- IDs are unique across a build's skill sets. Deleting a group or undoing its
-- creation must not let a later group inherit an existing reference.
function SkillsTabClass:NewSocketGroupId()
	self.lastSocketGroupId = self.lastSocketGroupId + 1
	return self.lastSocketGroupId
end

local function readSocketGroupId(value)
	local id = tonumber(value)
	if id and id > 0 and id <= 0x7FFFFFFF and id % 1 == 0 then
		return id
	end
end

function SkillsTabClass:LoadSkill(node, skillSetId, groupId)
	if node.elem ~= "Skill" then
		return
	end

	local socketGroup = { id = groupId }
	socketGroup.enabled = node.attrib.active == "true" or node.attrib.enabled == "true"
	socketGroup.includeInFullDPS = node.attrib.includeInFullDPS and node.attrib.includeInFullDPS == "true"
	socketGroup.groupCount = tonumber(node.attrib.groupCount)
	socketGroup.label = node.attrib.label
	socketGroup.source = node.attrib.source
	-- Ordinary groups no longer expose a slot selector, but retain legacy slot data
	-- until CalcSetup migrates old same-slot supports into generated source groups.
	socketGroup.slot = node.attrib.slot
	socketGroup.set1 = node.attrib.set1 and node.attrib.set1 == "true"
	socketGroup.set2 = node.attrib.set2 and node.attrib.set2 == "true"
	if node.attrib.set3 then
		socketGroup.set3 = node.attrib.set3 == "true"
	elseif socketGroup.set1 == false or socketGroup.set2 == false then
		-- Saved before set 3 existed: enable set 3 if both previous sets were enabled
		socketGroup.set3 = false
	end
	socketGroup.mainActiveSkill = tonumber(node.attrib.mainActiveSkill) or 1
	socketGroup.mainActiveSkillCalcs = tonumber(node.attrib.mainActiveSkillCalcs) or 1
	socketGroup.gemList = { }
	for _, child in ipairs(node) do
		local gemInstance = { }
		gemInstance.nameSpec = sanitiseText(child.attrib.nameSpec or "")
		if child.attrib.gemId then
			local gemData
			local possibleVariants = self.build.data.gemsByGameId[child.attrib.gemId]
			if possibleVariants then
				-- If it is a known gem, try to determine which variant is used
				if child.attrib.variantId and possibleVariants[child.attrib.variantId] then
					-- New save format from 3.23 that stores the specific variation (transfiguration)
					gemData = possibleVariants[child.attrib.variantId]
				else
					-- If a gem has changed names between updates, assumed it's the first gem in the list
					for _, variant in pairs(possibleVariants) do
						gemData = variant
						break
					end
				end
			end
			if gemData then
				gemInstance.gemId = gemData.id
				gemInstance.skillId = gemData.grantedEffectId
				if gemData.nameSpec then
					gemInstance.nameSpec = gemData.nameSpec
				end
			end
		elseif child.attrib.skillId then
			local grantedEffect = self.build.data.skills[child.attrib.skillId]
			if grantedEffect then
				gemInstance.gemId = self.build.data.gemForSkill[grantedEffect]
				gemInstance.skillId = grantedEffect.id
				gemInstance.nameSpec = grantedEffect.name
			end
		end
		gemInstance.level = tonumber(child.attrib.level)
		gemInstance.quality = tonumber(child.attrib.quality)
		-- Optional author note for the PoE2 .build export (Shift+Right-Click on the gem to set).
		gemInstance.note = child.attrib.note
		gemInstance.enabled = not child.attrib.enabled and true or child.attrib.enabled == "true"
		gemInstance.enableGlobal1 = not child.attrib.enableGlobal1 or child.attrib.enableGlobal1 == "true"
		gemInstance.enableGlobal2 = child.attrib.enableGlobal2 == "true"
		gemInstance.count = tonumber(child.attrib.count) or 1
		gemInstance.statSet = { index = tonumber(child.attrib.statSetIndex) or 1 }
		gemInstance.statSetCalcs = { index = tonumber(child.attrib.statSetIndexCalcs) or 1 }
		gemInstance.skillPart = tonumber(child.attrib.skillPart)
		gemInstance.skillPartCalcs = tonumber(child.attrib.skillPartCalcs)
		gemInstance.skillStageCount = tonumber(child.attrib.skillStageCount)
		gemInstance.skillStageCountCalcs = tonumber(child.attrib.skillStageCountCalcs)
		gemInstance.skillMineCount = tonumber(child.attrib.skillMineCount)
		gemInstance.skillMineCountCalcs = tonumber(child.attrib.skillMineCountCalcs)
		gemInstance.skillMinion = child.attrib.skillMinion
		gemInstance.skillMinionCalcs = child.attrib.skillMinionCalcs
		gemInstance.skillMinionItemSet = tonumber(child.attrib.skillMinionItemSet)
		gemInstance.skillMinionItemSetCalcs = tonumber(child.attrib.skillMinionItemSetCalcs)
		gemInstance.skillMinionSkill = tonumber(child.attrib.skillMinionSkill)
		gemInstance.skillMinionSkillCalcs = tonumber(child.attrib.skillMinionSkillCalcs)
		gemInstance.corrupted = child.attrib.corrupted == "true"
		gemInstance.corruptLevel = tonumber(child.attrib.corruptLevel) or 0
		gemInstance.statSet = { }
		gemInstance.statSetCalcs = { }
		gemInstance.skillMinionSkillStatSetIndexLookup = { }
		gemInstance.skillMinionSkillStatSetIndexLookupCalcs = { }
		for _, child in ipairs(child) do
			if child.elem == "StatSetIndex" and child.attrib.grantedEffect then
				gemInstance.statSet[child.attrib.grantedEffect] = tonumber(child.attrib.index)
			elseif child.elem == "StatSetCalcsIndex" and child.attrib.grantedEffect then
				gemInstance.statSetCalcs[child.attrib.grantedEffect] = tonumber(child.attrib.index)
			elseif child.elem == "MinionSkillIndexLookup" and child.attrib.grantedEffect then
				gemInstance.skillMinionSkillStatSetIndexLookup[child.attrib.grantedEffect] = { }
				for _, map in ipairs(child) do
					gemInstance.skillMinionSkillStatSetIndexLookup[child.attrib.grantedEffect][tonumber(map.attrib.skillIndex)] = tonumber(map.attrib.statSetIndex)
				end
			elseif child.elem == "MinionSkillIndexLookupCalcs" and child.attrib.grantedEffect then
				gemInstance.skillMinionSkillStatSetIndexLookupCalcs[child.attrib.grantedEffect] = { }
				for _, map in ipairs(child) do
					gemInstance.skillMinionSkillStatSetIndexLookupCalcs[child.attrib.grantedEffect][tonumber(map.attrib.skillIndex)] = tonumber(map.attrib.statSetIndex)
				end
			end
		end

		t_insert(socketGroup.gemList, gemInstance)
	end
	if node.attrib.skillPart and socketGroup.gemList[1] then
		socketGroup.gemList[1].skillPart = tonumber(node.attrib.skillPart)
	end
	self:ProcessSocketGroup(socketGroup)
	if node.attrib.removed == "true" then
		local key = (node.attrib.removedSource or "") .. "\0" .. (node.attrib.removedSlot or "") .. "\0" .. (node.attrib.removedSkillId or "")
		self.skillSets[skillSetId].removedSocketGroupList[key] = socketGroup
	else
		t_insert(self.skillSets[skillSetId].socketGroupList, socketGroup)
	end
end

function SkillsTabClass:Load(xml, fileName)
	-- Reserve saved IDs before allocating replacements for missing or duplicate IDs.
	local groupIds, usedIds = { }, { }
	self.lastSocketGroupId = readSocketGroupId(xml.attrib.lastSocketGroupId) or 0
	for _, node in ipairs(xml) do
		for _, skill in ipairs(node.elem == "SkillSet" and node or { node }) do
			local id = skill.elem == "Skill" and readSocketGroupId(skill.attrib.id)
			if id and not usedIds[id] then
				groupIds[skill] = id
				usedIds[id] = true
				self.lastSocketGroupId = m_max(self.lastSocketGroupId, id)
			end
		end
	end
	self.activeSkillSetId = 0
	self.skillSets = { }
	self.skillSetOrderList = { }
	-- Handle legacy configuration settings when loading `defaultGemLevel`
	if xml.attrib.matchGemLevelToCharacterLevel == "true" then
		self.controls.defaultLevel:SelByValue("characterLevel", "gemLevel")
	elseif type(xml.attrib.defaultGemLevel) == "string" and tonumber(xml.attrib.defaultGemLevel) == nil then
		self.controls.defaultLevel:SelByValue(xml.attrib.defaultGemLevel, "gemLevel")
	else
		self.controls.defaultLevel:SelByValue("normalMaximum", "gemLevel")
	end
	self.defaultGemLevel = self.controls.defaultLevel:GetSelValueByKey("gemLevel")
	self.defaultGemQuality = m_max(m_min(tonumber(xml.attrib.defaultGemQuality) or 0, 23), 0)
	self.controls.defaultQuality:SetText(self.defaultGemQuality or "")
	if xml.attrib.sortGemsByDPS then
		self.sortGemsByDPS = xml.attrib.sortGemsByDPS == "true"
	end
	self.controls.sortGemsByDPS.state = self.sortGemsByDPS
	if xml.attrib.showLegacyGems then
		self.showLegacyGems = xml.attrib.showLegacyGems == "true"
	end
	self.controls.showLegacyGems.state = self.showLegacyGems
	self.controls.showSupportGemTypes:SelByValue(xml.attrib.showSupportGemTypes or "ALL", "show")
	self.controls.sortGemsByDPSFieldControl:SelByValue(xml.attrib.sortGemsByDPSField or "CombinedDPS", "type")
	self.showSupportGemTypes = self.controls.showSupportGemTypes:GetSelValueByKey("show")
	self.sortGemsByDPSField = self.controls.sortGemsByDPSFieldControl:GetSelValueByKey("type")
	for _, node in ipairs(xml) do
		if node.elem == "Skill" then
			-- Old format, initialize skill sets if needed
			if not self.skillSetOrderList[1] then
				self.skillSetOrderList[1] = 1
				self:CreateSkillSet(1)
			end
			self:LoadSkill(node, 1, groupIds[node])
		end

		if node.elem == "SkillSet" then
			local skillSet = self:CreateSkillSet(tonumber(node.attrib.id))
			skillSet.title = node.attrib.title
			t_insert(self.skillSetOrderList, skillSet.id)
			for _, subNode in ipairs(node) do
				self:LoadSkill(subNode, skillSet.id, groupIds[subNode])
			end
		end
	end
	self:SetActiveSkillSet(tonumber(xml.attrib.activeSkillSet) or 1)
	self:ResetUndo()
end

function SkillsTabClass:Save(xml)
	xml.attrib = {
		activeSkillSet = tostring(self.activeSkillSetId),
		lastSocketGroupId = tostring(self.lastSocketGroupId),
		defaultGemLevel = self.defaultGemLevel,
		defaultGemQuality = tostring(self.defaultGemQuality),
		sortGemsByDPS = tostring(self.sortGemsByDPS),
		showSupportGemTypes = self.showSupportGemTypes,
		sortGemsByDPSField = self.sortGemsByDPSField,
		showLegacyGems = tostring(self.showLegacyGems),
	}
	for _, skillSetId in ipairs(self.skillSetOrderList) do
		local skillSet = self.skillSets[skillSetId]
		local child = { elem = "SkillSet", attrib = { id = tostring(skillSetId), title = skillSet.title } }
		t_insert(xml, child)

		local socketGroups = { }
		for _, socketGroup in ipairs(skillSet.socketGroupList) do
			t_insert(socketGroups, { group = socketGroup })
		end
		local removedKeys = { }
		for key in pairs(skillSet.removedSocketGroupList or { }) do
			t_insert(removedKeys, key)
		end
		table.sort(removedKeys)
		for _, key in ipairs(removedKeys) do
			local source, slot, skillId = key:match("^(.-)%z(.-)%z(.*)$")
			t_insert(socketGroups, { group = skillSet.removedSocketGroupList[key], removed = true, source = source, slot = slot, skillId = skillId })
		end
		for _, entry in ipairs(socketGroups) do
			local socketGroup = entry.group
			local node = { elem = "Skill", attrib = {
				id = socketGroup.id and tostring(socketGroup.id),
				enabled = tostring(socketGroup.enabled),
				includeInFullDPS = tostring(socketGroup.includeInFullDPS),
				groupCount = socketGroup.groupCount ~= nil and tostring(socketGroup.groupCount),
				label = socketGroup.label,
				slot = socketGroup.slot,
				source = socketGroup.source,
				set1 = tostring(socketGroup.set1 ~= false),
				set2 = tostring(socketGroup.set2 ~= false),
				set3 = tostring(socketGroup.set3 ~= false),
				mainActiveSkill = tostring(socketGroup.mainActiveSkill),
				mainActiveSkillCalcs = tostring(socketGroup.mainActiveSkillCalcs),
				removed = entry.removed and "true" or nil,
				removedSource = entry.source,
				removedSlot = entry.slot,
				removedSkillId = entry.skillId,
			} }
			for _, gemInstance in ipairs(socketGroup.gemList) do
				local gemInfo =  { elem = "Gem", attrib = {
					nameSpec = gemInstance.nameSpec,
					skillId = gemInstance.skillId,
					gemId = gemInstance.gemData and gemInstance.gemData.gameId,
					variantId = gemInstance.gemData and gemInstance.gemData.variantId,
					level = tostring(gemInstance.level),
					quality = tostring(gemInstance.quality),
					enabled = tostring(gemInstance.enabled),
					enableGlobal1 = tostring(gemInstance.enableGlobal1),
					enableGlobal2 = tostring(gemInstance.enableGlobal2),
					count = tostring(gemInstance.count),
					statSetIndex = gemInstance.statSet and tostring(gemInstance.statSet.index),
					statSetIndexCalcs = gemInstance.statSetCalcs and tostring(gemInstance.statSetCalcs.index),
					skillPart = gemInstance.skillPart and tostring(gemInstance.skillPart),
					skillPartCalcs = gemInstance.skillPartCalcs and tostring(gemInstance.skillPartCalcs),
					skillStageCount = gemInstance.skillStageCount and tostring(gemInstance.skillStageCount),
					skillStageCountCalcs = gemInstance.skillStageCountCalcs and tostring(gemInstance.skillStageCountCalcs),
					skillMineCount = gemInstance.skillMineCount and tostring(gemInstance.skillMineCount),
					skillMineCountCalcs = gemInstance.skillMineCountCalcs and tostring(gemInstance.skillMineCountCalcs),
					skillMinion = gemInstance.skillMinion,
					skillMinionCalcs = gemInstance.skillMinionCalcs,
					skillMinionItemSet = gemInstance.skillMinionItemSet and tostring(gemInstance.skillMinionItemSet),
					skillMinionItemSetCalcs = gemInstance.skillMinionItemSetCalcs and tostring(gemInstance.skillMinionItemSetCalcs),
					skillMinionSkill = gemInstance.skillMinionSkill and tostring(gemInstance.skillMinionSkill),
					skillMinionSkillCalcs = gemInstance.skillMinionSkillCalcs and tostring(gemInstance.skillMinionSkillCalcs),
					corrupted = tostring(gemInstance.corrupted),
					corruptLevel = tostring(gemInstance.corruptLevel),
					note = (gemInstance.note and gemInstance.note ~= "") and gemInstance.note or nil,
				} }
				if gemInstance.statSet then
					for grantedEffect, index in pairs(gemInstance.statSet) do
						t_insert(gemInfo, { elem = "StatSetIndex", attrib = { grantedEffect = grantedEffect, index = tostring(index)}})
					end
				end
				if gemInstance.statSetCalcs then
					for grantedEffect, index in pairs(gemInstance.statSetCalcs) do
						t_insert(gemInfo, { elem = "StatSetCalcsIndex", attrib = { grantedEffect = grantedEffect, index = tostring(index)}})
					end
				end
				if gemInstance.skillMinionSkillStatSetIndexLookup then
					for grantedEffect, map in pairs(gemInstance.skillMinionSkillStatSetIndexLookup) do
						local minionSkillStatSetIndexLookup = { elem = "MinionSkillIndexLookup", attrib = { grantedEffect = grantedEffect }}
						for k,v in pairs(map) do
							t_insert(minionSkillStatSetIndexLookup, { elem = "MinionSkillIndexMap",  attrib = {
								skillIndex = tostring(k),
								statSetIndex = tostring(v)
							} } )
						end
						t_insert(gemInfo, minionSkillStatSetIndexLookup)
					end
				end
				if gemInstance.skillMinionSkillStatSetIndexLookupCalcs then
					for grantedEffect, map in pairs(gemInstance.skillMinionSkillStatSetIndexLookupCalcs) do
						local minionSkillStatSetIndexLookupCalcs = { elem = "MinionSkillIndexLookupCalcs", attrib = { grantedEffect = grantedEffect } }
						for k,v in pairs(map) do
							t_insert(minionSkillStatSetIndexLookupCalcs, { elem = "MinionSkillIndexMap",  attrib = {
								skillIndex = tostring(k),
								statSetIndex = tostring(v)
							} } )
						end
						t_insert(gemInfo, minionSkillStatSetIndexLookupCalcs)
					end
				end
				t_insert(node, gemInfo)
			end
			t_insert(child, node)
		end
	end
end

function SkillsTabClass:Draw(viewPort, inputEvents)
	local validity = self.weaponSetValidityCache and self.weaponSetValidityCache[self.displayGroup]
	local needsReconcile = self.weaponSetValidityRevision ~= self.build.outputRevision
		or self.displayGroup and not self:IsSocketGroupWeaponSetLocked(self.displayGroup) and not self.displayGroup.forcedBoth
		and not self:HasWeaponSetValidity(validity)
	if needsReconcile and self.displayGroup and self.build.calcsTab and self.build.calcsTab.mainEnv
		and self:ReconcileSocketGroupWeaponSets(self.build.calcsTab.mainEnv, self.displayGroup) then
		self.build.buildFlag = true
	end
	self.x = viewPort.x
	self.y = viewPort.y
	self.width = viewPort.width
	self.height = viewPort.height
	self.controls.scrollBarH.width = viewPort.width
	self.controls.scrollBarH.x = viewPort.x
	self.controls.scrollBarH.y = viewPort.y + viewPort.height - 18

	do
		local maxX = self.controls.gemCountHeader:GetPos() + self.controls.gemCountHeader:GetSize() + 25
		local contentWidth = maxX - self.x
		self.controls.scrollBarH:SetContentDimension(contentWidth, viewPort.width)
	end
	self.x = self.x - self.controls.scrollBarH.offset

	for _, event in ipairs(inputEvents) do
		if event.type == "KeyDown" then
			if event.key == "z" and IsKeyDown("CTRL") then
				self:Undo()
				self.build.buildFlag = true
			elseif event.key == "y" and IsKeyDown("CTRL") then
				self:Redo()
				self.build.buildFlag = true
			elseif event.key == "v" and IsKeyDown("CTRL") then
				self:PasteSocketGroup()
			end
		end
	end
	self:ProcessControlsInput(inputEvents, viewPort)
	for _, event in ipairs(inputEvents) do
		if event.type == "KeyUp" then
			if self.controls.scrollBarH:IsScrollDownKey(event.key) then
				self.controls.scrollBarH:Scroll(1)
			elseif self.controls.scrollBarH:IsScrollUpKey(event.key) then
				self.controls.scrollBarH:Scroll(-1)
			end
		end
	end

	main:DrawBackground(viewPort)

	local newSetList = { }
	for index, skillSetId in ipairs(self.skillSetOrderList) do
		local skillSet = self.skillSets[skillSetId]
		t_insert(newSetList, skillSet.title or "Default")
		if skillSetId == self.activeSkillSetId then
			self.controls.setSelect.selIndex = index
		end
	end
	self.controls.setSelect:SetList(newSetList)

	if main.portraitMode then
		self.anchorGroupDetail:SetAnchor("TOPLEFT",self.controls.optionSection,"BOTTOMLEFT", 0, 20)
	else
		self.anchorGroupDetail:SetAnchor("TOPLEFT",self.controls.groupList,"TOPRIGHT", 20, 0)
	end

	self:UpdateGemSlots()

	self:DrawControls(viewPort)
end

function SkillsTabClass:CopySocketGroup(socketGroup)
	local skillText = ""
	if socketGroup.label and socketGroup.label:match("%S") then
		skillText = skillText .. "Label: " .. socketGroup.label .. "\r\n"
	end
	skillText = skillText .. "Weapon Set: " .. self:GetSocketGroupWeaponSetLabel(socketGroup) .. "\r\n"
	for _, gemInstance in ipairs(socketGroup.gemList) do
		skillText = skillText .. string.format(
			"%s %d/%d %s %s%s\r\n",
			gemInstance.nameSpec,
			gemInstance.level,
			gemInstance.quality,
			gemInstance.enabled and "" or "DISABLED",
			string.format("%g", gemInstance.count or 1),
			gemInstance.corrupted and (" C" .. ((gemInstance.corruptLevel or 0) ~= 0 and ((gemInstance.corruptLevel > 0 and "+" or "") .. gemInstance.corruptLevel) or "")) or ""
		)
	end
	Copy(skillText)
end

--- Parses pasted socketGroup or custom test string to generate new socketGroup
--- @param testInput string? optional string input mainly used for tests
---
--- **Expected `testInput` Format:**
--- ```text
--- [Label: <Group Label>] (Optional)
--- [Slot: <Equipment Slot>] (Optional)
--- [skillId:<id>] <Skill Name> <Level>/<Quality> [STATE] <Count> [C] [+/-CorruptLevel]
--- ```
--- `skillId` is only needed if skill name is not unique
--- `STATE` only used to disable gem via `DISABLED`
---
--- **Example lines:**
--- * `"skillId:LightningSpearPlayer Lightning Spear 20/7 2 C +1"` (Level 20, 7 Quality Lightning Spear, with +1 Level Corruption and Count set to 2 )
--- * `"RhoaMountPlayer Rhoa Mount 10/0 DISABLED 1"` (Level 10, 0 quality Rhoa Mount with count 1 that has been disabled)
function SkillsTabClass:PasteSocketGroup(testInput)
	local skillText = sanitiseText(Paste() or testInput)
	if skillText then
		local newGroup = { label = "", enabled = true, gemList = { } }
		local label = skillText:match("Label: (%C+)")
		if label then
			newGroup.label = label
		end
		local slot = skillText:match("Slot: (%C+)")
		if slot then
			newGroup.slot = slot
		end
		local weaponSets = skillText:match("Weapon Set: Sets? ([%d, ]+)")
		if weaponSets then
			for set = 1, 3 do
				newGroup["set" .. set] = weaponSets:match(tostring(set)) ~= nil
			end
		end
		for line in skillText:gmatch("([^\r\n]+)") do
			local currentLine = line -- reassignment to local var to avoid modifying iter var
			
			-- Check if specific skillId was provided via `testInput`
			local skillId = currentLine:match("^skillId:(%w+) ")
			if skillId then
				currentLine = currentLine:gsub("^skillId:%w+ ", "")
			end

			local nameSpec, level, quality, state, count, cFlag, cLevel =
				currentLine:match("^([ %a':%-]+) (%d+)/(%d+)%s*(%u*)%s+([%d%.]+)%s*(C?)([+%-]?%d*)%s*$")

			-- Ignore invalid or mismatched skillId
			if skillId and not (self.build.data.skills[skillId] and self.build.data.skills[skillId].baseTypeName == nameSpec) then
				skillId = nil
			end
			if nameSpec then
				local skillMinion = nil
				local skillMinionCalcs = nil
				local minionName = nil
				local minionList = nil

				if nameSpec:find("Spectre") then
					minionName = nameSpec:match(": (.+)")
					nameSpec = "Summon Spectre"
					minionList = self.build.spectreList
				elseif nameSpec:find("Companion") then
					minionName = nameSpec:match(": (.+)")
					nameSpec = "Tamed Companion"
					minionList = self.build.beastList
				end

				-- Search for the minion if we found a spectre or companion
				if minionName then
					for id, spectre in pairs(data.spectres) do
						if spectre.name == minionName then
							if not isValueInArray(minionList, id) then
								t_insert(minionList, id)
							end
							skillMinion = id
							skillMinionCalcs = id
							break
						end
					end
				end

				t_insert(newGroup.gemList, {
					nameSpec = nameSpec,
					level = tonumber(level) or 20,
					quality = tonumber(quality) or 0,
					enabled = state ~= "DISABLED",
					count = tonumber(count) or 1,
					corrupted = cFlag == "C",
					corruptLevel = tonumber(cLevel) or 0,
					enableGlobal1 = true,
					enableGlobal2 = true,
					skillMinion = skillMinion,
					skillMinionCalcs = skillMinionCalcs,
					skillId = skillId
				})
			end
		end
		if #newGroup.gemList > 0 then
			-- Copied groups only store names. Item skills are excluded from normal gem search.
			local first = newGroup.gemList[1]
			if not first.skillId then
				local set = self:GetSocketGroupWeaponSet(newGroup)
				for _, group in ipairs(self.socketGroupList) do
					local gem = group.gemList[1]
					if group.source == "Default Attack" and group["set" .. set] and gem and gem.nameSpec == first.nameSpec then
						if first.skillId then
							first.skillId = nil -- Ambiguous within this set.
							break
						end
						first.skillId = gem.skillId
					end
				end
			end
			t_insert(self.socketGroupList, newGroup)
			self.controls.groupList.selIndex = #self.socketGroupList
			self.controls.groupList.selValue = newGroup
			self:SetDisplayGroup(newGroup)
			self:AddUndoState()
			self.build.buildFlag = true
		end
	end
end

local function isGeneratedSourceGem(socketGroup, index)
	return index == 1 and socketGroup and (socketGroup.source or socketGroup.sourceItem or socketGroup.sourceNode)
end

-- Create the controls for editing the gem at a given index
function SkillsTabClass:CreateGemSlot(index)
	local slot = { }
	self.gemSlots[index] = slot

	local function deleteGem()
		t_remove(self.displayGroup.gemList, index)
		for index2 = index, #self.displayGroup.gemList do
			-- Update the other gem slot controls
			local gemInstance = self.displayGroup.gemList[index2]
			self.gemSlots[index2].nameSpec:SetText(gemInstance.nameSpec)
			self.gemSlots[index2].level:SetText(gemInstance.level)
			self.gemSlots[index2].quality:SetText(gemInstance.quality)
			self.gemSlots[index2].enabled.state = gemInstance.enabled
			self.gemSlots[index2].enableGlobal1.state = gemInstance.enableGlobal1
			self.gemSlots[index2].enableGlobal2.state = gemInstance.enableGlobal2
			self.gemSlots[index2].count:SetText(gemInstance.count or 1)
			self.gemSlots[index2].corruptLevel.selIndex = self:GetCorruptIndex(gemInstance)
		end
		self:AddUndoState()
		self.build.buildFlag = true
	end
	-- Delete gem
	slot.delete = new("ButtonControl"):ButtonControl(nil, { 0, 0, 20, 20 }, "x", function()
		return deleteGem()
	end)
	if index == 1 then
		slot.delete:SetAnchor("TOPLEFT", self.anchorGemSlots, "TOPLEFT", 0, 0)
	else
		local prevSlot = self.gemSlots[index-1]
		slot.delete:SetAnchor("TOPLEFT", prevSlot.delete, "BOTTOMLEFT", 0, function()
			return (prevSlot.enableGlobal1:IsShown() or prevSlot.enableGlobal2:IsShown()) and 24 or 2
		end)
	end
	slot.delete.shown = function()
		return index <= #self.displayGroup.gemList + 1 and self.displayGroup.explodeSources == nil
	end
	slot.delete.enabled = function()
		if isGeneratedSourceGem(self.displayGroup, index) then
			return false
		end
		return index <= #self.displayGroup.gemList
	end
	slot.delete.tooltipText = "Remove this gem."
	self.controls["gemSlot"..index.."Delete"] = slot.delete

	-- Gem name specification
	slot.nameSpec = new("GemSelectControl"):GemSelectControl({ "LEFT", slot.delete, "RIGHT" }, { 2, 0, 300, 20 }, self, index, function(gemId, addUndo, focusLost, bufMatchesGem)
		if not self.displayGroup then
			return
		end
		local gemInstance = self.displayGroup.gemList[index]
		if not gemInstance then
			if not gemId then
				return
			end
			gemInstance = {
				nameSpec = "",
				level = 1,
				quality = self.defaultGemQuality or 0,
				enabled = true,
				enableGlobal1 = true,
				enableGlobal2 = true,
				count = 1,
				new = true,
				corrupted = false,
				corruptLevel = 0,
			}
			self.displayGroup.gemList[index] = gemInstance
			slot.level:SetText(gemInstance.level)
			slot.quality:SetText(gemInstance.quality)
			slot.corruptLevel.selIndex = self:GetCorruptIndex(gemInstance)
			slot.enabled.state = true
			slot.enableGlobal1.state = true
			slot.enableGlobal2.state = true
			slot.count:SetText(gemInstance.count)
		elseif focusLost and not bufMatchesGem then
			return deleteGem()
		elseif gemId == gemInstance.gemId then
			if addUndo then
				self:AddUndoState()
			end
			-- Only rebuild if partial typing changed the gem without rebuilding
			if bufMatchesGem and slot.unbuiltGemChange then
				slot.unbuiltGemChange = nil
				self.build.buildFlag = true
			end
			return
		end
		gemInstance.gemId = gemId
		gemInstance.skillId = nil
		self:ProcessSocketGroup(self.displayGroup)
		-- New gems need to be constrained by ProcessGemLevel
		gemInstance.level = self:ProcessGemLevel(gemInstance.gemData)
		gemInstance.naturalMaxLevel = gemInstance.level
		-- Gem changed, update the list and default the quality id
		slot.level:SetText(gemInstance.level)
		if self.defaultCorruptionLevel == 1 then
			slot.corruptLevel.selIndex = 2
			gemInstance.corrupted = true
			gemInstance.corruptLevel = 1
		end
		slot.count:SetText(gemInstance.count or 1)
		if addUndo then
			self:AddUndoState()
		end
		if bufMatchesGem then
			slot.unbuiltGemChange = nil
			self.build.buildFlag = true
		else
			slot.unbuiltGemChange = true
		end
	end, true)
	slot.nameSpec.enabled = function()
		return not isGeneratedSourceGem(self.displayGroup, index)
	end
	slot.nameSpec:AddToTabGroup(self.controls.groupLabel)
	self.controls["gemSlot"..index.."Name"] = slot.nameSpec

	-- Gem level
	slot.level = new("EditControl"):EditControl({ "LEFT", slot.nameSpec, "RIGHT" }, { 2, 0, 60, 20 }, nil, nil, "%D", 2, function(buf)
		local gemInstance = self.displayGroup.gemList[index]
		if not gemInstance then
			gemInstance = { nameSpec = "", level = self.defaultGemLevel or 20, quality = self.defaultGemQuality or 0, enabled = true, enableGlobal1 = true, enableGlobal2 = true, count = 1, new = true, corruptLevel = 0, corrupted = false }
			self.displayGroup.gemList[index] = gemInstance
			slot.quality:SetText(gemInstance.quality)
			slot.enabled.state = true
			slot.enableGlobal1.state = true
			slot.count:SetText(gemInstance.count)
			slot.corruptLevel = self:GetCorruptIndex(gemInstance)
		end
		gemInstance.level = tonumber(buf) or self.displayGroup.gemList[index].naturalMaxLevel or self:ProcessGemLevel(gemInstance.gemData) or 20
		self:ProcessSocketGroup(self.displayGroup)
		self:AddUndoState()
		self.build.buildFlag = true
	end)
	slot.level:AddToTabGroup(self.controls.groupLabel)
	slot.level.enabled = function()
		if isGeneratedSourceGem(self.displayGroup, index) then
			return false
		end
		return index <= #self.displayGroup.gemList
	end
	self.controls["gemSlot"..index.."Level"] = slot.level

	-- Gem quality
	slot.quality = new("EditControl"):EditControl({ "LEFT", slot.level, "RIGHT" }, { 2, 0, 60, 20 }, nil, nil, "%D", 2, function(buf)
		local gemInstance = self.displayGroup.gemList[index]
		if not gemInstance then
			gemInstance = { nameSpec = "", level = self.defaultGemLevel or 20, quality = self.defaultGemQuality or 0, enabled = true, enableGlobal1 = true, enableGlobal2 = true, count = 1, new = true, corruptLevel = 0, corrupted = false }
			self.displayGroup.gemList[index] = gemInstance
			slot.level:SetText(gemInstance.level)
			slot.enabled.state = true
			slot.enableGlobal1.state = true
			slot.count:SetText(gemInstance.count)
			slot.corruptLevel = self:GetCorruptIndex(gemInstance)
		end
		gemInstance.quality = tonumber(buf) or self.defaultGemQuality or 0
		self:ProcessSocketGroup(self.displayGroup)
		self:AddUndoState()
		self.build.buildFlag = true
	end)
	slot.quality.tooltipFunc = function(tooltip)
		-- Reset the tooltip
		tooltip:Clear()
		-- Get the gem instance from the skills
		local gemInstance = self.displayGroup.gemList[index]
		if not gemInstance then
			return
		end
		local gemData = gemInstance.gemData
		-- gem data may not be initialized yet, or the quality may be nil, which happens when just floating over the dropdown
		if not gemData then
			return
		end
		local includeAltQualityStats = self.build.calcsTab.mainEnv.modDB:Flag(nil, "GemlingQuality")
		local hasQualityStats = function(grantedEffect)
			return grantedEffect and (
				(grantedEffect.qualityStats and #grantedEffect.qualityStats > 0) or
				(includeAltQualityStats and grantedEffect.altQualityStats and #grantedEffect.altQualityStats > 0)
			)
		end
		local getQualityStats = function(grantedEffect)
			local qualityStats = { }
			for _, stat in ipairs(grantedEffect.qualityStats or { }) do
				qualityStats[#qualityStats + 1] = { stat = stat[1], value = stat[2], statSetIndexes = stat[3], color = colorCodes.MAGIC }
			end
			if includeAltQualityStats then
				for _, stat in ipairs(grantedEffect.altQualityStats or { }) do
					qualityStats[#qualityStats + 1] = { stat = stat[1], value = stat[2], statSetIndexes = stat[3], color = colorCodes.ENCHANTED }
				end
			end
			return qualityStats
		end
		-- Function for both granted effect and secondary such as vaal
		local addQualityLines = function(qualityList, grantedEffect)
			if #qualityList > 0 then
				if grantedEffect.name == "" then
					tooltip:AddLine(18, colorCodes.GEM..grantedEffect.statSets[1].label)
				else
					tooltip:AddLine(18, colorCodes.GEM..grantedEffect.name)
				end
				-- Hardcoded to use 20% quality instead of grabbing from gem, this is for consistency and so we always show something
				tooltip:AddLine(16, colorCodes.NORMAL.."At +20% Quality:")
				for _, qual in ipairs(qualityList) do
					-- Do the stats one at a time because we're not guaranteed to get the descriptions in the same order we look at them here
					local stats = { }
					stats[qual.stat] = qual.value * 20
					local statSet = grantedEffect.statSets[(qual.statSetIndexes[1] or 0) + 1] or grantedEffect.statSets[1]
					local descriptions, lineMap = self.build.data.describeStats(stats, statSet.statDescriptionScope, true)
					-- line may be nil if the value results in no line due to not being enough quality
					for _, line in ipairs(descriptions) do
						if line then
							local statName = lineMap[line] or qual.stat
							-- Check if we have a handler for the mod in the gem's statMap or in the shared stat map for skills
							if statSet.statMap[statName] or self.build.data.skillStatMap[statName] then
								tooltip:AddLine(16, qual.color..line)
							else
								local line = colorCodes.UNSUPPORTED..line
								line = main.notSupportedModTooltips and (line .. main.notSupportedTooltipText) or line
								tooltip:AddLine(16, line)
							end
						end
					end
				end
			end
		end
		local qualityStatsShown = false
		if hasQualityStats(gemData.grantedEffect) then
			addQualityLines(getQualityStats(gemData.grantedEffect), gemData.grantedEffect)
			qualityStatsShown = true
		end
		for _, effect in ipairs(gemData.additionalGrantedEffects or { }) do
			if hasQualityStats(effect) then
				if qualityStatsShown then
					tooltip:AddSeparator(10)
				end
				addQualityLines(getQualityStats(effect), effect)
				qualityStatsShown = true
			end
		end
		-- Add stat comparisons for hovered quality (based on set quality)
		if qualityStatsShown and self.displayGroup.gemList[index] then
			local calcFunc, calcBase = self.build.calcsTab:GetMiscCalculator(self.build)
			if calcFunc then
				local storedQuality = self.displayGroup.gemList[index].quality
				self.displayGroup.gemList[index].quality = 20
				local output = calcFunc()
				self.displayGroup.gemList[index].quality = storedQuality
				tooltip:AddSeparator(10)
				self.build:AddStatComparesToTooltip(tooltip, calcBase, output, "^7Setting to 20 quality will give you:")
			end
		end
	end
	slot.quality:AddToTabGroup(self.controls.groupLabel)
	slot.quality.enabled = function()
		if isGeneratedSourceGem(self.displayGroup, index) then
			return false
		end
		return index <= #self.displayGroup.gemList
	end
	self.controls["gemSlot"..index.."Quality"] = slot.quality

	-- Enable gem
	slot.enabled = new("CheckBoxControl"):CheckBoxControl({ "LEFT", slot.quality, "RIGHT" }, { 18, 0, 20 }, nil, function(state)
		local gemInstance = self.displayGroup.gemList[index]
		if not gemInstance then
			gemInstance = { nameSpec = "", level = self.defaultGemLevel or 20, quality = self.defaultGemQuality or 0, enabled = true, enableGlobal1 = true, enableGlobal2 = true, count = 1, new = true, corruptLevel = 0, corrupted = false }
			self.displayGroup.gemList[index] = gemInstance
			slot.level:SetText(gemInstance.level)
			slot.quality:SetText(gemInstance.quality)
			slot.count:SetText(gemInstance.count)
			slot.corruptLevel = self:GetCorruptIndex(gemInstance)
		end
		if not gemInstance.gemData.vaalGem then
			slot.enableGlobal1.state = true
			gemInstance.enableGlobal1 = true
			slot.enableGlobal2.state = true
			gemInstance.enableGlobal2 = true
		end
		gemInstance.enabled = state
		self:ProcessSocketGroup(self.displayGroup)
		self:AddUndoState()
		self.build.buildFlag = true
	end)
	slot.enabled.tooltipFunc = function(tooltip)
		if tooltip:CheckForUpdate(self.build.outputRevision, self.displayGroup) then
			if self.displayGroup.gemList[index] then
				local calcFunc, calcBase = self.build.calcsTab:GetMiscCalculator(self.build)
				if calcFunc then
					self.displayGroup.gemList[index].enabled = not self.displayGroup.gemList[index].enabled
					local output = calcFunc()
					self.displayGroup.gemList[index].enabled = not self.displayGroup.gemList[index].enabled
					self.build:AddStatComparesToTooltip(tooltip, calcBase, output, self.displayGroup.gemList[index].enabled and "^7Disabling this gem will give you:" or "^7Enabling this gem will give you:")
				end
			end
		end
	end
	slot.enabled.enabled = function()
		if isGeneratedSourceGem(self.displayGroup, index) then
			return false
		end
		return index <= #self.displayGroup.gemList
	end
	self.controls["gemSlot"..index.."Enable"] = slot.enabled

	-- Count gem
	slot.count = new("EditControl"):EditControl({ "LEFT", slot.enabled, "RIGHT" }, { 18, 0, 80, 20 }, nil, nil, "^%d.", 5, function(buf)
		local gemInstance = self.displayGroup.gemList[index]
		if not gemInstance then
			gemInstance = { nameSpec = "", level = self.defaultGemLevel or 20, quality = self.defaultGemQuality or 0, enabled = true, enableGlobal1 = true, count = 1, new = true, corruptLevel = 0, corrupted = false }
			self.displayGroup.gemList[index] = gemInstance
			slot.level:SetText(gemInstance.level)
			slot.quality:SetText(gemInstance.quality)
			slot.enabled.state = true
			slot.enableGlobal1.state = true
			slot.corruptLevel = self:GetCorruptIndex(gemInstance)
		end
		gemInstance.count = tonumber(buf) or 1
		self:ProcessSocketGroup(self.displayGroup)
		self:AddUndoState()
		self.build.buildFlag = true
	end)
	slot.count.shown = function()
		if isGeneratedSourceGem(self.displayGroup, index) then
			return false
		end
		local gemInstance = self.displayGroup and self.displayGroup.gemList[index]
		if gemInstance then
			local grantedEffectList = gemInstance.gemData and gemInstance.gemData.grantedEffectList or { gemInstance.grantedEffect }
			for index, grantedEffect in ipairs(grantedEffectList) do
				if not grantedEffect.support and not grantedEffect.hideFromSideBar and (not grantedEffect.hasGlobalEffect or gemInstance["enableGlobal"..index]) then
					return true
				end
			end
		end
		return false
	end
	slot.count.tooltipFunc = function(tooltip)
		if tooltip:CheckForUpdate(self.build.outputRevision, self.displayGroup) then
			tooltip:AddLine(16, "^8Note: `count` numeric value scales the DPS of associated skill by a scalar.")
			tooltip:AddLine(16, "^8To be used with totems, minions, shot-gunning of projectiles (e.g., VD, magma-orbs),")
			tooltip:AddLine(16, "^8multi-hit projectiles (e.g. ball-lightning), traps, mines.")
		end
	end
	slot.count.enabled = function()
		if isGeneratedSourceGem(self.displayGroup, index) then
			return false
		end
		return index <= #self.displayGroup.gemList
	end
	self.controls["gemSlot"..index.."Count"] = slot.count

	slot.corruptLevel = new("DropDownControl"):DropDownControl({ "LEFT", slot.count, "RIGHT" }, { 18, 0, 140, 20 }, corruptOption, function(indexSel, value)
		local gemInstance = self.displayGroup.gemList[index]
		if not gemInstance then
			gemInstance = { nameSpec = "", level = 20, quality = 0, enabled = true, enableGlobal1 = true, count = 1, new = true, corruptLevel = 0, corrupted = false }
			self.displayGroup.gemList[index] = gemInstance
			slot.level:SetText(gemInstance.level)
			slot.quality:SetText(gemInstance.quality)
			slot.enabled.state = true
			slot.enableGlobal1.state = true
		end
		gemInstance.corruptLevel = value.level
		gemInstance.corrupted = (value.label ~= "Not Corrupted")
		slot.corruptLevel.selIndex = indexSel
		self:ProcessSocketGroup(self.displayGroup)
		self:AddUndoState()
		self.build.buildFlag = true
	end)

	slot.corruptLevel.shown = function()
		local gemInstance = self.displayGroup and self.displayGroup.gemList[index]
		if gemInstance then
			local activeGrantedEffect = gemInstance.grantedEffect or gemInstance.gemData and gemInstance.gemData.grantedEffect
			if gemInstance.fromItem or gemInstance.fromTree or activeGrantedEffect and (activeGrantedEffect.fromItem or activeGrantedEffect.fromTree) then
				return false
			end
			local grantedEffectList = gemInstance.gemData and gemInstance.gemData.grantedEffectList or { gemInstance.grantedEffect }
			for index, grantedEffect in ipairs(grantedEffectList) do
				if not grantedEffect.support and not grantedEffect.hideFromSideBar and (not grantedEffect.hasGlobalEffect or gemInstance["enableGlobal"..index]) then
					return true
				end
			end
		end
		return false
	end

	slot.corruptLevel.enabled = function()
		return index <= #self.displayGroup.gemList
	end

	self.controls["gemSlot"..index.."CorruptLevel"] = slot.corruptLevel

	-- Parser/calculator error message
	slot.errMsg = new("LabelControl"):LabelControl({ "LEFT", slot.count, "RIGHT" }, { 2, 2, 0, 16 }, function()
		local gemInstance = self.displayGroup and self.displayGroup.gemList[index]
		return "^1"..(gemInstance and gemInstance.errMsg or "")
	end)
	self.controls["gemSlot"..index.."ErrMsg"] = slot.errMsg

	-- Enable global-effect skill 1
	slot.enableGlobal1 = new("CheckBoxControl"):CheckBoxControl({ "TOPLEFT", slot.delete, "BOTTOMLEFT" }, { 0, 2, 20 }, "", function(state)
		local gemInstance = self.displayGroup.gemList[index]
		gemInstance.enableGlobal1 = state
		self:AddUndoState()
		self.build.buildFlag = true
	end)
	slot.enableGlobal1.shown = function()
		local gemInstance = self.displayGroup and self.displayGroup.gemList[index]
		return gemInstance and gemInstance.gemData and gemInstance.gemData.vaalGem and gemInstance.gemData.grantedEffectList[1] and not gemInstance.gemData.grantedEffectList[1].support
	end
	slot.enableGlobal1.x = function()
		return self:IsShown() and (DrawStringWidth(16, "VAR", slot.enableGlobal1:GetProperty("label")) + 5) or 0
	end
	slot.enableGlobal1.label = function()
		return "Enable "..self.displayGroup.gemList[index].gemData.grantedEffectList[1].name..":"
	end
	self.controls["gemSlot"..index.."EnableGlobal1"] = slot.enableGlobal1

	-- Enable global-effect skill 2
	slot.enableGlobal2 = new("CheckBoxControl"):CheckBoxControl({ "LEFT", slot.enableGlobal1, "RIGHT", true }, { 0, 0, 20 }, "", function(state)
		local gemInstance = self.displayGroup.gemList[index]
		gemInstance.enableGlobal2 = state
		self:AddUndoState()
		self.build.buildFlag = true
	end)
	slot.enableGlobal2.shown = function()
		local gemInstance = self.displayGroup and self.displayGroup.gemList[index]
		return gemInstance and gemInstance.gemData and gemInstance.gemData.vaalGem and gemInstance.gemData.grantedEffectList[2] and not gemInstance.gemData.grantedEffectList[2].support
	end
	slot.enableGlobal2.x = function()
		return self:IsShown() and (DrawStringWidth(16, "VAR", slot.enableGlobal2:GetProperty("label")) + 12) or 0
	end
	slot.enableGlobal2.label = function()
		return "Enable "..self.displayGroup.gemList[index].gemData.grantedEffectList[2].name..":"
	end
	self.controls["gemSlot"..index.."EnableGlobal2"] = slot.enableGlobal2
end

-- Update the gem slot controls to reflect the currently displayed socket group
function SkillsTabClass:UpdateGemSlots()
	if not self.displayGroup then
		return
	end
	self:EnsureSocketGroupDisplaySkills(self.displayGroup)
	for slotIndex = 1, #self.displayGroup.gemList + 1 do
		if not self.gemSlots[slotIndex] then
			self:CreateGemSlot(slotIndex)
		end
		local slot = self.gemSlots[slotIndex]
		if slotIndex == #self.displayGroup.gemList + 1 then
			slot.nameSpec:SetText("")
			slot.level:SetText("")
			slot.quality:SetText("")
			slot.enabled.state = false
			slot.count:SetText(1)
			slot.corruptLevel.selIndex = 1
		else
			local gemInstance = self.displayGroup.gemList[slotIndex]
			slot.nameSpec.inactiveCol = gemInstance.color
			if isGeneratedSourceGem(self.displayGroup, slotIndex) and tonumber(slot.level.buf) ~= gemInstance.level then
				slot.level:SetText(gemInstance.level)
			end
		end
	end
	self:UpdateGlobalGemCountAssignments()
end

-- Find the skill gem matching the given specification
function SkillsTabClass:FindSkillGem(nameSpec)
	-- Search for gem name using increasingly broad search patterns
	local patternList = {
		"^ "..nameSpec:gsub("%a", function(a) return "["..a:upper()..a:lower().."]" end).."$", -- Exact match (case-insensitive)
		"^"..nameSpec:gsub("%a", " %0%%l+").."$", -- Simple abbreviation ("CtF" -> "Cold to Fire")
		"^ "..nameSpec:gsub(" ",""):gsub("%l", "%%l*%0").."%l+$", -- Abbreviated words ("CldFr" -> "Cold to Fire")
		"^"..nameSpec:gsub(" ",""):gsub("%a", ".*%0"), -- Global abbreviation ("CtoF" -> "Cold to Fire")
		"^"..nameSpec:gsub(" ",""):gsub("%a", function(a) return ".*".."["..a:upper()..a:lower().."]" end), -- Case insensitive global abbreviation ("ctof" -> "Cold to Fire")
	}
	for i, pattern in ipairs(patternList) do
		local foundGemData
		for gemId, gemData in pairs(self.build.data.gems) do
			if not gemData.uniqueTriggered and not gemData.grantedEffect.fromItem and not gemData.grantedEffect.fromTree and (" "..gemData.name):match(pattern) then
				if foundGemData then
					return "Ambiguous gem name '" .. nameSpec .. "': matches '" .. foundGemData.name .. "', '" .. gemData.name .. "'"
				end
				foundGemData = gemData
			end
		end
		if foundGemData then
			return nil, foundGemData
		end
	end
	return "Unrecognised gem name '" .. nameSpec .. "'"
end

function SkillsTabClass:ProcessGemLevel(gemData)
	if not gemData then
		return 1
	end
	local grantedEffect = gemData.grantedEffect
	local naturalMaxLevel = gemData.naturalMaxLevel
	if self.defaultGemLevel == "awakenedMaximum" then
		return naturalMaxLevel + 1
	elseif self.defaultGemLevel == "corruptedMaximum" then
		if grantedEffect.plusVersionOf then
			return naturalMaxLevel
		else
			self.defaultCorruptionLevel = 1
			self.defaultCorruptionState = true
			return naturalMaxLevel
		end
	elseif self.defaultGemLevel == "normalMaximum" then
			self.defaultCorruptionLevel = 0
			self.defaultCorruptionState = false
		return naturalMaxLevel
	else -- self.defaultGemLevel == "characterLevel"
		self.defaultCorruptionLevel = 0
		self.defaultCorruptionState = false
		local maxGemLevel = naturalMaxLevel
		if not grantedEffect.levels[maxGemLevel] then
			maxGemLevel = #grantedEffect.levels
		end
		local characterLevel = self.build and self.build.characterLevel or 1
		for gemLevel = maxGemLevel, 1, -1 do
			if grantedEffect.levels[gemLevel].levelRequirement <= characterLevel then
				return gemLevel
			end
		end
		return 1
	end
end

-- Processes the given socket group, filling in information that will be used for display or calculations
function SkillsTabClass:ProcessSocketGroup(socketGroup)
	socketGroup.id = socketGroup.id or self:NewSocketGroupId()
	-- Loop through the skill gem list
	local data = self.build.data
	for _, gemInstance in ipairs(socketGroup.gemList) do
		gemInstance.color = "^8"
		gemInstance.nameSpec = gemInstance.nameSpec or ""
		local prevDefaultLevel = gemInstance.gemData and gemInstance.gemData.naturalMaxLevel or (gemInstance.new and 20)
		gemInstance.gemData, gemInstance.grantedEffect = nil
		if gemInstance.gemId then
			-- Specified by gem ID
			-- Used for skills granted by skill gems
			gemInstance.errMsg = nil
			gemInstance.gemData = data.gems[gemInstance.gemId]
			if gemInstance.gemData then
				if gemInstance.nameSpec:match("^Companion:") or gemInstance.nameSpec:match("^Spectre:") then
					gemInstance.nameSpec = gemInstance.nameSpec
				else
					gemInstance.nameSpec = gemInstance.gemData.name
				end
				gemInstance.skillId = gemInstance.gemData.grantedEffectId
			end
		elseif gemInstance.skillId then
			-- Specified by skill ID
			-- Used for skills granted by items and passive tree nodes
			gemInstance.errMsg = nil
			local grantedEffect = data.skills[gemInstance.skillId]
			local gemId = data.gemForSkill[grantedEffect]
			if gemId then
				gemInstance.gemData = data.gems[gemId]
				gemInstance.nameSpec = gemInstance.gemData.name
			else
				gemInstance.grantedEffect = grantedEffect
			end
			if gemInstance.triggered and gemInstance.grantedEffect then
				if gemInstance.grantedEffect.levels[gemInstance.level] then
					gemInstance.grantedEffect.levels[gemInstance.level].cost = {}
				end
			end
		elseif gemInstance.nameSpec:match("%S") then
			-- Specified by gem/skill name, try to match it
			-- Used to migrate pre-1.4.20 builds
			gemInstance.errMsg, gemInstance.gemData = self:FindSkillGem(gemInstance.nameSpec)
			gemInstance.gemId = gemInstance.gemData and gemInstance.gemData.id
			gemInstance.skillId = gemInstance.gemData and gemInstance.gemData.grantedEffectId
			if gemInstance.gemData then
				gemInstance.nameSpec = gemInstance.gemData.name
			end
		else
			gemInstance.errMsg, gemInstance.gemData, gemInstance.skillId = nil
		end
		if gemInstance.gemData and gemInstance.gemData.grantedEffect.hideFromSideBar then
			gemInstance.errMsg = gemInstance.nameSpec .. " cannot be used as an active skill"
			gemInstance.gemData = nil
		end
		if gemInstance.gemData or gemInstance.grantedEffect then
			local grantedEffect = gemInstance.grantedEffect or gemInstance.gemData.grantedEffect
			if grantedEffect.color == 1 then
				gemInstance.color = colorCodes.STRENGTH
			elseif grantedEffect.color == 2 then
				gemInstance.color = colorCodes.DEXTERITY
			elseif grantedEffect.color == 3 then
				gemInstance.color = colorCodes.INTELLIGENCE
			else
				gemInstance.color = colorCodes.NORMAL
			end
			if prevDefaultLevel and gemInstance.gemData and gemInstance.gemData.naturalMaxLevel ~= prevDefaultLevel then
				gemInstance.level = gemInstance.gemData.naturalMaxLevel
				gemInstance.naturalMaxLevel = gemInstance.level
			elseif gemInstance.new then
				gemInstance.level = gemInstance.gemData.naturalMaxLevel
				gemInstance.naturalMaxLevel = gemInstance.level
				gemInstance.new = nil
			end
			calcLib.validateGemLevel(gemInstance)
			if gemInstance.gemData then
				gemInstance.reqLevel = grantedEffect.levels[gemInstance.level].levelRequirement
				gemInstance.reqStr = calcLib.getGemStatRequirement(gemInstance.reqLevel, gemInstance.gemData.reqStr, grantedEffect.support)
				gemInstance.reqDex = calcLib.getGemStatRequirement(gemInstance.reqLevel, gemInstance.gemData.reqDex, grantedEffect.support)
				gemInstance.reqInt = calcLib.getGemStatRequirement(gemInstance.reqLevel, gemInstance.gemData.reqInt, grantedEffect.support)
			end
		end
	end
	local sourceSlot = (socketGroup.sourceItem or socketGroup.source == "Default Attack") and socketGroup.slot and self.build.itemsTab.slots[socketGroup.slot]
	local anyEnabled = false
	for set = 1, 3 do
		local key = "set" .. set
		if sourceSlot and sourceSlot.weaponSet then
			socketGroup[key] = sourceSlot.weaponSet == set
			anyEnabled = true
		else
			socketGroup[key] = socketGroup.forcedBoth or socketGroup[key] ~= false
			anyEnabled = anyEnabled or socketGroup[key]
		end
	end
	if not anyEnabled then
		for set = 1, 3 do
			socketGroup["set" .. set] = true
		end
	end
end

function SkillsTabClass:IsSocketGroupWeaponSetLocked(socketGroup)
	local sourceSlot = socketGroup and (socketGroup.sourceItem or socketGroup.source == "Default Attack") and socketGroup.slot and self.build.itemsTab.slots[socketGroup.slot]
	return sourceSlot and sourceSlot.weaponSet ~= nil
end

-- The active weapon set if the group can be used in it, otherwise the first set it can be used in
function SkillsTabClass:GetSocketGroupWeaponSet(socketGroup)
	local activeSet = self.build.itemsTab.activeItemSet.weaponSet
	if not socketGroup or socketGroup["set" .. activeSet] ~= false then
		return activeSet
	end
	for set = 1, 3 do
		if socketGroup["set" .. set] ~= false then
			return set
		end
	end
	return activeSet
end

function SkillsTabClass:IsSocketGroupInAllWeaponSets(socketGroup)
	for set = 1, self.build.itemsTab:GetWeaponSetCount() do
		if socketGroup["set" .. set] == false then
			return false
		end
	end
	return true
end

function SkillsTabClass:GetSocketGroupWeaponSetLabel(socketGroup)
	local count = self.build.itemsTab:GetWeaponSetCount()
	if not socketGroup or self:IsSocketGroupInAllWeaponSets(socketGroup) then
		return count == 3 and "All" or "Both"
	end
	local sets = {}
	-- Fall back to unavailable sets so a group locked to one is still labelled
	for _, limit in ipairs({ count, 3 }) do
		for set = 1, limit do
			if socketGroup["set" .. set] ~= false then
				t_insert(sets, set)
			end
		end
		if #sets > 0 then
			break
		end
	end
	return (#sets == 1 and "Set " or "Sets ") .. table.concat(sets, ", ")
end

-- True once validity is known for every available weapon set
function SkillsTabClass:HasWeaponSetValidity(validity)
	if not validity then
		return false
	end
	for set = 1, self.build.itemsTab:GetWeaponSetCount() do
		if validity[set] == nil then
			return false
		end
	end
	return true
end

local function cacheWeaponSetContext(skillsTab, context)
	if not context then
		return
	end
	local groupSkillIndex = { }
	for _, activeSkill in ipairs(context.weaponSetValidationSkillList or context.player.activeSkillList) do
		local socketGroup = activeSkill.socketGroup
		if socketGroup then
			if activeSkill.skillData.reservesInAllWeaponSets then
				socketGroup.forcedBoth = true
			end
			groupSkillIndex[socketGroup] = (groupSkillIndex[socketGroup] or 0) + 1
			local selectedIndex = context.mode == "CALCS" and socketGroup.mainActiveSkillCalcs or socketGroup.mainActiveSkill
			if groupSkillIndex[socketGroup] == (selectedIndex or 1) then
				local flags = context.mode == "CALCS" and activeSkill.activeEffect.statSetCalcs and activeSkill.activeEffect.statSetCalcs.skillFlags
					or activeSkill.activeEffect.statSet and activeSkill.activeEffect.statSet.skillFlags
				skillsTab.weaponSetValidityCache[socketGroup] = skillsTab.weaponSetValidityCache[socketGroup] or { }
				skillsTab.weaponSetValidityCache[socketGroup][context.weaponSet] = not (flags and flags.disable)
			end
		end
	end
end

function SkillsTabClass:CacheSocketGroupWeaponSetValidity(env)
	if not self.weaponSetValidityCache or self.weaponSetValidityRevision ~= self.build.outputRevision then
		self.weaponSetValidityRevision = self.build.outputRevision
		self.weaponSetValidityCache = { }
		for _, socketGroup in ipairs(self.socketGroupList) do
			socketGroup.forcedBoth = false
		end
	end
	if not env or env.outputRevision ~= self.build.outputRevision then
		return
	end
	cacheWeaponSetContext(self, env)
	if env.weaponSetEnvs then
		for _, context in pairs(env.weaponSetEnvs) do
			cacheWeaponSetContext(self, context)
		end
	end
end

-- Disables the sets the group cannot be used in. Valid sets keep their state, unless that would leave none enabled.
function SkillsTabClass:ApplySocketGroupWeaponSetValidity(socketGroup, validity)
	local count = self.build.itemsTab:GetWeaponSetCount()
	local anyValid, anyValidEnabled = false, false
	for set = 1, count do
		anyValid = anyValid or validity[set]
		anyValidEnabled = anyValidEnabled or validity[set] and socketGroup["set" .. set]
	end
	local changed = false
	for set = 1, count do
		local key = "set" .. set
		local state = not anyValid or validity[set] and (socketGroup[key] or not anyValidEnabled)
		changed = changed or socketGroup[key] ~= state
		socketGroup[key] = state
	end
	return changed
end

function SkillsTabClass:ReconcileSocketGroupWeaponSets(env, validateSocketGroup)
	self:CacheSocketGroupWeaponSetValidity(env)
	local count = self.build.itemsTab:GetWeaponSetCount()
	local changed = false
	for _, socketGroup in ipairs(self.socketGroupList) do
		if socketGroup.enabled and not self:IsSocketGroupWeaponSetLocked(socketGroup) then
			if socketGroup.forcedBoth then
				for set = 1, count do
					changed = not socketGroup["set" .. set] or changed
					socketGroup["set" .. set] = true
				end
			else
				local validity = self.weaponSetValidityCache and self.weaponSetValidityCache[socketGroup]
				if validateSocketGroup == true or socketGroup == validateSocketGroup
					or validity and validity[env.weaponSet] == false then
					for set = 1, count do
						self:IsSocketGroupWeaponSetValid(socketGroup, set)
					end
					validity = self.weaponSetValidityCache[socketGroup]
				end
				if self:HasWeaponSetValidity(validity) then
					changed = self:ApplySocketGroupWeaponSetValidity(socketGroup, validity) or changed
				end
			end
		end
	end
	if changed then
		self:AddUndoState()
		if self.displayGroup then
			for set = 1, 3 do
				self.controls["set" .. set .. "Enabled"].state = self.displayGroup["set" .. set]
			end
		end
	end
	return changed
end

function SkillsTabClass:IsSocketGroupWeaponSetValid(socketGroup, weaponSet)
	if not socketGroup or not self.build.calcsTab or self.weaponSetValidityInProgress then
		return true
	end
	self:CacheSocketGroupWeaponSetValidity(self.build.calcsTab.mainEnv)
	self.weaponSetValidityCache[socketGroup] = self.weaponSetValidityCache[socketGroup] or { }
	if self.weaponSetValidityCache[socketGroup][weaponSet] ~= nil then
		return self.weaponSetValidityCache[socketGroup][weaponSet]
	end
	local groupIndex = isValueInArray(self.socketGroupList, socketGroup)
	if not groupIndex then
		return true
	end
	self.weaponSetValidityInProgress = true
	local valid = true
	local ok, env = pcall(self.build.calcsTab.calcs.initEnv, self.build, "CALCULATOR", {
		weaponSet = weaponSet,
		mainSocketGroup = groupIndex,
		skipWeaponSetContexts = true,
	})
	if ok and env and env.player.mainSkill then
		self:CacheSocketGroupWeaponSetValidity(env)
		valid = self.weaponSetValidityCache[socketGroup][weaponSet] ~= false
	elseif not ok then
		ConPrintf("Error validating weapon set %d for socket group %d: %s", weaponSet, groupIndex, tostring(env))
	end
	self.weaponSetValidityInProgress = false
	self.weaponSetValidityCache[socketGroup][weaponSet] = valid
	return valid
end

-- Set the skill to be displayed/edited
function SkillsTabClass:SetDisplayGroup(socketGroup)
	self.displayGroup = socketGroup
	if socketGroup then
		self:ProcessSocketGroup(socketGroup)

		-- Update the main controls
		self.controls.groupLabel:SetText(socketGroup.label)
		for set = 1, 3 do
			self.controls["set" .. set .. "Enabled"].state = socketGroup["set" .. set]
		end
		self.controls.groupEnabled.state = socketGroup.enabled
		self.controls.includeInFullDPS.state = socketGroup.includeInFullDPS and socketGroup.enabled
		self.controls.groupCount:SetText(socketGroup.groupCount or 1)

		-- Update the gem slot controls
		self:UpdateGemSlots()
		for index, gemInstance in pairs(socketGroup.gemList) do
			self.gemSlots[index].nameSpec:SetText(gemInstance.nameSpec)
			self.gemSlots[index].level:SetText(gemInstance.level)
			self.gemSlots[index].quality:SetText(gemInstance.quality)
			self.gemSlots[index].enabled.state = gemInstance.enabled
			self.gemSlots[index].enableGlobal1.state = gemInstance.enableGlobal1
			self.gemSlots[index].enableGlobal2.state = gemInstance.enableGlobal2
			self.gemSlots[index].count:SetText(gemInstance.count or 1)
			self.gemSlots[index].corruptLevel.selIndex = self:GetCorruptIndex(gemInstance)
		end
	else
		-- UpdateGemSlots returns early without a group, so refresh the counts here
		-- to drop the ones left over from the previously open build
		self:UpdateGlobalGemCountAssignments()
	end
end

-- Reuse the calculation cache to resolve deferred default attacks only when inspected.
function SkillsTabClass:EnsureSocketGroupDisplaySkills(socketGroup)
	local env = self.build.calcsTab.mainEnv
	if socketGroup.source ~= "Default Attack" or not env or env.outputRevision ~= self.build.outputRevision then
		return
	end
	for _, skill in ipairs(env.player.activeSkillList) do
		if skill.socketGroup == socketGroup and not GlobalCache.cachedData.MAIN[cacheSkillUUID(skill, env)] then
			self.build.calcsTab.calcs.buildActiveSkill(env, "MAIN", skill)
		end
	end
end

function SkillsTabClass:AddSocketGroupTooltip(tooltip, socketGroup)
	self:EnsureSocketGroupDisplaySkills(socketGroup)
	if socketGroup.explodeSources then
		for _, source in ipairs(socketGroup.explodeSources) do
			tooltip:AddLine(18, "^7Source: " .. colorCodes[source.rarity or "NORMAL"] .. (source.name or source.dn or "???"))
		end
		return
	end
	local sourceSingle = socketGroup.sourceItem or socketGroup.sourceNode
	if sourceSingle then
		tooltip:AddLine(18, "^7Source: " .. colorCodes[sourceSingle.rarity or "NORMAL"] .. sourceSingle.name)
		tooltip:AddSeparator(10)
	end
	local gemShown = { }
	for index, activeSkill in ipairs(socketGroup.displaySkillList) do
		if index > 1 then
			tooltip:AddSeparator(10)
		end
		tooltip:AddLine(16, "^7Active Skill #"..index..":")
		for _, skillEffect in ipairs(activeSkill.effectList) do
			tooltip:AddLine(20, string.format("%s%s ^7%d%s/%d%s%s",
				data.skillColorMap[skillEffect.grantedEffect.color or skillEffect.gemData and skillEffect.gemData.grantedEffect.color] or colorCodes.NORMAL,
				skillEffect.srcInstance.nameSpec or skillEffect.grantedEffect.name,
				skillEffect.srcInstance and skillEffect.srcInstance.level or skillEffect.level,
				(skillEffect.srcInstance and skillEffect.level > skillEffect.srcInstance.level) and colorCodes.MAGIC.."+"..(skillEffect.level - skillEffect.srcInstance.level).."^7" or "",
				skillEffect.srcInstance and skillEffect.srcInstance.quality or skillEffect.quality,
				(skillEffect.srcInstance and skillEffect.quality > skillEffect.srcInstance.quality) and colorCodes.MAGIC.."+"..(skillEffect.quality - skillEffect.srcInstance.quality).."^7" or "",
				(skillEffect.srcInstance and skillEffect.srcInstance.corrupted == true) and (colorCodes.NEGATIVE.." C"..((skillEffect.srcInstance.corruptLevel or 0) ~= 0 and ((skillEffect.srcInstance.corruptLevel > 0 and "+" or "")..skillEffect.srcInstance.corruptLevel) or "")) or ""
			))
			if skillEffect.srcInstance then
				gemShown[skillEffect.srcInstance] = true
			end
		end
		if activeSkill.minion and activeSkill.minion.mainSkill then
			tooltip:AddSeparator(10)
			tooltip:AddLine(16, "^7Active Skill #" .. index .. "'s Main Minion Skill:")
			local activeEffect = activeSkill.minion.mainSkill.effectList[1]
			tooltip:AddLine(20, string.format("%s%s ^7%d/%d",
				data.skillColorMap[activeEffect.grantedEffect.color] or colorCodes.NORMAL,
				activeEffect.grantedEffect.name,
				activeEffect.level,
				activeEffect.quality
			))
			if activeEffect.srcInstance then
				gemShown[activeEffect.srcInstance] = true
			end
		end
	end
	local showOtherHeader = true
	for _, gemInstance in ipairs(socketGroup.displayGemList or socketGroup.gemList) do
		if not gemShown[gemInstance] then
			if showOtherHeader then
				showOtherHeader = false
				tooltip:AddSeparator(10)
				tooltip:AddLine(16, "^7Inactive Gems:")
			end
			local reason = ""
			local displayEffect = gemInstance.displayEffect or gemInstance
			local grantedEffect = gemInstance.gemData and gemInstance.gemData.grantedEffect or gemInstance.grantedEffect
			if not grantedEffect then
				reason = "(Unsupported)"
			elseif not gemInstance.enabled then
				reason = "(Disabled)"
			elseif not socketGroup.enabled then
			elseif grantedEffect.support then
				if displayEffect.superseded then
					reason = "(Superseded)"
				elseif (not displayEffect.isSupporting or not next(displayEffect.isSupporting)) and #socketGroup.displaySkillList > 0 then
					reason = "(Cannot apply to any of the active skills)"
				end
			end
			tooltip:AddLine(20, string.format("%s%s ^7%d%s/%d%s %s",
				gemInstance.color,
				(gemInstance.grantedEffect and gemInstance.grantedEffect.name) or (gemInstance.gemData and gemInstance.gemData.name) or gemInstance.nameSpec,
				displayEffect.srcInstance and displayEffect.srcInstance.level or displayEffect.level,
				displayEffect.level > gemInstance.level and colorCodes.MAGIC .. "+" .. (displayEffect.level - gemInstance.level) .. "^7" or "",
				displayEffect.srcInstance and displayEffect.srcInstance.quality or displayEffect.quality,
				displayEffect.quality > gemInstance.quality and colorCodes.MAGIC .. "+" .. (displayEffect.quality - gemInstance.quality) .. "^7" or "",
				reason
			))
		end
	end
end

local function cloneSocketGroup(socketGroup)
	local clone = copyTable(socketGroup, true)
	clone.gemList = { }
	for gemIndex, gem in pairs(socketGroup.gemList) do
		clone.gemList[gemIndex] = copyTable(gem, true)
	end
	return clone
end

local function cloneSocketGroupList(socketGroupList, skillsTab, groupIds)
	local clone = { }
	for key, socketGroup in pairs(socketGroupList or { }) do
		clone[key] = cloneSocketGroup(socketGroup)
		if groupIds then
			clone[key].id = skillsTab:NewSocketGroupId()
			if socketGroup.id then
				groupIds[socketGroup.id] = clone[key].id
			end
		end
	end
	return clone
end

function SkillsTabClass:CreateUndoState()
	local state = { }
	state.activeSkillSetId = self.activeSkillSetId
	state.skillSets = { }
	for skillSetIndex, skillSet in pairs(self.skillSets) do
		local newSkillSet = copyTable(skillSet, true)
		newSkillSet.socketGroupList = cloneSocketGroupList(skillSet.socketGroupList)
		newSkillSet.removedSocketGroupList = cloneSocketGroupList(skillSet.removedSocketGroupList)
		state.skillSets[skillSetIndex] = newSkillSet
	end
	state.skillSetOrderList = copyTable(self.skillSetOrderList)
	-- Save active socket group for both skillsTab and calcsTab to UndoState
	state.activeSocketGroup = self.build.mainSocketGroup
	state.activeSocketGroup2 = self.build.calcsTab.input.skill_number
	return state
end

function SkillsTabClass:RestoreUndoState(state)
	local displayId = isValueInArray(self.socketGroupList, self.displayGroup)
	wipeTable(self.skillSets)
	for k, v in pairs(state.skillSets) do
		self.skillSets[k] = v
	end
	wipeTable(self.skillSetOrderList)
	for k, v in ipairs(state.skillSetOrderList) do
		self.skillSetOrderList[k] = v
	end
	self:SetActiveSkillSet(state.activeSkillSetId)
	self:SetDisplayGroup(displayId and self.socketGroupList[displayId])
	if self.controls.groupList.selValue then
		self.controls.groupList.selValue = self.socketGroupList[self.controls.groupList.selIndex]
	end
	-- Load active socket group for both skillsTab and calcsTab from UndoState
	self.build.mainSocketGroup = state.activeSocketGroup
	self.build.calcsTab.input.skill_number = state.activeSocketGroup2
end

-- Opens the skill set manager
function SkillsTabClass:OpenSkillSetManagePopup()
	main:OpenPopup(370, 290, "Manage Skill Sets", {
		new("SkillSetListControl"):SkillSetListControl(nil, { 0, 50, 350, 200 }, self),
		new("ButtonControl"):ButtonControl(nil, { 0, 260, 90, 20 }, "Done", function()
			main:ClosePopup()
		end),
	})
end

-- Creates a new skill set without adding to order list
function SkillsTabClass:CreateSkillSet(skillSetId, title)
	local skillSet = { id = skillSetId, title = title, socketGroupList = { }, removedSocketGroupList = { } }
	if not skillSetId then
		skillSet.id = #self.skillSets + 1
	end
	self.skillSets[skillSet.id] = skillSet
	return skillSet
end

-- Creates a new skill set with title, adds to order list and sets modFlag
function SkillsTabClass:NewSkillSet(skillSetId, title)
	local skillSet = self:CreateSkillSet(skillSetId, title)
	t_insert(self.skillSetOrderList, skillSet.id)
	self.modFlag = true
	return skillSet
end

function SkillsTabClass:CopySkillSet(sourceSkillSetId, newSkillSetName)
	local skillSet = self.skillSets[sourceSkillSetId]
	local newSkillSet = copyTable(skillSet, true)
	newSkillSet.title = newSkillSetName or skillSet.title .. " (Copy)"
	local groupIds = { }
	newSkillSet.socketGroupList = cloneSocketGroupList(skillSet.socketGroupList, self, groupIds)
	newSkillSet.removedSocketGroupList = cloneSocketGroupList(skillSet.removedSocketGroupList, self, groupIds)
	newSkillSet.id = #self.skillSets + 1
	self.skillSets[newSkillSet.id] = newSkillSet
	t_insert(self.skillSetOrderList, newSkillSet.id)
	self.modFlag = true
	return newSkillSet, groupIds
end

function SkillsTabClass:RenameSkillSet(skillSetId, newTitle)
	local skillSet = self.skillSets[skillSetId]
	
	if not skillSet then
		return
	end

	skillSet.title = newTitle
	self.modFlag = true
end

function SkillsTabClass:DeleteSkillSet(skillSetId, orderListIndex)
	t_remove(self.skillSetOrderList, orderListIndex)
	self.skillSets[skillSetId] = nil
	self.modFlag = true
end

-- Changes the active skill set
function SkillsTabClass:SetActiveSkillSet(skillSetId, deferSync)
	-- Initialize skill sets if needed
	if not self.skillSetOrderList[1] then
		self.skillSetOrderList[1] = 1
		self:CreateSkillSet(1)
	end

	if not skillSetId then
		skillSetId = self.activeSkillSetId
	end

	if not self.skillSets[skillSetId] then
		skillSetId = self.skillSetOrderList[1]
	end

	self.socketGroupList = self.skillSets[skillSetId].socketGroupList
	self.controls.groupList.list = self.socketGroupList
	self.activeSkillSetId = skillSetId
	self.build.buildFlag = true

	-- set the loadout option to the dummy option since it is now dirty
	self:SetDisplayGroup(self.socketGroupList[1])
	if not deferSync then
		self.build:SyncLoadouts()
	end
end

-- Loop over all socket groups and gem instances
-- to updated global gem count assignments
function SkillsTabClass:UpdateGlobalGemCountAssignments()
	wipeTable(GlobalGemAssignments)
	local countSocketGroups = 0
	for _, socketGroup in ipairs(self.socketGroupList) do
		local countGroup = false
		if socketGroup.enabled then
			for _, gemInstance in ipairs(socketGroup.gemList) do
				if gemInstance.enabled and not countGroup then
					local grantedEffect = gemInstance.grantedEffect or gemInstance.gemData and gemInstance.gemData.grantedEffect
					-- Support gems never occupy a skill slot by themselves, so they must not
					-- decide whether this group is counted. Without this, adding any support
					-- to a group whose active skill is provided by an item or the tree (the
					-- default weapon attack, a skill granted by a unique) flips the group to
					-- counted, because the loop re-evaluates on every gem.
					if not (grantedEffect and grantedEffect.support) then
						local provided = gemInstance.fromItem or gemInstance.fromTree or
							grantedEffect and (grantedEffect.fromItem or grantedEffect.fromTree)
						countGroup = not provided
					end
				end
				if gemInstance.gemData and gemInstance.enabled then
					if GlobalGemAssignments[gemInstance.gemData.name] then
						GlobalGemAssignments[gemInstance.gemData.name].count = GlobalGemAssignments[gemInstance.gemData.name].count + 1
						if socketGroup.displayLabel then
							t_insert(GlobalGemAssignments[gemInstance.gemData.name].groups, socketGroup.displayLabel)
						end
					else
						GlobalGemAssignments[gemInstance.gemData.name] = {
							count = 1,
							support = gemInstance.gemData.grantedEffect and gemInstance.gemData.grantedEffect.support or false,
							lineage = gemInstance.gemData.grantedEffect and gemInstance.gemData.grantedEffect.isLineage or false,
							groups = { }
						}
						if socketGroup.displayLabel then
							t_insert(GlobalGemAssignments[gemInstance.gemData.name].groups, socketGroup.displayLabel)
						end
					end
				end
			end
		end
		if countGroup then
			countSocketGroups = countSocketGroups + 1
		end
	end
	GlobalGemAssignments["GemGroupCount"] = countSocketGroups
end
