-- Path of Building
--
-- Module: Build Export (Path of Exile 2 BuildPlanner)
-- Serialises one loadout of the current build into a .build JSON file the
-- in-game BuildPlanner can load.
-- See: https://www.pathofexile.com/developer/docs/game

local ipairs = ipairs
local pairs = pairs
local tostring = tostring
local tonumber = tonumber
local t_insert = table.insert
local t_concat = table.concat
local t_sort = table.sort
local s_format = string.format
local m_max = math.max

local dkjson = require "dkjson"

local M = {}

local function safeFilename(name)
	name = (name and name ~= "") and name or "Unnamed"
	name = name:gsub("[\\/:%*%?\"<>|%c]", "-")
	return name
end

local function treeVersionSuffix(treeVersion)
	return treeVersion and " [" .. tostring(treeVersion):gsub("_", ".") .. "]" or ""
end

--- The game's own BuildPlanner folder, ignoring any user override.
function M.StandardDir()
	local home = os.getenv("USERPROFILE") or (GetScriptPath() .. "/../") or ""
	local sep = home:find("\\") and "\\" or "/"
	return home .. sep .. "Documents" .. sep .. "My Games" .. sep
	     .. "Path of Exile 2" .. sep .. "BuildPlanner" .. sep
end

--- The export folder: the "Build planner path" option if set, otherwise the standard folder.
function M.DefaultDir()
	local custom = main and main.buildPlannerPath
	if custom and custom:match("%S") then
		if not custom:match("[/\\]$") then
			custom = custom .. (custom:find("\\") and "\\" or "/")
		end
		return custom
	end
	return M.StandardDir()
end

function M.BuildPath(buildName, treeVersion, path)
	local dir = path and (path:match("^(.*[/\\])") or "") or M.DefaultDir()
	return dir .. safeFilename(buildName) .. treeVersionSuffix(treeVersion) .. ".build"
end

function M.DisplayPath(path)
	local defaultDir = M.DefaultDir()
	local sep = defaultDir:find("\\") and "\\" or "/"
	if path:sub(1, #defaultDir):lower() == defaultDir:lower() then
		local fileName = path:sub(#defaultDir + 1)
		-- Show the last two folders of the export directory, e.g. "...\Path of Exile 2\BuildPlanner\My Build.build"
		local parent, leaf = defaultDir:gsub("[/\\]+$", ""):match("([^/\\]*)[/\\]+([^/\\]+)$")
		local shownDir = parent and (parent ~= "" and parent .. sep or "") .. leaf or defaultDir:gsub("[/\\]+$", "")
		return "..." .. sep .. shownDir .. (fileName ~= "" and sep .. fileName or "")
	end
	return "..." .. sep .. (path:gsub("[/\\]+$", ""):match("([^/\\]+)$") or "")
end

--- Insert a loadout name before the extension: "My Build.build" -> "My Build - Leveling.build"
function M.LoadoutPath(basePath, loadoutName, treeVersion)
	local suffix = " - " .. safeFilename(loadoutName)
	local stem, ext = basePath:match("^(.*)(%.[^%./\\]*)$")
	stem, ext = stem or basePath, ext or ""
	local versionSuffix = treeVersion and treeVersionSuffix(treeVersion) or stem:match("( %[%d+%.%d+%])$") or ""
	return stem:gsub(" %[%d+%.%d+%]$", "") .. suffix .. versionSuffix .. ext
end

local function buildAscendancy(spec)
	if not spec or not spec.tree or not spec.curClassId then return nil end
	local class = spec.tree.classes[spec.curClassId]
	if not class or not class.classes or not spec.curAscendClassId then return nil end
	local asc = class.classes[spec.curAscendClassId]
	if not asc or not asc.internalId or asc.internalId == "" then return nil end
	return asc.internalId
end

local function buildPassives(spec)
	local out = {}
	if not spec or not spec.allocNodes then return out end
	local notes = spec.nodeNotes or {}
	for nodeId, node in pairs(spec.allocNodes) do
		local idStr = type(node) == "table" and node.stringId
		-- Skip cluster-jewel synthetic subgraph nodes; they aren't in the
		-- vanilla PassiveSkills table the loader looks up.
		if idStr and type(nodeId) == "number" and nodeId < 65536 then
			local note = notes[nodeId]
			local override = spec.hashOverrides and spec.hashOverrides[nodeId]
			local obj = { id = idStr, weapon_set = node.allocMode }
			if note and note ~= "" then
				obj.additional_text = note
			elseif override and override.isAttribute and override.dn then
				-- The game id identifies the node, not its selected attribute.
				-- BuildPassive exposes only hover text for this choice.
				obj.additional_text = "Allocate " .. override.dn
			end
			t_insert(out, obj)
		end
	end
	return out
end

-- Build the additional_text for a gem instance. An author-set note (via
-- Shift+Right-Click on the gem) takes precedence; otherwise falls back to a
-- "Level N[, Q% Quality]" hint so the loader has something useful to show.
-- The .build schema has no level field on BuildSkill/BuildSupport, so this is
-- the only channel for either piece of info.
--
-- Support gems get the trivial "Level 1, 0% Quality" hint suppressed - that's
-- the default PoB assigns when a support is first placed and showing it on
-- every uncustomised support is just noise. Custom level/quality and notes
-- still come through.
local function gemAdditionalText(gem, isSupport)
	if not gem then return nil end
	if gem.note and gem.note ~= "" then
		return gem.note
	end
	local level = tonumber(gem.level)
	if not level or level <= 0 then return nil end
	local quality = tonumber(gem.quality) or 0
	if isSupport and level == 1 and quality == 0 then
		return nil
	end
	if quality > 0 then
		return "Level " .. tostring(level) .. ", " .. tostring(quality) .. "% Quality"
	end
	return "Level " .. tostring(level)
end

local function activeSkillGems(group)
	local out = {}
	for _, gemInstance in ipairs(group.gemList) do
		if gemInstance.enabled and (gemInstance.gemData or gemInstance.grantedEffect) then
			local grantedEffectList = gemInstance.gemData and gemInstance.gemData.grantedEffectList or { gemInstance.grantedEffect }
			for index, grantedEffect in ipairs(grantedEffectList) do
				if not grantedEffect.support and not grantedEffect.hideFromSideBar
					and (not grantedEffect.hasGlobalEffect or gemInstance["enableGlobal" .. index]) then
					t_insert(out, gemInstance)
				end
			end
		end
	end
	return out
end
local function buildSkills(skillSet)
	local out = {}
	if not skillSet or not skillSet.socketGroupList then return out end
	for _, group in ipairs(skillSet.socketGroupList) do
		if group.enabled ~= false and group.gemList and #group.gemList > 0 then
			local activeIdx = tonumber(group.mainActiveSkill) or 1
			local activeGem
			if group.displaySkillList then
				local activeSkill = group.displaySkillList[activeIdx]
				activeGem = activeSkill and activeSkill.activeEffect.srcInstance
			else
				-- inactive skill sets don't have a display skill list so we need to make one
				activeGem = activeSkillGems(group)[activeIdx]
			end
			if not activeGem then continue end
			local activeId = activeGem.gemData?.gameId
			if activeId then
				local entry = { id = activeId }
				local activeText = gemAdditionalText(activeGem, false)
				if activeText then entry.additional_text = activeText end
				local supports = {}
				for _, gem in ipairs(group.gemList) do
					if gem ~= activeGem and gem.enabled ~= false and gem.gemData?.grantedEffect.support then
						local supId = gem.gemData?.gameId
						if supId then
							local supText = gemAdditionalText(gem, true)
							if supText then
								t_insert(supports, { id = supId, additional_text = supText })
							else
								-- Bare-string shorthand when there's nothing else to attach.
								t_insert(supports, supId)
							end
						else
							ConPrintf("[PoE2Export] skipping support gem with no id in group '%s'", tostring(group.label or "?"))
						end
					end
				end
				if #supports > 0 then entry.support_skills = supports end
				t_insert(out, entry)
			else
				ConPrintf("[PoE2Export] skipping active gem with no id in group '%s'", tostring(group.label or "?"))
			end
		end
	end
	return out
end

-- additional_text uses PoE2's Custom Text markup (see
-- https://www.pathofexile.com/developer/docs/game#buildplanner):
--   <bold>{ text }    <italic>{ text }    <red>{ text }    <rgb(R,G,B)>{ text }
-- The format uses { } as delimiters, so any stray braces in mod text must be
-- stripped to avoid breaking the parser.
local function stripBraces(s)
	if not s then return "" end
	return (s:gsub("[{}]", ""))
end

-- Header for non-unique gear. Displays the item's name on two lines, coloured by rarity and shown in a larger text.
-- Usually shows as:
-- Item title
-- Item base name
local function itemHeader(item)
	local rarityCode = colorCodes[item.rarity]
	local colorTag = colorCodeToMarkupColour(rarityCode)
	local itemName = item.name:gsub(", ", "\n")
	return string.format("%s{<b>{%s}}\n", colorTag, itemName)
end

-- Builds a styled hint for non-unique gear. Implicit/rune/enchant mods are
-- italicised to set them apart from explicit mods, matching PoE convention.
function M.ItemAdditionalText(item)
	local parts = { itemHeader(item) }
	local function appendPlain(modLines)
		if not modLines then return end
		for _, modLine in ipairs(modLines) do
			local variantCount = modLine.line and modLine.line ~= "" and item:GetModLineVariantCount(modLine) or 0
			if variantCount > 0 then
				local formatted = itemLib.formatModLine(modLine, nil, true)
				if formatted then
					local colorCode = formatted:match("%^x%x%x%x%x%x%x")
					formatted = formatted:gsub("%^x%x%x%x%x%x%x", "")
					local line = string.format("%s{%s}", colorCodeToMarkupColour(colorCode), stripBraces(formatted))
					for _ = 1, variantCount do
						t_insert(parts, line)
					end
				end
			end
		end
	end
	appendPlain(item.enchantModLines)
	appendPlain(item.runeModLines)
	appendPlain(item.implicitModLines)
	appendPlain(item.explicitModLines)
	local text = t_concat(parts, "\n")
	return text
end

local function buildItems(itemsTab, itemSet, useGeneratedItemText)
	local out = {}
	if not itemsTab or not itemSet then return out end
	for pobSlotName, mapping in pairs(data.buildFileInventorySlotMap) do
		local slotEntry = itemSet[pobSlotName]
		local item = slotEntry and slotEntry.selItemId and slotEntry.selItemId ~= 0
			and itemsTab.items[slotEntry.selItemId]
		local note = slotEntry and slotEntry.note ~= "" and slotEntry.note
		if note or item and useGeneratedItemText then
			local entry = {
				inventory_id = mapping.id,
				slot_x = mapping.slot_x,
			}
			-- the unique_name field shows a larger header when you don't have the matching unique
			-- equipped in the slot, but since we show the full item name in the additional
			-- text, it doesn't really do anything useful here
			entry.additional_text = note or M.ItemAdditionalText(item)

			t_insert(out, entry)
		end
	end
	return out
end

--- Resolve a selection into the actual spec/skill set/item set to export.
function M.ResolveSelection(build, selection)
	selection = selection or {}
	local treeTab, skillsTab, itemsTab = build.treeTab, build.skillsTab, build.itemsTab
	local spec = treeTab and (treeTab.specList[selection.specIndex])
	local skillSet = skillsTab and (skillsTab.skillSets[selection.skillSetId])
	local itemSet = itemsTab and (itemsTab.itemSets[selection.itemSetId])
	return spec, skillSet, itemSet
end

function M.GetLoadouts(build)
	local out = {}
	if not (build.treeTab and build.skillsTab and build.itemsTab) then return out end
	build:SyncLoadouts(true)
	for _, displayName in ipairs(build.controls.buildLoadouts.list) do
		if not displayName:find("^%^7%^7") then
			local loadout = build:GetLoadoutByName(displayName)
			local plainName = displayName:gsub(" {.-}$", "")
			t_insert(out, {
				name = plainName,
				fileName = displayName,
				specIndex = loadout?.specId,
				skillSetId = loadout?.skillSetId,
				itemSetId = loadout?.itemSetId,
			})
		end
	end
	return out
end

--- Build the in-memory table that will be JSON-encoded as the .build file.
--- Exposed for testing.
function M.BuildTable(build, metadata, selection)
	metadata = metadata or {}
	local spec, skillSet, itemSet = M.ResolveSelection(build, selection)
	local root = {
		name = (metadata.name and metadata.name ~= "") and metadata.name
			or ((build.buildName and build.buildName ~= "") and build.buildName or "Unnamed"),
	}
	local ascendancy = buildAscendancy(spec)
	if ascendancy then root.ascendancy = ascendancy end
	root.author = metadata.author
	root.description = metadata.description

	root.passives = buildPassives(spec)
	root.skills = buildSkills(skillSet)
	root.inventory_slots = buildItems(build.itemsTab, itemSet, metadata.useGeneratedItemText ~= false)
	return root
end

--- Returns (jsonString, nil) on success, or (nil, errorMessage) on failure.
function M.Export(build, metadata, selection)
	local root = M.BuildTable(build, metadata, selection)
	-- Force array-ness on the three top-level lists even when empty so the
	-- loader sees `[]` instead of `{}`.
	local state = { indent = true, level = 0 }
	local json, err = dkjson.encode(root, state)
	if not json then return nil, "JSON encode failed: " .. tostring(err) end
	return json
end

--- Writes one loadout to disk. Returns (path, nil) on success.
function M.WriteFile(build, path, metadata, selection)
	local json, err = M.Export(build, metadata, selection)
	if not json then return nil, err end
	-- Best-effort: ensure the target directory exists.
	local dir = path:match("^(.*[/\\])")
	if dir then MakeDir(dir) end
	local file = io.open(path, "w")
	if not file then return nil, "Couldn't open the file for writing." end
	file:write(json)
	file:close()
	return path
end

--- Write every loadout to "build - loadout.build"
function M.WriteAllLoadouts(build, basePath, metadata, loadouts)
	local written = {}
	local errors = {}
	loadouts = loadouts or M.GetLoadouts(build)
	if #loadouts == 0 then
		return written, { "This build has no passive trees to export." }
	end
	local pending = {}
	local pathNames = {}
	for _, loadout in ipairs(loadouts) do
		local spec = M.ResolveSelection(build, loadout)
		local path = M.LoadoutPath(basePath, loadout.fileName or loadout.name, spec and spec.treeVersion)
		local pathKey = path:lower()
		if pathNames[pathKey] then
			return written, { s_format("Loadouts '%s' and '%s' export to the same file: %s", pathNames[pathKey], loadout.name, path:match("([^/\\]+)$")) }
		end
		pathNames[pathKey] = loadout.name
		t_insert(pending, { path = path, loadout = loadout })
	end
	for _, entry in ipairs(pending) do
		local path = entry.path
		local loadout = entry.loadout
		local loadoutMeta = {
			name = s_format("%s - %s", metadata and metadata.name or build.buildName, loadout.name),
			author = metadata and metadata.author,
			description = metadata and metadata.description,
			useGeneratedItemText = metadata and metadata.useGeneratedItemText,
		}
		local ok, err = M.WriteFile(build, path, loadoutMeta, loadout)
		if ok then
			t_insert(written, ok)
		else
			t_insert(errors, path:match("([^/\\]+)$") .. ": " .. err)
		end
	end
	return written, errors
end

--- Lists the .build files in a directory as { label, path } entries.
function M.ListBuildFiles(dir)
	local out = {}
	local handle = NewFileSearch(dir .. "*.build")
	while handle do
		local fileName = handle:GetFileName()
		t_insert(out, { label = fileName:gsub("%.build$", ""), path = dir .. fileName })
		if not handle:NextFile() then break end
	end
	t_sort(out, function(a, b) return a.label:lower() < b.label:lower() end)
	return out
end

--- Returns (buildTable, nil) on success, or (nil, errorMessage) on failure.
function M.ReadFile(path)
	local file = io.open(path, "r")
	if not file then return nil, "Couldn't open the file." end
	local text = file:read("*a")
	file:close()
	local buildTable, _, err = dkjson.decode(text)
	if type(buildTable) ~= "table" then
		return nil, "Invalid .build file: " .. tostring(err or "not a JSON object")
	end
	return buildTable
end

local function stripMarkup(text)
	return (text:gsub("\r", ""):gsub("<[^<>{}]*>{", ""):gsub("[{}]", ""))
end

-- Notes recommend an attribute by name, or on some sites (e.g. maxroll) by the attribute's colour.
local attributeColours = { ["200, 103, 110"] = "Strength", ["134, 189, 163"] = "Dexterity", ["162, 207, 251"] = "Intelligence" }
local function recommendedAttribute(text)
	local textLower = text:lower()
	local rgb = text:match("<rgb%(([%d, ]+)%)>")
	return rgb and attributeColours[rgb] or textLower:match("strength") and "Strength" or textLower:match("dexterity") and "Dexterity" or textLower:match("intelligence") and "Intelligence"
end

-- Normalises a list of ids or { id = ... } entries. If any entries have level intervals, only the
-- ones still present at the highest level are kept. This is technically not correct, but nobody
-- seems to be using the level interval feature of GGG's format, so it's probably fine.
local function finalEntries(list)
	local entries, levels = {}, {}
	local maxLevel = 0
	for _, entry in ipairs(type(list) == "table" and list or {}) do
		if type(entry) == "string" then
			entry = { id = entry }
		end
		if type(entry) == "table" then
			local interval = entry.level_interval
			local level = type(interval) == "table" and tonumber(interval[2]) or math.huge
			if level < math.huge then
				maxLevel = m_max(maxLevel, level)
			end
			t_insert(entries, entry)
			t_insert(levels, level)
		end
	end
	local out = {}
	for i, entry in ipairs(entries) do
		if levels[i] >= maxLevel then
			t_insert(out, entry)
		end
	end
	return out
end

local function inferClassId(spec, nodeIds)
	local firstFound
	for _, id in ipairs(nodeIds) do
		for _, other in ipairs(spec.nodes[id].linked) do
			for _, className in ipairs(other.type == "ClassStart" and other.classesStart or {}) do
				local classId = spec.tree.classNameMap[className]
				if classId == spec.curClassId then
					return classId
				end
				firstFound = firstFound or classId
			end
		end
	end
	return firstFound or spec.curClassId
end

--- Allocates the passives of a .build table on the given spec. If any passives have level intervals,
--- only the ones still allocated at the highest level are used.
--- Returns the list of unknown passive ids and the number of passives that couldn't be connected.
function M.ImportTree(spec, buildTable)
	local tree = spec.tree
	if not tree.nodeIdByStringId then
		tree.nodeIdByStringId = {}
		for id, node in pairs(tree.nodes) do
			if node.stringId then
				tree.nodeIdByStringId[node.stringId] = id
			end
		end
	end

	local hashList, weaponSets, notes, unknown = {}, {}, {}, {}
	for _, passive in ipairs(finalEntries(buildTable.passives)) do
		local id = tree.nodeIdByStringId[passive.id]
		if not id then
			t_insert(unknown, tostring(passive.id))
		else
			t_insert(hashList, id)
			weaponSets[id] = tonumber(passive.weapon_set) or 0
			notes[id] = type(passive.additional_text) == "string" and passive.additional_text or nil
		end
	end

	local ascendancy = type(buildTable.ascendancy) == "string" and tree.internalAscendNameMap[buildTable.ascendancy] or nil
	local classId = ascendancy and ascendancy.classId or inferClassId(spec, hashList)
	spec:ImportFromNodeList(nil, classId, ascendancy and ascendancy.ascendClassId or 0, 0, hashList, weaponSets, {}, {})

	for id, note in pairs(notes) do
		local attribute = recommendedAttribute(note)
		local attributeIndex = attribute and spec:GetAttributeIndexForNodeId(id, attribute) or 0
		if attributeIndex > 0 then
			spec:SwitchAttributeNode(id, attributeIndex)
		end
		-- Avoid putting our own allocation hint in the note
		if note ~= "Allocate " .. tostring(attribute) then
			spec.nodeNotes[id] = stripMarkup(note)
		end
	end
	local disconnected = 0
	for id in pairs(weaponSets) do
		if not spec.allocNodes[id] then
			disconnected = disconnected + 1
		elseif spec.nodes[id].isAttribute and not spec.hashOverrides[id] then
			spec:SwitchAttributeNode(id, spec.attributeIndex or 1)
		end
		if spec.hashOverrides[id] then
			spec:ReplaceNode(spec.nodes[id], spec.hashOverrides[id])
		end
	end
	return unknown, disconnected, ascendancy ~= nil
end

local function importGem(skillsTab, entry)
	local variants = data.gemsByGameId[entry.id]
	local gemData = variants and variants[next(variants)]
	if not gemData then return end
	return {
		gemId = gemData.id,
		nameSpec = gemData.name,
		skillId = gemData.grantedEffectId,
		level = skillsTab:ProcessGemLevel(gemData),
		quality = skillsTab.defaultGemQuality or 0,
		corrupted = skillsTab.defaultCorruptionState == true,
		corruptLevel = skillsTab.defaultCorruptionLevel,
		count = 1,
		enabled = true,
		enableGlobal1 = true,
		enableGlobal2 = true,
	}
end

--- Adds the skills of a .build table to the given skill set as socket groups. Supports are
--- added to the group of the skill they're listed under. Returns the list of unknown gem ids.
function M.ImportSkills(skillsTab, skillSet, buildTable)
	local unknown = {}
	for _, skill in ipairs(finalEntries(buildTable.skills)) do
		local active = importGem(skillsTab, skill)
		if active then
			local group = { label = "", enabled = true, mainActiveSkill = 1, gemList = { active } }
			for _, support in ipairs(finalEntries(skill.support_skills)) do
				local gem = importGem(skillsTab, support)
				if gem then
					t_insert(group.gemList, gem)
				else
					t_insert(unknown, tostring(support.id))
				end
			end
			skillsTab:ProcessSocketGroup(group)
			t_insert(skillSet.socketGroupList, group)
		else
			t_insert(unknown, tostring(skill.id))
		end
	end
	return unknown
end
return M
