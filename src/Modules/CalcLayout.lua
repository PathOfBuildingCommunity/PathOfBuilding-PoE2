-- Path of Building Community Fork (PoE2)
--
-- Module: CalcLayout
-- PoE2-inspired sub-tab mapping and responsive layout engine for CalcsTab.
-- Single source of truth for section filtering, column widths (section.layoutWidth),
-- full-width wide tables, and the Character 2-column accordion.

local m_floor = math.floor
local m_max = math.max
local m_min = math.min

local CalcLayout = { }

CalcLayout.HEADER_H = 38
CalcLayout.PAD_X = 14
CalcLayout.GAP = 10

CalcLayout.subTabs = {
	{ name = "tabCharacter", label = "Character", mode = "CHARACTER", w = 86 },
	{ name = "tabSkills",    label = "Skills",    mode = "SKILLS",    w = 64 },
	{ name = "tabAilments",  label = "Ailments",  mode = "AILMENTS",  w = 76 },
	{ name = "tabDefence",   label = "Defence",   mode = "DEFENCE",   w = 74 },
	{ name = "tabAll",       label = "All",       mode = "ALL",       w = 48 },
}

-- Character tab accordion: 1 = Core/Life/Mana, 2 = Spirit/ES/Ward/Flasks, 3 = Defences
local characterCols = {
	Attributes      = 1,
	Life            = 1,
	Mana            = 1,
	Spirit          = 2,
	EnergyShield    = 2,
	Ward            = 2,
	Flasks          = 2,
	Resist          = 3,
	Armour          = 3,
	Evasion         = 3,
	DamageAvoidance = 3,
	MiscDefences    = 3,
}

local skillsSections = {
	SkillSelect    = true,
	HitDamage      = true,
	Warcries       = true,
	Dot            = true,
	Speed          = true,
	Crit           = true,
	Impale         = true,
	SkillTypeStats = true,
	HitChance      = true,
	MiscEffects    = true,
}

local ailmentSections = {
	Bleed       = true,
	Poison      = true,
	Ignite      = true,
	Decay       = true,
	DecayDebuff = true,
	EleAilments = true,
	LeechGain   = true,
}

local defenceSections = {
	DamageTaken     = true,
	Attributes      = true,
	Life            = true,
	Mana            = true,
	Spirit          = true,
	EnergyShield    = true,
	Ward            = true,
	Resist          = true,
	Armour          = true,
	Evasion         = true,
	DamageAvoidance = true,
	Flasks          = true,
	Rage            = true,
	Charges         = true,
	MiscDefences    = true,
}

function CalcLayout:SectionVisibleInTab(section, mode)
	if mode == "ALL" then
		return true
	elseif mode == "CHARACTER" then
		return characterCols[section.id] ~= nil
	elseif mode == "SKILLS" then
		return skillsSections[section.id] == true
	elseif mode == "AILMENTS" then
		return ailmentSections[section.id] == true
	elseif mode == "DEFENCE" then
		return defenceSections[section.id] == true
	end
	return true
end

local function isExpanded(section)
	return section.subSection and section.subSection[1] and not section.subSection[1].collapsed
end

local function sectionMatchesSearch(calcsTab, section)
	local buf = calcsTab.controls.search and calcsTab.controls.search.buf
	if not buf or buf == "" then
		return false
	end
	for _, subSec in ipairs(section.subSection or { }) do
		if calcsTab:SearchMatch(subSec.label) then
			return true
		end
		for _, rowData in ipairs(subSec.data or { }) do
			if calcsTab:SearchMatch(rowData.label) then
				return true
			end
		end
	end
	return false
end

-- Computes layoutWidth, (x, y), and visibility for every section, and returns:
-- contentX, contentY, contentW, totalContentH
function CalcLayout:Arrange(calcsTab, viewPort)
	local padX = self.PAD_X
	local gap = self.GAP
	local headerH = self.HEADER_H
	local contentX = viewPort.x + padX
	local contentY = viewPort.y + headerH
	local contentW = m_max(440, viewPort.width - padX * 2 - 20)
	local mode = calcsTab.subTab or "CHARACTER"

	-- Auto-expand matching sections only when search text changes
	local searchBuf = calcsTab.controls.search and calcsTab.controls.search.buf or ""
	if searchBuf ~= calcsTab._lastSearchBuf then
		calcsTab._lastSearchBuf = searchBuf
		if searchBuf ~= "" then
			for _, section in ipairs(calcsTab.sectionList) do
				if section.subSection and section.subSection[1] and sectionMatchesSearch(calcsTab, section) then
					section.subSection[1].collapsed = false
				end
			end
		end
	end

	local startY = contentY + 6
	local maxY = startY

	if mode == "CHARACTER" then
		-- Reserve space for the 4 KPI cards + 2 chart panels
		local dashH = 86 + gap + 228 + gap
		local numCols = (contentW >= 620) and 3 or 2
		local colW = m_floor((contentW - gap * (numCols - 1)) / numCols)
		local colY = { }
		for c = 1, numCols do
			colY[c] = startY + dashH
		end
		for _, section in ipairs(calcsTab.sectionList) do
			local show = self:SectionVisibleInTab(section, mode)
			section.layoutWidth = colW
			section:UpdateSize()
			section.enabled = section.enabled and show
			if section.enabled and not section.isOverlay then
				local col = m_min(characterCols[section.id] or 1, numCols)
				section.x = contentX + (col - 1) * (colW + gap)
				section.y = colY[col]
				colY[col] = section.y + section.height + gap
				maxY = m_max(maxY, colY[col])
			end
		end
	else
		-- Responsive multi-column grid (3 cols on >= 620px, 2 cols on narrower viewports)
		local numCols = (contentW >= 620) and 3 or 2
		local colW = m_floor((contentW - gap * (numCols - 1)) / numCols)
		local colY = { }
		for c = 1, numCols do
			colY[c] = startY
		end
		for _, section in ipairs(calcsTab.sectionList) do
			local show = self:SectionVisibleInTab(section, mode)
			local spanFull = (section.widthCols >= 3) and isExpanded(section)
			section.layoutWidth = spanFull and contentW or colW
			section:UpdateSize()
			section.enabled = section.enabled and show
			if section.enabled and not section.isOverlay then
				if spanFull then
					local fullY = startY
					for c = 1, numCols do
						fullY = m_max(fullY, colY[c])
					end
					section.x = contentX
					section.y = fullY
					local nextY = fullY + section.height + gap
					for c = 1, numCols do
						colY[c] = nextY
					end
					maxY = m_max(maxY, nextY)
				else
					-- Shortest column wins for clean vertical packing
					local col = 1
					local minY = colY[1]
					for c = 2, numCols do
						if colY[c] < minY then
							col = c
							minY = colY[c]
						end
					end
					section.x = contentX + (col - 1) * (colW + gap)
					section.y = colY[col]
					colY[col] = section.y + section.height + gap
					maxY = m_max(maxY, colY[col])
				end
			end
		end
	end

	-- Scrollbar covers only the area below the pinned header
	calcsTab.controls.scrollBar.y = headerH
	calcsTab.controls.scrollBar.height = m_max(40, viewPort.height - headerH)
	local totalContentH = m_max(0, maxY - contentY)
	calcsTab.controls.scrollBar:SetContentDimension(totalContentH, viewPort.height - headerH)

	for _, section in ipairs(calcsTab.sectionList) do
		if not section.isOverlay then
			section.y = section.y - calcsTab.controls.scrollBar.offset
			section:UpdatePos()
		end
	end

	return contentX, contentY, contentW, totalContentH
end

return CalcLayout
