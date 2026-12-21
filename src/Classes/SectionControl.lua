-- Path of Building
--
-- Class: Section Control
-- Section box with label
--

---@class SectionControl: Control
local SectionClass = newClass("SectionControl", "Control")

function SectionClass:SectionControl(anchor, rect, label)
	self:Control(anchor, rect)
	self.label = label
	return self
end

function SectionClass:Draw()
	local x, y = self:GetPos()
	local width, height = self:GetSize()
	SetDrawLayer(nil, -10)
	if not (Theme and Theme:DrawPanelSection(x, y, width, height)) then
		SetDrawColor(0.66, 0.66, 0.66)
		DrawImage(nil, x, y, width, height)
		SetDrawColor(0.1, 0.1, 0.1)
		DrawImage(nil, x + 2, y + 2, width - 4, height - 4)
	end
	SetDrawLayer(nil, 0)
	local label = self:GetProperty("label")
	local labelWidth = DrawStringWidth(14, "VAR", label)
	if Theme and Theme:DrawSectionHeader(x + 6, y - 8, labelWidth + 8, 18) then
		SetDrawColor(unpack(Theme.colour.text))
	elseif Theme and Theme:DrawInputBox(x + 6, y - 8, labelWidth + 8, 18, "normal") then
		SetDrawColor(unpack(Theme.colour.text))
	else
		SetDrawColor(0.66, 0.66, 0.66)
		DrawImage(nil, x + 6, y - 8, labelWidth + 6, 18)
		SetDrawColor(0, 0, 0)
		DrawImage(nil, x + 7, y - 7, labelWidth + 4, 16)
		SetDrawColor(1, 1, 1)
	end
	DrawString(x + 10, y - 6, "LEFT", 14, "VAR", label)
end