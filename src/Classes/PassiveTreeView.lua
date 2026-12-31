-- Path of Building
--
-- Class: Passive Tree View
-- Passive skill tree viewer.
-- Draws the passive skill tree, and also maintains the current view settings (zoom level, position, etc)
--
local pairs = pairs
local ipairs = ipairs
local t_insert = table.insert
local t_remove = table.remove
local m_min = math.min
local m_max = math.max
local m_floor = math.floor
local band = AND64 -- bit.band
local b_rshift = bit.rshift
--This variable is used to display the Unseen Path nodes in green when unallocated and hovered over
--When true the checkUnlockConstraint function will return true for the check
local unseenPathHover = false
local clickAllocModes = { LEFT = 1, RIGHT = 2, MIDDLE = 3 }

local gemTooltip = LoadModule("Classes/GemTooltip")
local JEWEL_RADIUS_TINT_NEUTRAL = { 1, 1, 1, 0.7 }
local JEWEL_RADIUS_TINT_PRIMARY_ONLY = { 1, 0, 0, 0.7 }
local JEWEL_RADIUS_TINT_COMPARE_ONLY = { 0, 1, 0, 0.7 }
-- Tree art for nodes conquered by timeless jewels, by conqueror type
local conquestArt = {
	abyss = {
		connectionArt = "AbyssAlternateTree",
		framePrefix = "Abyss",
		socketPattern = "art/textures/interface/2d/2dart/uiimages/ingame/abyss/abyssactivepatternkeystone.dds",
		desecratedPattern = "art/textures/interface/2d/2dart/uiimages/ingame/abyss/abyssactivepatternnotable.dds",
	},
}

local function newKeywordTooltip(anchor)
	local popup = data.keywordPopups[anchor.id]
	local tooltip = new("Tooltip"):Tooltip()
	tooltip.keywordId = anchor.id
	tooltip.anchor = anchor
	tooltip.maxWidth = 500
	tooltip:AddLine(16, colorCodes.MAGIC .. popup.name)
	tooltip:AddSeparator(10)
	tooltip.keywords = { }
	for id, display in popup.description:gmatch("%[([^|%]]+)|?([^%]]*)%]") do
		if id ~= anchor.id then
			tooltip.keywords[display ~= "" and display or id] = id
		end
	end
	tooltip:AddLine(14, "^xA0A080" .. escapeGGGString(popup.description):gsub("\r", ""))
	return tooltip
end

---@class PassiveTreeView
local PassiveTreeViewClass = newClass("PassiveTreeView")

function PassiveTreeViewClass:PassiveTreeView()
	self.ring = NewImageHandle()
	self.ring:Load("Assets/ring.png", "CLAMP")
	self.highlightRing = NewImageHandle()
	self.highlightRing:Load("Assets/small_ring.png", "CLAMP")
	self.jewelShadedOuterRing = NewImageHandle()
	self.jewelShadedOuterRing:Load("Assets/ShadedOuterRing.png", "CLAMP")
	self.jewelShadedOuterRingFlipped = NewImageHandle()
	self.jewelShadedOuterRingFlipped:Load("Assets/ShadedOuterRingFlipped.png", "CLAMP")
	self.jewelShadedInnerRing = NewImageHandle()
	self.jewelShadedInnerRing:Load("Assets/ShadedInnerRing.png", "CLAMP")
	self.jewelShadedInnerRingFlipped = NewImageHandle()
	self.jewelShadedInnerRingFlipped:Load("Assets/ShadedInnerRingFlipped.png", "CLAMP")

	self.tooltip = new("Tooltip"):Tooltip()
	self.skillTooltip = new("Tooltip"):Tooltip()
	self.keywordTooltips = { }

	self.zoomLevel = 3
	self.zoom = 1.2 ^ self.zoomLevel
	self.zoomX = 0
	self.zoomY = 0

	self.searchStr = ""
	self.searchStrSaved = ""
	self.searchStrCached = ""
	self.searchStrResults = {}
	self.showStatDifferences = true
	self.hoverNode = nil
	self.connectorQueue = {}
	return self
end

function PassiveTreeViewClass:Load(xml, fileName)
	if xml.attrib.zoomLevel then
		self.zoomLevel = tonumber(xml.attrib.zoomLevel)
		self.zoom = 1.2 ^ self.zoomLevel
	end
	if xml.attrib.zoomX and xml.attrib.zoomY then
		self.zoomX = tonumber(xml.attrib.zoomX)
		self.zoomY = tonumber(xml.attrib.zoomY)
	end
	if xml.attrib.searchStr then
		self.searchStr = xml.attrib.searchStr
		self.searchStrSaved = xml.attrib.searchStr
	end
	if xml.attrib.showStatDifferences then
		self.showStatDifferences = xml.attrib.showStatDifferences == "true"
	end
end

function PassiveTreeViewClass:Save(xml)
	self.searchStrSaved = self.searchStr
	xml.attrib = {
		zoomLevel = tostring(self.zoomLevel),
		zoomX = tostring(self.zoomX),
		zoomY = tostring(self.zoomY),
		searchStr = self.searchStr,
		showStatDifferences = tostring(self.showStatDifferences),
	}
end

-- Look up the jewel item socketed at a given node ID in a compare spec.
-- Uses itemsTab.sockets (the slot controls) which stay in sync with the active item/tree set.
function PassiveTreeViewClass:GetCompareJewel(nodeId)
	if not self.compareSpec then return nil end
	local cBuild = self.compareSpec.build
	local cItemsTab = cBuild and cBuild.itemsTab
	if not cItemsTab or not cItemsTab.sockets then return nil end
	local cSocket = cItemsTab.sockets[nodeId]
	if cSocket and cSocket.selItemId and cSocket.selItemId > 0 then
		return cItemsTab.items[cSocket.selItemId]
	end
	return nil
end

-- Returns the overlay asset name for a socketed jewel, or nil if no special overlay applies.
function PassiveTreeViewClass:GetJewelSocketOverlay(jewel, isExpansion)
	if jewel.baseName == "Crimson Jewel" then
		return isExpansion and "JewelSocketActiveRedAlt" or "JewelSocketActiveRed"
	elseif jewel.baseName == "Viridian Jewel" then
		return isExpansion and "JewelSocketActiveGreenAlt" or "JewelSocketActiveGreen"
	elseif jewel.baseName == "Cobalt Jewel" then
		return isExpansion and "JewelSocketActiveBlueAlt" or "JewelSocketActiveBlue"
	elseif jewel.baseName == "Prismatic Jewel" then
		return isExpansion and "JewelSocketActivePrismaticAlt" or "JewelSocketActivePrismatic"
	elseif jewel.base and jewel.base.subType == "Abyss" then
		return isExpansion and "JewelSocketActiveAbyssAlt" or "JewelSocketActiveAbyss"
	elseif jewel.base and jewel.base.subType == "Charm" then
		if jewel.baseName == "Ursine Charm" then
			return "CharmSocketActiveStr"
		elseif jewel.baseName == "Corvine Charm" then
			return "CharmSocketActiveInt"
		elseif jewel.baseName == "Lupine Charm" then
			return "CharmSocketActiveDex"
		end
	elseif jewel.baseName == "Timeless Jewel" then
		return isExpansion and "JewelSocketActiveLegionAlt" or "JewelSocketActiveLegion"
	elseif jewel.baseName == "Large Cluster Jewel" then
		return "JewelSocketActiveAltPurple"
	elseif jewel.baseName == "Medium Cluster Jewel" then
		return "JewelSocketActiveAltBlue"
	elseif jewel.baseName == "Small Cluster Jewel" then
		return "JewelSocketActiveAltRed"
	end
end

local function compareJewelsEqual(a, b)
	if not a or not b then
		return a == b
	end
	return a:BuildRaw() == b:BuildRaw()
end

-- Returns the topmost open tooltip under the cursor, and its depth: 0 is the node's tooltip, 1 and up are keywords
function PassiveTreeViewClass:GetTooltipUnderCursor()
	for depth = #self.keywordTooltips, 0, -1 do
		local tooltip = self.keywordTooltips[depth] or self.tooltip
		if tooltip.drawnBounds and isMouseInRegion(tooltip.drawnBounds) then
			return tooltip, depth
		end
	end
end

-- Opens the tooltip of the keyword under the cursor, replacing any opened from the same tooltip, and draws all open ones
function PassiveTreeViewClass:DrawKeywordTooltips(viewPort)
	local tooltip, depth = self:GetTooltipUnderCursor()
	if tooltip then
		local hovered
		for _, rect in ipairs(tooltip.keywordRects) do
			-- Keywords can overlap, like "Energy Shield" and "Energy Shield Recharge", so use the longest
			if isMouseInRegion(rect) and (not hovered or rect.width > hovered.width) then
				hovered = rect
			end
		end
		local open = self.keywordTooltips[depth + 1]
		if hovered and not (open and open.keywordId == hovered.id) then
			for i = #self.keywordTooltips, depth + 1, -1 do
				self.keywordTooltips[i] = nil
			end
			t_insert(self.keywordTooltips, newKeywordTooltip(hovered))
		end
	end
	for i, keywordTooltip in ipairs(self.keywordTooltips) do
		local anchor = keywordTooltip.anchor
		SetDrawLayer(nil, 100 + i)
		keywordTooltip:Draw(anchor.x, anchor.y, anchor.width, anchor.height, viewPort)
	end
end

-- Returns the draw color for a node when compare overlay is active.
-- Handles diff coloring for allocated/unallocated, weapon set changes, mastery changes, and jewel socket differences.
-- Nodes without a difference are drawn white.
---@param node Node
---@param compareNode Node?
---@param spec PassiveSpec
---@param build Build
function PassiveTreeViewClass:GetCompareNodeColor(node, compareNode, spec, build)
	if not compareNode then
		return 1, 1, 1
	end
	if compareNode.alloc and not node.alloc then
		-- Base has, current has not, color green (take these nodes to match)
		return 0, 1, 0
	elseif not compareNode.alloc and node.alloc then
		-- Base has not, current has, color red (Remove nodes to match)
		return 1, 0, 0
	elseif compareNode.alloc and node.alloc and (node.allocMode or 0) ~= (compareNode.allocMode or 0) then
		-- Both have, but in a different weapon set (or one has it outside of weapon sets)
		return 0, 0, 1
	elseif node.type == "Mastery" and compareNode.alloc and node.alloc and node.sd ~= compareNode.sd then
		return 0, 0, 1
	elseif node.type == "Socket" and compareNode.alloc and node.alloc then
		local pJewelId = spec.jewels[node.id]
		local pJewel = pJewelId and build.itemsTab.items[pJewelId]
		local cJewel = self:GetCompareJewel(node.id)
		if not compareJewelsEqual(pJewel, cJewel) then
			return 0, 0, 1
		end
	end
	return 1, 1, 1
end

-- SimpleGraphic needs all commands each frame, even when only a jewel ring
-- rotates. Save the final coordinates, colours and layers on the first timer
-- tick so subsequent ticks can skip visiting every group, connector and node.
local function recordDraw(commands, draw)
	local operations = { }
	return function(...)
		-- A flat buffer avoids allocating a table per draw. Preserve nils
		-- (layers and optional texture coordinates) by saving the arity.
		local start, n = commands.size + 1, select("#", ...)
		operations[n] = operations[n] or { draw = draw, count = n }
		commands[start] = operations[n]
		for i = 1, n do
			commands[start + i] = select(i, ...)
		end
		commands.size = start + n
		return draw(...)
	end
end

-- Most frames contain tens of thousands of calls. Keep the common argument
-- counts explicit so LuaJIT can trace the loop without unpacking every call.
local function replayDraw(c)
	local i = 1
	while i <= c.size do
		local op = c[i]
		local draw, n = op.draw, op.count
		if n == 1 then
			draw(c[i + 1])
		elseif n == 2 then
			draw(c[i + 1], c[i + 2])
		elseif n == 3 then
			draw(c[i + 1], c[i + 2], c[i + 3])
		elseif n == 4 then
			draw(c[i + 1], c[i + 2], c[i + 3], c[i + 4])
		elseif n == 5 then
			draw(c[i + 1], c[i + 2], c[i + 3], c[i + 4], c[i + 5])
		elseif n == 6 then
			draw(c[i + 1], c[i + 2], c[i + 3], c[i + 4], c[i + 5], c[i + 6])
		elseif n == 10 then
			draw(c[i + 1], c[i + 2], c[i + 3], c[i + 4], c[i + 5], c[i + 6], c[i + 7], c[i + 8], c[i + 9], c[i + 10])
		elseif n == 17 then
			draw(c[i + 1], c[i + 2], c[i + 3], c[i + 4], c[i + 5], c[i + 6], c[i + 7], c[i + 8], c[i + 9], c[i + 10],
				c[i + 11], c[i + 12], c[i + 13], c[i + 14], c[i + 15], c[i + 16], c[i + 17])
		else
			draw(unpack(c, i + 1, i + n))
		end
		i = i + n + 1
	end
end

-- Draws the given asset at the given position
local function drawAsset(DrawImage, data, x, y, scale, isHalf)
	if not data or not data.found then
		return
	end
	if data.width == 0 then
		data.width, data.height = data.handle:ImageSize()
		if data.width == 0 then
			return
		end
	end
	local width = data.width * scale
	local height = data.height * scale
	if isHalf then
		DrawImage(data.handle, x - width, y - height * 2, width * 2, height * 2)
		DrawImage(data.handle, x - width, y, width * 2, height * 2, 0, 1, 1, 0)
	else
		if data[2] then
			DrawImage(data.handle, x - width, y - height, width * 2, height * 2, data[1], data[2], data[3], data[4], data[5] or 1)
		else
			DrawImage(data.handle, x - width, y - height, width * 2, height * 2, data[1])
		end
	end
end

---@param build Build
---@param viewPort any
---@param inputEvents any
function PassiveTreeViewClass:Draw(build, viewPort, inputEvents)
	local spec = build.spec
	---@type PassiveTree
	local tree = spec.tree

	local cursorX, cursorY = GetCursorPos()
	local mOver = cursorX >= viewPort.x and cursorX < viewPort.x + viewPort.width and cursorY >= viewPort.y and cursorY < viewPort.y + viewPort.height

	-- Process input events
	local treeClick
	for _, event in ipairs(inputEvents) do
		if event.type == "KeyDown" then
			if event.key == "LEFTBUTTON" then
				if mOver then
					-- Record starting coords of mouse drag
					-- Dragging won't actually commence unless the cursor moves far enough
					self.dragX, self.dragY = cursorX, cursorY
				end
			elseif IsKeyDown("ALT") and mOver then
				if event.key == "WHEELDOWN" then
					spec.allocMode = math.max(0, spec.allocMode - 1)
				elseif event.key == "WHEELUP" then
					spec.allocMode = math.min(build.itemsTab:GetWeaponSetCount(), spec.allocMode + 1)
				end
			elseif event.key == "p" then
				self.showHeatMap = not self.showHeatMap
			elseif event.key == "d" and IsKeyDown("CTRL") then
				self.showStatDifferences = not self.showStatDifferences
			elseif event.key == "c" and IsKeyDown("CTRL") and self.hoverNode and self.hoverNode.type ~= "Socket" then
				local result = "# ".. self.hoverNode.dn .. " (#".. self.hoverNode.id ..")\n"
				for _, line in ipairs(self.hoverNode.sd) do
					result = result .. line .. "\n"
				end
				Copy(result)
			elseif event.key == "PAGEUP" then
				self:Zoom(IsKeyDown("SHIFT") and 3 or 1, viewPort)
			elseif event.key == "PAGEDOWN" then
				self:Zoom(IsKeyDown("SHIFT") and -3 or -1, viewPort)
			elseif itemLib.wiki.matchesKey(event.key) and self.hoverNode then
				itemLib.wiki.open(self.hoverNode.name or self.hoverNode.dn)
			end
		elseif event.type == "KeyUp" then
			if event.key == "LEFTBUTTON" then
				if self.dragX and not self.dragging then
					-- Mouse button went down, but didn't move far enough to trigger drag, so register a normal click
					treeClick = "LEFT"
				end
			elseif mOver then
				if event.key == "RIGHTBUTTON" then
					treeClick = "RIGHT"
				elseif event.key == "MIDDLEBUTTON" and IsKeyDown("CTRL") and IsKeyDown("SHIFT") and build.itemsTab:GetWeaponSetCount() == 3 then
					treeClick = "MIDDLE"
				elseif event.key == "WHEELUP" and not IsKeyDown("ALT") then
					self:Zoom(IsKeyDown("SHIFT") and 3 or 1, viewPort)
				elseif event.key == "WHEELDOWN" and not IsKeyDown("ALT") then
					self:Zoom(IsKeyDown("SHIFT") and -3 or -1, viewPort)
				end
			end
		end
	end

	if not IsKeyDown("LEFTBUTTON") then
		-- Left mouse button isn't down, stop dragging if dragging was in progress
		self.dragging = false
		self.dragX, self.dragY = nil, nil
	end
	if self.dragX then
		-- Left mouse is down
		if not self.dragging then
			-- Check if mouse has moved more than a few pixels, and if so, initiate dragging
			if math.abs(cursorX - self.dragX) > 5 or math.abs(cursorY - self.dragY) > 5 then
				self.dragging = true
			end
		end
		if self.dragging then
			self.zoomX = self.zoomX + cursorX - self.dragX
			self.zoomY = self.zoomY + cursorY - self.dragY
			self.dragX, self.dragY = cursorX, cursorY
		end
	end

	-- Ctrl + Shift + LMB/RMB/MMB allocates directly into weapon set 1/2/3, Ctrl + LMB/RMB zooms
	local clickAllocMode
	if treeClick and IsKeyDown("CTRL") then
		if IsKeyDown("SHIFT") then
			clickAllocMode = clickAllocModes[treeClick]
			treeClick = "LEFT"
		else
			self:Zoom(treeClick == "RIGHT" and -2 or 2, viewPort)
			treeClick = nil
		end
	end

	-- Clamp zoom offset
	local clampFactor = self.zoom * 2 / 3
	self.zoomX = self.zoomX ~= nil and m_min(m_max(self.zoomX, -viewPort.width * clampFactor), viewPort.width * clampFactor) or 1
	self.zoomY = self.zoomY ~= nil and m_min(m_max(self.zoomY, -viewPort.height * clampFactor), viewPort.height * clampFactor) or 1

	-- Create functions that will convert coordinates between the screen and tree coordinate spaces
	local scale = m_min(viewPort.width, viewPort.height) / tree.size * self.zoom

	local offsetX = self.zoomX + viewPort.x + viewPort.width/2
	local offsetY = self.zoomY + viewPort.y + viewPort.height/2
	local function treeToScreen(x, y)
		return x * scale + offsetX,
			y * scale + offsetY
	end
	local function screenToTree(x, y)
		return (x - offsetX) / scale,
			(y - offsetY) / scale
	end

	if IsKeyDown("SHIFT") and not IsKeyDown("CTRL") then
		-- Enable path tracing mode
		self.traceMode = true
		self.tracePath = self.tracePath or { }
	else
		self.traceMode = false
		self.tracePath = nil
	end

	local hoverNode
	local hoverCompareNode -- Track compare-only node hover separately
	if mOver then
		-- Cursor is over the tree, check if it is over a node
		local curTreeX, curTreeY = screenToTree(cursorX, cursorY)
		for nodeId, node in pairs(spec.nodes) do
			if node.rsq and node.group and not node.isProxy and not node.group.isProxy and not node.isAscendancyStart
				and (not node.variantRequirement or spec:IsNodeVariantVisible(node)) then
				-- Node has a defined size (i.e. has artwork)
				local vX = curTreeX - node.x
				local vY = curTreeY - node.y
				if vX * vX + vY * vY <= node.rsq then
					hoverNode = node
					break
				end
			end
		end
		-- If not hovering a primary node, check compare-only nodes (e.g. cluster jewel subgraph nodes)
		if not hoverNode and self.compareSpec then
			for nodeId, cNode in pairs(self.compareSpec.nodes) do
				if not spec.nodes[nodeId] and cNode.alloc and cNode.rsq and cNode.x and cNode.y
					and cNode.type ~= "ClassStart" and cNode.type ~= "AscendClassStart" then
					local vX = curTreeX - cNode.x
					local vY = curTreeY - cNode.y
					if vX * vX + vY * vY <= cNode.rsq then
						hoverCompareNode = cNode
						break
					end
				end
			end
		end
	end
	-- Hold Alt to keep the node's tooltip open, so the cursor can move into it.
	-- Hovering another node outside the tooltip switches to that node instead
	if IsKeyDown("ALT") and self.pinnedNode then
		local tooltip, depth = self:GetTooltipUnderCursor()
		-- The node's own tooltip can overlap the node, which should stay clickable
		local inTooltip = tooltip and (depth > 0 or hoverNode ~= self.pinnedNode)
		if inTooltip or not (hoverNode or hoverCompareNode) then
			hoverNode = self.pinnedNode
			hoverCompareNode = nil
			treeClick = nil
		end
	end
	local pinnedNode = IsKeyDown("ALT") and hoverNode or nil
	if pinnedNode ~= self.pinnedNode or self.dragging then
		self.keywordTooltips = { }
	end
	self.pinnedNode = pinnedNode
	-- Set again by Draw, so it never describes a tooltip that is no longer shown
	self.tooltip.drawnBounds = nil
	unseenPathHover = hoverNode and hoverNode.id == 5571 and not hoverNode.alloc or false
	self.hoverNode = hoverNode
	-- If hovering over a node, find the path to it (if unallocated) or the list of dependent nodes (if allocated)
	local hoverPath, hoverDep
	if self.traceMode then
		-- Path tracing mode is enabled
		if hoverNode then
			if not hoverNode.path then
				-- Don't highlight the node if it can't be pathed to
				hoverNode = nil
			elseif not self.tracePath[1] then
				-- Initialise the trace path using this node's path
				for _, pathNode in ipairs(hoverNode.path) do
					t_insert(self.tracePath, 1, pathNode)
				end
			else
				local lastPathNode = self.tracePath[#self.tracePath]
				if hoverNode ~= lastPathNode then
					-- If node is directly linked to the last node in the path, add it
					if isValueInArray(hoverNode.linked, lastPathNode) then
						local index = isValueInArray(self.tracePath, hoverNode)
						if index then
							-- Node is already in the trace path, remove it first
							t_remove(self.tracePath, index)
							t_insert(self.tracePath, hoverNode)
						else
							t_insert(self.tracePath, hoverNode)
						end
					else
						hoverNode = nil
					end
				end
			end
		end
		-- Use the trace path as the path
		hoverPath = { }
		for _, pathNode in pairs(self.tracePath) do
			hoverPath[pathNode] = true
		end
	elseif hoverNode and hoverNode.path then
		-- Use the node's own path and dependence list
		hoverPath = { }
		if #hoverNode.intuitiveLeapLikesAffecting == 0 then
			-- Use the same effective path as allocation so weapon-set promotion previews match clicks.
			local path = (hoverNode.alloc and hoverNode.path or spec:GetEffectiveAllocationPath(hoverNode)) or { }
			for _, pathNode in ipairs(path) do
				hoverPath[pathNode] = true
			end
			if path.root then
				hoverPath[path.root] = true
			end
		end
		hoverDep = { }
		for _, depNode in pairs(hoverNode.depends) do
			hoverDep[depNode] = true
		end
	end

	-- switchAttribute true -> allocating an attribute node, possibly with attribute in path -or- hot-swap allocated attribute
	-- switchAttribute false -> allocating a non-attribute node, possibly with attribute in path
	-- we always want to keep track of last used attribute
	local function processAttributeHotkeys(switchAttribute)
		if IsKeyDown("2") or IsKeyDown("S") then
			spec.attributeIndex = spec:GetAttributeIndexForNodeId(hoverNode.id, "Strength")
			if switchAttribute then spec:SwitchAttributeNode(hoverNode.id, spec.attributeIndex) end
		elseif IsKeyDown("3") or IsKeyDown("D") then
			spec.attributeIndex = spec:GetAttributeIndexForNodeId(hoverNode.id, "Dexterity")
			if switchAttribute then spec:SwitchAttributeNode(hoverNode.id, spec.attributeIndex) end
		elseif IsKeyDown("1") or IsKeyDown("I") then
			spec.attributeIndex = spec:GetAttributeIndexForNodeId(hoverNode.id, "Intelligence")
			if switchAttribute then spec:SwitchAttributeNode(hoverNode.id, spec.attributeIndex) end
		end
	end

	local hotkeyPressed = IsKeyDown("1") or IsKeyDown("I") or IsKeyDown("2") or IsKeyDown("S") or IsKeyDown("3") or IsKeyDown("D")

	-- Helper function to determine if global node allocation should be blocked
	local function shouldBlockGlobalNodeAllocation(node)
		local isGlobalNode = node.type == "Keystone" or node.type == "Socket" or node.containJewelSocket

		if not isGlobalNode or node.alloc or not node.path then
			return false
		end

		local weaponSetMode = spec.allocMode > 0
		local connectedToWeaponSetNodes = self:IsConnectedToWeaponSetNodes(node)

		-- Only allow allocation from main tree AND node must not be connected to weapon set nodes
		local shouldBlock = weaponSetMode or connectedToWeaponSetNodes

		return shouldBlock
	end

	-- Helper function to determine if global node deallocation should be blocked
	local function shouldBlockGlobalNodeDeallocation(node)
		local isGlobalNode = node.type == "Keystone" or node.type == "Socket" or node.containJewelSocket

		if not isGlobalNode or not node.alloc then
			return false
		end

		-- Main-tree global nodes can only be deallocated from main tree
		-- Legacy weapon-set global nodes can be deallocated from any mode
		local shouldBlock = node.allocMode == 0 and spec.allocMode > 0

		return shouldBlock
	end

	-- Ascendancy nodes are always global, and their class switch popup can return early before the mode is restored
	local prevAllocMode = spec.allocMode
	if clickAllocMode and hoverNode and not hoverNode.ascendancyName then
		spec.allocMode = clickAllocMode
	end
	if treeClick == "LEFT" then
		if hoverNode then
			-- User left-clicked on a node
			if hoverNode.alloc and not shouldBlockGlobalNodeDeallocation(hoverNode) then
				-- Handle deallocation of allocated nodes
				if hoverNode.isAttribute then
					-- change to other attribute without needing to deallocate
					if hotkeyPressed then
						processAttributeHotkeys(true)
						-- reload allocated node with new attribute
						spec:BuildAllDependsAndPaths()
					else -- reset switched node to generic Attribute
						spec.hashOverrides[hoverNode.id] = nil
						spec:DeallocNode(hoverNode)
					end
				else
					spec:DeallocNode(hoverNode)
				end
				spec:AddUndoState()
				build.buildFlag = true
			else
				-- Check if the node belongs to a different ascendancy
				if hoverNode.ascendancyName then
					local isDifferentAscendancy = false
					local targetAscendClassId = nil
					local targetBaseClassId = nil
					local targetBaseClass = nil

					-- Check if it's different from current primary or secondary ascendancy
					-- always check for alternate ascendancy class first
					if spec.curAscendClassId == 0 or (hoverNode.ascendancyName ~= (spec.curAscendClass.replace or spec.curAscendClassBaseName)) then
						if not (spec.curSecondaryAscendClass and hoverNode.ascendancyName == spec.curSecondaryAscendClass.id) then
							isDifferentAscendancy = true
						end
					end

					if isDifferentAscendancy then
						-- First, check if it's in the current class (same-class switching)
						for ascendClassId, ascendClass in pairs(spec.curClass.classes) do
							if ascendClass.id == hoverNode.ascendancyName then
								targetAscendClassId = ascendClassId
								break
							end
						end

						if targetAscendClassId then
							-- Same-class switching - always allowed
							spec:SelectAscendClass(targetAscendClassId)
							spec:AddUndoState()
							spec:SetWindowTitleWithBuildClass()
							build.buildFlag = true
						else
							-- Cross-class switching - search all classes
							for classId, classData in pairs(spec.tree.classes) do
								for ascendClassId, ascendClass in pairs(classData.classes) do
									if ascendClass.id == hoverNode.ascendancyName then
										targetBaseClassId = classId
										targetBaseClass = classData
										targetAscendClassId = ascendClassId
										break
									end
								end
								if targetBaseClassId then break end
							end

							if targetBaseClassId then
								local used = spec:CountAllocNodes()
								local clickedAscendNodeId = hoverNode and hoverNode.id
								local function allocateClickedAscendancy()
									if not clickedAscendNodeId then
										return
									end
									local targetNode = spec.nodes[clickedAscendNodeId]
									if targetNode and not targetNode.alloc then
										spec:AllocNode(targetNode)
									end
								end

								-- Allow cross-class switching if: no regular points allocated OR tree is connected to target class
								if used == 0 or spec:IsClassConnected(targetBaseClassId) then
									spec:SelectClass(targetBaseClassId)
									spec:SelectAscendClass(targetAscendClassId)
									allocateClickedAscendancy()
									spec:AddUndoState()
									spec:SetWindowTitleWithBuildClass()
									build.buildFlag = true
								else
									-- Tree has points but isn't connected to target class
									main:OpenConfirmPopup("Class Change", "Changing class to "..targetBaseClass.name.." will reset your passive tree.\nThis can be avoided by connecting one of the "..targetBaseClass.name.." starting nodes to your tree.", "Continue", function()
										spec:SelectClass(targetBaseClassId)
										spec:SelectAscendClass(targetAscendClassId)
										allocateClickedAscendancy()
										spec:AddUndoState()
										spec:SetWindowTitleWithBuildClass()
										build.buildFlag = true
									end, "Connect Path", function()
										if spec:ConnectToClass(targetBaseClassId) then
											spec:SelectClass(targetBaseClassId)
											spec:SelectAscendClass(targetAscendClassId)
											allocateClickedAscendancy()
											spec:AddUndoState()
											spec:SetWindowTitleWithBuildClass()
											build.buildFlag = true
										end
									end)
									return
								end
							end
						end
					end
				end
				if hoverNode.path and not shouldBlockGlobalNodeAllocation(hoverNode) then
					-- Handle allocation of unallocated nodes
					if hoverNode.isMultipleChoiceVariant then
						build.treeTab:ModifyVariantPopup(hoverNode)
					elseif hoverNode.isAttribute and not hotkeyPressed then
						build.treeTab:ModifyAttributePopup(hoverNode, spec.allocMode)
					else
						-- the odd conditional here is so the popup only calls AllocNode inside and to avoid duplicating some code
						-- same flow for hotkey attribute and non attribute nodes
						if hotkeyPressed then
							processAttributeHotkeys(hoverNode.isAttribute)
						end
						spec:AllocNode(hoverNode, self.tracePath and hoverNode == self.tracePath[#self.tracePath] and self.tracePath)
						spec:AddUndoState()
						build.buildFlag = true
					end
				end
			end
		end
	elseif treeClick == "RIGHT" then
		-- User right-clicked on a node
		if hoverNode then
			if IsKeyDown("SHIFT") then
				-- Shift+Right-Click: open a popup to edit the per-node author note
				-- (consumed by the PoE2 .build export as the node's additional_text).
				local nodeId = hoverNode.id
				local title = "Note: " .. (hoverNode.dn or hoverNode.name or "Passive")
				main:OpenNoteEditPopup(title, spec.nodeNotes[nodeId], function(text)
					spec.nodeNotes[nodeId] = text
					build.modFlag = true
				end)
			elseif hoverNode.alloc and hoverNode.isMultipleChoiceVariant then
				build.treeTab:ModifyVariantPopup(hoverNode)
			elseif hoverNode.alloc and (hoverNode.type == "Socket" or hoverNode.containJewelSocket) then
				local slot = build.itemsTab.sockets[hoverNode.id]
				if slot:IsEnabled() then
					-- User right-clicked a jewel socket, jump to the item page and focus the corresponding item slot control
					slot.dropped = true
					build.itemsTab:SelectControl(slot)
					build.viewMode = "ITEMS"
				end
			else
				-- a way for us to bypass the popup when allocating attribute nodes, last used hotkey + RMB
				-- RMB + non attribute node logic
				-- RMB hot-swap logic
				if hotkeyPressed then
					processAttributeHotkeys(hoverNode.isAttribute)
				elseif hoverNode.isAttribute then
					-- If the attribute node is already set to str, int, or dex create a toggle effect between attrs
					if spec:GetAttributeIndexForNodeId(hoverNode.id, hoverNode.dn) > 0 then
						spec.attributeIndex = spec:GetNextAttributeIndexForNodeId(hoverNode.id, hoverNode.dn)
					end

					spec:SwitchAttributeNode(hoverNode.id, spec.attributeIndex or 1)
				end
				spec:AllocNode(hoverNode, self.tracePath and hoverNode == self.tracePath[#self.tracePath] and self.tracePath)
				spec:AddUndoState()
				build.buildFlag = true
			end
		end
	end
	spec.allocMode = prevAllocMode

	-- Draw on the caller's sublayer so embedded views (e.g. breakdown node preview) aren't covered
	main:DrawBackground(viewPort, true)

	-- draw allocMode text
	self:DrawAllocMode(spec.allocMode, viewPort)

	-- TODO: More dynamic
	local treeCenter = tree:GetAssetByName("BGTree")
	local treeCenterActive = tree:GetAssetByName("BGTreeActive")
	-- draw background artwork base on current class
	local class = tree.classes[spec.curClassId]
	if class and class.background then
		local bgAssetName = class.background.image
		if spec.curAscendClassId ~= 0 and class.classes[spec.curAscendClassId] then
			bgAssetName = class.classes[spec.curAscendClassId].background.image
		end
		local bg = tree:GetAssetByName(bgAssetName)
		local scrX, scrY = treeToScreen(class.background.x * tree.scaleImage, class.background.y * tree.scaleImage)
		bg.width =  class.background.width
		bg.height = class.background.height

		drawAsset(DrawImage, bg, scrX, scrY, scale)

		-- calculate rotation with quad
		local startNode = spec.nodes[class.startNodeId]
		local xActive = class.background.x * tree.scaleImage
		local yActive = class.background.y * tree.scaleImage
		local angleRad = (math.pi / 2) + math.atan2(startNode.y - yActive, startNode.x - xActive)
		treeCenterActive.width = class.background['active'].width
		treeCenterActive.height = class.background['active'].height
		self:DrawQuadAndRotate(treeCenterActive, class.background.x * tree.scaleImage, class.background.y * tree.scaleImage, angleRad, treeToScreen)

		treeCenter.width = class.background['bg'].width
		treeCenter.height = class.background['bg'].height
		drawAsset(DrawImage, treeCenter, scrX, scrY, scale)
	end

	-- draw ascendancies
	for name, data in pairs(tree.ascendNameMap) do
		local ascendancy = data.ascendClass
		local drawn = true
		if ascendancy.replaceBy and ascendancy.replaceBy == spec.curAscendClassBaseName then
			drawn = false
		elseif ascendancy.replace and name ~= spec.curAscendClassBaseName then
			drawn = false
		end

		if ascendancy.background and drawn  then
			local bg = tree:GetAssetByName(ascendancy.background.image)
			local scrX, scrY = treeToScreen(ascendancy.background.x * tree.scaleImage, ascendancy.background.y * tree.scaleImage)
			bg.width = ascendancy.background.width
			bg.height = ascendancy.background.height
			if name == spec.curAscendClassBaseName then
				SetDrawColor(1, 1, 1)
			else
				SetDrawColor(0.5, 0.5, 0.5)
			end
			drawAsset(DrawImage, bg, scrX, scrY, scale)
		end
	end

	local cache = main.treeDrawCache
	if cache then
		if build.treeTab.viewer ~= self or hoverNode or self.traceMode or self.dragging then
			main.treeDrawCache = nil
			cache = nil
		elseif cache.commands and cache.spec == spec and cache.revision == build.outputRevision
			and cache.scale == scale and cache.x == offsetX and cache.y == offsetY then
			replayDraw(cache.commands)
			self:DrawJewelRadii(build, viewPort, hoverNode, scale, treeToScreen)
			return
		end
	end

	local DrawImage, DrawImageQuad, SetDrawColor, SetDrawLayer = DrawImage, DrawImageQuad, SetDrawColor, SetDrawLayer
	if cache then
		cache.spec, cache.revision = spec, build.outputRevision
		cache.scale, cache.x, cache.y = scale, offsetX, offsetY
		cache.commands = { size = 0 }
		DrawImage = recordDraw(cache.commands, DrawImage)
		DrawImageQuad = recordDraw(cache.commands, DrawImageQuad)
		SetDrawColor = recordDraw(cache.commands, SetDrawColor)
		SetDrawLayer = recordDraw(cache.commands, SetDrawLayer)
	end

	local function renderGroup(group)
		if group.background then
			local scrX, scrY = treeToScreen(group.x * tree.scaleImage, group.y * tree.scaleImage)
			local bgAsset = tree:GetAssetByName(group.background.image)
			if group.background.offsetX and group.background.offsetY then
				scrX, scrY = treeToScreen(group.x + group.background.offsetX, group.y + group.background.offsetY)
			end
			drawAsset(DrawImage, bgAsset, scrX, scrY, scale * tree.scaleImage, group.background.isHalfImage ~= nil)
		end
	end

	-- Draw the group backgrounds
	for _, group in pairs(tree.groups) do
		if not group.isProxy then
			renderGroup(group)
		end
	end
	-- Desecrated notables get a pattern in place of their mastery art
	for _, node in pairs(spec.desecratedNodes) do
		local art = conquestArt[node.conquerorType]
		if art then
			local scrX, scrY = treeToScreen(node.x, node.y)
			-- Unlike group art, the game draws these patterns at their pixel size
			self:DrawAsset(tree:GetAssetByName(art.desecratedPattern), scrX, scrY, scale * tree.scaleImage * 0.5)
		end
	end
	-- The game brightens the texture up slightly. It's not clear how exactly, but we can brighten
	-- it up here a bit, at least. This doesn't seem to work on Rusty PoB.
	SetDrawColor(1.5, 1.5, 1.5)
	for nodeId in pairs(tree.sockets) do
		local node = spec.nodes[nodeId]
		local art = node and conquestArt[node.conquerorType]
		if art then
			local scrX, scrY = treeToScreen(node.x, node.y)
			self:DrawAsset(tree:GetAssetByName(art.socketPattern), scrX, scrY, scale * tree.scaleImage * 0.65)
		end
	end
	SetDrawColor(1, 1, 1)

	local function nodeIsHoverPathEndpoint(node)
		if node == hoverNode or hoverPath[node] then
			return true
		end
		if node.alloc then
			local mode = node.allocMode or 0
			return mode == 0 or mode == spec.allocMode
		end
	end
	local function nodeWillChangeAllocMode(node)
		-- Hovering a normal allocation can preview weapon-set nodes being promoted back to normal.
		return hoverNode and hoverPath and hoverPath[node] and not hoverNode.alloc and spec.allocMode == 0 and (node.allocMode or 0) > 0
	end
	local function nodeWillAllocateWithAllocMode(node)
		-- Unallocated hover/trace path nodes should preview with the selected weapon-set tint.
		return hoverPath and hoverPath[node] and (self.traceMode or hoverNode and not hoverNode.alloc) and not node.alloc and spec.allocMode > 0 and not node.ascendancyName and node.type ~= "Keystone" and node.type ~= "Socket" and not node.containJewelSocket
	end
	local function getState(n1, n2)
		-- Determine the connector state
		local state = "Normal"
		local mode1, mode2 = n1.allocMode or 0, n2.allocMode or 0
		if hoverPath and nodeIsHoverPathEndpoint(n1) and nodeIsHoverPathEndpoint(n2) and hoverPath[n1] and hoverPath[n2] and (nodeWillChangeAllocMode(n1) or nodeWillChangeAllocMode(n2)) then
			state = "Intermediate"
		elseif n1.alloc and n2.alloc and (mode1 == 0 or mode2 == 0 or mode1 == mode2) then
			state = "Active"
		elseif hoverPath then
			if nodeIsHoverPathEndpoint(n1) and nodeIsHoverPathEndpoint(n2) and (not n1.alloc or not n2.alloc or hoverPath[n1] and hoverPath[n2]) then
				state = "Intermediate"
			end
		end
		return state
	end
	for _, connectorList in pairs(self.connectorQueue) do
		connectorList.n = 0
	end
	-- 0.75 gray
	local inactiveGray = "^xBFBFBF"
	local brightRed = colorCodes.HIGHLIGHT
	local brightGreen = "^x00FF00"
	local white = "^xFFFFFF"
	local function renderConnector(connector)
		local node1, node2 = spec.nodes[connector.nodeId1], spec.nodes[connector.nodeId2]

		-- support for isHiddenConnection
		if node1.isHideConnection or node2.isHideConnection then
			return
		end

		connector.colour = white
		local state = getState(node1, node2)
		local baseState = state
		if self.compareSpec then
			local cNode1, cNode2 = self.compareSpec.nodes[connector.nodeId1], self.compareSpec.nodes[connector.nodeId2]
			if cNode1 and cNode2 then
				baseState = getState(cNode1,cNode2)
			end
		end
		if baseState == "Active" and state ~= "Active" then
			state = "Active"
			connector.colour = brightGreen
		end
		if baseState ~= "Active" and state == "Active" then
			connector.colour = brightRed
		end
		if baseState == "Intermediate" and spec.allocMode > 0 and not connector.ascendancyName then
			connector.colour = colorCodes["WEAPONSET" .. spec.allocMode]
		end
		if baseState == "Active" and state == "Active" and not connector.ascendancyName then
			local allocMode = (node1 and node1.allocMode and node1.allocMode ~= 0 and node1.allocMode) or (node2 and node2.allocMode and node2.allocMode ~= 0 and node2.allocMode) or 0
			if allocMode > 0 then
				connector.colour = colorCodes["WEAPONSET" .. allocMode]
			end
		end

		-- Convert vertex coordinates to screen-space and add them to the coordinate array
		local vert = connector.vert[state]
		connector.c[1], connector.c[2] = treeToScreen(vert[1], vert[2])
		connector.c[3], connector.c[4] = treeToScreen(vert[3], vert[4])
		connector.c[5], connector.c[6] = treeToScreen(vert[5], vert[6])
		connector.c[7], connector.c[8] = treeToScreen(vert[7], vert[8])
		if hoverNode and hoverNode.id == 5571 and hoverDep and (hoverDep[node1] or hoverDep[node2]) and not hoverNode.alloc and not connector.ascendancyName then
			--Used to display Unseen Path nodes green when unallocated and hovered over
			connector.colour = brightGreen
		elseif hoverDep and (hoverDep[node1] or hoverDep[node2]) and hoverNode.id == 5571 and not hoverNode.isAlloc and not connector.ascendancyName then
			--Used to display Unseen Path nodes red when allocated and hovered over node
			connector.colour = brightRed
		elseif hoverDep and hoverDep[node1] and hoverDep[node2] then
			-- Both nodes depend on the node currently being hovered over, so color the line red
			connector.colour = brightRed
		elseif connector.ascendancyName and connector.ascendancyName ~= spec.curAscendClassBaseName then
			-- Fade out lines in ascendancy classes other than the current one (0.75 gray)
			connector.colour = inactiveGray
		end
		local handleName = connector.assetNames[state]
		-- Lines between nodes conquered by the same timeless jewel type use its art
		local art = node1.conquerorType and node1.conquerorType == node2.conquerorType and conquestArt[node1.conquerorType]
		if art and tree.assets[art.connectionArt .. "LineConnectorNormal"] then
			connector.conquestAssetNames = connector.conquestAssetNames or { }
			handleName = connector.conquestAssetNames[state]
			if not handleName then
				handleName = art.connectionArt .. connector.type .. state
				connector.conquestAssetNames[state] = handleName
			end
		end
		connector.state = state
		local connectorHandleQueue = self.connectorQueue[handleName]
		if not connectorHandleQueue then
			connectorHandleQueue = { n = 0 }
			self.connectorQueue[handleName] = connectorHandleQueue
		end
		connectorHandleQueue.n += 1
		connectorHandleQueue[connectorHandleQueue.n] = connector
	end

	-- Draw the connecting lines between nodes
	SetDrawLayer(nil, 20)

	local vpMaxX, vpMaxY = screenToTree(viewPort.x + viewPort.width, viewPort.y + viewPort.height)
	local vpMinX, vpMinY = screenToTree(viewPort.x, viewPort.y)
	for i = 1, #tree.connectors do
		local connector = tree.connectors[i]
		-- avoid rendering connectors that are out of view
		if vpMinX <= connector.maxX and connector.minX <= vpMaxX
			and vpMinY <= connector.maxY and connector.minY <= vpMaxY then
			local node1 = spec.nodes[connector.nodeId1]
			local node2 = spec.nodes[connector.nodeId2]
			if (node1.variantRequirement and not spec:IsNodeVariantVisible(node1)) or (node2.variantRequirement and not spec:IsNodeVariantVisible(node2)) then
				goto continueConnector
			end
			if not node1.unlockConstraint and not node2.unlockConstraint then
				renderConnector(connector)
			elseif self:checkUnlockConstraints(build, node1) and self:checkUnlockConstraints(build, node2) then
				renderConnector(connector)
			end
		end
		::continueConnector::
	end

	for _, subGraph in pairs(spec.subGraphs) do
		for _, connector in pairs(subGraph.connectors) do
			renderConnector(connector)
		end
	end
	for assetName, connectors in pairs(self.connectorQueue) do
		-- Empty queues may reference assets from a previously displayed tree version.
		if connectors.n > 0 then
			local handle = tree:GetAssetByName(assetName).handle
			local currentColour
			for i = 1, connectors.n do
				local connector = connectors[i]
				local c = connector.c
				local colour = connector.colour or white
				if currentColour ~= colour then
					SetDrawColor(colour)
					currentColour = colour
				end
				DrawImageQuad(handle, c[1], c[2], c[3], c[4], c[5], c[6], c[7], c[8], c[9], c[10], c[11], c[12], c[13], c[14], c[15], c[16])
			end
		end
	end
	-- Draw connectors for compare-only subgraphs (cluster jewels only in compare build)
	if self.compareSpec then
		for subGraphId, subGraph in pairs(self.compareSpec.subGraphs) do
			if not spec.subGraphs[subGraphId] then
				for _, connector in pairs(subGraph.connectors) do
					local cNode1 = self.compareSpec.nodes[connector.nodeId1]
					local cNode2 = self.compareSpec.nodes[connector.nodeId2]
					if cNode1 and cNode2 and cNode1.alloc and cNode2.alloc and connector.vert then
						local state = "Active"
						local vert = connector.vert[state] or connector.vert["Normal"]
						if vert then
							connector.c = connector.c or {}
							connector.c[1], connector.c[2] = treeToScreen(vert[1], vert[2])
							connector.c[3], connector.c[4] = treeToScreen(vert[3], vert[4])
							connector.c[5], connector.c[6] = treeToScreen(vert[5], vert[6])
							connector.c[7], connector.c[8] = treeToScreen(vert[7], vert[8])
							SetDrawColor(0, 1, 0)
							local asset = tree.assets[connector.type..state] or tree.assets[connector.type.."Normal"]
							if asset then
								DrawImageQuad(asset.handle, unpack(connector.c))
							end
						end
					end
				end
			end
		end
		SetDrawColor(1, 1, 1)
	end

	if self.showHeatMap then
		-- Build the power numbers if needed
		build.calcsTab:BuildPower()
		self.heatMapStat = build.calcsTab.powerStat
	end

	-- Update cached node data
	if self.searchStrCached ~= self.searchStr then
		self.searchStrCached = self.searchStr

		local function prepSearch(search)
			search = search:lower()
			local searchWords = {}
			search = search:gsub('"([^"]*)"', function(phrase)
				searchWords[#searchWords+1] = phrase
				return " "
			end)
			for matchstring, v in search:gmatch("(%S*)") do
				if matchstring:match("%S") ~= nil then
					searchWords[#searchWords+1] = matchstring
				end
			end
			return searchWords
		end
		self.searchParams = prepSearch(self.searchStr)

		for nodeId, node in pairs(spec.nodes) do
			self.searchStrResults[nodeId] = #self.searchParams > 0 and self:DoesNodeMatchSearchParams(build, node)
		end
	end

	if launch.devModeAlt and hoverNode then
		-- Draw orbits of the group node
		local groupNode = hoverNode.group
		SetDrawLayer(nil, 80)
		SetDrawColor(1, 0, 0)
		for _, orbit in ipairs(groupNode.orbits) do
			local x, y = treeToScreen(groupNode.x * tree.scaleImage, groupNode.y * tree.scaleImage)
			local orbitRadius = tree.orbitRadii[orbit + 1] * tree.scaleImage
			local innerSize = orbitRadius * scale
			DrawImage(self.ring, x - innerSize, y - innerSize, innerSize * 2, innerSize * 2)
		end
		SetDrawColor(1, 1, 1)

		local node1 = hoverNode
		for _, connection in ipairs(hoverNode.connections) do
			-- draw connections by hand
			local node2 = spec.nodes[connection.id]
			if node2 ~= nil and connection.orbit ~= 0 and tree.orbitRadii[math.abs(connection.orbit) + 1] then
				local r =  tree.orbitRadii[math.abs(connection.orbit) + 1] * tree.scaleImage

				local dx, dy = node2.x - node1.x, node2.y - node1.y
				local dist = math.sqrt(dx * dx + dy * dy) * (connection.orbit > 0 and 1 or -1)

				if dist < r * 2 then
					local perpendicular = math.sqrt(r * r - (dist * dist) / 4) * (r > 0 and 1 or -1)
					local cx = node1.x + dx / 2 + perpendicular * (dy / dist)
					local cy = node1.y + dy / 2 - perpendicular * (dx / dist)
					local scx, scy = treeToScreen(cx, cy)

					local innerSize = r * scale
					SetDrawColor(0, 1, 0)
					DrawImage(self.ring, scx - innerSize, scy - innerSize, innerSize * 2, innerSize * 2)
					SetDrawColor(1, 1, 1)
				end
			end
		end
	end

	-- calculate inc from SmallPassiveSkillEffect
	local incSmallPassiveSkillEffect = 0
	for _, node in pairs(spec.allocNodes) do
		incSmallPassiveSkillEffect = incSmallPassiveSkillEffect + node.modList:Sum("INC", nil ,"SmallPassiveSkillEffect")
	end

	-- Draw the nodes
	local halfGray = "^x808080"
	for nodeId, node in pairs(spec.nodes) do
		if node.variantRequirement and not spec:IsNodeVariantVisible(node) then
			goto continueNode
		end
		-- Determine the base and overlay images for this node based on type and state
		local compareNode = self.compareSpec and self.compareSpec.nodes[nodeId] or nil

		local base, overlay, effect
		local isAlloc = node.alloc or build.calcsTab.mainEnv.grantedPassives[nodeId] or (compareNode and compareNode.alloc)
		local allocMode = nodeWillAllocateWithAllocMode(node) and spec.allocMode or node.allocMode
		local allocModeColor = not self.showHeatMap and not launch.devModeAlt and not compareNode and isAlloc and allocMode and allocMode > 0 and not nodeWillChangeAllocMode(node)
		SetDrawLayer(nil, 25)
		if node.type == "ClassStart" then
			overlay = nil
		elseif node.type == "AscendClassStart" then
			overlay = "AscendancyMiddle"
			if node.ascendancyName and tree.secondaryAscendNameMap and tree.secondaryAscendNameMap[node.ascendancyName] then
				overlay = "Azmeri"..overlay
			end
		else
			local state
			if self.showHeatMap or isAlloc or node == hoverNode or (self.traceMode and node == self.tracePath[#self.tracePath])then
				-- Show node as allocated if it is being hovered over
				-- Also if the heat map is turned on (makes the nodes more visible)
				state = "alloc"
			elseif hoverPath and hoverPath[node] then
				state = "path"
			else
				state = "unalloc"
			end
			if node.type == "Socket" or node.containJewelSocket then
				-- Node is a jewel socket, retrieve the socketed jewel (if present) so we can display the correct art
				base = tree:GetAssetByName(node.overlay[state])

				local socket, jewel = build.itemsTab:GetSocketAndJewelForNodeID(nodeId)
				if isAlloc and jewel then
					if jewel.rarity == "UNIQUE" then
						local hasUniqueJewelArt = tree.ddsMap[jewel.title] or tree.assets[jewel.title] or tree.spriteMap[jewel.title]
						overlay = hasUniqueJewelArt and jewel.title or jewel.baseName
					else
						overlay = jewel.baseName
					end
				end
			elseif node.type == "OnlyImage" then
				-- This is the icon that appears in the center of many groups
				if not node.unlockConstraint then
					base = tree:GetAssetByName(node.activeEffectImage)
				elseif self:checkUnlockConstraints(build, node) then
					base = tree:GetAssetByName(node.activeEffectImage)
				end
				SetDrawLayer(nil, 15)
			else
				-- Normal node (includes keystones and notables)
				-- draws image below notables which light up when allocated
				if node.activeEffectImage and not spec.desecratedNodes[nodeId] then
					if not node.unlockConstraint then
						effect = tree:GetAssetByName(node.activeEffectImage)
					elseif self:checkUnlockConstraints(build, node) then
						effect = tree:GetAssetByName(node.activeEffectImage)
					end
				end
				--draws node image and border
				if not node.unlockConstraint then
					base = tree:GetAssetByName(node.icon)
					overlay = node.overlay[state]
				elseif self:checkUnlockConstraints(build, node) then
					base = tree:GetAssetByName(node.icon)
					overlay = node.overlay[state]
				end
				-- Conquered nodes have their own frames
				local art = conquestArt[node.conquerorType]
				if overlay and art and art.framePrefix then
					local conquestOverlay = art.framePrefix .. node.type .. "Frame" .. (state == "alloc" and "Allocated" or state == "path" and "CanAllocate" or "Unallocated")
					if tree.ddsMap[conquestOverlay] then
						overlay = conquestOverlay
					end
				end
			end
		end

		-- Convert node position to screen-space
		local scrX, scrY = treeToScreen(node.x, node.y)

		-- Determine color for the base artwork
		if self.showHeatMap then
			if not isAlloc and node.type ~= "ClassStart" and node.type ~= "AscendClassStart" then
				if self.heatMapStat and self.heatMapStat.stat then
					-- Calculate color based on a single stat
					local stat = m_max(node.power.singleStat or 0, 0)
					local statCol = (stat / build.calcsTab.powerMax.singleStat * 1.5) ^ 0.5
					if main.nodePowerTheme == "RED/BLUE" then
						SetDrawColor(statCol, 0, 0)
					elseif main.nodePowerTheme == "RED/GREEN" then
						SetDrawColor(0, statCol, 0)
					elseif main.nodePowerTheme == "GREEN/BLUE" then
						SetDrawColor(0, 0, statCol)
					end
				else
					-- Calculate color based on DPS and defensive powers
					local offence = m_max(node.power.offence or 0, 0)
					local defence = m_max(node.power.defence or 0, 0)
					local dpsCol = (offence / build.calcsTab.powerMax.offence * 1.5) ^ 0.5
					local defCol = (defence / build.calcsTab.powerMax.defence * 1.5) ^ 0.5
					local mixCol = (m_max(dpsCol - 0.5, 0) + m_max(defCol - 0.5, 0)) / 2
					if main.nodePowerTheme == "RED/BLUE" then
						SetDrawColor(dpsCol, mixCol, defCol)
					elseif main.nodePowerTheme == "RED/GREEN" then
						SetDrawColor(dpsCol, defCol, mixCol)
					elseif main.nodePowerTheme == "GREEN/BLUE" then
						SetDrawColor(mixCol, dpsCol, defCol)
					end
				end
			else
				SetDrawColor(self:GetCompareNodeColor(node, compareNode, spec, build))
			end
		elseif launch.devModeAlt then
			-- Debug display
			if node.extra then
				SetDrawColor(1, 0, 0)
			elseif node.unknown then
				SetDrawColor(0, 1, 1)
			else
				SetDrawColor(0, 0, 0)
			end
		else
			SetDrawColor(self:GetCompareNodeColor(node, compareNode, spec, build))
		end

		-- Draw mastery effect artwork
		if effect and not launch.devModeAlt and not self.showHeatMap then
			if node.targetSize and node.targetSize["effect"] then
				effect.width = node.targetSize["effect"].width
				effect.height = node.targetSize["effect"].height
			end
			SetDrawLayer(nil, 15)
			if isAlloc or (self.tracePath and isValueInArray(self.tracePath, node)) or (hoverNode and hoverNode.path and isValueInArray(hoverNode.path, node))  then
				SetDrawColor(1, 1, 1)
			else
				SetDrawColor(1,1,1, 0.15)
			end
			drawAsset(DrawImage, effect, scrX, scrY, scale)
			SetDrawColor(1, 1, 1)
			SetDrawLayer(nil, 25)
		end

		-- Quest reward frames are solid discs, so they are drawn below the icon
		if overlay and node.isQuestReward then
			local overlayImage = tree:GetAssetByName(overlay)
			overlayImage.width = node.targetSize["overlay"].width
			overlayImage.height = node.targetSize["overlay"].height
			drawAsset(DrawImage, overlayImage, scrX, scrY, scale)
			overlay = nil
		end

		-- Draw base artwork
		if base then
			-- apply target size to the base image
			if node.targetSize then
				base.width = node.targetSize.width
				base.height = node.targetSize.height
			end
			if node.type == "Socket" and hoverDep and hoverDep[node] then
				SetDrawColor(1, 0, 0);
				drawAsset(DrawImage, base, scrX, scrY, scale)
				SetDrawColor(1, 1, 1);
			elseif node.type == "Socket" then
				drawAsset(DrawImage, base, scrX, scrY, scale)
			elseif node.type == "OnlyImage" then
				SetDrawColor(1,1,1, 0.15)
				drawAsset(DrawImage, base, scrX, scrY, scale)
			else

				local shouldFadeOut = not self.showHeatMap
					and not launch.devModeAlt
					and not node.alloc
					and not (node.name == hoverNode?.name)
				if shouldFadeOut then
					SetDrawColor(halfGray)
				end

				drawAsset(DrawImage, base, scrX, scrY, scale)

				if shouldFadeOut then
					SetDrawColor(1, 1, 1, 1);
				end
			end
		end

		if overlay then
			if allocModeColor then
				SetDrawColor(colorCodes["WEAPONSET" .. allocMode])
			end
			-- Draw overlay
			if node.type ~= "ClassStart" and node.type ~= "AscendClassStart" then
				if hoverNode and hoverNode ~= node then
					-- Mouse is hovering over a different node
					if hoverDep and hoverDep[node] and hoverNode.id == 5571 and not hoverNode.alloc then
						SetDrawColor(0, 1, 0)
					elseif hoverDep and hoverDep[node] then
						-- This node depends on the hover node, turn it red
						SetDrawColor(1, 0, 0)
					elseif hoverNode.type == "Socket" and hoverNode.nodesInRadius then
						-- Hover node is a socket, check if this node falls within its radius and color it accordingly
						local socket, jewel = build.itemsTab:GetSocketAndJewelForNodeID(hoverNode.id)
						local isThreadOfHope = jewel and jewel.jewelRadiusLabel == "Variable"
						if isThreadOfHope then
							-- Jewel in socket is Thread of Hope or similar
							for index, data in ipairs(build.data.jewelRadius) do
								if hoverNode.nodesInRadius[index][node.id] then
									-- Draw Thread of Hope's annuli
									if data.inner ~= 0 then
										SetDrawColor(data.col)
										break
									end
								end
							end
						else
							-- Jewel in socket is not Thread of Hope or similar
							-- Use the increased radii instead of the base ones if the socketed jewel is upgraded
							local isIncreased = jewel and spec:GetJewelRadiusIndex(jewel) ~= jewel.jewelRadiusIndex
							for index, data in ipairs(build.data.jewelRadius) do
								if (not data.increased) == (not isIncreased) and hoverNode.nodesInRadius[index][node.id] then
									-- Draw normal jewel radii
									if data.inner == 0 then
										SetDrawColor(data.col)
										break
									end
								end
							end
						end
					end
				end
			end

			local overlayImage = tree:GetAssetByName(overlay)

			-- apply target size to the base image
			if overlayImage and node.targetSize and node.targetSize["overlay"] then
				overlayImage.width = node.targetSize["overlay"].width
				overlayImage.height = node.targetSize["overlay"].height
			end

			if not self.showHeatMap and not launch.devModeAlt and not node.alloc and (node.type == "AscendClassStart" or node.type == "ClassStart") then
				SetDrawColor(halfGray)
			end
			drawAsset(DrawImage, overlayImage, scrX, scrY, scale)
			if not self.showHeatMap and not launch.devModeAlt and not node.alloc and (node.type == "AscendClassStart" or node.type == "ClassStart") then
				SetDrawColor(1, 1, 1)
			elseif allocModeColor then
				SetDrawColor(1, 1, 1)
			end
		end
		-- Quest reward choices show the number of the selected option
		local variantOverride = node.isQuestReward and node.alloc and spec.hashOverrides[nodeId]
		if variantOverride and variantOverride.variantIndex then
			local numberImage = tree:GetAssetByName("GoldenNumber" .. variantOverride.variantIndex)
			if numberImage then
				numberImage.width = node.targetSize["number"].width
				numberImage.height = node.targetSize["number"].height
				drawAsset(DrawImage, numberImage, scrX, scrY, scale)
			end
		end

		if self.searchStrResults[nodeId] then
			-- Node matches the search string, show the highlight circle
			SetDrawLayer(nil, 30)
			SetDrawColor(1, 0, 0)
			local size = 140 * scale / self.zoom ^ 0.2

			if main.edgeSearchHighlight then
				-- Snap node matches to the edge of the viewPort
				local peekaboo_ratio = 1.15
				local scaled_down_ratio = 0.6667
				local newX = m_min(m_max(scrX - size, viewPort.x - size / peekaboo_ratio), viewPort.x + viewPort.width - size * peekaboo_ratio)
				local newY = m_min(m_max(scrY - size, viewPort.y - size / peekaboo_ratio), viewPort.y + viewPort.height - size * peekaboo_ratio)

				if newX ~= scrX - size or newY ~= scrY - size then
					size = size * scaled_down_ratio
					newX = newX + size / 2
					newY = newY + size / 2
				end
				DrawImage(self.highlightRing, newX, newY, size * 2, size * 2)
			else
				DrawImage(self.highlightRing, scrX - size, scrY - size, size * 2, size * 2)
			end

		end
		if node == hoverNode and (not node.unlockConstraint or self:checkUnlockConstraints(build, node)) and (node.type ~= "Socket" or not IsKeyDown("SHIFT")) and not IsKeyDown("CTRL") and not main.popups[1] then
			-- Draw tooltip
			SetDrawLayer(nil, 100)
			local size = m_floor(node.size * scale)
			if self.tooltip:CheckForUpdate(node, self.showStatDifferences, self.tracePath, launch.devModeAlt, build.outputRevision, build.spec.allocMode) then
				self:AddNodeTooltip(self.tooltip, node, build, incSmallPassiveSkillEffect)
			end
			self.tooltip.center = true
			local ttWidth, ttHeight = self.tooltip:GetDynamicSize(viewPort)
			local skillWidth, skillHeight = self.skillTooltip:GetDynamicSize(viewPort)

			local fatSkill = skillWidth > skillHeight*1.5

			local totalWidth, totalHeight
			if fatSkill then
				totalWidth = m_max(ttWidth, (#self.skillTooltip.lines > 0 and skillWidth or 0))
				totalHeight = ttHeight + (#self.skillTooltip.lines > 0 and skillHeight or 0)
			else
				totalWidth = ttWidth + (#self.skillTooltip.lines > 0 and skillWidth or 0)
				totalHeight = m_max(ttHeight, (#self.skillTooltip.lines > 0 and skillHeight or 0))
			end

			-- main tooltip is anchored from top left to the node
			local nodeX = m_floor(scrX + size)
			local ttX = m_floor(scrX + size)
			local nodeY = m_floor(scrY - size)
			local ttY = m_floor(scrY - size)


			-- if the right side goes outside the viewport, we adjust by moving to the left
			local rEdgeX = ttX + totalWidth - viewPort.x
			local rOverBy = rEdgeX - viewPort.width
			if rOverBy > 0 then
				ttX = ttX - rOverBy
			end

			-- same for bottom edge
			local btmEdgeY = ttY + totalHeight - viewPort.y
			local btmOverBy = btmEdgeY - viewPort.height
			if btmOverBy > 0 then
				ttY = ttY - btmOverBy
			end

			SetDrawLayer(nil, 100)
			-- main tooltip is attached to node, unless it is pushed
			if fatSkill then
				self.tooltip:Draw(m_min(nodeX, viewPort.width - ttWidth + viewPort.x), m_max(ttY, viewPort.y), nil, nil, viewPort)
			else
				self.tooltip:Draw(m_max(ttX, viewPort.x), m_min(nodeY, viewPort.height - ttHeight + viewPort.y), nil, nil, viewPort)
			end
			if self.pinnedNode then
				self:DrawKeywordTooltips(viewPort)
			end
			SetDrawLayer(nil, 99)
			-- draw below main tooltip
			if fatSkill then
				self.skillTooltip:Draw(ttX, ttY + ttHeight + 5, nil, nil,
					viewPort)
			-- draw to the right of main tooltip
			else
				self.skillTooltip:Draw(ttX + ttWidth + 5, ttY, nil, nil,
					viewPort)
			end
		end
		::continueNode::
	end

	self:DrawJewelRadii(build, viewPort, hoverNode, scale, treeToScreen)
end

function PassiveTreeViewClass:DrawJewelRadii(build, viewPort, hoverNode, scale, treeToScreen)
	local spec = build.spec
	local tree = spec.tree
	-- Draw ring overlays for jewel sockets
	local function drawJewelRadius(jewel, scrX, scrY, tint, jewelSpec)
		-- Use the spec the ring belongs to, so compared trees can differ (e.g. Baryanic Leylines)
		local radData = build.data.jewelRadius[jewelSpec:GetJewelRadiusIndex(jewel)]
		local outerSize = radData.outer * data.gameConstants["PassiveTreeJewelDistanceMultiplier"] * scale
		local innerSize = radData.inner * data.gameConstants["PassiveTreeJewelDistanceMultiplier"] * scale * 1.06
		SetDrawColor(tint[1], tint[2], tint[3], tint[4])
		if jewel.title == "From Nothing" then
			-- From Nothing ring shows on the allocated Keystone
			for keystoneName, _ in pairs(jewel.jewelData.fromNothingKeystones) do
				local keystone = spec.tree.keystoneMap[keystoneName]
				if keystone and keystone.x and keystone.y then
					innerSize = 150 * scale
					local keyX, keyY = treeToScreen(keystone.x, keystone.y)
					self:DrawImageRotated(viewPort, self.jewelShadedOuterRing, keyX, keyY, outerSize * 2, outerSize * 2, -0.7)
					self:DrawImageRotated(viewPort, self.jewelShadedOuterRingFlipped, keyX, keyY, outerSize * 2, outerSize * 2, 0.7)
					self:DrawImageRotated(viewPort, self.jewelShadedInnerRing, keyX, keyY, innerSize * 2, innerSize * 2, -0.7)
					self:DrawImageRotated(viewPort, self.jewelShadedInnerRingFlipped, keyX, keyY, innerSize * 2, innerSize * 2, 0.7)
				end
			end
		elseif jewel.jewelData and jewel.jewelData.conqueredBy and jewel.jewelData.conqueredBy.conqueror and jewel.jewelData.conqueredBy.conqueror.type then
			local conqueror = jewel.jewelData.conqueredBy.conqueror.type
			if conqueror == "kalguur" then
				conqueror = "kalguuran"
			end
			local circle1 = tree:GetAssetByName("art/textures/interface/2d/2dart/uiimages/ingame/passiveskillscreen".. conqueror .."jewelcircle1.dds")
			local circle2 = tree:GetAssetByName("art/textures/interface/2d/2dart/uiimages/ingame/passiveskillscreen".. conqueror .."jewelcircle2.dds")
			if conqueror == "abyss" then
				circle1 = tree:GetAssetByName("art/textures/interface/2d/2dart/uiimages/ingame/".. conqueror .."/".. conqueror .."passiveskillscreenjewelcircle1.dds")
				circle2 = circle1
			end
			self:DrawImageRotated(viewPort, circle1.handle, scrX, scrY, outerSize * 2, outerSize * 2, -0.7, circle1)
			self:DrawImageRotated(viewPort, circle2.handle, scrX, scrY, outerSize * 2, outerSize * 2, 0.7, circle2)
		else
			self:DrawImageRotated(viewPort, self.jewelShadedOuterRing, scrX, scrY, outerSize * 2, outerSize * 2, -0.7)
			self:DrawImageRotated(viewPort, self.jewelShadedOuterRingFlipped, scrX, scrY, outerSize * 2, outerSize * 2, 0.7)
			self:DrawImageRotated(viewPort, self.jewelShadedInnerRing, scrX, scrY, innerSize * 2, innerSize * 2, -0.7)
			self:DrawImageRotated(viewPort, self.jewelShadedInnerRingFlipped, scrX, scrY, innerSize * 2, innerSize * 2, 0.7)
		end
	end

	SetDrawLayer(nil, 25)
	for nodeId in pairs(tree.sockets) do
		local node = spec.nodes[nodeId]
		if node and node.name ~= "Charm Socket" and node.containJewelSocket ~= true and (not node.expansionJewel or node.expansionJewel.size == 2) and (not node.noRadius) then
			local scrX, scrY = treeToScreen(node.x, node.y)
			local socket, jewel = build.itemsTab:GetSocketAndJewelForNodeID(nodeId)
			local compareNode = self.compareSpec and self.compareSpec.nodes[nodeId] or nil
			local cJewel = self.compareSpec and self:GetCompareJewel(nodeId) or nil
			if node == hoverNode then
				local effectiveJewel = jewel or cJewel
				local isThreadOfHope = effectiveJewel and effectiveJewel.jewelRadiusLabel == "Variable"
				-- Preview the increased radii instead of the base ones if the socketed jewel is upgraded
				local jewelSpec = jewel and spec or self.compareSpec
				local isIncreased = effectiveJewel and jewelSpec and jewelSpec:GetJewelRadiusIndex(effectiveJewel) ~= effectiveJewel.jewelRadiusIndex
				for _, radData in ipairs(build.data.jewelRadius) do
					local outerSize = radData.outer * data.gameConstants["PassiveTreeJewelDistanceMultiplier"] * scale
					local innerSize = radData.inner * data.gameConstants["PassiveTreeJewelDistanceMultiplier"] * scale
					if isThreadOfHope then
						-- Thread of Hope-like: draw the annulus (only radii with a non-zero inner)
						if innerSize ~= 0 then
							SetDrawColor(radData.col)
							DrawImage(self.ring, scrX - outerSize, scrY - outerSize, outerSize * 2, outerSize * 2)
							DrawImage(self.ring, scrX - innerSize, scrY - innerSize, innerSize * 2, innerSize * 2)
						end
					else
						-- Standard jewel: draw the full-disc radii (inner == 0)
						if innerSize == 0 and (not radData.increased) == (not isIncreased) then
							SetDrawColor(radData.col)
							DrawImage(self.ring, scrX - outerSize, scrY - outerSize, outerSize * 2, outerSize * 2)
						end
					end
				end
			end
			if node.alloc or (compareNode and compareNode.alloc) then
				local pHasRadius = jewel and jewel.jewelRadiusIndex
				local cHasRadius = cJewel and cJewel.jewelRadiusIndex
				local sameJewel = compareJewelsEqual(jewel, cJewel)
				if sameJewel and pHasRadius and cHasRadius then
					-- Identical jewels can have different radii when only one spec has a Time-Lost radius upgrade
					sameJewel = spec:GetJewelRadiusIndex(jewel) == self.compareSpec:GetJewelRadiusIndex(cJewel)
				end
				if pHasRadius then
					local tint = (not self.compareSpec or sameJewel) and JEWEL_RADIUS_TINT_NEUTRAL or JEWEL_RADIUS_TINT_PRIMARY_ONLY
					drawJewelRadius(jewel, scrX, scrY, tint, spec)
				end
				if cHasRadius and not sameJewel then
					drawJewelRadius(cJewel, scrX, scrY, JEWEL_RADIUS_TINT_COMPARE_ONLY, self.compareSpec)
				end
			end
		end
	end

	-- Draw ring overlays for other sources of intuitive leap-like effects
	for _, effectData in ipairs(spec.intuitiveLeapLikeNodes) do
		local radData = build.data.jewelRadius[effectData.radiusIndex]
		local outerSize = radData.outer * data.gameConstants["PassiveTreeJewelDistanceMultiplier"] * scale
		if effectData.from == "Keystone" then
			for keystoneName, keystoneNode in pairs(spec.tree.keystoneMap) do
				if keystoneNode and spec.allocNodes[keystoneNode.id]
					and keystoneName == keystoneNode.name -- keystoneMap contains both TitleCase and lowercase names, so we only need to draw once
					and keystoneNode.x and keystoneNode.y then
					local keyX, keyY = treeToScreen(keystoneNode.x, keystoneNode.y)
					self:DrawImageRotated(viewPort, self.jewelShadedOuterRing, keyX, keyY, outerSize * 2, outerSize * 2,  -0.7)
					self:DrawImageRotated(viewPort, self.jewelShadedOuterRingFlipped, keyX, keyY, outerSize * 2, outerSize * 2, 0.7)
				end
			end
		end
	end
end

function PassiveTreeViewClass:DrawImageRotated(viewPort, handle, x, y, width, height, angle, data)
	-- An off-screen ring should never keep the tree animating. Use the
	-- half-diagonal so even the corners stay outside throughout rotation.
	local radius = math.sqrt(width * width + height * height) / 2
	if x + radius < viewPort.x or x - radius > viewPort.x + viewPort.width
		or y + radius < viewPort.y or y - radius > viewPort.y + viewPort.height then
		return
	end
	if main.showAnimations == false then
		-- Skip rotation and animation
		if data then
			DrawImage(handle, x - width / 2, y - height / 2, width, height, unpack(data))
		else
			DrawImage(handle, x - width / 2, y - height / 2, width, height)
		end
		return
	end

	main.animating = true
	local t = GetTime() * 0.00003
	local rot = angle * t

	local hw, hh = width / 2, height / 2
	local cosA, sinA = math.cos(rot), math.sin(rot)

	local x1 = x - hw * cosA + hh * sinA
	local y1 = y - hw * sinA - hh * cosA
	local x2 = x + hw * cosA + hh * sinA
	local y2 = y + hw * sinA - hh * cosA
	local x3 = x + hw * cosA - hh * sinA
	local y3 = y + hw * sinA + hh * cosA
	local x4 = x - hw * cosA - hh * sinA
	local y4 = y - hw * sinA + hh * cosA

	local lengthData = data and #data or 0
	if lengthData == 0 then
		DrawImageQuad(handle, x1, y1, x2, y2, x3, y3, x4, y4)
	elseif lengthData == 1 then
		-- stack idx only
		DrawImageQuad(handle, x1, y1, x2, y2, x3, y3, x4, y4, data[1])
	elseif lengthData == 4 or lengthData == 5 then
		DrawImageQuad(handle, x1, y1, x2, y2, x3, y3, x4, y4,
			-- top-left
			data[1], data[2],
			-- top-right
			data[3], data[2],
			-- bottom-right
			data[3], data[4],
			-- bottom-left
			data[1], data[4],
			-- stack idx
			data[5] or 1
		)
	else
		error("Invalid DrawImageRotated data length")
	end
end

local function rotate(x, y, cx, cy, theta)
	local translatedX = x - cx
	local translatedY = y - cy

	local cosTheta = math.cos(theta)
	local sinTheta = math.sin(theta)
	local rotatedX = translatedX * cosTheta - translatedY * sinTheta
	local rotatedY = translatedX * sinTheta + translatedY * cosTheta

	return rotatedX + cx, rotatedY + cy
end
function PassiveTreeViewClass:DrawQuadAndRotate(data, xTree, yTree, angleRad, treeToScreen)
	local vertActive = {}
	local xActive = xTree
	local yActive = yTree
	local widthActive = data.width
	local heightActive = data.height

	local x1, y1 = xActive - widthActive, yActive - heightActive
	local x2, y2 = xActive + widthActive, yActive - heightActive
	local x3, y3 = xActive + widthActive, yActive + heightActive
	local x4, y4 = xActive - widthActive, yActive + heightActive

	-- rotate the quad
	x1, y1 = treeToScreen(rotate(x1, y1, xActive, yActive, angleRad))
	x2, y2 = treeToScreen(rotate(x2, y2, xActive, yActive, angleRad))
	x3, y3 = treeToScreen(rotate(x3, y3, xActive, yActive, angleRad))
	x4, y4 = treeToScreen(rotate(x4, y4, xActive, yActive, angleRad))

	local lengthData = data and #data or 0
	if lengthData == 0 then
		DrawImageQuad(data.handle, x1, y1, x2, y2, x3, y3, x4, y4)
	elseif lengthData == 1 then
		DrawImageQuad(data.handle, x1, y1, x2, y2, x3, y3, x4, y4, data[1])
	elseif lengthData == 4 or lengthData == 5 then
		DrawImageQuad(data.handle, x1, y1, x2, y2, x3, y3, x4, y4,
			-- top-left
			data[1], data[2],
			-- top-right
			data[3], data[2],
			-- bottom-right
			data[3], data[4],
			-- bottom-left
			data[1], data[4],
			-- stack idx
			data[5] or 1
		)
	else
		error("Invalid DrawQuadAndRotate data length")
	end
end

-- Zoom the tree in or out
function PassiveTreeViewClass:Zoom(level, viewPort)
	-- Calculate new zoom level and zoom factor
	self.zoomLevel = m_max(0, m_min(20, self.zoomLevel + level))
	local oldZoom = self.zoom
	self.zoom = 1.2 ^ self.zoomLevel

	-- Adjust zoom center position so that the point on the tree that is currently under the mouse will remain under it
	local factor = self.zoom / oldZoom
	local cursorX, cursorY = GetCursorPos()
	local relX = cursorX - viewPort.x - viewPort.width/2
	local relY = cursorY - viewPort.y - viewPort.height/2
	self.zoomX = relX + (self.zoomX - relX) * factor
	self.zoomY = relY + (self.zoomY - relY) * factor
end

---@param build Build
function PassiveTreeViewClass:Focus(node, viewPort, build)
	self.zoomLevel = 12
	self.zoom = 1.2 ^ self.zoomLevel

	local tree = build.spec.tree
	local scale = m_min(viewPort.width, viewPort.height) / tree.size * self.zoom

	self.zoomX = -node.x * scale
	self.zoomY = -node.y * scale
	self.searchStr = tostring(node.id)
end

function PassiveTreeViewClass:DoesNodeMatchSearchParams(build, node)
	if node.type == "ClassStart" or node.type == "OnlyImage" then
		return
	end

	if node.unlockConstraint and not self:checkUnlockConstraints(build, node) or node.variantRequirement and not build.spec:IsNodeVariantVisible(node) then
		return
	end

	local needMatches = copyTable(self.searchParams)
	local err

	local function search(haystack, need)
		for i=#need, 1, -1 do
			if haystack:matchOrPattern(need[i]) then
				table.remove(need, i)
			end
		end
		return need
	end

	-- Check recipes
	if needMatches[1] == "oil:" then
		if node.recipe then
			for _, recipeName in ipairs(node.recipe) do
				err, needMatches = PCall(search, recipeName:gsub("Oil",""):lower(), needMatches)
				if err then return false end
				if #needMatches == 1 and needMatches[1] == "oil:" then
					return true
				end
			end
		end
		return false
	end

	-- Check node name
	err, needMatches = PCall(search, node.dn:lower(), needMatches)
	if err then return false end
	if #needMatches == 0 then
		return true
	end

	-- Check node description
	if not node.sd then
		ConPrintf("Node %d has no sd", node.id)
	else
		for index, line in ipairs(node.sd) do
			-- Check display text first
			err, needMatches = PCall(search, line:lower(), needMatches)
			if err then return false end
			if #needMatches == 0 then
				return true
			end
			if #needMatches > 0 and node.mods[index].list then
				-- Then check modifiers
				for _, mod in ipairs(node.mods[index].list) do
					err, needMatches = PCall(search, mod.name, needMatches)
					if err then return false end
					if #needMatches == 0 then
						return true
					end
				end
			end
		end
	end

	-- Check node type
	err, needMatches = PCall(search, node.type:lower(), needMatches)
	if err then return false end
	if #needMatches == 0 then
		return true
	end

	-- Check unlock ascendancy
	if node.unlockConstraint and node.unlockConstraint.ascendancy then
		err, needMatches = PCall(search, node.unlockConstraint.ascendancy:lower(), needMatches)
		if err then return false end
		if #needMatches == 0 then
			return true
		end
	end

	-- Check node id, allowing partial matches for devs
	local nodeId = tostring(node.id)
	if launch.devMode then
		err, needMatches = PCall(search, nodeId, needMatches)
		if err then return false end
	else
		for i = #needMatches, 1, -1 do
			if needMatches[i] == nodeId then
				table.remove(needMatches, i)
			end
		end
	end
	if #needMatches == 0 then
		return true
	end
end

---@param tooltip Tooltip
---@param node Node
---@param build Build
function PassiveTreeViewClass:AddNodeName(tooltip, node, build)
	local fontSizeBig = main.showFlavourText and 18 or 16
	tooltip:SetRecipe(node.infoRecipe)
	local tooltipMap = {
		Normal = "PASSIVE",
		Notable = "NOTABLE",
		Socket = "JEWEL",
		Keystone = "KEYSTONE",
		Ascendancy = "ASCENDANCY",
	}
	if (node.type == "Notable" or node.type == "Normal") and node.ascendancyName then
		tooltip.tooltipHeader = "ASCENDANCY"
	else
		tooltip.tooltipHeader = tooltipMap[node.type] or "UNKNOWN"
	end
	if node.unlockConstraint and node.unlockConstraint.ascendancy then
		tooltip.tooltipHeader = "ORACLE_" .. tooltip.tooltipHeader
	end
	local nodeName = node.dn
	if main.showFlavourText then
		nodeName = "^xF8E6CA" .. node.dn
	end
	tooltip.center = true
	tooltip:AddLine(24, launch.devModeAlt and (node.iname .. " ["..node.id.."]") or nodeName, "FONTIN")
	tooltip.center = false
	if launch.devModeAlt and node.id > 65535 then
		-- Decompose cluster node Id
		local index = band(node.id, 0xF)
		local size = band(b_rshift(node.id, 4), 0x3)
		local large = band(b_rshift(node.id, 6), 0x7)
		local medium = band(b_rshift(node.id, 9), 0x3)
		tooltip:AddLine(fontSizeBig, string.format("^7Cluster node index: %d, size: %d, large index: %d, medium index: %d", index, size, large, medium))
	end
	if node.type == "Socket" and node.nodesInRadius then
		local attribTotals = { }
		for nodeId in pairs(node.nodesInRadius[2]) do
			local specNode = build.spec.nodes[nodeId]
			for _, attrib in ipairs{"Str","Dex","Int"} do
				attribTotals[attrib] = (attribTotals[attrib] or 0) + specNode.finalModList:Sum("BASE", nil, attrib)
			end
		end
		if attribTotals["Str"] >= 40 then
			tooltip:AddLine(fontSizeBig, "^7Can support "..colorCodes.STRENGTH.."Strength ^7threshold jewels", "FONTIN SC")
		end
		if attribTotals["Dex"] >= 40 then
			tooltip:AddLine(fontSizeBig, "^7Can support "..colorCodes.DEXTERITY.."Dexterity ^7threshold jewels", "FONTIN SC")
		end
		if attribTotals["Int"] >= 40 then
			tooltip:AddLine(fontSizeBig, "^7Can support "..colorCodes.INTELLIGENCE.."Intelligence ^7threshold jewels", "FONTIN SC")
		end
	end
	if node.type == "Socket" and node.alloc then
		if node.distanceToClassStart and node.distanceToClassStart > 0 then
			tooltip:AddSeparator(14)
			tooltip:AddLine(16, string.format("^7Distance to start: %d", node.distanceToClassStart))
		end
	end
end

---@param tooltip Tooltip
---@param node Node
---@param build Build
---@param incSmallPassiveSkillEffect number? Whether the function should stop after writing the mod info, before any allocation-specific info
function PassiveTreeViewClass:AddNodeTooltip(tooltip, node, build, incSmallPassiveSkillEffect)
	local fontSizeBig = main.showFlavourText and 18 or 16
	tooltip.center = true
	tooltip.maxWidth = 800
	self.skillTooltip:Clear()
	self.skillTooltip.maxWidth = 600
	-- Appends the compare spec's jewel tooltip if it has a jewel in this socket
	local function addCompareJewelSection(socket, withLabel)
		local cJewel = self.compareSpec and self:GetCompareJewel(node.id)
		local cAllocated = self.compareSpec and self.compareSpec.allocNodes and self.compareSpec.allocNodes[node.id]
		if not cJewel or not cAllocated then return false end
		if withLabel then
			tooltip:AddSeparator(14)
			tooltip:AddLine(14, colorCodes.DEXTERITY .. "Compared build:")
		end
		self.compareSpec.build.itemsTab:AddItemTooltip(tooltip, cJewel, socket)
		return true
	end

	-- Special case for sockets
	if (node.type == "Socket" or node.containJewelSocket) and node.alloc then
		local socket, jewel = build.itemsTab:GetSocketAndJewelForNodeID(node.id)
		local cJewel = self.compareSpec and self:GetCompareJewel(node.id) or nil
		if jewel then
			build.itemsTab:AddItemTooltip(tooltip, jewel, socket)
			if not compareJewelsEqual(jewel, cJewel) then
				addCompareJewelSection(socket, true)
			end
			if node.distanceToClassStart and node.distanceToClassStart > 0 then
				tooltip:AddSeparator(14)
				tooltip:AddLine(16, string.format("^7Distance to start: %d", node.distanceToClassStart))
			end
		elseif not addCompareJewelSection(socket, false) then
			self:AddNodeName(tooltip, node, build)
		end
		tooltip:AddSeparator(14)
		if socket ~= nil and socket:IsEnabled() then
			tooltip:AddLine(14, colorCodes.TIP.."Tip: Right click this socket to go to the items page and choose the jewel for this socket.")
		end

		self:AddGlobalNodeWarningsToTooltip(tooltip, node, build)

		tooltip:AddLine(14, colorCodes.TIP.."Tip: Hold Shift or Ctrl to hide this tooltip.")
		return
	end

	-- For unallocated sockets, show compare build's jewel if it has one
	if node.type == "Socket" and not node.alloc then
		local socket = build.itemsTab:GetSocketAndJewelForNodeID(node.id)
		if addCompareJewelSection(socket, false) then
			tooltip:AddLine(14, colorCodes.TIP.."Tip: Hold Shift or Ctrl to hide this tooltip.")
			return
		end
	end

	-- Node name
	self:AddNodeName(tooltip, node, build)
	tooltip.center = false
	if launch.devModeAlt then
		if node.power and node.power.offence then
			-- Power debugging info
			tooltip:AddLine(16, string.format("DPS power: %g   Defence power: %g", node.power.offence, node.power.defence))
		end
	end

	-- add position dev info
	if launch.devModeAlt then
		tooltip:AddSeparator(14)
		tooltip:AddLine(16, string.format("^7Position: %d, %d", node.x, node.y))
		tooltip:AddLine(16, string.format("Angle: %f", node.angle))
		tooltip:AddLine(16, string.format("Orbit: %d, Orbit Index: %d", node.orbit, node.orbitIndex))
		tooltip:AddLine(16, string.format("Group: %d", node.g))
		tooltip:AddLine(16, string.format("AllocMode: %d", node.allocMode))
		tooltip:AddSeparator(14)

		-- add connection info for debugging
		for _, connection in ipairs(node.connections) do
			tooltip:AddLine(16, string.format("^7Connection: %d, Orbit: %d", connection.id, connection.orbit))
		end

		tooltip:AddSeparator(14)
	end

	local showedVariantHeader = false
	local function addModInfoToTooltip(node, i, line, localIncEffect)
		if node.mods[i] and node.mods[i].isVariantName then
			tooltip:AddSeparator(14)
			if not showedVariantHeader then
				tooltip:AddLine(14, "^7Available node options are:")
				tooltip:AddLine(6, "")
				showedVariantHeader = true
			end
			if line ~= node.dn then
				tooltip:AddLine(fontSizeBig, "^xF8E6CA" .. line, "FONTIN")
			end
		elseif node.mods[i] then
			if launch.devModeAlt and node.mods[i].list then
				-- Modifier debugging info
				local modStr
				for _, mod in pairs(node.mods[i].list) do
					modStr = (modStr and modStr..", " or "^2") .. modLib.formatMod(mod)
				end
				if node.mods[i].extra then
					modStr = (modStr and modStr.."  " or "") .. colorCodes.NEGATIVE .. node.mods[i].extra
				end
				if modStr then
					line = line .. "  " .. modStr
				end
			end

			-- Apply Inc Node scaling from Hulking Form + Radius Jewels only visually
			if (((incSmallPassiveSkillEffect + localIncEffect) ~= 0 and node.type == "Normal") or (localIncEffect > 0 and node.type == "Notable")) and not node.isQuestReward and not node.isAttribute and not node.ascendancyName and node.mods[i].list then
				local base = (localIncEffect or 0)
				local scale = 1 + ((node.type == "Normal" and ((incSmallPassiveSkillEffect or 0) + base) or base) / 100)

				local modsList = copyTable(node.mods[i].list)
				local scaledList = new("ModList"):ModList()
				scaledList:ScaleAddList(modsList, scale)
				for j, mod in ipairs(scaledList) do
					local newValue
					if type(mod.value) == "number" then
						newValue = mod.value
					elseif type(mod.value) == "table" then
						if mod.value.mod then
							newValue = mod.value.mod.value
						else
							newValue = mod.value.value
						end
					end
					if type(newValue) == "number" then
						line = line:gsub("%d*%.?%d+", math.abs(newValue), 1) -- Only scale first number in line
					end
				end
				-- line = line .. "  ^8(Effect increased by "..incSmallPassiveSkillEffect.."%)"
			end

			if line ~= " " and (node.mods[i].extra or not node.mods[i].list) then
				local line = colorCodes.UNSUPPORTED..line
				line = main.notSupportedModTooltips and (line .. main.notSupportedTooltipText) or line
				tooltip:AddLine(fontSizeBig, line, "FONTIN SC")
			else
				tooltip:AddLine(fontSizeBig, colorCodes.MAGIC..line, "FONTIN SC")
			end
		end
	end

	local function mergeStats(nodeSd, jewelSd, spec)
		-- copy the original tree node so we ignore the mods being added from the jewel
		local nodeSdCopy = copyTable(nodeSd)
		local nodeNumber = 0
		local nodeString = ""
		local modToAddNumber = 0
		local modToAddString = ""

		-- loop the original node mods and compare to the jewel mod we want to add
		-- if the strings without the numbers are identical, the mods should be identical
		-- if so, update the node's version of the mod and do not add the jewel mods to the list
		-- otherwise, add the jewel mod because it's unique/new to the node
		for index, originalSd in ipairs(nodeSdCopy) do
			nodeString = originalSd:gsub("(%d+)", function(number)
				nodeNumber = number
				return ""
			end)
			modToAddString = jewelSd:gsub("(%d+)", function(number)
				modToAddNumber = number
				return ""
			end)
			if nodeString == modToAddString then
				nodeSd[index] = nodeSd[index]:gsub("(%d+)", (nodeNumber + modToAddNumber))
				return
			end
		end
		t_insert(nodeSd, jewelSd)
	end

	-- loop over mods generated in CalcSetup by rad.func calls and grab the lines added
	-- processStats once on copied node to cleanly setup for the tooltip
	local function processTimeLostModsAndGetLocalEffect(mNode, build)
		local localIncEffect = 0
		local hasWSCondition = false
		local newSd = copyTable(mNode.sd)
		local weaponSet = build.calcsTab.mainEnv and build.calcsTab.mainEnv.weaponSet or build.itemsTab.activeItemSet.weaponSet
		for _, mod in ipairs(mNode.finalModList) do
			-- if the jewelMod has a WS Condition, only add the incEffect given it matches the activeWeaponSet
			-- otherwise the mod came from a jewel that is allocMode 0, so it always applies
			for _, modCriteria in ipairs(mod) do
				if modCriteria.type == "Condition" and modCriteria.var and modCriteria.var:match("^WeaponSet") then
					if tonumber(modCriteria.var:match("(%d)")) == weaponSet then
						if mod.name == "JewelSmallPassiveSkillEffect" then
							localIncEffect = localIncEffect + mod.value
						elseif mod.name == "JewelNotablePassiveSkillEffect" then
							localIncEffect = localIncEffect + mod.value
						elseif mod.parsedLine then
							mergeStats(newSd, mod.parsedLine, build.spec)
						end
					end
					hasWSCondition = true
				end
			end
			if not hasWSCondition then
				if mod.name == "JewelSmallPassiveSkillEffect" then
					localIncEffect = localIncEffect + mod.value
				elseif mod.name == "JewelNotablePassiveSkillEffect" then
						localIncEffect = localIncEffect + mod.value
				elseif mod.parsedLine then
					mergeStats(newSd, mod.parsedLine, build.spec)
				end
			end
		end
		mNode.sd = copyTable(newSd)
		build.spec.tree:ProcessStats(mNode)
		return localIncEffect
	end

	-- we only want to run the timeLost function on a node that can could be in a jewel socket radius of up to Large
	-- essentially trying to avoid calling ProcessStats for a Normal/Notable node that can't possibly be affected
	-- loops potentially every socket (24) until itemsTab is loaded or a jewel socket is hovered, then it will only loop the allocated sockets
	-- Radius indexes to probe: Very Large (4) plus any Time-Lost upgrade tiers (e.g. Baryanic Leylines'
	-- "Very Large +40%" at 16) that the current build actually has access to.
	local radiusProbeIndexes = { 4 }
	local timeLostRadiusUpgrade = build.calcsTab and build.calcsTab.mainEnv and build.calcsTab.mainEnv.modDB
		and build.calcsTab.mainEnv.modDB:Sum("INC", nil, "NonUniqueTimeLostJewelRadius") or 0
	if timeLostRadiusUpgrade > 0 and data.nonUniqueTimeLostJewelRadiusUpgrades then
		for pct, map in pairs(data.nonUniqueTimeLostJewelRadiusUpgrades) do
			if pct <= timeLostRadiusUpgrade then
				for _, upgradedIndex in pairs(map) do
					local seen = false
					for _, existing in ipairs(radiusProbeIndexes) do
						if existing == upgradedIndex then
							seen = true
							break
						end
					end
					if not seen then
						t_insert(radiusProbeIndexes, upgradedIndex)
					end
				end
			end
		end
	end
	local function isNodeInARadius(node)
		local isInRadius = false
		for id, socket in pairs(build.itemsTab.sockets) do
			if build.itemsTab.activeSocketList and socket.inactive == false or socket.inactive == nil then
				local socketNode = build.spec.nodes[id]
				if socketNode and socketNode.nodesInRadius then
					for _, radiusIndex in ipairs(radiusProbeIndexes) do
						if socketNode.nodesInRadius[radiusIndex] and socketNode.nodesInRadius[radiusIndex][node.id] ~= nil then
							isInRadius = true
							break
						end
					end
				end
				if isInRadius then break end
			end
		end
		return isInRadius
	end

	-- If so, check if the left hand tree is unallocated, but the right hand tree is allocated.
	-- Then continue processing as normal<
	local mNode = copyTableSafe(node, true, true)

	-- This stanza actives for both Mastery and non Mastery tooltips. Proof: add '"Blah "..' to addModInfoToTooltip
	if not mNode.sd then
		ConPrintf("Node %d has no sd", node.id)
	end
	if mNode.sd and mNode.sd[1] and not mNode.allMasteryOptions then
		tooltip:AddLine(16, "")
		local localIncEffect = 0
		if not (mNode.isAttribute and not mNode.conqueredBy) and (mNode.type == "Normal" or mNode.type == "Notable") and isNodeInARadius(node) then
			localIncEffect = processTimeLostModsAndGetLocalEffect(mNode, build)
		end
		tooltip.keywords = tooltip == self.tooltip and mNode.keywords
		for i, line in ipairs(mNode.sd) do
			addModInfoToTooltip(mNode, i, line, localIncEffect)
		end
		tooltip.keywords = nil
		-- add child tooltip for skills
		for _, mod in ipairs(mNode.finalModList or mNode.modList or {}) do
			if mod.name == "ExtraSkill" then
				for grantedEffect, gemId in pairs(data.gemForSkill) do
					if grantedEffect.id == mod.value.skillId then
						local gem = data.gems[gemId]
						local gemInst = { gemData = gem, level = 1, quality = 0, grantedEffect = grantedEffect }
						gemTooltip.AddGemTooltip(self.skillTooltip, build, gemInst, {
							levelRange = true,
							includeQualityRange = true,
						})
						break
					end
				end
			end
		end
	end

	if node.containJewelSocket and node.alloc then
		tooltip:AddSeparator(14)
		-- Jewel socket with a jewel in it, show the jewel tooltip instead of the node tooltip
		local socket, jewel = build.itemsTab:GetSocketAndJewelForNodeID(node.id)
		if jewel then
			build.itemsTab:AddItemTooltip(tooltip, jewel, { nodeId = node.id })
			tooltip:AddSeparator(14)
		end

		if socket ~= nil and socket:IsEnabled() then
			tooltip:AddLine(14, colorCodes.TIP.."Tip: Right click this socket to go to the items page and choose the jewel for this socket.")
		end
	end

	-- Reminder text
	if node.reminderText then
		tooltip:AddSeparator(14)
		for _, line in ipairs(node.reminderText) do
			tooltip:AddLine(14, "^xA0A080"..line)
		end
	end

	-- Flavour text
	if node.flavourText and main.showFlavourText then
		tooltip:AddSeparator(14)
		tooltip:AddLine(fontSizeBig, colorCodes.UNIQUE..node.flavourText, "FONTIN ITALIC")
	end

	-- Mod differences
	if self.showStatDifferences then
		local calcFunc, calcBase = build.calcsTab:GetMiscCalculator(build)
		tooltip:AddSeparator(14)
		local path = (node.alloc and node.depends) or self.tracePath or node.path or { }
		local pathLength = #path
		local pathNodes = { }
		for _, node in pairs(path) do
			pathNodes[node] = true
		end
		local nodeOutput, pathOutput
		local isGranted = build.calcsTab.mainEnv.grantedPassives[node.id]
		local realloc = false
		if node.alloc then
			-- Calculate the differences caused by deallocating this node and its dependent nodes
			nodeOutput = calcFunc({ removeNodes = { [node] = true } })
			if pathLength > 1 then
				pathOutput = calcFunc({ removeNodes = pathNodes })
			end
		elseif isGranted then
			-- Calculate the differences caused by deallocating this node
			nodeOutput = calcFunc({ removeNodes = { [node.id] = true } })
		else
			nodeOutput = calcFunc({ addNodes = { [node] = true } })
			if pathLength > 1 then
				pathOutput = calcFunc({ addNodes = pathNodes })
			end
		end
		local count = build:AddStatComparesToTooltip(tooltip, calcBase, nodeOutput, realloc and "^7Reallocating this node will give you:" or node.alloc and "^7Unallocating this node will give you:" or isGranted and "^7This node is granted by an item. Removing it will give you:" or "^7Allocating this node will give you:")
		if pathLength > 1 and not isGranted and (#node.intuitiveLeapLikesAffecting == 0 or node.alloc) then
			count = count + build:AddStatComparesToTooltip(tooltip, calcBase, pathOutput, node.alloc and "^7Unallocating this node and all nodes depending on it will give you:" or "^7Allocating this node and all nodes leading to it will give you:", pathLength)
		end
		if count == 0 then
			if isGranted then
				tooltip:AddLine(14, string.format("^7This node is granted by an item. Removing it will cause no changes"))
			else
				tooltip:AddLine(14, string.format("^7No changes from %s this node%s.", node.alloc and "unallocating" or "allocating", node.intuitiveLeapLikesAffecting == 0 and pathLength > 1 and " or the nodes leading to it" or ""))
			end
		end
		tooltip:AddLine(14, colorCodes.TIP.."Tip: Press Ctrl+D to disable the display of stat differences.")
	else
		tooltip:AddSeparator(14)
		tooltip:AddLine(14, colorCodes.TIP.."Tip: Press Ctrl+D to enable the display of stat differences.")
	end

	-- add isOnlyWeaponSet warning message if allow mode is 0
	if node.isOnlyWeaponSet and build.spec.allocMode == 0 then
		tooltip:AddSeparator(14)
		tooltip:AddLine(14, "^1This node can only be allocated to a weapon set, but you are not in weapon set allocation mode.")
	end

	-- add isQuestFlagNode warning message
	if node.isQuestFlagNode then
		tooltip:AddSeparator(14)
		tooltip:AddLine(14, "^1This node is a quest flag node and may have special allocation requirements in game.")
	end

	-- Pathing distance
	tooltip:AddSeparator(14)
	if node.path and #node.path > 0 then
		if self.traceMode and isValueInArray(self.tracePath, node) then
			tooltip:AddLine(14, "^7"..#self.tracePath .. " nodes in trace path")
			tooltip:AddLine(14, colorCodes.TIP)
		else
			tooltip:AddLine(14, "^7"..node.pathDist .. " points to node" .. (#node.intuitiveLeapLikesAffecting > 0 and " ^8(Can be allocated without pathing to it)" or ""))
			tooltip:AddLine(14, colorCodes.TIP)
			if #node.path > 1 then
				-- Handy hint!
				tooltip:AddLine(14, "Tip: To reach this node by a different path, hold Shift, then trace the path and click this node")
			end
		end
	end
	local goldCost = data.goldRespecPrices[build.characterLevel]
	if node.ascendancyName then
		goldCost = goldCost * 5
	end
	if node.depends and #node.depends > 1 then
		-- remove node that have unlockConstraint from the count as they are not unallocated together with this node
		local dependCount = #node.depends
		for _, depNode in ipairs(node.depends) do
			if depNode.unlockConstraint then
				for _, reqNodeId in ipairs(depNode.unlockConstraint.nodes) do
					local reqNode = build.spec.nodes[reqNodeId]
					if reqNode == node and not depNode.alloc then
						dependCount = dependCount - 1
						break
					end
					if reqNode and not reqNode.alloc then
						dependCount = dependCount - 1
						break
					end
				end
			end
		end
		if dependCount > 0 then
			tooltip:AddSeparator(14)
			tooltip:AddLine(14, "^7"..dependCount .. " points gained from unallocating these nodes")
			tooltip:AddLine(14, "^xFFD700"..formatNumSep(dependCount * goldCost) .. " Gold ^7required to unallocate these nodes")
			tooltip:AddLine(14, colorCodes.TIP)
		end
	elseif node.alloc then
		tooltip:AddLine(14, "^xFFD700"..formatNumSep(#node.depends * goldCost) .. " Gold ^7required to unallocate this node")
		tooltip:AddLine(14, colorCodes.TIP)
	end

	self:AddGlobalNodeWarningsToTooltip(tooltip, node, build)

	if node.unlockConstraint then
		local addedSeparator = false
		for _, nodeId in ipairs(node.unlockConstraint.nodes) do
			local reqNode = build.spec.nodes[nodeId]
			if reqNode and not reqNode.alloc then
				if not addedSeparator then
					addedSeparator = true
					tooltip:AddSeparator(14)
				end
				tooltip:AddLine(14, colorCodes.WARNING.."Requires allocation of node: "..reqNode.dn)
			end
		end

		if addedSeparator then
			tooltip:AddSeparator(14)
		end
	end

	if node.type == "Socket" then
		tooltip:AddLine(14, colorCodes.TIP.."Tip: Hold Shift or Ctrl to hide this tooltip.")
	else
		tooltip:AddLine(14, colorCodes.TIP.."Tip: Hold Ctrl to hide this tooltip.")
		tooltip:AddLine(14, colorCodes.TIP.."Tip: Press Ctrl+C to copy this node's text.")
		if node.keywords and tooltip == self.tooltip then
			tooltip:AddLine(14, colorCodes.TIP.."Tip: Hold Alt and hover an underlined keyword to see what it means.")
		end
	end
	-- Per-node author note (Shift+Right-Click to set/edit) emitted into the PoE2 .build export.
	if node.id and build.spec and build.spec.nodeNotes then
		local existing = build.spec.nodeNotes[node.id]
		tooltip:AddSeparator(10)
		tooltip:AddLine(14, colorCodes.TIP.."Shift + Right-Click to add a build note (PoE2 .build export)")
		if existing and existing ~= "" then
			tooltip:AddBuildPlannerNote(14, existing, "^7Note: ")
		end
	end
end

-- Helper function to check if a node is connected to weapon set nodes
function PassiveTreeViewClass:IsConnectedToWeaponSetNodes(node)
	-- First check the path for weapon set nodes
	if node.path and #node.path > 1 then
		-- Check all nodes in the path (except the first element since it's the target node itself)
		for i = 2, #node.path do
			local pathNode = node.path[i]
			if pathNode.alloc and pathNode.allocMode > 0 then
				return true
			end
		end
	end

	-- And finally check for direct connections when path is short or empty
	-- (This handles cases where global nodes are directly adjacent to weapon set nodes)
	if node.linked then
		for _, linkedNode in ipairs(node.linked) do
			if linkedNode.alloc and linkedNode.allocMode and linkedNode.allocMode > 0 then
				return true
			end
		end
	end

	return false
end

-- Helper function to add warnings in the tooltip for global nodes (keystones/jewel sockets)
function PassiveTreeViewClass:AddGlobalNodeWarningsToTooltip(tooltip, node, build)
	local isGlobalNode = node.type == "Keystone" or node.type == "Socket" or node.containJewelSocket

	if not isGlobalNode then
		return -- No warning needed for non-global nodes
	end

	local nodeTypeText = node.type == "Keystone" and "keystones" or "jewel sockets"
	local warningText = ""
	local tipText = ""

	if not node.alloc and node.path then
		-- Unallocated global node - check allocation conditions
		if build.spec.allocMode > 0 then
			warningText = "Cannot allocate " .. nodeTypeText .. " while weapon set " .. build.spec.allocMode .. " is selected"
			tipText = "Tip: Switch to main tree (Alt+scroll) to allocate " .. nodeTypeText
		elseif self:IsConnectedToWeaponSetNodes(node) then
			warningText = "Cannot allocate " .. nodeTypeText .. " - connected to weapon set nodes"
			tipText = "Tip: Deallocate weapon set nodes in the connection path to allow allocation"
		end
	elseif node.alloc and node.allocMode == 0 and build.spec.allocMode > 0 then
		-- Allocated main-tree global node viewed from weapon set
		warningText = "Cannot deallocate global " .. nodeTypeText .. " from weapon set " .. build.spec.allocMode
		tipText = "Tip: Switch to main tree (Alt+scroll) to deallocate " .. nodeTypeText
	end

	if warningText ~= "" then
		tooltip:AddSeparator(14)
		tooltip:AddLine(14, colorCodes.WARNING .. warningText)
		tooltip:AddLine(14, colorCodes.TIP .. tipText)
	end
end

function PassiveTreeViewClass:DrawAllocMode(allocMode, viewPort)
	if allocMode == 0 then
		return
	end
	local rgbColor = hexToRGB(colorCodes["WEAPONSET" .. allocMode]:sub(3))

	SetDrawLayer(nil, 80)
	SetDrawColor(rgbColor[1], rgbColor[2], rgbColor[3], 0.4)
	DrawImage(nil, viewPort.x, viewPort.y + viewPort.height - 20 , viewPort.width, 20)

	SetDrawColor(1, 1, 1, 1)
	DrawString(viewPort.x + 2, viewPort.y + viewPort.height - 20 + 2, "LEFT", 16, "VAR", string.format("^7Allocating Weapon set %d Mode", allocMode))

	SetDrawColor(1, 1, 1, 1)

	SetDrawLayer(nil, 10)
end

-- Checks if a node has unlockConstraint and if that node is allocated
function PassiveTreeViewClass:checkUnlockConstraints(build, node)
	if unseenPathHover and node.unlockConstraint and node.unlockConstraint.nodes[1] == 5571 then
		return true
	end
	if node.unlockConstraint then
			for _, nodeId in ipairs(node.unlockConstraint.nodes) do
				if nodeId and not build.spec.nodes[nodeId]?.alloc then
					return false
				end
			end
	end
	return true
end
