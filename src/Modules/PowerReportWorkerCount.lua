-- Return the number of workers (including the UI) and whether to preload them.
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
	local availableGiB = tonumber(memory.available) / 2^30
	if availableGiB < 8 then
		return 1
	elseif availableGiB < 12 then
		-- At most four helpers in addition to the UI.
		return math.max(1, math.min(cores, 5))
	end
	return math.max(1, cores)
end

if jit and jit.os == "Windows" and jit.arch == "x64" then
	local ok, count = pcall(windowsCount)
	if ok and count then return count, count > 1 end
end
-- Keep the smaller, on-demand pool when hardware information is unavailable.
return math.max(1, math.min(4, tonumber(os.getenv("NUMBER_OF_PROCESSORS")) or 1)), false
