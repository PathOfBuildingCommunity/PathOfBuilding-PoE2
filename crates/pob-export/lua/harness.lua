-- Runs the original exporter scripts (src/Export) without the SimpleGraphic GUI.
--
-- Mirrors main:Init from Export/Main.lua. File access is routed through an
-- overlay so nothing under src/ is ever written: writes to src/<rel> land in
-- OUT/<rel>, reads of src/<rel> prefer OUT/<rel> when a script produced it, and
-- src/Export/ggpk/<rel> (the original extraction folder) maps to DATA/<rel>.
-- Expects cwd = src/Export and the host functions __mkdirs and __listDir.

local SRC, OUT, DATA = ...

local function lower(s) return s:lower() end

local function normalize(path)
	path = path:gsub("\\", "/")
	if not path:match("^%a:/") and not path:match("^/") then
		path = SRC .. "/Export/" .. path
	end
	local parts = { }
	for part in path:gmatch("[^/]+") do
		if part == ".." then
			table.remove(parts)
		elseif part ~= "." then
			table.insert(parts, part)
		end
	end
	return table.concat(parts, "/")
end

local function under(abs, root)
	local l, r = lower(abs), lower(root) .. "/"
	if l:sub(1, #r) == r then
		return abs:sub(#r + 1)
	end
end

local rawOpen = io.open

local function resolve(path, write)
	local abs = normalize(path)
	local ggpkRel = under(abs, SRC .. "/Export/ggpk")
	if ggpkRel then
		return DATA .. "/" .. ggpkRel
	end
	local rel = under(abs, SRC)
	if not rel then
		return path
	end
	if write then
		return OUT .. "/" .. rel
	end
	local generated = OUT .. "/" .. rel
	local f = rawOpen(generated, "rb")
	if f then
		f:close()
		return generated
	end
	return path
end

function io.open(path, mode)
	local write = mode and mode:match("[wa]")
	local real = resolve(path, write)
	if write then
		__mkdirs(real:gsub("[^/\\]*$", ""))
	end
	return rawOpen(real, mode)
end

local rawLines = io.lines
function io.lines(path, ...)
	if path == nil then return rawLines() end
	return rawLines(resolve(path, false), ...)
end
local rawLoadfile = loadfile
function loadfile(path, ...)
	return rawLoadfile(resolve(path, false), ...)
end
local rawDofile = dofile
function dofile(path)
	return rawDofile(resolve(path, false))
end

dofile("../_SimpleGraphic.def.lua")
arg = { }

-- SimpleGraphic's PLoadModule returns the load error instead of raising it;
-- skills.lua relies on that to fall back between stat description folders.
function PLoadModule(modName, ...)
	if not modName:find(".", 1, true) then
		modName = modName .. ".lua"
	end
	local func, err = loadfile(modName)
	if not func then
		return err
	end
	return PCall(func, ...)
end
launch = { devMode = true }

-- SimpleGraphic's texture handles, reduced to what the asset sheets need: Info
-- comes from the DDS header (via __ddsInfo); a stack remembers its source files and
-- Save writes it through the exporter's texture writer (__ddsStackSave).
local texHandleClass = { }
texHandleClass.__index = texHandleClass
function Texture.new()
	return setmetatable({ info = { width = 0, height = 0, layerCount = 0, mipCount = 0, formatStr = "<unknown>" } }, texHandleClass)
end
function texHandleClass:Load(fileName)
	local info = __ddsInfo(fileName)
	if not info then
		return false
	end
	self.info = info
	self.path = fileName
	return true
end
function texHandleClass:Info() return self.info end
function texHandleClass:IsValid() return self.info.width > 0 end
function texHandleClass:StackTextures(textures)
	self.sources = { }
	for i, tex in ipairs(textures) do
		self.sources[i] = tex.path or ""
	end
	return true
end
function texHandleClass:Save(fileName)
	local real = resolve(fileName, true)
	__mkdirs(real:gsub("[^/\\]*$", ""))
	return __ddsStackSave(self.sources or { }, real)
end

-- External tools (nvtt_export, gimp-console) are never run; the scripts still
-- write the batch files that would invoke them.
function os.execute(cmd)
	io.stderr:write("os.execute skipped: ", tostring(cmd), "\n")
	return 0
end

local startTime = os.clock()
function GetTime() return math.floor((os.clock() - startTime) * 1000) end
function GetWorkDir() return SRC .. "/Export" end
function GetScriptPath() return SRC .. "/Export" end
function MakeDir(path) __mkdirs(resolve(path, true)) return true end
function ConPrintf(fmt, ...) io.stderr:write(string.format(fmt, ...), "\n") end
function IsKeyDown() return false end

local fileSearchClass = { }
fileSearchClass.__index = fileSearchClass
function fileSearchClass:GetFileName() return self.names[self.i] end
function fileSearchClass:NextFile()
	self.i = self.i + 1
	return self.names[self.i] ~= nil
end
function NewFileSearch(spec, findDirectories)
	local real = resolve(spec, false):gsub("\\", "/")
	local dir, pattern = real:match("^(.*)/([^/]*)$")
	local names = __listDir(dir, pattern, findDirectories and true or false)
	if #names == 0 then return nil end
	return setmetatable({ names = names, i = 1 }, fileSearchClass)
end

local rawRequire = require
function require(name)
	if name == "lcurl.safe" then return end
	return rawRequire(name)
end

LoadModule("../Modules/Common.lua")
USE_DAT64 = true
main = { scriptOutput = { }, datFileList = { }, datFileByName = { }, controls = { scriptOutput = { controls = { scrollBar = { } } } } }
for _, className in ipairs({ "DatFile", "Dat64File", "GGPKData" }) do
	LoadModule("Classes/" .. className)
end

function print(text)
	for line in tostring(text):gmatch("[^\r\n]+") do
		io.stderr:write(line, "\n")
	end
end
function printf(...)
	print(string.format(...))
end
function processTemplateFile(name, inDir, outDir, directiveTable)
	local state = { }
	local out = io.open(outDir..name..".lua", "w")
	out:write("-- This file is automatically generated, do not edit!\n")
	for line in io.lines(inDir..name..".txt") do
		local spec, args = line:match("#(%a+) ?(.*)")
		if spec then
			if directiveTable[spec] then
				directiveTable[spec](state, args, out)
			else
				printf("Unknown directive '%s'", spec)
			end
		else
			if line:match("^%-%-") or line:match("^local") or line == "" then
				out:write(line, "\n")
			elseif line:match("^legacy") then
				out:write("\t"..line, ",\n")
			else
				out:write("\t\t\t"..line, "\n")
			end
		end
	end
	out:close()
end
function dat(name)
	name = name:lower()
	if not main.datFileByName[name] then
		error(name..".dat not found")
	end
	return main.datFileByName[name]
end
function getFile(name)
	name = name:lower()
	if not main.ggpk.txt[name] then
		local f = io.open(main.ggpk.oozPath .. name, 'rb')
		if f then
			main.ggpk.txt[name] = f:read("*all")
			f:close()
		else
			ConPrintf("Cannot Find File: %s", main.ggpk.oozPath .. name)
		end
	end
	return main.ggpk.txt[name]
end

main.datSpecs = LoadModule("spec")
-- GGPKData only regenerates the enum tables when it extracts; run it explicitly.
local errMsg = PLoadModule("Scripts/enums.lua")
if errMsg then print(errMsg) end
main.ggpk = new("GGPKData"):GGPKData(nil, DATA:gsub("/", "\\"))
function main.ggpk:ExtractList(list, cache, useRegex)
	__extract(list, useRegex and true or false)
end
for _, record in ipairs(main.ggpk.dat) do
	local datFile = new("Dat64File"):Dat64File(record.name:gsub("%.datc64$", ""), record.data)
	table.insert(main.datFileList, datFile)
	main.datFileByName[datFile.name] = datFile
end

local harness = { }

function harness.run(script)
	local err = PLoadModule("Scripts/" .. script .. ".lua")
	if err then
		print(err)
		return false
	end
	return true
end

function harness.scripts()
	local list = { }
	local handle = NewFileSearch("Scripts/*.lua")
	while handle do
		table.insert(list, (handle:GetFileName():gsub("%.lua", "")))
		if not handle:NextFile() then break end
	end
	return list
end

return harness
