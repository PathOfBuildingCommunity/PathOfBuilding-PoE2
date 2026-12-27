-- Path of Building
--
-- Class: Build List
-- Build list control.
--
local ipairs = ipairs
local s_format = string.format
local buildListHelpers = LoadModule("Modules/BuildListHelpers")

local BANNER_HEIGHT = 120
local SKILL_ICON_SIZE = 52
local KEYSTONE_ICON_SIZE = 26
local CELL_HEIGHT = 48

---@class BuildListControl: ListControl
local BuildListClass = newClass("BuildListControl", "ListControl")

---@param anchor Anchor?
---@param rect Rect?
---@param listMode any
function BuildListClass:BuildListControl(anchor, rect, listMode)
	self:ListControl(anchor, rect, 20, "VERTICAL", false, listMode.list)
	self.listMode = listMode
	self.colList = { 
		{ width = function() return self:GetProperty("width") - 172 end }, 
		{ },
	}
	self.showRowSeparators = true
	self.controls.path = new("PathControl"):PathControl({ "BOTTOM", self, "TOP" }, { 0, -2, self.width, 24 }, main.buildPath, listMode.subPath, function(subPath)
		listMode.subPath = subPath
		listMode:BuildList()
		self.selIndex = nil
		self.selValue = nil
		self.selDragging = false
		self.selDragActive = false
		self.otherDragSource = false
	end)
	function self.controls.path:CanReceiveDrag(type, build)
		return type == "Build" and #self.folderList > 1
	end
	function self.controls.path:ReceiveDrag(type, build, source)
		if type == "Build" then
			for index, folder in ipairs(self.folderList) do
				if folder.button:IsMouseOver() then
					if buildListHelpers.CanMoveToSubPath(build, folder.path) then
						if build.folderName then
							main:MoveFolder(build.folderName, main.buildPath..build.subPath, main.buildPath..folder.path)
						else
							local destPath = listMode:GetDestName(folder.path, build.fileName)
							local res, msg = os.rename(build.fullFileName, destPath)
							if not res then
								main:OpenMessagePopup("Error", "Couldn't move '"..build.fullFileName.."' to '"..destPath.."': "..(msg or ""))
								return
							end
						end
						listMode:BuildList()
					end
					break
				end
			end
		end
	end
	self.dragTargetList = { self.controls.path, self }
	self.controls.path.width = function ()
		return self.width()
	end
	return self
end

function BuildListClass:SelByFullFileName(fullFileName)
	if fullFileName then
		for index, build in ipairs(self.list) do
			if build.fullFileName == fullFileName then
				self:SelectIndex(index)
				return
			end
		end
	end
	self.selIndex = nil
	self.selValue = nil
end

function BuildListClass:LoadBuild(build)
	if build.folderName then
		self.controls.path:SetSubPath(build.subPath .. build.folderName  .. "/")
	else
		main:SetMode("BUILD", build.fullFileName, build.buildName)
	end
end

function BuildListClass:NewFolder()
	main:OpenNewFolderPopup(main.buildPath..self.listMode.subPath, function(newFolderName)
		if newFolderName then
			self.listMode:BuildList()
		end
		self.listMode:SelectControl(self)
	end)
end

function BuildListClass:RenameBuild(build, copyOnName)
	local controls = { }
	controls.label = new("LabelControl"):LabelControl(nil, { 0, 20, 0, 16 }, "^7Enter the new name for this " .. (build.folderName and "folder:" or "build:"))
	controls.edit = new("EditControl"):EditControl(nil, { 0, 40, 350, 20 }, build.folderName or build.buildName, nil, "\\/:%*%?\"<>|%c", 100, function(buf)
		controls.save.enabled = false
		if build.folderName then
			if buf:match("%S") then
				controls.save.enabled = true
			end
		else
			if buf:match("%S") then
				if buf:lower() ~= build.buildName:lower() then
					local newName = buf..".xml"
					local newFile = io.open(main.buildPath..build.subPath..newName, "r")
					if newFile then
						newFile:close()
					else
						controls.save.enabled = true
					end
				elseif buf ~= build.buildName then
					controls.save.enabled = true
				end
			end
		end
	end)
	controls.save = new("ButtonControl"):ButtonControl(nil, { -45, 70, 80, 20 }, "Save", function()
		local newBuildName = controls.edit.buf
		if build.folderName then
			if copyOnName then
				main:CopyFolder(build.fullFileName, main.buildPath..build.subPath..newBuildName)
			else
				local res, msg = os.rename(build.fullFileName, main.buildPath..build.subPath..newBuildName)
				if not res then
					main:OpenMessagePopup("Error", "Couldn't rename '"..build.fullFileName.."' to '"..newBuildName.."': "..msg)
					return
				end
			end
			self.listMode:BuildList()
		else
			local newFileName = newBuildName..".xml"
			if copyOnName then
				local res, msg = copyFile(build.fullFileName, main.buildPath..build.subPath..newFileName)
				if not res then
					main:OpenMessagePopup("Error", "Couldn't copy build: "..msg)
					return
				end
			else
				local res, msg = os.rename(build.fullFileName, main.buildPath..build.subPath..newFileName)
				if not res then
					main:OpenMessagePopup("Error", "Couldn't rename '"..build.fullFileName.."' to '"..newFileName.."': "..msg)
					return
				end
			end
			self.listMode:BuildList()
			self:SelByFullFileName(main.buildPath..build.subPath..newFileName)
		end
		main:ClosePopup()
		self.listMode:SelectControl(self)
	end)
	controls.save.enabled = false
	controls.cancel = new("ButtonControl"):ButtonControl(nil, { 45, 70, 80, 20 }, "Cancel", function()
		main:ClosePopup()
		self.listMode:SelectControl(self)
	end)
	main:OpenPopup(370, 100, (copyOnName and "Copy " or "Rename ")..(build.folderName and "Folder" or "Build"), controls, "save", "edit")	
end

function BuildListClass:DeleteBuild(build)
	if build.folderName then
		if NewFileSearch(build.fullFileName.."/*") or NewFileSearch(build.fullFileName.."/*", true) then
			main:OpenConfirmPopup("Confirm Folder Delete", "The folder is not empty.\nAre you sure you want to delete folder:\n"..build.folderName.."\nThis cannot be undone.", "Delete", function()
				RemoveDir(build.fullFileName, true)
				self.listMode:BuildList()
				self.selIndex = nil
				self.selValue = nil
			end)
		else
			local res, msg = RemoveDir(build.fullFileName)
			if not res then
				main:OpenMessagePopup("Error", "Couldn't delete '"..build.fullFileName.."': "..msg)
				return
			end
			self.listMode:BuildList()
			self.selIndex = nil
			self.selValue = nil
		end
	else
		main:OpenConfirmPopup("Confirm Delete", "Are you sure you want to delete build:\n"..build.buildName.."\nThis cannot be undone.", "Delete", function()
			os.remove(build.fullFileName)
			self.listMode:BuildList()
			self.selIndex = nil
			self.selValue = nil
		end)
	end
end

function BuildListClass:GetRowValue(column, index, build)
	if column == 1 then
		local label
		local subPathPrefix = ""
		if build.subPath and self.listMode and self.listMode.subPath and build.subPath ~= self.listMode.subPath then
			local baseSub = self.listMode.subPath
			if build.subPath:sub(1, #baseSub) == baseSub then
				subPathPrefix = build.subPath:sub(#baseSub + 1)
			else
				subPathPrefix = build.subPath
			end
		end
		if build.folderName then
			label = ">> " .. subPathPrefix .. build.folderName
		else
			label = subPathPrefix .. (build.buildName or "?")
		end
		if self.cutBuild and self.cutBuild.buildName == build.buildName and self.cutBuild.folderName == build.folderName and self.cutBuild.subPath == build.subPath then
			return "^xC0B0B0"..label
		else
			return label
		end
	elseif column == 2 then
		if build.buildName then
			return s_format("%sLevel %d %s", 
				build.className and colorCodes[build.className:upper()] or "^7", 
				build.level or 1, 
				(build.ascendClassName ~= "None" and build.ascendClassName) or build.className or "?"
			)
		else
			return ""
		end
	end
end

local function formatStat(value, fmt)
	value = value or 0
	if not fmt and value < math.huge then
		if value >= 1000000 then
			value, fmt = value / 1000000, "%.1fM"
		elseif value >= 10000 then
			value, fmt = value / 1000, "%.1fk"
		end
	end
	return (formatNumSep(s_format(fmt or "%.0f", value)))
end

local iconSheets = { }
local function getSkillIcon(name)
	for file, coords in pairs(data.skillAssets.ddsCoords) do
		if name and coords[name] then
			if not iconSheets[file] then
				iconSheets[file] = NewImageHandle()
				iconSheets[file]:Load("Data/Skills/"..file, "CLAMP")
			end
			return applyDDSCoords({ handle = iconSheets[file] }, coords[name], iconSheets[file]:ImageSize())
		end
	end
end

function BuildListClass:AddBuildTooltip(tooltip, build)
	if not tooltip:CheckForUpdate(build) then return end
	self.tooltipArt = { }
	if build.folderName then return end

	tooltip.minWidth = 400
	tooltip.maxWidth = 320
	tooltip.color = build.className and colorCodes[build.className:upper()] or tooltip.color

	local red, green, blue = unpack(type(tooltip.color) == "string" and hexToRGB(tooltip.color) or tooltip.color)
	tooltip.color = { red * 0.4, green * 0.4, blue * 0.4 }
	local newSection = false
	local addArt
	local function addLine(text, size)
		if newSection then
			newSection = false
			addArt(10, function(x, y, width)
				SetDrawColor(red * 0.4, green * 0.4, blue * 0.4)
				DrawImage(nil, x + 6, y + 4, width - 12, 1.25)
			end)
		end
		tooltip:AddLine(size or 14, text)
	end
	function addArt(height, draw)
		addLine(" ", height)
		local _, tooltipHeight = tooltip:GetSize()
		table.insert(self.tooltipArt, { y = tooltipHeight - 10 - height, draw = draw })
	end

	local artName = build.ascendClassName ~= "None" and build.ascendClassName or build.className
	local banner = artName and main.showFlavourText and main.tree[latestTreeVersion]:GetAssetByName("Classes"..artName)
	if banner then
		addArt(BANNER_HEIGHT, function(x, y, width)
			SetDrawColor(1, 1, 1)
			DrawImage(banner.handle, x + 1, y - 1, width - 2, BANNER_HEIGHT, 0.08, 0.22, 0.92, 0.22 + 0.84 * BANNER_HEIGHT / (width - 2), banner[1])
		end)
	end
	addLine("^7"..build.buildName, 18)
	addLine(self:GetRowValue(2, nil, build), 16)

	newSection = true
	local stats = buildListHelpers.ReadBuildStats(build.fullFileName)
	if not stats.Life then
		addLine("^x808080No saved stats. Open and save the build to add them.")
		return
	end

	local function addStat(label, stat)
		if stats[stat] and stats[stat] ~= 0 then
			addLine("^7"..label..": ^7"..formatStat(stats[stat]))
		end
	end
	local function addCells(title, columns, cells)
		local shownCells = { }
		for _, cell in ipairs(cells) do
			if cell.value and cell.value ~= 0 then
				cell.text = cell.text or formatStat(cell.value, cell.fmt)
				table.insert(shownCells, cell)
			end
		end
		if title and shownCells[1] then
			addLine("^7"..title)
			addLine(" ", 4)
		end
		for first = 1, #shownCells, columns do
			if first > 1 then
				addLine(" ", 2)
			end
			addArt(CELL_HEIGHT, function(x, y, width)
				local cellWidth = (width - 12) / columns
				for index = first, math.min(first + columns - 1, #shownCells) do
					local cell = shownCells[index]
					local cellX = x + 6 + (index - first) * cellWidth
					local barWidth = cellWidth - 8
					DrawString(cellX + barWidth / 2, y, "CENTER_X", 14, "VAR", "^xB0B0B0"..cell.label)
					DrawString(cellX + barWidth / 2, y + 17, "CENTER_X", 18, "VAR BOLD", "^7"..cell.text)
					SetDrawColor(cell.color)
					DrawImage(nil, cellX, y + 40, barWidth, 2.5)
				end
			end)
		end
	end

	local mainDPS = math.max(stats.CombinedDPS or 0, stats.MinionDPS or 0)
	local primaryDPS, primaryName = mainDPS, nil
	for _, skill in ipairs(stats.fullDPSSkills) do
		if skill.dps >= primaryDPS and not skill.name:match(" DPS$") then
			primaryDPS, primaryName = skill.dps, skill.name
		end
	end
	local mainSkill = primaryName or stats.activeSkills[math.min(stats.mainActiveSkill or 1, #stats.activeSkills)]
	local skillName = mainSkill and mainSkill:gsub("^[%d%.]+x ", "") or ""
	if mainSkill or primaryDPS > 0 then
		local icons = stats.skillIcons[skillName] or { }
		local icon = getSkillIcon(icons.gem) or getSkillIcon(icons.skill)
		addArt(SKILL_ICON_SIZE, function(x, y)
			local textX = x + 6
			if icon then
				SetDrawColor(1, 1, 1)
				DrawImage(icon.handle, textX, y, SKILL_ICON_SIZE, SKILL_ICON_SIZE, unpack(icon))
				textX = textX + SKILL_ICON_SIZE + 8
			end
			DrawString(textX, y + (primaryDPS > 0 and 4 or 18), "LEFT", 16, "VAR", colorCodes.GEM..(mainSkill or ""))
			if primaryDPS > 0 then
				DrawString(textX, y + 21, "LEFT", 26, "VAR BOLD", "^7"..formatStat(primaryDPS).." DPS")
			end
		end)
	end
	if primaryDPS == mainDPS then
		addStat("Combined Total Damage", "CombinedAvg")
	end

	if stats.keystones[1] then
		addLine(" ", 4)
	end
	for first = 1, #stats.keystones, 2 do
		addArt(KEYSTONE_ICON_SIZE + 4, function(x, y, width)
			for index = first, math.min(first + 1, #stats.keystones) do
				local node = stats.keystones[index]
				local icon = main.tree[latestTreeVersion]:GetAssetByName(node.icon)
				local iconX = x + 6 + (index - first) * (width - 12) / 2
				if icon then
					SetDrawColor(1, 1, 1)
					DrawImage(icon.handle, iconX, y + 2, KEYSTONE_ICON_SIZE, KEYSTONE_ICON_SIZE, unpack(icon))
				end
				DrawString(iconX + KEYSTONE_ICON_SIZE + 6, y + 8, "LEFT", 14, "VAR", "^xF8E6CA"..node.dn)
			end
		end)
	end

	newSection = true
	local spirit = stats.SpiritUnreserved or stats.Spirit or 0
	addCells(nil, 4, {
		{ label = "Effective HP", value = stats.TotalEHP, color = colorCodes.NORMAL },
		{ label = "Life", value = stats.Life, color = colorCodes.LIFE },
		{ label = "Energy Shield", value = stats.EnergyShield, color = colorCodes.ES },
		{ label = "Runic Ward", value = stats.Ward, color = colorCodes.WARD },
		{ label = "Mana", value = stats.Mana, color = colorCodes.MANA },
		{ label = "Spirit", value = stats.Spirit, color = colorCodes.SPIRIT, text = (spirit < 0 and colorCodes.WARNING or "^7")..formatStat(spirit).."^7 / "..formatStat(stats.Spirit) },
		{ label = "Armour", value = stats.Armour, color = colorCodes.ARMOUR },
		{ label = "Evasion", value = stats.Evasion, color = colorCodes.EVASION },
		{ label = "Deflection", value = stats.DeflectionRating, color = colorCodes.EVASION },
	})
	newSection = true
	addCells(nil, 4, {
		{ label = "Strength", value = stats.Str, color = colorCodes.STRENGTH },
		{ label = "Dexterity", value = stats.Dex, color = colorCodes.DEXTERITY },
		{ label = "Intelligence", value = stats.Int, color = colorCodes.INTELLIGENCE },
		{ label = "Move Speed", value = ((stats.EffectiveMovementSpeedMod or 1) - 1) * 100, color = colorCodes.NORMAL, fmt = "%+.1f%%" },
	})
	newSection = true
	addCells("Resistances", 4, {
		{ label = "Fire", value = stats.FireResist, color = colorCodes.FIRE, fmt = "%.0f%%" },
		{ label = "Cold", value = stats.ColdResist, color = colorCodes.COLD, fmt = "%.0f%%" },
		{ label = "Lightning", value = stats.LightningResist, color = colorCodes.LIGHTNING, fmt = "%.0f%%" },
		{ label = "Chaos", value = stats.ChaosResist, color = colorCodes.CHAOS, fmt = "%.0f%%" },
	})
	newSection = true
	addCells("Max Hit", 5, {
		{ label = "Physical", value = stats.PhysicalMaximumHitTaken, color = colorCodes.PHYS },
		{ label = "Fire", value = stats.FireMaximumHitTaken, color = colorCodes.FIRE },
		{ label = "Cold", value = stats.ColdMaximumHitTaken, color = colorCodes.COLD },
		{ label = "Lightning", value = stats.LightningMaximumHitTaken, color = colorCodes.LIGHTNING },
		{ label = "Chaos", value = stats.ChaosMaximumHitTaken, color = colorCodes.CHAOS },
	})
end

function BuildListClass:Draw(viewPort, noTooltip)
	self.ListControl.Draw(self, viewPort, noTooltip)
	if noTooltip or not self.hoverValue or main.popups[1] then return end

	self:AddBuildTooltip(self.tooltip, self.hoverValue)
	local x, y = self:GetPos()
	local width = self:GetSize()
	local ttWidth = self.tooltip:GetSize()
	local rowY = y + 2 + (self.hoverIndex - 1) * self.rowHeight - self.controls.scrollBarV.offset
	SetDrawLayer(nil, 100)
	local tooltipArea = { x = viewPort.x, y = viewPort.y + 10, width = viewPort.width, height = viewPort.height - 20 }
	self.tooltip:Draw(x, rowY, math.min(width, viewPort.x + viewPort.width - x - ttWidth - 10), self.rowHeight, tooltipArea)
	for _, art in ipairs(self.tooltipArt) do
		art.draw(self.tooltip.drawnBounds.x, self.tooltip.drawnBounds.y + art.y, ttWidth)
	end
	SetDrawLayer(nil, 0)
end

function BuildListClass:GetDragValue(index, build)
	return "Build", build
end

function BuildListClass:CanReceiveDrag(type, build)
	return type == "Build"
end

function BuildListClass:ReceiveDrag(type, build, source)
	if type == "Build" then
		if self.hoverValue and self.hoverValue.folderName then
			local targetSubPath = self.hoverValue.subPath .. self.hoverValue.folderName .. "/"
			if buildListHelpers.CanMoveToSubPath(build, targetSubPath) then
				if build.folderName then
					main:MoveFolder(build.folderName, main.buildPath..build.subPath, main.buildPath..targetSubPath)
				else
					local destPath = self.listMode:GetDestName(targetSubPath, build.fileName)
					local res, msg = os.rename(build.fullFileName, destPath)
					if not res then
						main:OpenMessagePopup("Error", "Couldn't move '"..build.fullFileName.."' to '"..destPath.."': "..(msg or ""))
						return
					end
				end
				self.listMode:BuildList()
			end
		end
	end
end

function BuildListClass:CanDragToValue(index, build, source)
	return build.folderName and source.selValue ~= build and buildListHelpers.CanMoveToSubPath(source.selValue, build.subPath .. build.folderName .. "/")
end

function BuildListClass:OnSelClick(index, build, doubleClick)
	if doubleClick then
		self:LoadBuild(build)
		self.selDragging = false
		self.selDragActive = false
	end
end

function BuildListClass:OnSelCopy(index, build)
	self.copyBuild = build
	self.cutBuild = nil
end

function BuildListClass:OnSelCut(index, build)
	self.copyBuild = nil
	self.cutBuild = build
end

function BuildListClass:OnSelDelete(index, build)
	self:DeleteBuild(build)
end

function BuildListClass:OnSelKeyDown(index, build, key)
	if key == "RETURN" then
		self:LoadBuild(build)
	elseif key == "F2" then
		self:RenameBuild(build)
	end	
end
