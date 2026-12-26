-- Path of Building
--
-- Class: Tooltip
-- Tooltip
--
local ipairs = ipairs
local t_insert = table.insert
local t_concat = table.concat
local m_max = math.max
local m_floor = math.floor
local s_find = string.find
local s_format = string.format
local s_gmatch = string.gmatch

-- Constants

local BORDER_WIDTH = 1
local H_PAD	= 12
local V_PAD = 10
-- spell-checker: disable
local headerConfigs = {
	RELIC = {left="itemsheaderfoilleft.png", middle="itemsheaderfoilmiddle.png", right="itemsheaderfoilright.png", height=58, sideWidth=47, middleWidth=47, textYOffset=4, allowInfluenceIcon=true},
	UNIQUE = {left="itemsheaderuniqueleft.png", middle="itemsheaderuniquemiddle.png", right="itemsheaderuniqueright.png", height=58, sideWidth=47, middleWidth=47, textYOffset=4, allowInfluenceIcon=true},
	RARE = {left="itemsheaderrareleft.png", middle="itemsheaderraremiddle.png", right="itemsheaderrareright.png", height=58, sideWidth=47, middleWidth=47, textYOffset=4, allowInfluenceIcon=true},
	MAGIC = {left="itemsheadermagicleft.png", middle="itemsheadermagicmiddle.png", right="itemsheadermagicright.png", height=38, sideWidth=32, middleWidth=32, textYOffset=6, allowInfluenceIcon=true},
	NORMAL = {left="itemsheaderwhiteleft.png", middle="itemsheaderwhitemiddle.png", right="itemsheaderwhiteright.png", height=38, sideWidth=32, middleWidth=32, textYOffset=6, allowInfluenceIcon=true},
	JEWEL = {left="jewelpassiveheaderleft.png", middle="jewelpassiveheadermiddle.png", right="jewelpassiveheaderright.png", height=38, sideWidth=32, middleWidth=32, textYOffset=6},
	NOTABLE = {left="notablepassiveheaderleft.png", middle="notablepassiveheadermiddle.png", right="notablepassiveheaderright.png", height=38, sideWidth=38, middleWidth=32, textYOffset=6},
	PASSIVE = {left="normalpassiveheaderleft.png", middle="normalpassiveheadermiddle.png", right="normalpassiveheaderright.png", height=38, sideWidth=32, middleWidth=32, textYOffset=6},
	KEYSTONE = {left="keystonepassiveheaderleft.png", middle="keystonepassiveheadermiddle.png", right="keystonepassiveheaderright.png", height=38, sideWidth=32, middleWidth=32, textYOffset=6},
	ASCENDANCY = {left="ascendancypassiveheaderleft.png", middle="ascendancypassiveheadermiddle.png", right="ascendancypassiveheaderright.png", height=38, sideWidth=32, middleWidth=32, textYOffset=6},
	ORACLE_PASSIVE = {left="oraclenormalpassiveheaderleft.png", middle="oraclenormalpassiveheadermiddle.png", right="oraclenormalpassiveheaderright.png", height=38, sideWidth=32, middleWidth=32, textYOffset=6},
	ORACLE_NOTABLE = {left="oraclenotablepassiveheaderleft.png", middle="oraclenotablepassiveheadermiddle.png", right="oraclenotablepassiveheaderright.png", height=38, sideWidth=38, middleWidth=32, textYOffset=6},
	ORACLE_KEYSTONE = {left="oraclekeystonepassiveheaderleft.png", middle="oraclekeystonepassiveheadermiddle.png", right="oraclekeystonepassiveheaderright.png", height=38, sideWidth=32, middleWidth=32, textYOffset=6},
}
local headerInfluence = {
	Fractured = "Assets/fractureditemsymbol.png",
	Desecrated = "Assets/veileditemsymbol.png",
	Mutated = "Assets/vaalitemicon.png",
}
local separatorConfigs = {
	RELIC = "Assets/itemsseparatorfoil.png",
	UNIQUE = "Assets/itemsseparatorunique.png",
	RARE = "Assets/itemsseparatorrare.png",
	MAGIC = "Assets/itemsseparatormagic.png",
	NORMAL = "Assets/itemsseparatorwhite.png",
	GEM = "Assets/itemsseparatorgem.png",
}
-- spell-checker: enable

-- Cache tooltip assets
local tooltipAssetCache = {
	header = {},
	influence = {},
	separator = {},
	tab = {},
}

local function getCachedImage(cache, key, path)
	local image = cache[key]

	if image == nil then
		image = NewImageHandle()
		image:Load(path)
		cache[key] = image
	end

	return image
end

local function getTabImage(name)
	return getCachedImage(tooltipAssetCache.tab, name, "Assets/gemhover" .. name .. ".png")
end

local function getHeaderImage(rarity, location, isRunic)
	local resolvedRarity = headerConfigs[rarity] and rarity or "NORMAL"
	local runic = isRunic and "runic" or ""
	local key = runic .. ":" .. resolvedRarity .. ":" .. location
	local path = "Assets/" .. runic .. headerConfigs[resolvedRarity][location]
	return getCachedImage(tooltipAssetCache.header, key, path)
end

local function getInfluenceIconImage(influence)
	return getCachedImage(tooltipAssetCache.influence, influence, headerInfluence[influence])
end

local function getSeparatorImage(rarity)
	local path = separatorConfigs[rarity] or separatorConfigs["NORMAL"]
	return getCachedImage(tooltipAssetCache.separator, rarity, path)
end

local skillAssetMap
local missingSkillAssets = { }
local function getSkillAssetByName(name)
	if not name or not data.skillAssets then
		return nil
	end
	if not skillAssetMap then
		skillAssetMap = { }
		for file, fileInfo in pairs(data.skillAssets.ddsCoords or { }) do
			local assetData = { }
			assetData.handle = NewImageHandle()
			assetData.handle:Load("Data/Skills/" .. file, "CLAMP")
			assetData.width, assetData.height = assetData.handle:ImageSize()
			for assetName, positionData in pairs(fileInfo) do
				local asset = {
					found = assetData.width > 0,
					handle = assetData.handle,
					width = assetData.width,
					height = assetData.height,
				}
				skillAssetMap[assetName] = applyDDSCoords(asset, positionData, assetData.width, assetData.height)
			end
		end
	end
	if not skillAssetMap[name] and not missingSkillAssets[name] then
		missingSkillAssets[name] = true
		ConPrintf("missing skill asset with name " .. name)
	end
	return skillAssetMap[name]
end

---@class Tooltip
local TooltipClass = newClass("Tooltip")

function TooltipClass:Tooltip()
	self.lines = { }
	self.blocks = { }
	self:Clear()
	return self
end

function TooltipClass:Clear(clearUpdateParams)
	wipeTable(self.lines)
	wipeTable(self.blocks)
	if self.updateParams and clearUpdateParams then
		wipeTable(self.updateParams)
	end
	self.tooltipHeader = false
	self.isUniqueGem = nil
	self.runicItem = nil
	self.titleYOffset = 0
	self.tab = nil
	self.subTab = nil
	self.tabRects = nil
	self.recipe = nil
	self.gemIcon = nil
	self.gemBackground = nil
	self.center = false
	self.maxWidth = nil
	self.minWidth = nil
	self.color = { 0.5, 0.3, 0 }
	t_insert(self.blocks, { height = 0 })
end

function TooltipClass:CheckForUpdate(...)
	local doUpdate = false
	if not self.updateParams then
		self.updateParams = { }
	end

	for i = 1, select('#', ...) do
		local temp = select(i, ...)
		if self.updateParams[i] ~= temp then
			self.updateParams[i] = temp
			doUpdate = true
		end
	end
	if doUpdate or self.updateParams.notSupportedModTooltips ~= main.notSupportedModTooltips then
		self.updateParams.notSupportedModTooltips = main.notSupportedModTooltips
		self:Clear()
		return true
	end
end

-- Finds which keywords from self.keywords (displayed word -> keyword id) appear in a line.
-- For one row of a wrapped line, pass the whole line and which part of it the row covers,
-- so a keyword split over two rows is found on both
function TooltipClass:FindKeywords(text, rowStart, rowLength)
	if not self.keywords then
		return
	end
	local plain = StripEscapes(text)
	rowStart = rowStart or 1
	local rowEnd = rowStart + (rowLength or #plain) - 1
	local spans = { }
	for word, id in pairs(self.keywords) do
		local popup = data.keywordPopups[id]
		if popup and popup.description ~= "" then
			local s, e = plain:find(word, 1, true)
			while s do
				-- whole words only, so "Hit" doesn't match inside "White"
				if not plain:sub(s - 1, s - 1):match("%w") and not plain:sub(e + 1, e + 1):match("%w") then
					local from, to = m_max(s, rowStart), math.min(e, rowEnd)
					if from <= to then
						t_insert(spans, { prefix = plain:sub(rowStart, from - 1), text = plain:sub(from, to), id = id })
					end
				end
				s, e = plain:find(word, e + 1, true)
			end
		end
	end
	return spans
end

function TooltipClass:AddLine(size, text, font, background, modLine)
	if text then
		local fontToUse
		if main.showFlavourText then
			fontToUse = font or "VAR"
		else
			fontToUse = "VAR"
		end
		local activeColour
		for line in s_gmatch(text .. "\n", "([^\n]*)\n") do
			if line:match("^.*(Equipping)") == "Equipping" or line:match("^.*(Removing)") == "Removing" then
				t_insert(self.blocks, { height = size + 2})
			else
				self.blocks[#self.blocks].height = self.blocks[#self.blocks].height + size + 2
			end
			if self.maxWidth then
				local rowStart = 1
				for _, wrappedLine in ipairs(main:WrapString(line, size, self.maxWidth - H_PAD)) do
					local rowLength = #StripEscapes(wrappedLine)
					if activeColour then wrappedLine = activeColour .. wrappedLine end
					for pos, code in s_gmatch(wrappedLine, "()%^(.)") do
						if code == "x" and wrappedLine:sub(pos + 2, pos + 7):match("^%x%x%x%x%x%x$") then
							activeColour = wrappedLine:sub(pos, pos + 7)
						elseif code == "7" then
							activeColour = nil
						end
					end
					if activeColour then wrappedLine = wrappedLine .. "^7" end
					t_insert(self.lines, { size = size, text = wrappedLine, block = #self.blocks, font = fontToUse, center = self.center, background = background, modLine = modLine, keywords = self:FindKeywords(line, rowStart, rowLength), tab = self.tab, subTab = self.subTab })
					rowStart = rowStart + rowLength + 1
				end
			else
				t_insert(self.lines, { size = size, text = line, block = #self.blocks, font = fontToUse, center = self.center, background = background, modLine = modLine, keywords = self:FindKeywords(line), tab = self.tab, subTab = self.subTab })
			end
		end
	end
end

function TooltipClass:AddBuildPlannerNote(size, text, prefix)
	-- BuildPlanner colours can be nested, so restore the parent colour after each child.
	local lineStyles = { }
	local function parse(start, finish, colour, startsLine, endsLine)
		local out, pos = { }, start
		local function append(value)
			t_insert(out, colour and value:gsub("\n", "^7\n" .. colour) or value)
		end
		while pos <= finish do
			local tagStart = s_find(text, "<", pos, true)
			if not tagStart or tagStart > finish then
				append(text:sub(pos, finish))
				break
			end
			append(text:sub(pos, tagStart - 1))
			local tagEnd = s_find(text, ">", tagStart + 1, true)
			local tag = tagEnd and tagEnd <= finish and text:sub(tagStart + 1, tagEnd - 1):lower()
			local newColour
			if tag == "red" then
				newColour = "^xFF0000"
			elseif tag then
				local r, g, b = tag:match("^rgb%(%s*(%d+)%s*,%s*(%d+)%s*,%s*(%d+)%s*%)$")
				if r and tonumber(r) <= 255 and tonumber(g) <= 255 and tonumber(b) <= 255 then
					newColour = s_format("^x%02X%02X%02X", tonumber(r), tonumber(g), tonumber(b))
				end
			end
			local isMarkup = newColour or tag == "r" or tag == "b" or tag == "i" or tag == "u" or tag == "s" or tag == "m" or tag == "l"
			local openBrace = tagEnd and tagEnd + 1
			local validMarkup = isMarkup and text:sub(openBrace, openBrace) == "{"
			local closeBrace, depth = openBrace, 0
			if validMarkup then
				depth, closeBrace = 1, openBrace + 1
				while closeBrace <= finish and depth > 0 do
					local char = text:sub(closeBrace, closeBrace)
					if char == "{" then depth += 1 elseif char == "}" then depth -= 1 end
					closeBrace += 1
				end
			end
			if validMarkup and depth == 0 then
				local coversLineStart = tagStart == start and startsLine or text:sub(tagStart - 1, tagStart - 1) == "\n"
				local coversLineEnd = closeBrace - 1 == finish and endsLine or text:sub(closeBrace, closeBrace) == "\n"
				if not newColour and coversLineStart and coversLineEnd then
					local font, lineSize
					if tag == "b" then font = "VAR BOLD" elseif tag == "i" then font = "FONTIN SC ITALIC" elseif tag == "r" then font = false end
					if tag == "s" then lineSize = m_floor(size * 0.75 + 0.5) elseif tag == "m" then lineSize = size elseif tag == "l" then lineSize = m_floor(size * 1.25 + 0.5) end
					if font ~= nil or lineSize then
						local line = 1
						for _ in text:sub(1, tagStart - 1):gmatch("\n") do line += 1 end
						local lastLine = line
						for _ in text:sub(tagStart, closeBrace - 1):gmatch("\n") do lastLine += 1 end
						for index = line, lastLine do
							lineStyles[index] = lineStyles[index] or { }
							if font ~= nil then lineStyles[index].font = font end
							if lineSize then lineStyles[index].size = lineSize end
						end
					end
				end
				if newColour then t_insert(out, newColour) end
				t_insert(out, parse(openBrace + 1, closeBrace - 2, newColour or colour, coversLineStart, coversLineEnd))
				if newColour then t_insert(out, colour or "^7") end
				pos = closeBrace
			elseif tagEnd and tagEnd <= finish then
				append(text:sub(tagStart, tagEnd))
				pos = tagEnd + 1
			else
				append(text:sub(tagStart, finish))
				break
			end
		end
		return t_concat(out)
	end

	local renderedText = parse(1, #text, nil, true, true)
	local line = 1
	for renderedLine in (renderedText .. "\n"):gmatch("([^\n]*)\n") do
		local style = lineStyles[line]
		self:AddLine(style and style.size or size, (line == 1 and (prefix or "") or "") .. renderedLine, style and style.font)
		line += 1
	end
end

function TooltipClass:SetRecipe(recipe)
	self.recipe = recipe
end

function TooltipClass:AddSeparator(size)
	size = size or 10

	local lastLine = self.lines[#self.lines]
	if lastLine and lastLine.separatorImage and lastLine.tab == self.tab and lastLine.subTab == self.subTab then
		-- Prevent back-to-back separator lines
		return
	end

	local separatorImage = nil

	if self.tooltipHeader then
		local rarity = tostring(self.tooltipHeader):upper()
		separatorImage = getSeparatorImage(rarity)
	end

	local lastBlock = lastLine and lastLine.block or 1
	t_insert(self.lines, {
		separatorImage = separatorImage,
		size = size,
		block = lastBlock,
		tab = self.tab,
		subTab = self.subTab,
	})
end

function TooltipClass:AddTabs(labels, owner)
	if self.tabOwner ~= owner then
		self.tabOwner = owner
		self.selTab = 1
		self.selSubTab = 1
	end
	self.tabRects = self.tabRects or { }
	local font = main.showFlavourText and "FONTIN SC" or "VAR"
	local row
	for index, label in ipairs(labels) do
		local width = DrawStringWidth(16, font, label) + 20
		if not row or row.width + width > self.minWidth - H_PAD then
			row = { width = 0, isSubRow = self.tab ~= nil }
			t_insert(self.lines, { size = 24, text = "", block = #self.blocks, font = font, center = true, tabs = row, tab = self.tab })
			self.blocks[#self.blocks].height += 26
		end
		t_insert(row, { index = index, label = label, width = width })
		row.width += width
	end
	row.hasDivider = true
end

function TooltipClass:ClickTab()
	for _, rect in ipairs(self.tabRects or { }) do
		if isMouseInRegion(rect) then
			if rect.isSubTab then
				self.selSubTab = rect.index
			elseif rect.index ~= self.selTab then
				self.selTab = rect.index
				self.selSubTab = 1
			end
			return
		end
	end
end

function TooltipClass:GetTabLines()
	local lines, tabHeights, subTabHeights = { }, { }, { }
	local height, tallest = 0, 0
	for _, line in ipairs(self.lines) do
		local tab, subTab = line.tab, line.subTab
		self.minWidth = m_max(self.minWidth, line.text and DrawStringWidth(line.size, line.font, line.text) or 0)
		if not tab then
			height += line.size + 2
		elseif not subTab then
			tabHeights[tab] = (tabHeights[tab] or 0) + line.size + 2
		else
			subTabHeights[tab] = subTabHeights[tab] or { }
			subTabHeights[tab][subTab] = (subTabHeights[tab][subTab] or 0) + line.size + 2
		end
		if not tab or tab == self.selTab and (not subTab or subTab == self.selSubTab) then
			t_insert(lines, line)
		end
	end
	for tab, tabHeight in pairs(tabHeights) do
		local tallestSubTab = 0
		for _, subTabHeight in pairs(subTabHeights[tab] or { }) do
			tallestSubTab = m_max(tallestSubTab, subTabHeight)
		end
		tallest = m_max(tallest, tabHeight + tallestSubTab)
	end
	return lines, height + tallest + V_PAD
end

function TooltipClass:DrawTabs(line)
	local x = m_floor(line[1] - line.tabs.width / 2)
	SetDrawColor(1, 1, 1)
	if line.tabs.hasDivider then
		DrawImage(getTabImage("dividergreenbig"), line[1] - self.minWidth / 2, line[2] + 17, self.minWidth, 3)
	end
	for _, tab in ipairs(line.tabs) do
		local rect = { x = x + 2, y = line[2], width = tab.width - 4, height = 20, index = tab.index, isSubTab = line.tabs.isSubRow }
		local selected = tab.index == (rect.isSubTab and self.selSubTab or self.selTab)
		local art = selected and "tabactive" or "tabinactive"
		SetDrawColor(1, 1, 1)
		DrawImage(getTabImage(art .. "left"), rect.x, rect.y, 7, rect.height)
		DrawImage(getTabImage(art .. "center"), rect.x + 7, rect.y, rect.width - 14, rect.height)
		DrawImage(getTabImage(art .. "right"), rect.x + rect.width - 7, rect.y, 7, rect.height)
		DrawString(rect.x + rect.width / 2, rect.y + 2, "CENTER_X", 16, line[5], ((selected or isMouseInRegion(rect)) and colorCodes.GEMINFO or "^x486463") .. tab.label)
		t_insert(self.tabRects, rect)
		x += tab.width
	end
	SetDrawColor(1, 1, 1)
end

function TooltipClass:GetSize()
	local ttW, ttH = 0, 0
	for i, data in ipairs(self.lines) do
		if data.text or (self.lines[i - 1] and self.lines[i + 1] and self.lines[i + 1].text) then
			ttH = ttH + data.size + 2
		end
		if data.text then
			ttW = m_max(ttW, DrawStringWidth(data.size, data.font, data.text))
		end
	end

	-- Account for recipe display
	if self.recipe and self.lines[1] then
		local title = self.lines[1]
		local font = main.showFlavourText and "FONTIN" or "VAR"
		local imageX = DrawStringWidth(title.size, font, title.text) + title.size
		local recipeTextSize = (title.size * 3) / 4
		for _, recipeInfo in ipairs(self.recipe) do
			local recipeName = recipeInfo.name
			-- Trim "Oil" from the recipe name, which normally looks like "GoldenOil"
			local recipeNameShort = recipeName
			if #recipeNameShort > 3 and recipeNameShort:sub(-3) == "Oil" then
				recipeNameShort = recipeNameShort:sub(1, #recipeNameShort - 3)
			end
			imageX = imageX + DrawStringWidth(recipeTextSize, font, recipeNameShort) + title.size * 1.25
		end
		ttW = m_max(ttW, imageX)
	end

	if self.minWidth then
		ttW = m_max(ttW, self.minWidth)
	end

	return ttW + H_PAD, ttH + V_PAD
end

function TooltipClass:GetDynamicSize(viewPort)
	local allLines = self.lines
	local tallestTabH = 0
	if self.tabRects then
		self.lines, tallestTabH = self:GetTabLines()
	end
	local staticttW, staticttH = self:GetSize()
	if self.tooltipHeader and main.showFlavourText and self.lines[1] and self.lines[1].text then
		local rarity = tostring(self.tooltipHeader):upper()
		local config = headerConfigs[rarity] or headerConfigs.NORMAL
		self.titleYOffset = config.textYOffset or 0
		staticttW = m_max(staticttW, DrawStringWidth(self.lines[1].size, self.lines[1].font, self.lines[1].text) + 50)
	end
	local columns, ttH, _, extraColumnWidth = self:CalculateColumns(0, 0, staticttH, staticttW, viewPort)

	-- ensure extra column width has sensible value
	extraColumnWidth = (columns > 1 and extraColumnWidth > 0) and extraColumnWidth or staticttW
	local ttW = staticttW + (m_max(columns - 1, 0) * extraColumnWidth)

	self.lines = allLines
	return ttW + H_PAD, m_max(ttH, tallestTabH) + V_PAD
end

--- Calculates the column breaks, layout heights, and individual rendering instructions for tooltip lines.
--- By default, items exceeding window height will wrap to a new column.
---@param ttY number Base y-coordinate for the tooltip content
---@param ttX number Base x-coordinate for the tooltip content
---@param ttH number The total estimated height of the tooltip content, used to determine column breakpoints
---@param ttW number The pixel width of the primary (first) tooltip column
---@param viewPort table A table `{x, y, width, height}` containing active screen boundaries
---@return number columns The total number of layout columns generated
---@return number maxColumnHeight The maximum pixel height reached across all formatted columns
---@return table drawStack An array of sequential rendering instructions (texts, images, separators, and their coordinates)
---@return number extraColumnWidth The required dynamic pixel width calculated for any additional columns beyond the first
function TooltipClass:CalculateColumns(ttY, ttX, ttH, ttW, viewPort)
	local y = ttY + 2 * BORDER_WIDTH
	if self.titleYOffset then
		y = y + self.titleYOffset
	end
	local x = ttX
	local columns = 1 -- reset to count columns by block heights
	local currentBlock = 1
	local extraColumnWidth = 0
	local maxColumnHeight = 0
	local drawStack = {}
	local font

	for i, data in ipairs(self.lines) do
		-- Handle first line with recipe/oils
		if main.showFlavourText then
			font = data.font or "VAR"
		else
			font = "VAR"
		end
		if self.recipe and i == 1 and data.text then
			local title = data
			local titleSize = title.size
			local recipeTextSize = math.floor(titleSize * 3 / 4)
			local padding = 4

			-- Measure total width for centering
			local totalWidth = DrawStringWidth(titleSize, font, title.text)
			local oilWidths = {}
			for _, r in ipairs(self.recipe) do
				local rn = r.name
				if #rn > 3 and rn:sub(-3) == "Oil" then
					rn = rn:sub(1, #rn - 3)
				end
				local textW = DrawStringWidth(recipeTextSize, font, rn)
				local iconW = titleSize
				table.insert(oilWidths, {rn, r.sprite, textW, iconW})
				totalWidth = totalWidth + textW + iconW + padding
			end

			-- Center title + oils
			local curX = ttX + ttW / 2 - totalWidth / 2
			-- Draw title
			t_insert(drawStack, {curX, y + (titleSize - titleSize)/2, "LEFT", titleSize, font, title.text})
			curX = curX + DrawStringWidth(titleSize, font, title.text) + (H_PAD / 2)

			-- Draw oils
			local maxOilHeight = 0
			for _, part in ipairs(oilWidths) do
				local rn, sprite, textW, iconW = part[1], part[2], part[3], part[4]
				if main.showFlavourText then
					rn = "^xF8E6CA" .. rn
				end
				t_insert(drawStack, {curX, y + (titleSize - recipeTextSize)/2, "LEFT", recipeTextSize, font, rn})
				curX = curX + textW
				t_insert(drawStack, {sprite, curX, y, iconW, iconW})
				curX = curX + iconW + padding
				maxOilHeight = m_max(maxOilHeight, recipeTextSize, iconW)
			end

			-- Advance y by max height
			y = y + m_max(titleSize, maxOilHeight) + 2

			-- Mark line handled so it won’t print again
			data._handled = true
		end

		-- Normal text handling (skip if first line handled)
		if data.text and not data._handled then
			-- Column break logic
			if currentBlock ~= data.block and self.blocks[data.block].height + y > ttY + math.min(ttH, viewPort.height) then
				y = ttY + 2 * BORDER_WIDTH
				x = ttX + ttW * columns
				columns = columns + 1
			end
			currentBlock = data.block

			local lineCentered = data.center
			if lineCentered == nil then
				lineCentered = self.center
			end
			local lineX = lineCentered and (x + ttW / 2) or (x + (H_PAD / 2))
			local lineAlign = lineCentered and "CENTER_X" or "LEFT"

			local stackEntry = {lineX, y, lineAlign, data.size, font, data.text, background = data.background}
			if data.modLine then
				stackEntry.tooltipLine = data
				stackEntry.bounds = { x = x + (H_PAD / 2), y = y, width = ttW - H_PAD, height = data.size + 2 }
				stackEntry.strikethrough = data.modLine.disabled
			end
			stackEntry.keywords = data.keywords
			stackEntry.tabs = data.tabs
			t_insert(drawStack, stackEntry)
			y = y + data.size + 2

			-- track max width for extra columns
			if columns > 1 then
				extraColumnWidth = m_max(extraColumnWidth, DrawStringWidth(data.size, font, data.text) + H_PAD)
			end

		elseif data.separatorImage and main.showFlavourText then
			local sepSize = data.size or 10
			if currentBlock ~= data.block and y + sepSize > ttY + math.min(ttH, viewPort.height) then
				y = ttY + 2 * BORDER_WIDTH
				x = ttX + ttW * columns
				columns = columns + 1
			end
			currentBlock = data.block
			t_insert(drawStack, {{ handle = data.separatorImage, isSeparator = true }, x + (H_PAD / 2), y, ttW - H_PAD, sepSize})
			y = y + sepSize

		elseif self.lines[i + 1] and self.lines[i - 1] and self.lines[i + 1].text then
			t_insert(drawStack, {nil, x, y - 1 + data.size / 2, ttW - BORDER_WIDTH, 2})
			y = y + data.size + 2
		end

		maxColumnHeight = m_max(y - ttY + 2 * BORDER_WIDTH, maxColumnHeight)
	end

	-- Resizing/Shrinking drawStack elements in extra columns
	-- NOTE: this logic depends on the current structure of `drawStack` --> needs adjustment if lengths or coordinates logic changes
	if columns > 1 and extraColumnWidth > 0 then
	 	for _, line in ipairs(drawStack) do
			local isText = #line >= 6 -- Text elements have 6 props, images/separators have 5
			local xIdx = isText and 1 or 2 -- `x` value at index 1 for text, 2 otherwise
			local origX = line[xIdx]

			-- calculate column index (origX is at least x * original widths from start)
			local colIndex = m_floor((origX - ttX) / ttW) + 1

			if colIndex > 1 then
				local oldBaseX = ttX + ttW * (colIndex - 1)
				local newBaseX = ttX + ttW + extraColumnWidth * (colIndex - 2) -- `- 2` because first column is unchanged

				-- Update x coordinates
				if isText and line[3] == "CENTER_X" then
					-- centered texts
					line[xIdx] = newBaseX + extraColumnWidth / 2
				else
					-- "LEFT" aligned text and images (NOTE: "RIGHT" aligned does not seem to exist)
					line[xIdx] = origX - oldBaseX + newBaseX
				end
				if line.bounds then
					line.bounds.x = line.bounds.x - oldBaseX + newBaseX
					line.bounds.width = extraColumnWidth - H_PAD
				end

				-- Resize separators/dividers (technically unlikely to appear in extra columns, but just in case)
				if not isText then
					-- separator images have `width` value at index 4
					if line[1] and type(line[1]) == "table" and line[1].isSeparator then
						line[4] = extraColumnWidth - H_PAD -- "fancy" separators get extra padding
					else
						line[4] = extraColumnWidth - BORDER_WIDTH
					end
				end
			end
		end
	end

	return columns, maxColumnHeight, drawStack, extraColumnWidth
end
--- Draws tooltip to screen
---@param x number x-coordinate to draw the tooltip at
---@param y number y-coordinate to draw the tooltip at
---@param w number|nil optional width of the UI element being hovered over. Tooltip will position itself outside this box (if possible)
---@param h number|nil optional height of the UI element being hovered over. Needs to be provided alongside `w`
---@param viewPort table A table `{x, y, width, height}` contains active screen boundaries
function TooltipClass:Draw(x, y, w, h, viewPort)
	self.keywordRects = { }
	if #self.lines == 0 or main.pinnedTooltip and w and h then
		return
	end
	local allLines = self.lines
	if self.tabRects then
		self.tabRects = { }
		local tallestTabH
		self.lines, tallestTabH = self:GetTabLines()
		if h and y + tallestTabH > viewPort.y + viewPort.height then
			y = m_max(viewPort.y, y + h - tallestTabH)
		end
	end
	local ttW, ttH = self:GetSize()

	-- ensure ttW is at least title width + 50 pixels, this fixes the header image for Magic items and some Tree passives.
	if self.tooltipHeader and main.showFlavourText and self.lines[1] and self.lines[1].text then
		local titleW = DrawStringWidth(self.lines[1].size, self.lines[1].font, self.lines[1].text)
		if titleW + 50 > ttW then
			ttW = titleW + 50
		end
	end
	local config
	if self.tooltipHeader and main.showFlavourText and self.lines[1] and self.lines[1].text then
		local rarity = tostring(self.tooltipHeader):upper()
		config = headerConfigs[rarity] or headerConfigs.NORMAL
		self.titleYOffset = config.textYOffset or 0
	end
	local ttX = x
	local ttY = y
	local isHoverToolTip = w and h -- `w` and `h` typically only provided for hover tooltips
	if isHoverToolTip then
		ttX = ttX + w + 5
		if ttX + ttW > viewPort.x + viewPort.width then
			ttX = m_max(viewPort.x, x - 5 - ttW)
			if ttX + ttW > x then
				ttY = ttY + h
			end
		end
		if ttY + ttH > viewPort.y + viewPort.height then
			ttY = m_max(viewPort.y, y + h - ttH)
		end
	end

	SetDrawColor(1, 1, 1)

	-- Initial column calculation
	local columns, maxColumnHeight, drawStack, extraColumnWidth = self:CalculateColumns(ttY, ttX, ttH, ttW, viewPort)

	-- ensure extraColumnWidth has sensible value and calculate new total width (original width + extraColumns)
	extraColumnWidth = (columns > 1 and extraColumnWidth > 0) and extraColumnWidth or ttW
	local totalDrawWidth = ttW + (m_max(columns - 1, 0) * extraColumnWidth)

	-- If hover tooltip and extra columns don't fit, shift to left and adjust drawStack (because hover tooltips can't scroll)
	if columns > 1 and isHoverToolTip and totalDrawWidth + ttX >= viewPort.x + viewPort.width then
		local newX = m_max(viewPort.x, viewPort.x + viewPort.width - totalDrawWidth)
		local offsetX = newX - ttX
		ttX = newX

		for _, line in ipairs(drawStack) do
			if #line < 6 then
				-- Text element entries have 6 entries and `x` at `[2]`
				line[2] = line[2] + offsetX
			else
				-- Image, Separators, etc. have 5 entries and `x` at `[1]`
				line[1] = line[1] + offsetX
			end
			if line.bounds then
				line.bounds.x = line.bounds.x + offsetX
			end
		end
	end

	self.drawnBounds = { x = ttX, y = ttY, width = totalDrawWidth, height = maxColumnHeight }
	-- background shading currently must be drawn before text lines.  API change will allow something like the commented lines below
	SetDrawColor(0, 0, 0, .85)
	--SetDrawLayer(nil, GetDrawLayer() - 5)
	DrawImage(nil, ttX, ttY + BORDER_WIDTH, totalDrawWidth - BORDER_WIDTH, maxColumnHeight - 2 * BORDER_WIDTH)
	--SetDrawLayer(nil, GetDrawLayer())
	SetDrawColor(1, 1, 1)

	-- Item header (drawn within borders)
	if self.tooltipHeader and main.showFlavourText and self.lines[1] and self.lines[1].text then
		local rarity = tostring(self.tooltipHeader):upper()
		local isRunic = self.runicItem ~= nil
		local config = headerConfigs[rarity] or headerConfigs.NORMAL
		-- Animate RELIC header color (light green → bright yellow → white)
		if rarity == "RELIC" and main.showAnimations then
			local t = GetTime() * 0.003

			-- Three phase-shifted sine waves
			local s1 = math.sin(t)
			local s2 = math.sin(t + 2.094) -- +120°
			local s3 = math.sin(t + 4.188) -- +240°

			local r = 0.8 + 0.2 * ((s1 + 1) / 2)   -- boosts yellows/whites
			local g = 0.75 + 0.25 * ((s2 + 1) / 2) -- slightly darker green range
			local b = 0.6 + 0.15 * ((s3 + 1) / 2)  -- minimal blue, keeps warmth

			SetDrawColor(r, g, b)
		else
			SetDrawColor(1, 1, 1)
		end

		self.titleYOffset = config.textYOffset or 0

		local headerHeight = config.height
		local headerSideWidth = config.sideWidth
		local headerMiddleWidth = config.middleWidth

		local headerX = ttX + BORDER_WIDTH
		local headerY = ttY + BORDER_WIDTH
		local headerTotalWidth = ttW - 2 * BORDER_WIDTH
		local headerMiddleAreaWidth = m_max(0, headerTotalWidth - 2 * headerSideWidth)

		if self.tooltipHeader ~= "GEM" then
			-- Draw left cap first, then influence icon on top
			DrawImage(getHeaderImage(rarity, "left", isRunic), headerX, headerY, headerSideWidth, headerHeight)
			if self.influenceHeader1 and config.allowInfluenceIcon then
				DrawImage(getInfluenceIconImage(self.influenceHeader1), headerX + 2, headerY + (headerHeight - (headerHeight/2))/2, headerHeight/2, headerHeight/2)
			end

			-- Draw middle fill
			if headerMiddleAreaWidth > 0 then
				local drawX = headerX + headerSideWidth
				local endX = headerX + headerTotalWidth - headerSideWidth
				while drawX + headerMiddleWidth <= endX do
					DrawImage(getHeaderImage(rarity, "middle", isRunic), drawX, headerY, headerMiddleWidth, headerHeight)
					drawX = drawX + headerMiddleWidth
				end
				local remainingWidth = endX - drawX
				if remainingWidth > 0 then
					DrawImage(getHeaderImage(rarity, "middle", isRunic), drawX, headerY, remainingWidth, headerHeight)
				end
			end

			-- Draw right cap
			DrawImage(getHeaderImage(rarity, "right", isRunic), headerX + headerTotalWidth - headerSideWidth, headerY, headerSideWidth, headerHeight)
			if self.influenceHeader2 and config.allowInfluenceIcon then
				DrawImage(getInfluenceIconImage(self.influenceHeader2), headerX + headerTotalWidth - (headerHeight/2) - 2, headerY + (headerHeight - (headerHeight/2))/2, headerHeight/2, headerHeight/2)
			end
		elseif self.tooltipHeader == "GEM" then
			local gemIconImage = getSkillAssetByName(self.gemIcon)
			local gemBGImage = getSkillAssetByName(self.gemBackground)
			local headerPath = self.isUniqueGem and "Assets/gemhovertitleunique.png" or "Assets/gemhovertitle.png"
			if not self.gemHeaderImage or self.gemHeaderImagePath ~= headerPath then
				self.gemHeaderImage = NewImageHandle()
				self.gemHeaderImage:Load(headerPath)
				self.gemHeaderImagePath = headerPath
			end
			if not self.gemIconBorder then
				self.gemIconBorder = NewImageHandle()
				self.gemIconBorder:Load("Assets/skillpanelskilliconframe.png")
			end
			DrawImage(self.gemHeaderImage, headerX, headerY, 375, 59)
			if gemIconImage then
				DrawImage(gemIconImage.handle, headerX + 21, headerY + 6, 46, 46, unpack(gemIconImage))
				DrawImage(self.gemIconBorder, headerX + 21, headerY + 6, 48, 48)
			end
			if gemBGImage then
				DrawImage(gemBGImage.handle, headerX + headerTotalWidth -500, headerY, 500, 266, unpack(gemBGImage))
			else
				if not self.gemEmptyImage then
					self.gemEmptyImage = NewImageHandle()
					self.gemEmptyImage:Load("Assets/gemhoverimageempty.png")
				end
				DrawImage(self.gemEmptyImage, headerX + headerTotalWidth -500, headerY, 500, 266)
			end
		end
	end

	-- Draw lines and images
	local firstSeparatorSkipped = false
	for _, line in ipairs(drawStack) do
		if #line < 6 then
			local skip = false
			if line[1] and type(line[1]) == "table" and line[1].isSeparator then
				-- Only skip first separator for items and skill gems
				local tooltipType = self.tooltipHeader and tostring(self.tooltipHeader):upper() or ""
				if main.showFlavourText and not firstSeparatorSkipped and
				(tooltipType == "RELIC" or tooltipType == "UNIQUE" or tooltipType == "RARE" or tooltipType == "MAGIC" or tooltipType == "GEM" or tooltipType == "JEWEL") then
					firstSeparatorSkipped = true
					skip = true
				else
					SetDrawColor(1, 1, 1)
				end
			elseif type(self.color) == "string" then
				SetDrawColor(self.color)
			else
				SetDrawColor(unpack(self.color))
			end
			if not skip then
				if line[1] and line[1].handle then
					local args = { line[1].handle, line[2], line[3], line[4], line[5] }
					for _, v in ipairs(line[1]) do
						t_insert(args, v)
					end
					SetDrawColor(1,1,1)
					DrawImage(unpack(args))
				else
					DrawImage(unpack(line))
				end
			end
		else
			if line.tooltipLine then
				line.tooltipLine.bounds = line.bounds
			end
			-- Draw background if specified, used for gem mod lines and desecrated mods on items.
			local bg = line.background
			if bg then
				-- Save current draw color BEFORE drawing background image, otherwise wrapped strings print white text for later lines.
				local prevR, prevG, prevB, prevA = GetDrawColor()

				if type(bg) == "string" then
					if not self._bgHandles then
						self._bgHandles = {}
					end
					if not self._bgHandles[bg] then
						local h = NewImageHandle()
						h:Load("Assets/" .. bg .. ".png")
						self._bgHandles[bg] = h
					end
					bg = self._bgHandles[bg]
				end

				local x = ttX
				local y = line[2] - 1
				local width = ttW - 8
				local height = line[4] + 3
				SetDrawColor(1,1,1,1)
				DrawImage(bg, x + 4, y, width, height)

				-- Restore color BEFORE DrawString
				SetDrawColor(prevR, prevG, prevB, prevA)
			end

			-- Draw text line
			DrawString(unpack(line))
			if line.tabs then
				self:DrawTabs(line)
			end
			if line.strikethrough then
				local prevR, prevG, prevB, prevA = GetDrawColor()
				local textW = DrawStringWidth(line[4], line[5], line[6])
				local strikeX = line[3] == "CENTER_X" and line[1] - textW / 2 or line[1]
				SetDrawColor(0.75, 0.75, 0.75, 0.35)
				DrawImage(nil, strikeX, line[2] + line[4] / 2, textW, 1)
				SetDrawColor(prevR, prevG, prevB, prevA)
			end
			if line.keywords and line.keywords[1] then
				local prevR, prevG, prevB, prevA = GetDrawColor()
				local textW = DrawStringWidth(line[4], line[5], line[6])
				local textX = line[3] == "CENTER_X" and line[1] - textW / 2 or line[1]
				SetDrawColor(0.65, 0.65, 0.65, 0.8)
				for _, span in ipairs(line.keywords) do
					local x = textX + DrawStringWidth(line[4], line[5], span.prefix)
					local width = DrawStringWidth(line[4], line[5], span.text)
					DrawImage(nil, x, line[2] + line[4], width, 1)
					t_insert(self.keywordRects, { x = x, y = line[2], width = width, height = line[4] + 2, id = span.id })
				end
				SetDrawColor(prevR, prevG, prevB, prevA)
			end
		end
	end

	-- Draw borders
	if type(self.color) == "string" then
		SetDrawColor(self.color)
	else
		SetDrawColor(unpack(self.color))
	end

	-- draw vertical borders, accounting for separate extra column width
	for i = 0, columns do
		local extraColXOffset = i > 0 and ttW + ((i - 1) * extraColumnWidth) or 0
		local currentX = ttX + extraColXOffset
		DrawImage(nil, currentX - BORDER_WIDTH * math.ceil(i^2 / (i^2 + 1)), ttY, BORDER_WIDTH, maxColumnHeight)
	end
	-- draw horizontal borders
	DrawImage(nil, ttX, ttY, totalDrawWidth, BORDER_WIDTH) -- top
	DrawImage(nil, ttX, ttY + maxColumnHeight - BORDER_WIDTH, totalDrawWidth, BORDER_WIDTH) -- bottom

	self.lines = allLines
	if self:ShouldDrawChildTooltips(isHoverToolTip) then
		self:DrawChildTooltips(viewPort)
		if IsKeyDown("ALT") and not main.pinnedTooltip then
			main.pinnedTooltip = self:CopyForPin(viewPort)
		end
	end
	return ttW, ttH
end

function TooltipClass:ShouldDrawChildTooltips(isHoverToolTip)
	if self == main.pinnedTooltip then
		return true
	end
	if main.pinnedTooltip or not (IsKeyDown("SHIFT") or IsKeyDown("ALT")) then
		return false
	end
	local hasChild = false
	for _, tt in ipairs(self.childTooltips or { }) do
		hasChild = hasChild or tt.lines[1] ~= nil
	end
	return hasChild and (isHoverToolTip or not main.popups[1] and isMouseInRegion(self.drawnBounds))
end

-- draw child tooltips for item skills. these are placed directly to the right of the main
-- tooltip, growing downwards, or to the left if they would go outside the viewport. if neither
-- side fits, they will draw over the main tooltip
function TooltipClass:DrawChildTooltips(viewPort)
	local bounds = self.drawnBounds
	local rightEdge = viewPort.x + viewPort.width
	local totalH = 0
	for _, tt in ipairs(self.childTooltips) do
		if tt.lines[1] then
			local _, childH = tt:GetDynamicSize(viewPort)
			totalH = totalH + childH
		end
	end
	-- if the whole group would go over the bottom edge, we move them up to keep them in
	local yPos = m_max(math.min(bounds.y, viewPort.y + viewPort.height - totalH), viewPort.y)
	for _, tt in ipairs(self.childTooltips) do
		if tt.lines[1] then
			local childW, childH = tt:GetDynamicSize(viewPort)
			childW = childW - H_PAD
			local childX = bounds.x + bounds.width
			if childX + childW > rightEdge then
				childX = bounds.x - childW
				if childX < viewPort.x then
					childX = m_max(viewPort.x, rightEdge - childW)
				end
			end
			tt:Draw(childX, yPos, nil, nil, viewPort)
			-- next tooltip goes below this one
			yPos = yPos + childH
		end
	end
end

function TooltipClass:CopyForPin(viewPort)
	local function copyTooltip(tooltip)
		local copy = copyTableSafe(tooltip, true, true)
		copy.lines = copyTable(tooltip.lines, true)
		copy.blocks = copyTable(tooltip.blocks, true)
		return copy
	end
	local pinned = copyTooltip(self)
	pinned.childTooltips = { }
	for _, tt in ipairs(self.childTooltips) do
		if tt.lines[1] then
			t_insert(pinned.childTooltips, copyTooltip(tt))
		end
	end
	pinned.pinViewPort = copyTable(viewPort, true)
	return pinned
end
