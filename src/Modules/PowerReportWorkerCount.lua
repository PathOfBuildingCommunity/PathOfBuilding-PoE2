-- Auto counts the UI as one worker, like the manual settings. Leave scheduling
-- to the OS and avoid loading more private builds than available memory allows.
local function windowsCount()
	local ffi = require("ffi")
	ffi.cdef[[
		typedef struct { uint64_t mask; int relationship; uint32_t padding; uint64_t data[2]; } PoBProcessor;
		typedef struct { uint32_t size, load; uint64_t total, available, other[5]; } PoBMemory;
		int GetLogicalProcessorInformation(PoBProcessor*, uint32_t*);
		int GlobalMemoryStatusEx(PoBMemory*);
		void* GetCurrentProcess(void);
		int GetProcessAffinityMask(void*, uint64_t*, uint64_t*);
	]]
	local size = ffi.new("uint32_t[1]")
	ffi.C.GetLogicalProcessorInformation(nil, size)
	local stride = ffi.sizeof("PoBProcessor")
	if size[0] == 0 then return end
	local entries = ffi.new("PoBProcessor[?]", size[0] / stride)
	local mask = ffi.new("uint64_t[1]")
	local memory = ffi.new("PoBMemory")
	memory.size = ffi.sizeof(memory)
	if ffi.C.GetLogicalProcessorInformation(entries, size) == 0 or
		ffi.C.GetProcessAffinityMask(ffi.C.GetCurrentProcess(), mask, ffi.new("uint64_t[1]")) == 0 or
		ffi.C.GlobalMemoryStatusEx(memory) == 0 then return end
	local cores = 0
	for i = 0, size[0] / stride - 1 do
		-- RelationProcessorCore includes all SMT siblings in one mask.
		if entries[i].relationship == 0 and bit.band(entries[i].mask, mask[0]) ~= 0 then
			cores = cores + 1
		end
	end
	-- Reserve 2 GiB for foreground work and budget 2 GiB per helper at peak.
	return math.max(1, math.min(cores, math.floor(tonumber(memory.available) / 2^31)))
end

if jit and jit.os == "Windows" and jit.arch == "x64" then
	local ok, count = pcall(windowsCount)
	if ok and count then return count end
end
-- Without memory information, stay within the range of the manual settings.
return math.max(1, math.min(4, tonumber(os.getenv("NUMBER_OF_PROCESSORS")) or 1))
