-- Path of Building
--
-- Module: AgentBridge (main instance)
-- Opt-in local control channel for agents.
--
-- Request flow:
--   HTTP request -> AgentBridgeServer (subscript thread)
--                -> AgentBridgeDispatch (blocking proxy)
--                -> this module, executed on the main thread
--
-- There is no single "OpenBuild" entry point in PoB: a build is opened by
-- queuing a mode switch with main:SetMode("BUILD", fileName, buildName),
-- which is processed on the next frame. open_build/open_xml do exactly that,
-- so those calls are asynchronous by design -- poll "status" to confirm.
--
-- The HTTP server runs in a subscript thread (see Modules/AgentBridgeServer.lua)
-- so it never blocks the UI.
--
-- Enable with POB_AGENT_BRIDGE=1 (optional POB_AGENT_BRIDGE_PORT, default 49090).
-- Run the "help" action for the command list.
--

local dkjson = require("dkjson")

local agentBridge = { }

local DEFAULT_PORT = 49090

local VALID_VIEWS = {
	IMPORT = true, NOTES = true, CONFIG = true, TREE = true, SKILLS = true,
	ITEMS = true, CALCS = true, PARTY = true, COMPARE = true,
}

-- Machine-readable command reference, served by the "help" action.
-- Keeping it next to the handlers is deliberate: agents should discover the
-- command surface here instead of guessing internal PoB method names.
local COMMANDS = {
	{ action = "help", params = {}, description = "List the bridge commands." },
	{ action = "status", params = {}, description = "GUI mode, view, build, class, level, spec and main skill summary." },
	{ action = "builds", params = {}, description = "List build XML files under the build directory." },
	{ action = "open_build", params = { "file", "name?" }, description = "Queue loading a build by absolute file path. Asynchronous: the build loads on the next GUI frame." },
	{ action = "open_xml", params = { "xml", "name?" }, description = "Queue loading a build from raw PoB2 XML text." },
	{ action = "open_list", params = {}, description = "Queue a switch to the build list screen." },
	{ action = "set_view", params = { "view" }, description = "Switch the visible tab (BUILD mode only): TREE, SKILLS, ITEMS, CALCS, CONFIG, NOTES, IMPORT, PARTY, COMPARE." },
	{ action = "save", params = {}, description = "Save the active build to its XML file." },
	{ action = "auto_save", params = { "enabled" }, description = "Automatically save after every mutating command, keeping the build XML in sync with the GUI." },
	{ action = "tree_alloc", params = { "nodes" }, description = "Allocate passive nodes by ID; paths are allocated too. Per-node results plus changedNodes (every node actually affected, auto-pathed included) are returned." },
	{ action = "tree_dealloc", params = { "nodes" }, description = "Deallocate passive nodes by ID; dependent nodes are removed too and listed in changedNodes." },
	{ action = "tree_reset", params = {}, description = "Clear all allocated passives on the active spec (class starts stay)." },
	{ action = "tree_list", params = {}, description = "List allocated passive node IDs on the active spec (class start included), sorted." },
	{ action = "tree_search", params = { "query" }, description = "Set the passive tree search string." },
	{ action = "spec_set", params = { "index" }, description = "Switch the active passive spec (1-based)." },
	{ action = "skill_set_main", params = { "index" }, description = "Select the main skill group (1-based)." },
	{ action = "config_set", params = { "key", "value" }, description = "Set a Configuration tab option." },
	{ action = "config_unset", params = { "key" }, description = "Reset a Configuration tab option to its default." },
	{ action = "item_equip", params = { "text" }, description = "Add an item from copied in-game text and auto-equip it." },
	{ action = "invoke", params = { "path" }, description = "Click a GUI control by dotted Lua path (calls its Click method)." },
	{ action = "call", params = { "path", "args?" }, description = "Call a Lua method by dotted path, e.g. modes.BUILD.spec.Undo." },
	{ action = "get", params = { "path" }, description = "Read a scalar value or table size by dotted path." },
	{ action = "popup_close", params = {}, description = "Close the currently open popup." },
	{ action = "import_list", params = {}, description = "Fetch the account's character list using the GUI's live OAuth token." },
	{ action = "import_state", params = {}, description = "Import tab mode/status (wait for mode SELECTCHAR before importing)." },
	{ action = "import_character", params = { "name" }, description = "Import a character's passives, jewels, items and skills from the account, then save the build." },
}

local function ok(data)
	return { ok = true, data = data or {} }
end

local function fail(message)
	return { ok = false, error = tostring(message) }
end

local function asNodeList(value)
	local list = { }
	if type(value) == "table" then
		for _, node in ipairs(value) do
			table.insert(list, tonumber(node) or node)
		end
	elseif value ~= nil then
		table.insert(list, tonumber(value) or value)
	end
	return list
end

function agentBridge:Init(main)
	self.main = main
	local port = tonumber(os.getenv("POB_AGENT_BRIDGE_PORT")) or DEFAULT_PORT

	AgentBridgeDispatch = function(requestJson)
		return self:Dispatch(requestJson)
	end

	local file = io.open("Modules/AgentBridgeServer.lua", "r")
	if not file then
		ConPrintf("^1AgentBridge: could not open Modules/AgentBridgeServer.lua")
		return
	end
	local scriptText = file:read("*a")
	file:close()

	local id = LaunchSubScript(scriptText, "AgentBridgeDispatch", "ConPrintf", port)
	if not id then
		ConPrintf("^1AgentBridge: failed to start server subscript")
		return
	end
	launch.subScripts[id] = { type = "CUSTOM" }
	self.subScriptId = id
	ConPrintf("AgentBridge: control channel requested on http://127.0.0.1:%d", port)
end

function agentBridge:GetBuildMode()
	return self.main.modes and self.main.modes.BUILD
end

-- Persist GUI changes so the CLI (pob2) and other tools always read the
-- current state from the build XML. Only touches real files: an unsaved build
-- stays in memory so no Save As popup is ever opened behind the user's back.
function agentBridge:MaybeSave(build)
	if not self.autoSave or not build or not build.dbFileName then
		return false
	end
	build:SaveDBFile()
	return true
end

function agentBridge:GetStatus()
	local main = self.main
	local status = {
		mode = main.mode or "UNKNOWN",
	}
	local buildMode = self:GetBuildMode()
	if buildMode then
		status.view = buildMode.viewMode
		status.buildName = buildMode.buildName
		status.buildFile = buildMode.dbFileName
		status.characterLevel = buildMode.characterLevel
		if buildMode.spec then
			status.class = buildMode.spec.curClassName
			status.ascendancy = buildMode.spec.curAscendClassName
			status.allocatedNodes = buildMode.spec:CountAllocNodes()
		end
		if buildMode.treeTab then
			status.specIndex = buildMode.treeTab.activeSpec
			status.specCount = #buildMode.treeTab.specList
		end
		status.mainSocketGroup = buildMode.mainSocketGroup
		-- True when the GUI has unsaved changes: the build XML on disk (what
		-- the pob2 CLI reads) then lags behind the GUI. Agents must save
		-- (or enable auto_save) before trusting CLI-side verification.
		status.modified = buildMode.modFlag == true
	end
	status.autoSave = self.autoSave == true
	return status
end

function agentBridge:ListBuilds()
	local builds = { }
	local buildPath = self.main.buildPath
	if not buildPath then
		return builds
	end
	if not buildPath:match("/$") then
		buildPath = buildPath .. "/"
	end
	local function listDir(dir, prefix)
		local files = NewFileSearch(dir .. "*")
		while files do
			local fileName = files:GetFileName()
			table.insert(builds, {
				file = dir .. fileName,
				name = (prefix .. fileName):gsub("%.xml$", ""),
				modified = files:GetFileModifiedTime(),
			})
			if not files:NextFile() then
				break
			end
		end
		local folders = NewFileSearch(dir .. "*", true)
		while folders do
			local folderName = folders:GetFileName()
			listDir(dir .. folderName .. "/", prefix .. folderName .. "/")
			if not folders:NextFile() then
				break
			end
		end
	end
	listDir(buildPath, "")
	return builds
end

-- Resolve a dotted path against the main object, e.g. "modes.BUILD.treeTab".
function agentBridge:ResolvePath(path)
	local current = self.main
	for part in tostring(path):gmatch("[^%.]+") do
		if current == nil then
			return nil
		end
		local index = tonumber(part)
		if index and type(current) == "table" then
			current = current[index]
		else
			current = current[part]
		end
	end
	return current
end

function agentBridge:TreeAlloc(nodeIds, dealloc)
	local build = self:GetBuildMode()
	local spec = build and build.spec
	if not spec then
		return fail("no build loaded")
	end
	-- Snapshot allocations so auto-pathed (alloc) and dependent-removed
	-- (dealloc) nodes show up in the result, not just requested nodes.
	local before = { }
	for key, node in pairs(spec.allocNodes or { }) do
		before[node.id or key] = true
	end
	local results = { }
	for _, id in ipairs(nodeIds) do
		local node = spec.nodes[id]
		if not node then
			table.insert(results, { node = id, ok = false, error = "unknown node" })
		elseif dealloc then
			if node.alloc then
				spec:DeallocNode(node)
				table.insert(results, { node = id, ok = true, allocated = false })
			else
				table.insert(results, { node = id, ok = true, allocated = false, note = "already unallocated" })
			end
		elseif node.alloc then
			table.insert(results, { node = id, ok = true, allocated = true, note = "already allocated" })
		elseif not node.path then
			table.insert(results, { node = id, ok = false, error = "no path to node" })
		else
			if node.isAttribute then
				spec:SwitchAttributeNode(node.id, spec.attributeIndex or 1)
			elseif node.isMultipleChoiceVariant and not spec.hashOverrides[node.id] and node.options and node.options[1] then
				spec:SwitchVariantNode(node.id, node.options[1].effectId)
			end
			spec:AllocNode(node, nil)
			table.insert(results, { node = id, ok = node.alloc == true, allocated = node.alloc == true })
		end
	end
	local changed = { }
	local after = { }
	for key, node in pairs(spec.allocNodes or { }) do
		local nid = node.id or key
		after[nid] = true
		if not before[nid] then
			table.insert(changed, { node = nid, allocated = true })
		end
	end
	for nid in pairs(before) do
		if not after[nid] then
			table.insert(changed, { node = nid, allocated = false })
		end
	end
	table.sort(changed, function(a, b) return a.node < b.node end)
	spec:AddUndoState()
	build.buildFlag = true
	build.modFlag = true
	local saved = self:MaybeSave(build)
	return ok({ nodes = results, changedNodes = changed, allocatedCount = spec:CountAllocNodes(), saved = saved })
end

function agentBridge:Handle(command)
	local main = self.main
	local build = self:GetBuildMode()
	local action = command.action
	if action == "help" then
		return ok({ commands = COMMANDS })
	elseif action == "status" then
		return ok(self:GetStatus())
	elseif action == "builds" then
		return ok({ builds = self:ListBuilds() })
	elseif action == "open_build" then
		local file = command.file
		if not file or file == "" then
			return fail("missing 'file'")
		end
		local name = command.name or file:match("([^/\\]+)%.xml$") or "Unnamed build"
		main:SetMode("BUILD", file, name)
		return ok({ queued = true, file = file, name = name })
	elseif action == "open_xml" then
		if type(command.xml) ~= "string" or command.xml == "" then
			return fail("missing 'xml'")
		end
		main:SetMode("BUILD", false, command.name or "Imported build", command.xml)
		return ok({ queued = true, name = command.name or "Imported build" })
	elseif action == "open_list" then
		main:SetMode("LIST")
		return ok({ queued = true })
	elseif action == "set_view" then
		local view = tostring(command.view or ""):upper()
		if not VALID_VIEWS[view] then
			return fail("invalid view")
		end
		if main.mode ~= "BUILD" or not build then
			return fail("not in BUILD mode")
		end
		build.viewMode = view
		return ok({ view = view })
	elseif action == "save" then
		if main.mode ~= "BUILD" or not build then
			return fail("not in BUILD mode")
		end
		if not build.dbFileName then
			return fail("build has no file yet; save it in the GUI first")
		end
		build:SaveDBFile()
		return ok({ saved = true, file = build.dbFileName })
	elseif action == "auto_save" then
		self.autoSave = command.enabled == true
		return ok({ autoSave = self.autoSave })
	elseif action == "tree_alloc" then
		return self:TreeAlloc(asNodeList(command.nodes or command.node), false)
	elseif action == "tree_dealloc" then
		return self:TreeAlloc(asNodeList(command.nodes or command.node), true)
	elseif action == "tree_reset" then
		if not build or not build.spec then
			return fail("no build loaded")
		end
		build.spec:ResetNodes()
		build.spec:BuildAllDependsAndPaths()
		build.spec:AddUndoState()
		build.buildFlag = true
		build.modFlag = true
		local saved = self:MaybeSave(build)
		return ok({ allocatedCount = build.spec:CountAllocNodes(), saved = saved })
	elseif action == "tree_list" then
		if not build or not build.spec then
			return fail("no build loaded")
		end
		local ids = { }
		for key, node in pairs(build.spec.allocNodes or { }) do
			table.insert(ids, node.id or key)
		end
		table.sort(ids)
		return ok({ nodes = ids, allocatedCount = build.spec:CountAllocNodes() })
	elseif action == "tree_search" then
		if not build or not build.treeTab then
			return fail("no build loaded")
		end
		local query = tostring(command.query or "")
		build.treeTab.viewer.searchStr = query
		build.treeTab.viewer.searchStrCached = ""
		return ok({ query = query })
	elseif action == "spec_set" then
		if not build or not build.treeTab then
			return fail("no build loaded")
		end
		local index = tonumber(command.index)
		if not index or not build.treeTab.specList[index] then
			return fail("invalid spec index")
		end
		build.treeTab:SetActiveSpec(index)
		return ok({ specIndex = index })
	elseif action == "skill_set_main" then
		if not build then
			return fail("no build loaded")
		end
		local index = tonumber(command.index)
		if not index or not build.skillsTab.socketGroupList[index] then
			return fail("invalid skill group index")
		end
		build.mainSocketGroup = index
		if build.controls.mainSocketGroup then
			build.controls.mainSocketGroup:SetSel(index)
		end
		build.buildFlag = true
		return ok({ mainSocketGroup = index })
	elseif action == "config_set" then
		if not build then
			return fail("no build loaded")
		end
		local key = tostring(command.key or "")
		if key == "" then
			return fail("missing 'key'")
		end
		build.configTab.input[key] = command.value
		build.configTab:BuildModList()
		build.buildFlag = true
		local saved = self:MaybeSave(build)
		return ok({ key = key, value = command.value, saved = saved })
	elseif action == "config_unset" then
		if not build then
			return fail("no build loaded")
		end
		local key = tostring(command.key or "")
		build.configTab.input[key] = nil
		build.configTab:BuildModList()
		build.buildFlag = true
		local saved = self:MaybeSave(build)
		return ok({ key = key, saved = saved })
	elseif action == "item_equip" then
		if not build then
			return fail("no build loaded")
		end
		local item = new("Item"):Item(command.text)
		if not item.base then
			return fail("could not parse item text")
		end
		build.itemsTab:AddItem(item)
		build.itemsTab:PopulateSlots()
		build.itemsTab:AddUndoState()
		build.buildFlag = true
		build.modFlag = true
		local slotName
		for _, slot in ipairs(build.itemsTab.orderedSlots) do
			if slot.selItemId == item.id then
				slotName = slot.slotName
				break
			end
		end
		local saved = self:MaybeSave(build)
		return ok({ itemId = item.id, name = item.name, slot = slotName, saved = saved })
	elseif action == "invoke" then
		local target = self:ResolvePath(command.path)
		if not target then
			return fail("path not found")
		end
		if type(target) == "table" and target.Click then
			local clicked, err = pcall(target.Click, target)
			if not clicked then
				return fail(err)
			end
			return ok({ clicked = command.path })
		end
		return fail("target has no Click method")
	elseif action == "call" then
		local path = tostring(command.path or "")
		local parentPath, method = path:match("^(.*)%.([^%.]+)$")
		local parent = parentPath and parentPath ~= "" and self:ResolvePath(parentPath) or self.main
		if not parent then
			return fail("path not found")
		end
		local fn = parent[method]
		if type(fn) ~= "function" then
			return fail("'" .. tostring(method) .. "' is not a function")
		end
		local args = type(command.args) == "table" and command.args or { }
		local called, result = pcall(fn, parent, unpack(args))
		if not called then
			return fail(result)
		end
		return ok({ result = type(result) == "table" and "<table>" or tostring(result) })
	elseif action == "get" then
		local value = self:ResolvePath(command.path)
		if value == nil then
			return fail("path not found")
		end
		local result = { path = command.path, type = type(value) }
		if type(value) == "string" or type(value) == "number" or type(value) == "boolean" then
			result.value = value
		elseif type(value) == "table" then
			local count = 0
			for _ in pairs(value) do
				count = count + 1
			end
			result.entries = count
		end
		return ok(result)
	elseif action == "import_list" then
		if not build then
			return fail("no build loaded")
		end
		build.importTab:DownloadCharacterList()
		return ok({ started = true })
	elseif action == "import_state" then
		if not build then
			return fail("no build loaded")
		end
		local status = build.importTab.charImportStatus
		return ok({
			mode = build.importTab.charImportMode,
			status = type(status) == "function" and status() or status,
		})
	elseif action == "import_character" then
		if not build then
			return fail("no build loaded")
		end
		local importTab = build.importTab
		if importTab.charImportMode ~= "SELECTCHAR" then
			return fail("character list not ready (mode=" .. tostring(importTab.charImportMode) .. "); run import_list and wait for SELECTCHAR")
		end
		local name = tostring(command.name or "")
		local charSelect = importTab.controls.charSelect
		local index
		for i, entry in ipairs(charSelect.list or {}) do
			local char = entry.char
			if char and char.name and char.name:lower() == name:lower() then
				index = i
				break
			end
		end
		if not index then
			return fail("character '" .. name .. "' not in the list")
		end
		charSelect:SetSel(index)
		importTab:DownloadCharacter(function(charData)
			importTab:ImportPassiveTreeAndJewels(charData)
			importTab:ImportItemsAndSkills(charData)
			importTab:GuessMainSocketGroup()
			build.buildFlag = true
			build.modFlag = true
			-- A sync from the account is pointless unless it is persisted.
			if build.dbFileName then
				build:SaveDBFile()
			end
			ConPrintf("AgentBridge: imported character '%s' from the account", tostring(charData.name))
		end)
		return ok({ started = true, name = name })
	elseif action == "popup_close" then
		main:ClosePopup()
		return ok({ closed = true })
	end
	return fail("unknown action '" .. tostring(action) .. "'")
end

function agentBridge:Dispatch(requestJson)
	local request, _, decodeErr = dkjson.decode(requestJson)
	if not request then
		return dkjson.encode(fail("invalid request JSON: " .. tostring(decodeErr)))
	end
	local response = self:Handle(request)
	return dkjson.encode(response)
end

return agentBridge
