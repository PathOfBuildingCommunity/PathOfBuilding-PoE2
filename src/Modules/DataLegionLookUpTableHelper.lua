-- Path of Building
--
-- Module: Data Legion Look Up Table Helper Contains functions for managing the LUTs for the data
-- module
--
-- A timeless jewel LUT holds, for each socket of the tree and each notable in its radius, the legion
-- notable that every seed of the jewel conquers it with. Exported with Export/Scripts/legionLookUpTables.lua
-- The file is zlib compressed. Its layout (little endian) is:
--   "TJL2" | version u8 | seedMin u16 | seedMax u16
--   poolSize u8, then per pool entry: idLength u8, legion node id as a string
--   socketCount u8, then per socket: socketId u16, notableCount u8, notableCount x nodeId u16 (the notables in its radius)
--   data: per socket and notable in header order, one byte per seed: the 1-based pool index of the legion notable
--
local s_byte = string.byte

local luts = {}

-- Load legion jewel data
local function loadJewelFile(jewelTypeName)
	local path = "Data/TimelessJewelData/" .. jewelTypeName .. ".zip"
	local file = io.open(path, "rb")
	local jewelData
	if file then
		jewelData = Inflate(file:read("*a"))
		file:close()
	end
	if not jewelData or jewelData == "" then
		ConPrintf("Failed to load timeless jewel data: " .. path)
		return
	end
	return jewelData
end

local function readU16(raw, pos)
	local low, high = s_byte(raw, pos, pos + 1)
	return low + high * 256
end

-- lazy load a specific timeless jewel type
local function loadTimelessJewel(jewelType)
	local lut = { offsets = {}, seedMin = 0, seedMax = -1 }
	luts[jewelType] = lut
	local raw = loadJewelFile(data.timelessJewelTypes[jewelType]:gsub("%s+", ""))
	if not raw or raw:sub(1, 4) ~= "TJL2" or s_byte(raw, 5) ~= jewelType then
		ConPrintf("Invalid timeless jewel data for " .. data.timelessJewelTypes[jewelType])
		return lut
	end
	lut.raw = raw
	lut.seedMin = readU16(raw, 6)
	lut.seedMax = readU16(raw, 8)
	local pos = 11
	lut.pool = {}
	for index = 1, s_byte(raw, 10) do
		local length = s_byte(raw, pos)
		lut.pool[index] = raw:sub(pos + 1, pos + length)
		pos = pos + 1 + length
	end
	local sockets = {}
	for socketIndex = 1, s_byte(raw, pos) do
		local socket = { id = readU16(raw, pos + 1) }
		local notableCount = s_byte(raw, pos + 3)
		pos = pos + 3
		for notableIndex = 1, notableCount do
			socket[notableIndex] = readU16(raw, pos + 1)
			pos = pos + 2
		end
		sockets[socketIndex] = socket
	end
	pos = pos + 1
	-- The seed data follows the header in the same order
	local seedCount = lut.seedMax - lut.seedMin + 1
	for _, socket in ipairs(sockets) do
		local socketOffsets = {}
		lut.offsets[socket.id] = socketOffsets
		for _, nodeID in ipairs(socket) do
			socketOffsets[nodeID] = pos
			pos = pos + seedCount
		end
	end
	assert(pos == #raw + 1, "Timeless jewel data has the wrong size")
	return lut
end

-- Returns the id of the legion notable that a seed conquers a notable in radius of the socket with, or nil if the LUT does not cover them
local function readLUT(seed, socketID, nodeID, jewelType)
	local lut = luts[jewelType] or loadTimelessJewel(jewelType)
	local socketOffsets = lut.offsets[socketID]
	local offset = socketOffsets and socketOffsets[nodeID]
	if offset and seed >= lut.seedMin and seed <= lut.seedMax then
		return lut.pool[s_byte(lut.raw, offset + seed - lut.seedMin)]
	end
end

-- Returns the ids of the legion notables that a timeless jewel type conquers notables with
local function readLUTPool(jewelType)
	local lut = luts[jewelType] or loadTimelessJewel(jewelType)
	return lut.pool or {}
end

return readLUT, readLUTPool
