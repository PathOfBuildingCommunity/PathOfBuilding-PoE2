-- Writes the timeless jewel LUTs, whose format is described in Modules/DataLegionLookUpTableHelper.lua.
-- The notables in radius of each socket come from the exported tree, so this has to run after passivetree.lua. "Run All"
-- runs the scripts in reverse alphabetical order, which takes care of that.
local s_char = string.char
local t_insert = table.insert

LoadModule("../GameVersions.lua")
local timelessJewel = LoadModule("../Modules/TimelessJewel.lua")
local tree = LoadModule("../TreeData/" .. latestTreeVersion .. "/tree.lua")

-- Versions and seed ranges as in Modules/Data.lua
local jewels = {
	{ name = "HeroicTragedy", version = 6, seedMin = 100, seedMax = 8000 },
	{ name = "UndyingHate", version = 7, seedMin = 79, seedMax = 30977 },
}
-- Both jewels have a Very Large radius
local distanceMultiplier = dat("GameConstants"):GetRow("Id", "PassiveTreeJewelDistanceMultiplier")
local jewelRadius = 1500 * distanceMultiplier.Value / distanceMultiplier.Divisor

local function u16(value)
	return s_char(value % 256, math.floor(value / 256))
end

-- Same positions as PassiveTree:ProcessNode
local function nodePosition(node)
	local group = tree.groups[node.group]
	local angle = tree.constants.orbitAnglesByOrbit[node.orbit + 1][node.orbitIndex + 1]
	local orbitRadius = tree.constants.orbitRadii[node.orbit + 1]
	return group.x + math.sin(angle) * orbitRadius, group.y - math.cos(angle) * orbitRadius
end

-- Jewel sockets in PassiveJewelSlots order, with the sorted ids of the notables in their radius
local function getSockets()
	local notables = { }
	for _, node in pairs(tree.nodes) do
		if node.isNotable and node.group and not node.ascendancyName and not node.isKeystone and not node.isJewelSocket and not node.isOnlyImage then
			local x, y = nodePosition(node)
			t_insert(notables, { id = node.skill, x = x, y = y })
		end
	end
	table.sort(notables, function(a, b) return a.id < b.id end)
	local sockets = { }
	for index, socketId in ipairs(tree.jewelSlots) do
		local node = tree.nodes[socketId]
		if node and node.isJewelSocket and node.group and node.name ~= "Charm Socket" and not node.noRadius then
			local x, y = nodePosition(node)
			local socket = { id = socketId, slotIndex = index - 1, notables = { } }
			for _, notable in ipairs(notables) do
				if (notable.x - x) ^ 2 + (notable.y - y) ^ 2 <= jewelRadius ^ 2 then
					t_insert(socket.notables, notable.id)
				end
			end
			if socket.notables[1] then
				t_insert(sockets, socket)
			end
		end
	end
	return sockets
end

-- Weighted notables that a jewel conquers with, in table order
local function getPool(version)
	local pool = { }
	for legionPassive in dat("AlternatePassiveSkills"):Rows() do
		local versionKey = legionPassive.AlternateTreeVersionsKey
		local rowVersion = type(versionKey) == "number" and versionKey or versionKey._rowIndex - 1
		if rowVersion == version and isValueInTable(legionPassive.PassiveType, 3) and legionPassive.SpawnWeight > 0 then
			t_insert(pool, { id = legionPassive.Id, weight = legionPassive.SpawnWeight, index = #pool + 1 })
		end
	end
	return pool
end

-- Large files are split into parts just in case the updater would not be able to handle them
local maxFileSize = 5 * 1024 * 1024
local function writeSplitFile(path, contents)
	-- Remove the previous export, which can have a different number of parts
	os.remove(path)
	local part = 0
	while os.remove(path .. ".part" .. part) do
		part = part + 1
	end
	for offset = 0, #contents - 1, maxFileSize do
		local partPath = path
		if #contents > maxFileSize then
			partPath = path .. ".part" .. offset / maxFileSize
		end
		local file = assert(io.open(partPath, "wb"))
		file:write(contents:sub(offset + 1, offset + maxFileSize))
		file:close()
	end
end
local function writeLUT(jewel, sockets)
	local pool = getPool(jewel.version)
	local seedCount = jewel.seedMax - jewel.seedMin + 1
	local out = { "TJL2", s_char(jewel.version), u16(jewel.seedMin), u16(jewel.seedMax), s_char(#pool) }
	for _, legionNotable in ipairs(pool) do
		t_insert(out, s_char(#legionNotable.id) .. legionNotable.id)
	end
	t_insert(out, s_char(#sockets))
	for _, socket in ipairs(sockets) do
		t_insert(out, u16(socket.id) .. s_char(#socket.notables))
		for _, notableId in ipairs(socket.notables) do
			t_insert(out, u16(notableId))
		end
	end
	local breakValues = { }
	local picks = { }
	for _, socket in ipairs(sockets) do
		for i = 1, seedCount do
			breakValues[i] = timelessJewel.BreakValue(jewel.seedMin + i - 1, jewel.version, socket.slotIndex)
		end
		for _, notableId in ipairs(socket.notables) do
			for i = 1, seedCount do
				picks[i] = s_char(timelessJewel.ConquerNotable(notableId, breakValues[i], pool).index)
			end
			t_insert(out, table.concat(picks))
		end
	end
	writeSplitFile("../Data/TimelessJewelData/" .. jewel.name .. ".zip", assert(Deflate(table.concat(out))))
	printf("%s: %d sockets, %d seeds, %d legion notables", jewel.name, #sockets, seedCount, #pool)
end

local sockets = getSockets()
for _, jewel in ipairs(jewels) do
	writeLUT(jewel, sockets)
end

print("Timeless jewel LUTs exported.")
