-- Run from src in a PoB headless session after HeadlessWrapper.lua has initialized.
local generator = LoadModule("Modules/BuildGenerator")
local lines = {"-- Generated from an equipped standalone action probe with the installed PoB engine.", "return {"}
for name in pairsSortByKey(LoadModule("Data/BuildGeneratorGems")) do
	if generator.probeAction(name) then
		table.insert(lines, string.format("\t[%q] = true,", name))
	end
end
table.insert(lines, "}\n")
local file = assert(io.open("Data/BuildGeneratorDamage.lua", "wb"))
assert(file:write(table.concat(lines, "\n")))
assert(file:close())
