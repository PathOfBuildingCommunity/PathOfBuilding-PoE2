local utils = LoadModule("../Modules/Utils")

-- Names that stat description functions look up by the stat's value, such as "Legacy of {0}" on Mageblood
local lookups = {
	mages_legacy_index = { },
	passive_keystone_index = { },
	specific_skill = { },
}

for row in dat("UniqueMagesLegacy"):Rows() do
	table.insert(lookups.mages_legacy_index, row.Name)
end

for row in dat("PassiveKeystoneList"):Rows() do
	table.insert(lookups.passive_keystone_index, row.Id.Name)
end

for row in dat("SkillGemsForUniqueStat"):Rows() do
	local gem = row.SkillGem[1]
	if gem then
		-- Some gems are named after the selected minion, e.g. "Companion: {0}"
		lookups.specific_skill[row.Id] = gem.BaseItemType.Name:gsub(":? ?{0}", ""):gsub("%s+$", "")
	end
end

-- Each affinity tier has its own description function, e.g. lesser_affinity
for statRow in dat("AffinityStats"):Rows() do
	local func = statRow.Stat.Id:match("_(%a+)_affinity_selection$") .. "_affinity"
	lookups[func] = { }
	for row in dat("Affinities"):Rows() do
		if row.Tier == statRow.Tier then
			lookups[func][row.Key] = row.Name
		end
	end
end

utils.saveTableToFile("../Data/StatLookups.lua", lookups, "Names looked up by stat description functions, indexed by the stat's value.")

if not loadStatFile then
	dofile("statdesc.lua")
end
loadStatFile("stat_descriptions.csd")
local affinities = { }
for row in dat("Affinities"):Rows() do
	local affinity = { tag = row.Type.Tag.Id }
	for i = 1, 7 do
		local stat = row["Stat"..i]
		if stat then
			-- Undescribed stats are kept as empty lines so later bonuses keep their item count
			table.insert(affinity, table.concat(describeStats({ [stat.Id] = { min = row["Value"..i], max = row["Value"..i] } }), " "))
		end
	end
	affinities[row.Name:lower()] = affinity
end
utils.saveTableToFile("../Data/Affinities.lua", affinities, "Affinity bonuses in the order they are granted per Equipped Item with a modifier of the given tag.")
print("Stat lookups exported.")
