-- Generates spec.lua from dat-schema (https://github.com/poe-tool-dev/dat-schema)
-- Usage (from src/Export, with the exporter closed since it saves spec.lua on exit):
--   curl -LO https://github.com/poe-tool-dev/dat-schema/releases/download/latest/schema-poe2.min.json
--   luajit genspec.lua schema-poe2.min.json [out=spec.lua]
-- Column names PoB uses that differ from dat-schema go in specOverrides.lua.
-- Tables not in the schema (e.g. the enum dats written by Scripts/enums.lua) are carried over from the current spec.
package.path = "../../runtime/lua/?.lua;" .. package.path
local json = require("dkjson")

const schemaPath, outPath = arg[1], arg[2] or "spec.lua"
if not schemaPath then
	print("Usage: luajit genspec.lua <schema-poe2.min.json> [out=spec.lua]")
	os.exit(1)
end
const schema = json.decode(io.open(schemaPath, "rb"):read("a"))
const oldSpec = dofile("spec.lua")
const overrides = dofile("specOverrides.lua")

const scalarTypes = { bool = "Bool", string = "String", i32 = "Int", u32 = "UInt", f32 = "Float", u16 = "UInt16", i16 = "UInt16", array = "Int" }

local spec = { }
local usedOverrides = { }
for _, tbl in ipairs(schema.tables) do
	local key = tbl.name:lower()
	local tableOverrides = overrides[key] or { }
	local oldWidths = { }
	for _, col in ipairs(oldSpec[key] or { }) do
		oldWidths[col.name] = col.width
	end
	local cols = { }
	local seen = { }
	for i, col in ipairs(tbl.columns) do
		local ref = col.references and not col.references.column and col.references.table or ""
		local colType = scalarTypes[col.type]
		if col.interval then
			colType = "Interval"
		elseif col.type == "foreignrow" then
			colType = "Key"
		elseif col.type == "row" then
			colType, ref = "ShortKey", tbl.name
		elseif col.type == "enumrow" then
			colType = "Enum"
		end
		local overrideKey = tableOverrides[col.name] and col.name or tableOverrides[i] and i
		local name = overrideKey and tableOverrides[overrideKey] or col.name or ""
		if overrideKey then
			usedOverrides[key .. "." .. overrideKey] = true
		end
		if seen[name] and name ~= "" then
			print(("Warning: %s has duplicate column name '%s' (columns %d and %d)"):format(tbl.name, name, seen[name], i))
		end
		seen[name] = i
		cols[i] = { name = name, type = colType, list = col.array, refTo = ref, width = oldWidths[name] or (col.array and 300 or 150) }
	end
	spec[key] = cols
end
for key, tableOverrides in pairs(overrides) do
	for col in pairs(tableOverrides) do
		if not usedOverrides[key .. "." .. col] then
			print(("Warning: override %s.%s matches no schema column"):format(key, col))
		end
	end
end
for key, cols in pairs(oldSpec) do
	if not spec[key] then
		spec[key] = cols
	end
end

local function qFmt(s)
	return '"' .. s:gsub("\n", "\\n"):gsub("\"", "\\\"") .. '"'
end
local function writeLuaTable(out, t, indent)
	out:write("{\n")
	local keys = { }
	for k in pairs(t) do keys[#keys + 1] = k end
	table.sort(keys, function(a, b) if type(a) == type(b) then return a < b end return type(a) < type(b) end)
	for i, k in ipairs(keys) do
		local v = t[k]
		out:write(string.rep("\t", indent))
		if type(k) == "string" and k:match("^%a[%a%d]*$") and k ~= "in" then
			out:write(k, "=")
		else
			out:write("[", type(k) == "number" and k or qFmt(k), "]=")
		end
		if type(v) == "table" then
			writeLuaTable(out, v, indent + 1)
		elseif type(v) == "string" then
			out:write(qFmt(v))
		else
			out:write(tostring(v))
		end
		out:write(i < #keys and ",\n" or "\n")
	end
	out:write(string.rep("\t", indent - 1), "}")
end

local out = io.open(outPath, "w")
out:write("return ")
writeLuaTable(out, spec, 1)
out:close()
print(("Wrote %d tables from schema to %s"):format(#schema.tables, outPath))
