-- Serialises the raw results of PoB's Lua data modules to JSON, mirroring the
-- arguments Modules/Data.lua passes to each loader. Post-processing performed by
-- Data.lua is intentionally NOT applied here; the Rust loader re-implements it.
--
-- JSON conventions (read by crates/pob-data):
--   * A table whose keys are exactly 1..n (n >= 1) becomes an array.
--   * Any other table becomes an object with sorted keys; numeric keys become strings.
--   * A table with both 1..n and other keys keeps the positional part under "[]".
--   * An empty table becomes {}.
--   * Functions become {"$fn": "<source>:<line>"}.
--   * Integral numbers within 2^53 are written without a fraction; other numbers use %.17g.

local dump = {}

local function isInteger(n)
	return n == math.floor(n) and math.abs(n) < 2^53
end

local function encodeString(s)
	return '"' .. s:gsub('[%c"\\]', function(c)
		if c == '"' then return '\\"' end
		if c == "\\" then return "\\\\" end
		if c == "\n" then return "\\n" end
		if c == "\r" then return "\\r" end
		if c == "\t" then return "\\t" end
		return string.format("\\u%04x", c:byte())
	end) .. '"'
end

local function encodeNumber(n)
	if n ~= n then return '"NaN"' end
	if n == math.huge then return '"Infinity"' end
	if n == -math.huge then return '"-Infinity"' end
	if isInteger(n) then return string.format("%d", n) end
	return string.format("%.17g", n)
end

local function keyString(k)
	if type(k) == "number" then return encodeNumber(k):gsub('"', "") end
	return tostring(k)
end

local function sortKeys(a, b)
	local ta, tb = type(a), type(b)
	if ta == tb and (ta == "number" or ta == "string") then return a < b end
	if ta == "number" then return true end
	if tb == "number" then return false end
	return tostring(a) < tostring(b)
end

local encode

local function encodeTable(t, out, stack)
	if stack[t] then
		error("cycle detected while dumping")
	end
	stack[t] = true
	local n = #t
	local seqCount, otherKeys = 0, {}
	for k in pairs(t) do
		if type(k) == "number" and k >= 1 and k <= n and isInteger(k) then
			seqCount = seqCount + 1
		else
			otherKeys[#otherKeys + 1] = k
		end
	end
	-- `#t` may report a border inside a sparse table; only trust a contiguous 1..n.
	if seqCount ~= n then
		otherKeys = {}
		for k in pairs(t) do otherKeys[#otherKeys + 1] = k end
		n = 0
	end
	if n > 0 and #otherKeys == 0 then
		out[#out + 1] = "["
		for i = 1, n do
			if i > 1 then out[#out + 1] = "," end
			encode(t[i], out, stack)
		end
		out[#out + 1] = "]"
	else
		table.sort(otherKeys, sortKeys)
		out[#out + 1] = "{"
		local first = true
		for _, k in ipairs(otherKeys) do
			local v = t[k]
			if type(v) ~= "userdata" and type(v) ~= "thread" then
				if not first then out[#out + 1] = "," end
				first = false
				out[#out + 1] = encodeString(keyString(k))
				out[#out + 1] = ":"
				encode(v, out, stack)
			end
		end
		if n > 0 then
			if not first then out[#out + 1] = "," end
			out[#out + 1] = '"[]":['
			for i = 1, n do
				if i > 1 then out[#out + 1] = "," end
				encode(t[i], out, stack)
			end
			out[#out + 1] = "]"
		end
		out[#out + 1] = "}"
	end
	stack[t] = nil
end

encode = function(v, out, stack)
	local tv = type(v)
	if tv == "nil" then
		out[#out + 1] = "null"
	elseif tv == "boolean" then
		out[#out + 1] = v and "true" or "false"
	elseif tv == "number" then
		out[#out + 1] = encodeNumber(v)
	elseif tv == "string" then
		out[#out + 1] = encodeString(v)
	elseif tv == "table" then
		encodeTable(v, out, stack)
	elseif tv == "function" then
		local info = debug.getinfo(v, "S")
		out[#out + 1] = string.format('{"$fn":%s}', encodeString((info.short_src or "?") .. ":" .. (info.linedefined or 0)))
	else
		out[#out + 1] = "null"
	end
end

function dump.toJSON(v)
	local out = {}
	encode(v, out, {})
	return table.concat(out)
end

-- Constructors identical to Data.lua's makeSkillMod / makeFlagMod / makeSkillDataMod.
local function makeSkillMod(modName, modType, modVal, flags, keywordFlags, ...)
	return { name = modName, type = modType, value = modVal, flags = flags or 0, keywordFlags = keywordFlags or 0, ... }
end
local function makeFlagMod(modName, ...)
	return makeSkillMod(modName, "FLAG", true, 0, 0, ...)
end
local function makeSkillDataMod(dataKey, dataValue, ...)
	return makeSkillMod("SkillData", "LIST", { key = dataKey, value = dataValue }, 0, 0, ...)
end

local skillFiles = { "act_str", "act_dex", "act_int", "other", "minion", "spectre", "sup_str", "sup_dex", "sup_int" }
local itemTypes = {
	"axe", "bow", "claw", "crossbow", "dagger", "fishing", "flail", "focus", "mace", "spear", "staff", "sceptre",
	"sword", "talisman", "wand", "body", "gloves", "helmet", "boots", "shield", "quiver", "amulet", "ring", "belt",
	"jewel", "flask", "incursionlimb",
}

-- Each job returns the value to serialise. Paths are relative to src/.
dump.jobs = {
	{ "misc", function() return LoadModule("Data/Misc") end },
	{ "mod_scalability", function() return LoadModule("Data/ModScalability") end },
	{ "mods/item", function() return LoadModule("Data/ModItem") end },
	{ "mods/flask", function() return LoadModule("Data/ModFlask") end },
	{ "mods/charm", function() return LoadModule("Data/ModCharm") end },
	{ "mods/incursion_limb", function() return LoadModule("Data/ModIncursionLimb") end },
	{ "mods/jewel", function() return LoadModule("Data/ModJewel") end },
	{ "mods/corrupted", function() return LoadModule("Data/ModCorrupted") end },
	{ "mods/runes", function() return LoadModule("Data/ModRunes") end },
	{ "mods/item_exclusive", function() return LoadModule("Data/ModItemExclusive") end },
	{ "mods/veiled", function() return LoadModule("Data/ModVeiled") end },
	{ "mods/map", function() return LoadModule("Data/ModMap") end },
	{ "essences", function() return LoadModule("Data/Essence") end },
	{ "liquid_emotions", function() return LoadModule("Data/LiquidEmotions") end },
	{ "costs", function() return LoadModule("Data/Costs") end },
	{ "inventory_slots", function() return LoadModule("Data/InventorySlots") end },
	{ "bosses", function() return LoadModule("Data/Bosses") end },
	{ "boss_skills", function() return LoadModule("Data/BossSkills") end },
	{ "skill_stat_map", function() return LoadModule("Data/SkillStatMap")(makeSkillMod, makeFlagMod, makeSkillDataMod) end },
	{ "gems", function() return LoadModule("Data/Gems") end },
	{ "character_melee_skills", function() return LoadModule("Data/CharacterMeleeSkills") end },
	{ "assets", function() return LoadModule("Data/Assets") end },
	{ "skill_assets", function() return LoadModule("Data/Skills/SkillAssets") end },
	{ "minions", function() return LoadModule("Data/Minions")(makeSkillMod, makeFlagMod) end },
	{ "spectres", function() return LoadModule("Data/Spectres")(makeSkillMod, makeFlagMod) end },
	{ "verisium_crafts", function() return LoadModule("Data/VerisiumCrafts") end },
	{ "rares", function() return LoadModule("Data/Rares") end },
	{ "quest_rewards", function() return LoadModule("Data/QuestRewards") end },
	{ "flavour_text", function() return LoadModule("Data/FlavourText") end },
	{ "world_areas", function() local t = {} LoadModule("Data/WorldAreas")(t) return t end },
	{ "cluster_jewels", function() return LoadModule("Data/ClusterJewels") end },
	{ "pantheons", function() return LoadModule("Data/Pantheons") end },
	{ "query_mods", function() return LoadModule("Data/QueryMods") end },
	{ "trade_site_stats", function() return LoadModule("Data/TradeSiteStats") end },
	{ "currency_names", function() return LoadModule("Data/CurrencyNames") end },
	{ "uniques_race", function() return LoadModule("Data/Uniques/Special/race") end },
	-- Literal constants defined inline in Modules/Data.lua (functions excluded).
	{ "constants", function()
		local keys = {
			"misc", "keystones", "cursePriority", "ailmentTypeList", "elementalAilmentTypeList",
			"nonDamagingAilmentTypeList", "nonElementalAilmentTypeList", "nonDamagingAilment", "buildupTypes",
			"defaultAilmentDamageTypes", "defaultHighPrecision", "highPrecisionMods", "weaponTypeInfo",
			"unarmedWeaponData", "jewelRadii", "nonUniqueTimeLostJewelRadiusUpgrades", "itemTagSpecial",
			"itemTagSpecialExclusionPattern", "runeInfluences", "skillColorMap", "bossStats", "bossSkillsList",
			"enemyIsBossTooltip", "monsterVarietyLifeMult", "mapLevelLifeMult", "mapLevelBossLifeMult",
			"mapLevelBossAilmentMult", "goldRespecPrices", "hollowPalmAddedPhys", "playerMinionIntrinsicStats",
			"totemLifeMult", "monsterExperienceLevelMap", "maxJewelRadius",
		}
		local out = {}
		for _, k in ipairs(keys) do
			out[k] = data[k]
		end
		local stats = {}
		for i, entry in ipairs(data.powerStatList) do
			local copy = {}
			for k, v in pairs(entry) do
				if type(v) ~= "function" then copy[k] = v end
			end
			copy.hasTransform = entry.transform ~= nil
			stats[i] = copy
		end
		out.powerStatList = stats
		return out
	end },
	-- Reference output of Data/Uniques/Special/Generated.lua (ported as code in Rust).
	{ "uniques_generated", function() return data.uniques.generated end },
}
for _, name in ipairs(skillFiles) do
	table.insert(dump.jobs, { "skills/" .. name, function()
		local t = {}
		LoadModule("Data/Skills/" .. name)(t, makeSkillMod, makeFlagMod, makeSkillDataMod)
		return t
	end })
end
for _, name in ipairs(itemTypes) do
	table.insert(dump.jobs, { "bases/" .. name, function()
		local t = {}
		LoadModule("Data/Bases/" .. name)(t)
		return t
	end })
	table.insert(dump.jobs, { "uniques/" .. name, function() return LoadModule("Data/Uniques/" .. name) end })
end

-- Generic job for modules that simply return a table. `path` is relative to src/.
function dump.moduleJob(name, path)
	return { name, function() return LoadModule(path) end }
end

return dump
