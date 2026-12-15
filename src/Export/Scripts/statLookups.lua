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
print("Stat lookups exported.")
