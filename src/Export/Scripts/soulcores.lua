if not loadStatFile then
	dofile("statdesc.lua")
end
loadStatFile("stat_descriptions.csd")

classMap = {
	["All"] = { "weapon", "armour", "caster" },
	["Martial Weapon"] = { "weapon" },
	["Caster Weapon"] = { "caster" },
	["Wand or Staff"] = { "wand", "staff" },
	["Armour"] = { "armour" },
	["Buckler or Targe"] = { "buckler", "targe" },
	["Non-parrying Shields"] = { "tower shield", "crest shield" },
	["Martial Or Caster Weapon"] = { "weapon", "caster" },
	["Martial Weapon Wand or Staff"] = { "weapon", "wand", "staff" },
	["Quarterstaff or Spear"] = { "quarterstaff", "spear" },
	["Shield"] = { "targe", "buckler", "crest shield", "tower shield", "shield" }, -- shield is kept for Atziri Splendour. At the moment it only uses non-parrying shields, but may be a bug.
	["Maces or Talisman"] = { "one hand mace", "two hand mace", "talisman" },
	["Crossbow Bow or Spear"] = { "crossbow", "bow", "spear" },
	["One Hand Mace or Quarterstaff"] = { "one hand mace", "quarterstaff" },
}

function table.containsId(table, element)
  for _, value in pairs(table) do
    if value.Id == element then
      return true
    end
  end
  return false
end

local directiveTable = { }

directiveTable.type = function(state, args, out)
	state.type = args
end

directiveTable.base = function(state, args, out)
	local baseTypeId, displayName = args:match("([%w/_]+) (.+)")
	if not baseTypeId then
		baseTypeId = args
	end
	local baseItemType = dat("BaseItemTypes"):GetRow("Id", baseTypeId)
	if not baseItemType then
		printf("Invalid Id %s", baseTypeId)
		return
	end
	if not displayName then
		displayName = baseItemType.Name
	end
	if displayName:find("DNT") then
		return
	end
	displayName = displayName:gsub("\195\182","o")
	displayName = displayName:gsub("^%s*(.-)%s*$", "%1") -- trim spaces GGG might leave in by accident

	-- Check for Standard Weapon, Armour, Caster Runes
	local soulCores = dat("SoulCores"):GetRow("BaseItemTypes", baseItemType)
	local soulCoreStats = dat("SoulCoreStats"):GetRowList("Id", soulCores)
	out:write('\t["', displayName, '"] = {\n')
	-- Regular and Bonded stats may be separate data rows for the same slot. Keep an
	-- ordered output list and a slot lookup so each Lua key is emitted exactly once.
	local modLines = { }
	local modLinesBySlot = { }
	for _, soulCoreStat in ipairs(soulCoreStats) do
		local stats = { }
		local statHashes = {}
		for i, statKey in ipairs(soulCoreStat.Stats) do
			local statValue = soulCoreStat["StatValue"][i]
			table.insert(statHashes, intToBytes(statKey.Hash))
			stats[statKey.Id] = { min = statValue, max = statValue }
		end
		local bondedStats = {}
		for i, statKey in ipairs(soulCoreStat.BondedStats) do
			local statValue = soulCoreStat["BondedValues"][i]
			bondedStats[statKey.Id] = { min = statValue, max = statValue, bonded = true }
		end
		if next(stats) or next(bondedStats) then
			for _, class in ipairs(classMap[soulCoreStat.Category.Id] or { string.lower(soulCoreStat.Category.Id) }) do
				local statsCopy = {}
				for k, v in pairs(stats) do statsCopy[k] = { min = v.min, max = v.max } end
				local bondedStatsCopy = {}
				for k, v in pairs(bondedStats) do bondedStatsCopy[k] = { min = v.min, max = v.max, bonded = v.bonded } end
				local descStats, orders = describeStats(statsCopy)
				local descBondedStats, bondedOrders = describeStats(bondedStatsCopy)
				if #orders > 0 or #bondedOrders > 0 then
					local modIdx = 1
					local tradeHashes = {}
					local localMod = true
					while soulCoreStat.Stats[modIdx] do
						local currentStats = {}
						local stat = soulCoreStat.Stats[modIdx]
						if not (stat.Local or stat.WeaponLocal) then
							localMod = false
						end
						currentStats[stat.Id] = {
							min = soulCoreStat.StatValue[modIdx], max = soulCoreStat.StatValue[modIdx]
						}
						local bytes = intToBytes(stat.Hash)
						-- # to # stats consist of two different stats as the min and max have different ranges
						if stat.Id:match("minimum") then
							local nextStat = soulCoreStat.Stats[modIdx + 1]
							if nextStat and nextStat.Id:match("maximum") then
								modIdx = modIdx + 1
								bytes = bytes .. intToBytes(nextStat.Hash)
								currentStats[nextStat.Id] = {
									min = soulCoreStat.StatValue[modIdx], max = soulCoreStat.StatValue[modIdx]
								}
							end
						end
						local description, _, _ = describeStats(currentStats)
						tradeHashes[murmurHash2(bytes, 0x02312233)] = description
						modIdx = modIdx + 1
					end
					local modLine = modLinesBySlot[class]
					if not modLine then
						modLine = {
							type = soulCores.Type.Id,
							canSocketInChakraSlots = soulCores.CanSocketInChakraSlots,
							canSocketInUniqueItems = soulCores.CanSocketInUniqueItems,
							canSocketInJewellery = soulCores.CanSocketInJewellery,
							canSocketInCorruptedSanctified = soulCores.CanSocketInCorruptedSanctified,
							limit = soulCores.Limit and soulCores.Limit.Limit,
							limitId = soulCores.Limit and soulCores.Limit.Id,
							localMod = localMod,
							slotType = class,
							label = descStats,
							statOrder = orders,
							bondedLabel = descBondedStats,
							bondedStatOrder = bondedOrders,
							levelReq = soulCores.LevelReq,
							tradeHashes = tradeHashes,
							isSocketBound = soulCores.IsSocketBound
						}
						modLinesBySlot[class] = modLine
						table.insert(modLines, modLine)
					else
						modLine.localMod = modLine.localMod and localMod
						for _, line in ipairs(descStats) do table.insert(modLine.label, line) end
						for _, order in ipairs(orders) do table.insert(modLine.statOrder, order) end
						for _, line in ipairs(descBondedStats) do table.insert(modLine.bondedLabel, line) end
						for _, order in ipairs(bondedOrders) do table.insert(modLine.bondedStatOrder, order) end
						for hash, desc in pairs(tradeHashes) do modLine.tradeHashes[hash] = desc end
					end
				end
			end
		end
	end

	for _, modLine in ipairs(modLines) do
		out:write('\t\t["'..modLine.slotType..'"] = {\n')
		out:write('\t\t\t\ttype = "' .. modLine.type .. '",\n')
		if modLine.limit then
			out:write('\t\t\t\tlimit = ' .. modLine.limit .. ',\n')
			if modLine.limitId ~= "GenericLimit1" then
				out:write('\t\t\t\tlimitId = "' .. modLine.limitId .. '",\n')
			end
		end
		out:write('\t\t\t\tlocalMod = ' .. tostring(modLine.localMod) .. ',\n')
		if #modLine.label > 0 then
			out:write('\t\t\t\t"'..table.concat(modLine.label, '",\n\t\t\t\t"')..'",\n')
			out:write('\t\t\t\tstatOrder = { '..table.concat(modLine.statOrder, ', ')..' },\n')
		end
		out:write('\t\t\t\ttradeHashes = { ')
		for hash, desc in pairs(modLine.tradeHashes) do
			local descriptionLines = '"'..table.concat(desc, '", "')..'"'
			out:write(string.format('[%d] = { %s }, ', hash, descriptionLines))
		end
		out:write(' },\n')
		if #modLine.bondedLabel > 0 then
			out:write('\t\t\t\tbonded = {\n')
			out:write('\t\t\t\t\t"'..table.concat(modLine.bondedLabel, '",\n\t\t\t\t\t"')..'",\n')
			out:write('\t\t\t\t\tstatOrder = { '..table.concat(modLine.bondedStatOrder, ', ')..' },\n')
			out:write('\t\t\t\t},\n')
		end
		for _, field in ipairs({ "isSocketBound", "canSocketInChakraSlots", "canSocketInUniqueItems", "canSocketInJewellery", "canSocketInCorruptedSanctified" }) do
			if modLine[field] then
				out:write('\t\t\t\t' .. field .. ' = true,\n')
			end
		end
		out:write('\t\t\t\tlevelReq = '..modLine.levelReq..',\n')
		out:write('\t\t},\n')
	end
	out:write('\t},\n')
end

directiveTable.baseMatch = function(state, argstr, out)
	-- Default to look at the Id column for matching
	local key = "Id"
	local args = {}
	for i in string.gmatch(argstr, "%S+") do
		table.insert(args, i)
	end
	local value = args[1]
	-- If column name is specified, use that
	if args[2] then
		key = args[1]
		value = args[2]
	end
	for i, baseItemType in ipairs(dat("BaseItemTypes"):GetRowList(key, value, true)) do
		directiveTable.base(state, baseItemType.Id, out)
	end
end

local out = io.open("../Data/ModRunes.lua", "w")
out:write('-- spell-checker: disable\n')
out:write('-- This file is automatically generated, do not edit!\n')
out:write('-- Item data (c) Grinding Gear Games\n\nreturn {\n')

local state = { }
for line in io.lines("Bases/soulcore.txt") do
	local spec, args = line:match("#(%a+) ?(.*)")
	if spec then
		if directiveTable[spec] then
			directiveTable[spec](state, args, out)
		else
			printf("Unknown directive '%s'", spec)
		end
	end
end

out:write("}")
out:close()

print("Soul Cores exported.")
