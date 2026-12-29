-- Path of Building
--
-- Module: Data Legion Look Up Table Helper Contains functions for managing the LUTs for the data
-- module
--
-- A timeless jewel LUT holds, for each socket of the tree and each notable in its radius, the legion
-- notable that every seed of the jewel conquers it with. The file is zlib compressed; its layout (little endian) is:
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

-- Desecrated Undying Hates turn one or two of their conquered notables into other notables. Where the first one lands
-- is random, so a second LUT holds it, and the second one lands a fixed number of candidates after it. The file is not
-- compressed as a whole, so that a lookup only inflates the block of its socket. The layout (little endian) is:
--   "TJO1" | version u8 | seedMin u16 | seedMax u16
--   targetCount u8, then per target: hash u16, idLength u8, legion node id as a string
--   socketCount u8, then per socket: socketId u16, accBase u32, candidateCount u8,
--     candidateCount x nodeId u16 (the notables an override can land on, in placement order), blockLength u32
--   blocks: per socket in header order, zlib compressed: per seed and target (targets innermost), one byte:
--     the 0-based index of the candidate that the first override lands on
local overrideLUTs = {}
-- The game sums the placement hash in wrapping 32-bit unsigned integers
local UINT32_RANGE = 2 ^ 32

local function readU32(raw, pos)
	return readU16(raw, pos) + readU16(raw, pos + 2) * 65536
end

-- lazy load the header of a timeless jewel type's override LUT
local function loadOverrides(jewelType)
	local lut = { sockets = {}, targets = {}, seedMin = 0, seedMax = -1 }
	overrideLUTs[jewelType] = lut
	lut.path = "Data/TimelessJewelData/" .. data.timelessJewelTypes[jewelType]:gsub("%s+", "") .. "Overrides.zip"
	local file = io.open(lut.path, "rb")
	local raw = file and file:read(10)
	if not raw or raw:sub(1, 4) ~= "TJO1" or s_byte(raw, 5) ~= jewelType then
		ConPrintf("Invalid timeless jewel override data: " .. lut.path)
		if file then
			file:close()
		end
		return lut
	end
	lut.seedMin = readU16(raw, 6)
	lut.seedMax = readU16(raw, 8)
	lut.targetCount = s_byte(raw, 10)
	for index = 1, lut.targetCount do
		local entry = file:read(3)
		lut.targets[file:read(s_byte(entry, 3))] = { index = index, hash = readU16(entry, 1) }
	end
	local sockets = {}
	for socketIndex = 1, s_byte(file:read(1)) do
		local entry = file:read(7)
		local socket = { id = readU16(entry, 1), accBase = readU32(entry, 3) }
		local candidates = file:read(s_byte(entry, 7) * 2)
		for candidateIndex = 1, s_byte(entry, 7) do
			socket[candidateIndex] = readU16(candidates, candidateIndex * 2 - 1)
		end
		socket.length = readU32(file:read(4), 1)
		sockets[socketIndex] = socket
	end
	-- The blocks follow the header in the same order
	local offset = file:seek()
	for _, socket in ipairs(sockets) do
		socket.offset = offset
		offset = offset + socket.length
		lut.sockets[socket.id] = socket
	end
	assert(offset == file:seek("end"), "Timeless jewel override data has the wrong size")
	file:close()
	return lut
end

-- Returns the nodes that the first and the second override of a desecrated timeless jewel land on, or nil if the LUT does not cover them
local function readOverrideLUT(seed, socketID, firstID, secondID, jewelType)
	local lut = overrideLUTs[jewelType] or loadOverrides(jewelType)
	local socket = lut.sockets[socketID]
	local first = lut.targets[firstID]
	if not socket or not first or seed < lut.seedMin or seed > lut.seedMax then
		return
	end
	if not socket.data then
		local file = io.open(lut.path, "rb")
		file:seek("set", socket.offset)
		socket.data = Inflate(file:read(socket.length))
		file:close()
	end
	local index = s_byte(socket.data, (seed - lut.seedMin) * lut.targetCount + first.index)
	local second = lut.targets[secondID]
	local count = #socket
	if second and count > 1 then
		local acc = (first.hash + socket.accBase) % UINT32_RANGE
		local step = count == 2 and 1 or (second.hash + acc) % UINT32_RANGE % (count - 2) + 1
		return socket[index + 1], socket[(index + step) % count + 1]
	end
	return socket[index + 1]
end

return readLUT, readLUTPool, readOverrideLUT
