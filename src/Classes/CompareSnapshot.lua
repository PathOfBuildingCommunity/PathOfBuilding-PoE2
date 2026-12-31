-- Capture the sections CompareEntry loads, including unsaved set changes.
local snapshot = { }

-- Temporary trees and skill groups update several shared resources while
-- loading. Always restore them, including when an intermediate build fails.
function snapshot.run(fn, cache)
	local savedCache, assignments = GlobalCache.cachedData, GlobalGemAssignments
	local radius, maxRadius = data.jewelRadius, data.maxJewelRadius
	GlobalCache.cachedData = cache or { MAIN = { }, CALCS = { }, CALCULATOR = { } }
	GlobalGemAssignments = { }
	local ok, a, b = pcall(fn)
	GlobalCache.cachedData, GlobalGemAssignments = savedCache, assignments
	data.jewelRadius, data.maxJewelRadius = radius, maxRadius
	main.modes.BUILD.spec:SetWindowTitleWithBuildClass()
	return ok, a, b
end

-- ItemsTab:Save normally reparses each item in place. A snapshot only needs
-- its text, and BuildRaw updates display scalars on rune lines.
local function writeRaw(item)
	item.raw = item:BuildRaw()
end

local function itemSaver(tab)
	local items = { }
	for id, item in pairs(tab.items) do
		local copy = setmetatable({ BuildAndParseRaw = writeRaw, runeModLines = { } }, { __index = item })
		for i, line in ipairs(item.runeModLines) do
			copy.runeModLines[i] = copyTable(line, true)
		end
		items[id] = copy
	end
	return setmetatable({ items = items }, { __index = tab })
end

function snapshot.sections(build)
	local info = { elem = "Build", attrib = {
		targetVersion = build.targetVersion, level = tostring(build.characterLevel),
		characterLevelAutoMode = tostring(build.characterLevelAutoMode),
		mainSocketGroup = tostring(build.mainSocketGroup),
		bandit = build.bandit, pantheonMajorGod = build.pantheonMajorGod, pantheonMinorGod = build.pantheonMinorGod,
	} }
	for _, id in ipairs(build.spectreList) do
		table.insert(info, { elem = "Spectre", attrib = { id = id } })
	end
	for _, id in ipairs(build.beastList) do
		table.insert(info, { elem = "BeastCompanion", attrib = { id = id } })
	end
	local sections = { Build = info }
	-- Preserve explicit overrides, including zero, even if they currently
	-- equal a placeholder that could change when swapping other sections.
	local config = setmetatable({ GetDefaultState = function() return nil end }, { __index = build.configTab })
	for name, saver in pairs({ Items = itemSaver(build.itemsTab), Config = config,
		Tree = build.treeTab, Skills = build.skillsTab, Calcs = build.calcsTab }) do
		local node = { elem = name }
		saver:Save(node)
		sections[name] = node
	end
	return sections
end

function snapshot.compose(sections)
	return common.xml.ComposeXML({ elem = "PathOfBuilding2", sections.Build, sections.Calcs,
		sections.Config, sections.Items, sections.Skills, sections.Tree })
end

function snapshot.xml(build)
	return snapshot.compose(snapshot.sections(build))
end

return snapshot
