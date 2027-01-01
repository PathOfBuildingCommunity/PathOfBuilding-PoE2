-- Path of Building
--
-- Class: Timeless Jewel List Control
-- Specialized UI element for listing and generating Timeless Jewels with specific seeds.
--

local m_min = math.min
local m_max = math.max
local t_concat = table.concat

---@class TimelessJewelListControl: ListControl
local TimelessJewelListControlClass = newClass("TimelessJewelListControl", "ListControl")

function TimelessJewelListControlClass:TimelessJewelListControl(anchor, rect, build)
	self.build = build
	self.sharedList = self.build.timelessData.sharedResults or { }
	self.list = self.build.timelessData.searchResults or { }
	self:ListControl(anchor, rect, 16, true, false, self.list)
	self.selIndex = nil
	return self
end

function TimelessJewelListControlClass:Draw(viewPort, noTooltip)
	self.noTooltip = noTooltip
	self.ListControl.Draw(self, viewPort)
end

function TimelessJewelListControlClass:SetHighlightColor(index, value)
	if not self.highlightIndex or not self.selIndex then
		return false
	end
	local isHighlighted = m_min(self.selIndex, self.highlightIndex) <= index and m_max(self.selIndex, self.highlightIndex) >= index

	if isHighlighted then
		if self.selIndex == index or self.highlightIndex == index then
			SetDrawColor(1, 0.5, 0)
		else
			SetDrawColor(1, 1, 0)
		end

		return true
	end

	return false
end

function TimelessJewelListControlClass:OverrideSelectIndex(index)
	if IsKeyDown("SHIFT") and self.selIndex then
		self.highlightIndex = index
		return true
	else
		self.highlightIndex = nil
	end

	return false
end

function TimelessJewelListControlClass:GetRowValue(column, index, data)
	if column == 1 then
		return data.label
	end
end

function TimelessJewelListControlClass:AddValueTooltip(tooltip, index, data)
	tooltip:Clear()
	if not self.noTooltip then
		if self.list[index].label:match("B2B2B2") == nil then
			tooltip:AddLine(16, "^7Double click to add this jewel to your build.")
		else
			tooltip:AddLine(16, "^7" .. self.sharedList.type.label .. " " .. data.seed .. " was successfully added to your build.")
		end
		local treeData = self.build.spec.tree
		local sortedNodeLists = { }
		for legionId, desiredNode in pairs(self.sharedList.desiredNodes) do
			if self.list[index][legionId] then
				if self.list[index][legionId].targetNodeNames and #self.list[index][legionId].targetNodeNames > 0 then
					sortedNodeLists[desiredNode.desiredIdx] = "^7        " .. desiredNode.displayName .. ":\n^8                " .. t_concat(self.list[index][legionId].targetNodeNames, "\n                ")
				else
					sortedNodeLists[desiredNode.desiredIdx] = "^7        " .. desiredNode.displayName .. ":\n^8                None"
				end
			end
		end
		if next(sortedNodeLists) then
			tooltip:AddLine(16, "^7Node List:")
			for _, sortedNodeList in pairs(sortedNodeLists) do
				tooltip:AddLine(16, sortedNodeList)
			end
		end
		if data.total > 0 then
			tooltip:AddLine(16, "^7Combined Node Weight: " .. data.total)
		end
	end
end

function TimelessJewelListControlClass:OnSelClick(index, data, doubleClick)
	if doubleClick and self.list[index].label:match("B2B2B2") == nil then
		local label = "[" .. data.seed .. "; " .. data.total.. "; " .. self.sharedList.socket.keystone .. "]\n"
		local variant = m_max(self.sharedList.conqueror.id - 1, 1)
		local itemData
		if self.sharedList.type.id == 6 then
			itemData = [[
Heroic Tragedy ]] .. label .. [[
Timeless Jewel
Limited to: 1 Historic
Variant: Vorana
Variant: Medved
Variant: Olroth
Selected Variant: ]] .. variant .. "\n" .. [[
Radius: Very Large
Implicits: 0
{variant:1}Remembrancing ]] .. data.seed .. [[ songworthy deeds by the line of Vorana
{variant:2}Remembrancing ]] .. data.seed .. [[ songworthy deeds by the line of Medved
{variant:3}Remembrancing ]] .. data.seed .. [[ songworthy deeds by the line of Olroth
Passives in radius are Conquered by the Kalguur
Historic
]]
		else
			itemData = [[
Undying Hate ]] .. label .. [[
Timeless Jewel
Limited to: 1 Historic
Variant: Amanamu
Variant: Kulemak
Variant: Kurgal
Variant: Tecrod
Variant: Ulaman
Selected Variant: ]] .. variant .. "\n" .. [[
Radius: Very Large
Implicits: 0
{variant:1}Glorifying the defilement of ]] .. data.seed .. [[ souls in tribute to Amanamu
{variant:2}Glorifying the defilement of ]] .. data.seed .. [[ souls in tribute to Kulemak
{variant:3}Glorifying the defilement of ]] .. data.seed .. [[ souls in tribute to Kurgal
{variant:4}Glorifying the defilement of ]] .. data.seed .. [[ souls in tribute to Tecrod
{variant:5}Glorifying the defilement of ]] .. data.seed .. [[ souls in tribute to Ulaman
Passives in radius are Conquered by the Abyssals
Desecration makes this item unstable
Historic
]]
		end
		local item = new("Item"):Item(itemData)
		self.build.itemsTab:AddItem(item, true)
		self.build.itemsTab:PopulateSlots()
		self.list[index].label = "^xB2B2B2" .. self.list[index].label
	end
end
