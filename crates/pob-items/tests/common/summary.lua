-- Item fields compared against the Rust port; mirrored by `summary.rs`.
local summary = {}

local LINE_FLAGS = { "crafted", "custom", "disabled", "enchant", "fractured", "implicit", "desecrated", "mutated", "rune", "unscalable", "prefix", "suffix", "bonded" }
local SECTIONS = { "enchantModLines", "runeModLines", "classRequirementModLines", "implicitModLines", "explicitModLines", "buffModLines" }

local function setKeys(set)
	if not set then return nil end
	local out = { }
	for k in pairs(set) do out[#out + 1] = k end
	table.sort(out)
	return out
end

local function line(l)
	local flags = { }
	for _, f in ipairs(LINE_FLAGS) do
		if l[f] then flags[#flags + 1] = f end
	end
	return {
		line = l.line, range = l.range, valueScalar = l.valueScalar, displayValueScalar = l.displayValueScalar,
		corruptedRange = l.corruptedRange, extra = l.extra, modTags = l.modTags, flags = flags,
		variantList = setKeys(l.variantList), versionList = setKeys(l.versionList),
		variantGroupList = setKeys(l.variantGroupList), baseVariantList = setKeys(l.baseVariantList),
		augmentType = l.augmentType, modList = l.modList, bondedModList = l.bondedModList,
	}
end

local function mods(list)
	if not list then return nil end
	local out = { }
	for i, mod in ipairs(list) do out[i] = mod end
	return out
end

local function affixes(a)
	local out = { limit = a.limit, list = { } }
	for i, affix in ipairs(a) do
		out.list[i] = { modId = affix.modId, range = affix.range, fractured = affix.fractured or false }
	end
	return out
end

function summary.item(item)
	local r = item.requirements
	local out = {
		name = item.name, baseName = item.baseName, type = item.type, rarity = item.rarity, title = item.title,
		baseId = item.base and item.base.id, quality = item.quality, itemLevel = item.itemLevel,
		variant = item.variant, variantAlt = { item.variantAlt, item.variantAlt2, item.variantAlt3, item.variantAlt4, item.variantAlt5 },
		selectedBase = item.selectedBase, selectedVersion = item.selectedVersion,
		corrupted = item.corrupted or false, mirrored = item.mirrored or false, crafted = item.crafted or false,
		fractured = item.fractured or false, desecrated = item.desecrated or false, runicItem = item.runicItem or false,
		spiritValue = item.spiritValue, charmLimit = item.charmLimit, limit = item.limit,
		jewelRadiusIndex = item.jewelRadiusIndex, jewelRadiusLabel = item.jewelRadiusLabel, classRestriction = item.classRestriction,
		affixLimit = item.affixLimit, socketCount = #(item.sockets or { }), itemSocketCount = item.itemSocketCount,
		runes = item.runes, catalyst = item.catalyst, catalystQuality = item.catalystQuality,
		requirements = {
			level = r.level, naturalLevel = r.naturalLevel, runeLevel = r.runeLevel, str = r.str, dex = r.dex, int = r.int,
			strMod = r.strMod, dexMod = r.dexMod, intMod = r.intMod,
		},
		weaponData = item.weaponData, armourData = item.armourData, flaskData = item.flaskData,
		charmData = item.charmData, jewelData = item.jewelData,
		modList = mods(item.modList), grantedSkills = item.grantedSkills,
		socketedJewelEffectModifier = item.socketedJewelEffectModifier,
	}
	if item.slotModList then
		out.slotModList = { }
		for i, list in ipairs(item.slotModList) do out.slotModList[i] = mods(list) end
	end
	if item.crafted then
		out.prefixes = affixes(item.prefixes)
		out.suffixes = affixes(item.suffixes)
	end
	for _, section in ipairs(SECTIONS) do
		local lines = { }
		for i, l in ipairs(item[section] or { }) do lines[i] = line(l) end
		out[section] = lines
	end
	local baseLines = { }
	for name in pairs(item.baseLines or { }) do baseLines[#baseLines + 1] = name end
	out.baseLineNames = baseLines
	out.raw = item:BuildRaw()
	return out
end

return summary
