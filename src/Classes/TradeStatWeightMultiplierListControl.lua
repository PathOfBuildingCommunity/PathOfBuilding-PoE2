-- Path of Building
--
-- Class: Trade Stat Weight Multiplier List Control
-- Specialized UI element for listing and modifying Trade Stat Weight Multipliers.
--

local TOOLTIP_MAX_WIDTH = 460

---@class TradeStatWeightMultiplierListControl: ListControl
local TradeStatWeightMultiplierListControlClass = newClass("TradeStatWeightMultiplierListControl", "ListControl")

function TradeStatWeightMultiplierListControlClass:TradeStatWeightMultiplierListControl(anchor, rect, list, indexController)
	self.list = list
	self.indexController = indexController
	self:ListControl(anchor, rect, 16, true, false, self.list)
	self.tooltip.maxWidth = TOOLTIP_MAX_WIDTH
	self.selIndex = nil
	return self
end

function TradeStatWeightMultiplierListControlClass:Draw(viewPort, noTooltip)
	self.noTooltip = noTooltip
	self.ListControl.Draw(self, viewPort)
end

function TradeStatWeightMultiplierListControlClass:GetRowValue(column, index, data)
	if column == 1 then
		return data.label
	end
end

function TradeStatWeightMultiplierListControlClass:AddValueTooltip(tooltip, index, data)
	tooltip:Clear()
	-- Clear() resets maxWidth, so restore the wrapping width after clearing
	tooltip.maxWidth = TOOLTIP_MAX_WIDTH
	if self.noTooltip then
		return
	end
	local stat = data and data.stat or {}
	local label = stat.label or (data and data.label) or ""
	tooltip:AddLine(16, "^7" .. label)
	local description = stat.description
	if type(description) ~= "string" or description == "" then
		if type(stat.label) == "string" and stat.label ~= "" then
			description = "Represents the '" .. stat.label .. "' stat in your build."
		else
			description = "No description available for this stat."
		end
	end
	tooltip:AddLine(14, description)
	if stat.transform then
		tooltip:AddLine(14, "This stat is scored in the opposite direction: its value is inverted before scoring, so a higher weight favors items that reduce it. The weight multiplier still acts as a positive priority multiplier.")
	end
	if stat.isMinion or (type(stat.stat) == "string" and stat.stat:match("^Minion")) then
		tooltip:AddLine(14, "Evaluated using your minion's stats instead of your character's.")
	end
	if stat.requiresEHP then
		tooltip:AddLine(14, "Uses Effective Hit Pool / maximum hit calculations.")
	end
	tooltip:AddLine(14, "Weight multiplier: scales how strongly this stat affects the generated trade filter weights and the trader's weighted-sum item score. 0 disables the stat; higher values prioritize it more. Changes apply after Save.")
	tooltip:AddLine(16, "^7Click to modify this stats weight multiplier.")
end

function TradeStatWeightMultiplierListControlClass:OnSelClick(index, data, doubleClick)
	if self.indexController.index ~= index then
		self.indexController.index = index
		self.indexController.SliderLabel.label = self.list[index].stat.label
		self.indexController.Slider:SetVal(self.list[index].stat.weightMult == 1 and 1 or self.list[index].stat.weightMult - 0.01)
	end
end
