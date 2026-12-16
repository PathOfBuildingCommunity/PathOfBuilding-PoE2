describe("TradeAffixHelpers", function()
	local affixHelpers = LoadModule("Classes/TradeAffixHelpers")

	local craftedRingRaw = [[
Rarity: RARE
Test Ring
Ruby Ring
Crafted: true
Prefix: {range:1}IncreasedLife2
Suffix: {range:0}FireResist3
Implicits: 0
+29 to maximum Life
+16% to Fire Resistance]]

	local importedRingRaw = [[
Rarity: RARE
Test Ring
Ruby Ring
Implicits: 0
+25 to maximum Life
+18% to Fire Resistance]]

	local hybridWandRaw = [[
Rarity: RARE
Test Wand
Attuned Wand
Implicits: 0
10% more Spell Damage
+18 to Maximum Mana]]

	local magicRingRaw = [[
Rarity: MAGIC
Test Ring
Ruby Ring
Crafted: true
Prefix: {range:1}IncreasedLife2
Suffix: {range:0}FireResist3
Implicits: 0
+29 to maximum Life
+16% to Fire Resistance]]

	describe("collectAffixes", function()
		it("collects serialized crafted prefixes and suffixes", function()
			local item = new("Item"):Item(craftedRingRaw)
			local entries = affixHelpers.collectAffixes(item)

			assert.are.equal(2, #entries)

			local prefix = entries[1]
			assert.are.equal("Prefix", prefix.affixType)
			assert.are.equal("IncreasedLife", prefix.group)
			assert.are.equal("Healthy", prefix.name)
			assert.are.equal("IncreasedLife2", prefix.modId)
			assert.are.same({ "+29 to maximum Life" }, prefix.lines)
			assert.is_true(prefix.canSearch)
			assert.are.equal(1, #prefix.tradeEntries)
			assert.are.same({ "explicit.stat_3299347043" }, prefix.tradeEntries[1].tradeIds)
			assert.are.equal(29, prefix.tradeEntries[1].value)
			assert.is_false(prefix.tradeEntries[1].invert)

			local suffix = entries[2]
			assert.are.equal("Suffix", suffix.affixType)
			assert.are.equal("FireResistance", suffix.group)
			assert.are.equal("of the Drake", suffix.name)
			assert.are.same({ "+16% to Fire Resistance" }, suffix.lines)
			assert.are.same({ "explicit.stat_3372524247" }, suffix.tradeEntries[1].tradeIds)
			assert.are.equal(16, suffix.tradeEntries[1].value)
		end)

		it("infers prefixes and suffixes for imported items", function()
			local item = new("Item"):Item(importedRingRaw)
			assert.is_falsy(item.crafted)
			local entries = affixHelpers.collectAffixes(item)

			assert.are.equal(2, #entries)
			assert.are.equal("Prefix", entries[1].affixType)
			assert.are.equal("IncreasedLife", entries[1].group)
			assert.are.same({ "+25 to maximum Life" }, entries[1].lines)
			assert.are.same({ "explicit.stat_3299347043" }, entries[1].tradeEntries[1].tradeIds)
			assert.are.equal(25, entries[1].tradeEntries[1].value)

			assert.are.equal("Suffix", entries[2].affixType)
			assert.are.equal("FireResistance", entries[2].group)
			assert.are.same({ "+18% to Fire Resistance" }, entries[2].lines)
			assert.are.same({ "explicit.stat_3372524247" }, entries[2].tradeEntries[1].tradeIds)
			assert.are.equal(18, entries[2].tradeEntries[1].value)
		end)

		it("uses the same key for the same affix on crafted and imported items", function()
			local craftedEntries = affixHelpers.collectAffixes(new("Item"):Item(craftedRingRaw))
			local importedEntries = affixHelpers.collectAffixes(new("Item"):Item(importedRingRaw))
			assert.are.equal(craftedEntries[1].key, importedEntries[1].key)
			assert.are.equal(craftedEntries[2].key, importedEntries[2].key)
		end)

		it("keeps stable keys across repeated collection", function()
			local item = new("Item"):Item(importedRingRaw)
			local first = affixHelpers.collectAffixes(item)
			local second = affixHelpers.collectAffixes(item)
			assert.are.equal(#first, #second)
			for index = 1, #first do
				assert.are.equal(first[index].key, second[index].key)
				assert.are.same(first[index].lines, second[index].lines)
			end
		end)

		it("collects magic item prefixes and suffixes", function()
			local item = new("Item"):Item(magicRingRaw)
			local entries = affixHelpers.collectAffixes(item)

			assert.are.equal(2, #entries)
			assert.are.equal("Prefix", entries[1].affixType)
			assert.are.equal("Suffix", entries[2].affixType)
			assert.are.same({ "+29 to maximum Life" }, entries[1].lines)
			assert.are.same({ "+16% to Fire Resistance" }, entries[2].lines)
		end)

		it("skips disabled explicit lines", function()
			local item = new("Item"):Item(importedRingRaw)
			item.explicitModLines[1].disabled = true
			local entries = affixHelpers.collectAffixes(item)

			assert.are.equal(1, #entries)
			assert.are.same({ "+18% to Fire Resistance" }, entries[1].lines)
		end)

		it("groups hybrid affix lines into one entry", function()
			local item = new("Item"):Item(hybridWandRaw)
			local entries = affixHelpers.collectAffixes(item)

			assert.are.equal(1, #entries)
			assert.are.equal("Prefix", entries[1].affixType)
			assert.are.equal("WandMoreSpellDamageManaHybrid", entries[1].group)
			assert.are.equal(2, #entries[1].lines)
			assert.are.same({ "10% more Spell Damage", "+18 to Maximum Mana" }, entries[1].lines)
			assert.is_true(entries[1].canSearch)
		end)

		it("omits unmatched explicit lines that have no trade stat mapping", function()
			local item = new("Item"):Item([[
Rarity: RARE
Test Ring
Ruby Ring
Implicits: 0
+100 to IQ]])
			local entries = affixHelpers.collectAffixes(item)
			assert.are.same({ }, entries)
		end)

		it("returns an empty list for items without explicit mods", function()
			local item = new("Item"):Item("Rarity: RARE\nTest Ring\nRuby Ring\nImplicits: 0")
			assert.are.same({ }, affixHelpers.collectAffixes(item))
			assert.are.same({ }, affixHelpers.collectAffixes(nil))
		end)
	end)

	describe("buildQueryFilters", function()
		local function entry(key, tradeEntries)
			return { key = key, tradeEntries = tradeEntries, canSearch = #tradeEntries > 0 }
		end

		it("builds min filters for normal stats", function()
			local entries = {
				entry("life", { { tradeIds = { "explicit.stat_1" }, value = 25, invert = false, isOption = false } }),
			}
			local result = affixHelpers.buildQueryFilters(entries, { life = true })
			assert.are.same({
				andFilters = { { id = "explicit.stat_1", value = { min = 25 } } },
				countGroups = { },
			}, result)
		end)

		it("builds max filters for inverted stats", function()
			local entries = {
				entry("inverted", { { tradeIds = { "explicit.stat_2" }, value = 67, invert = true, isOption = false } }),
			}
			local result = affixHelpers.buildQueryFilters(entries, { inverted = true })
			assert.are.same({ { id = "explicit.stat_2", value = { max = -67 } } }, result.andFilters)
		end)

		it("builds exact min/max filters for option stats", function()
			local entries = {
				entry("option", { { tradeIds = { "explicit.stat_3|52" }, value = 52, invert = false, isOption = true } }),
			}
			local result = affixHelpers.buildQueryFilters(entries, { option = true })
			assert.are.same({ { id = "explicit.stat_3|52", value = { min = 52, max = 52 } } }, result.andFilters)
		end)

		it("builds presence-only filters when there is no value", function()
			local entries = {
				entry("flag", { { tradeIds = { "explicit.stat_4" }, value = nil, invert = false, isOption = false } }),
			}
			local result = affixHelpers.buildQueryFilters(entries, { flag = true })
			assert.are.same({ { id = "explicit.stat_4" } }, result.andFilters)
		end)

		it("builds count groups for ambiguous trade ids", function()
			local entries = {
				entry("ambiguous", { { tradeIds = { "explicit.stat_5", "explicit.stat_6" }, value = 10, invert = false, isOption = false } }),
			}
			local result = affixHelpers.buildQueryFilters(entries, { ambiguous = true })
			assert.are.same({ }, result.andFilters)
			assert.are.same({
				{
					type = "count",
					value = { min = 1 },
					filters = {
						{ id = "explicit.stat_5", value = { min = 10 } },
						{ id = "explicit.stat_6", value = { min = 10 } },
					},
				},
			}, result.countGroups)
		end)

		it("merges duplicate trade ids across selected affixes", function()
			local entries = {
				entry("first", { { tradeIds = { "explicit.stat_1" }, value = 10, invert = false, isOption = false } }),
				entry("second", { { tradeIds = { "explicit.stat_1" }, value = 20, invert = false, isOption = false } }),
			}
			local result = affixHelpers.buildQueryFilters(entries, { first = true, second = true })
			assert.are.same({ { id = "explicit.stat_1", value = { min = 20 } } }, result.andFilters)
		end)

		it("ignores unselected entries and handles malformed input", function()
			local entries = {
				entry("life", { { tradeIds = { "explicit.stat_1" }, value = 25, invert = false, isOption = false } }),
			}
			assert.are.same({ andFilters = { }, countGroups = { } }, affixHelpers.buildQueryFilters(entries, { }))
			assert.are.same({ andFilters = { }, countGroups = { } }, affixHelpers.buildQueryFilters(nil, nil))
		end)
	end)

	describe("makeAffixKey", function()
		it("is deterministic regardless of template order", function()
			local a = affixHelpers.makeAffixKey("Prefix", "Group", { "+(10-20) to maximum Life" })
			local b = affixHelpers.makeAffixKey("Prefix", "Group", { "+25 to maximum Life" })
			assert.are.equal(a, b)

			local c = affixHelpers.makeAffixKey("Prefix", "Hybrid", { "+(1-2) to A", "+(3-4) to B" })
			local d = affixHelpers.makeAffixKey("Prefix", "Hybrid", { "+(5-6) to B", "+(7-8) to A" })
			assert.are.equal(c, d)
		end)

		it("distinguishes type and group", function()
			local template = { "+# to maximum Life" }
			assert.are_not.equal(
				affixHelpers.makeAffixKey("Prefix", "Life", template),
				affixHelpers.makeAffixKey("Suffix", "Life", template))
			assert.are_not.equal(
				affixHelpers.makeAffixKey("Prefix", "Life", template),
				affixHelpers.makeAffixKey("Prefix", "Other", template))
		end)
	end)

	describe("getEntryTooltipLines", function()
		it("includes affix header, lines, and filter constraint", function()
			local item = new("Item"):Item(craftedRingRaw)
			local entries = affixHelpers.collectAffixes(item)
			local lines = affixHelpers.getEntryTooltipLines(entries[1])
			assert.are.equal("Prefix: Healthy", lines[1])
			assert.are.equal("+29 to maximum Life", lines[2])
			assert.are.equal("Search constraint: min 29", lines[3])
		end)

		it("explains disabled affixes", function()
			local lines = affixHelpers.getEntryTooltipLines({
				affixType = "Prefix",
				name = "Test",
				lines = { "+1 to something" },
				tradeEntries = { },
				canSearch = false,
			})
			assert.are.equal("Prefix: Test", lines[1])
			assert.are.equal("+1 to something", lines[2])
			assert.are.equal("No matching trade stat filter found; this affix cannot be preserved.", lines[3])
		end)
	end)
end)
