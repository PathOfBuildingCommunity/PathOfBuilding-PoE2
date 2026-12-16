describe("TradeQueryOptions", function()
	local queryOptions = LoadModule("Classes/TradeQueryOptions")

	describe("getSlotKey", function()
		it("keys classic slots by slot name", function()
			assert.are.equal("slot:Ring 1", queryOptions.getSlotKey({ slotName = "Ring 1" }))
		end)

		it("prefers fullName for nested slot rows", function()
			assert.are.equal("slot:Jewel Socket 1", queryOptions.getSlotKey({ slotName = "Jewel 1", fullName = "Jewel Socket 1" }))
		end)

		it("keys active jewel sockets by node id", function()
			assert.are.equal("node:12345", queryOptions.getSlotKey({ slotName = "Jewel 1", nodeId = 12345 }))
		end)

		it("keys unique trade rows separately", function()
			assert.are.equal("unique:Megalomaniac", queryOptions.getSlotKey({ slotName = "Megalomaniac", unique = true }))
		end)

		it("returns an empty key for nil slot tables", function()
			assert.are.equal("", queryOptions.getSlotKey(nil))
		end)
	end)

	describe("getDefaults", function()
		it("enables corrupted mods for normal slots", function()
			local defaults = queryOptions.getDefaults({ slotName = "Ring 1" })
			assert.is_true(defaults.includeCorrupted)
			assert.is_true(defaults.includeMirrored)
			assert.are.equal(1, defaults.augmentBehaviourIdx)
			assert.are.equal("Copy Current", defaults.augmentBehaviour)
			assert.are.equal(1, defaults.anointBehaviourIdx)
			assert.are.equal("Copy Current", defaults.anointBehaviour)
			assert.are.equal(1, defaults.jewelTypeIdx)
			assert.are.equal("", defaults.maxPrice)
			assert.are.equal(1, defaults.maxPriceTypeIdx)
			assert.are.equal("", defaults.maxLevel)
			assert.are.equal("", defaults.sockets)
			assert.are.same({ }, defaults.requiredMods)
			assert.are.same({ }, defaults.blockedMods)
			assert.are.same({ }, defaults.preservedAffixKeys)
		end)

		it("disables corrupted mods for already corrupted slots", function()
			local defaults = queryOptions.getDefaults({ slotName = "Megalomaniac", unique = true, alreadyCorrupted = true })
			assert.is_false(defaults.includeCorrupted)
		end)

		it("returns fresh nested tables on every call", function()
			local first = queryOptions.getDefaults({ slotName = "Ring 1" })
			local second = queryOptions.getDefaults({ slotName = "Ring 1" })
			first.requiredMods[1] = { label = "Life", tradeId = "explicit.stat_1" }
			first.preservedAffixKeys["prefix:1"] = true
			assert.are.same({ }, second.requiredMods)
			assert.are.same({ }, second.preservedAffixKeys)
		end)
	end)

	describe("normalize", function()
		it("fills missing fields from defaults", function()
			local state = queryOptions.normalize({ maxPrice = "15" }, { slotName = "Ring 1" })
			assert.are.equal("15", state.maxPrice)
			assert.are.equal("", state.maxLevel)
			assert.are.equal(1, state.maxPriceTypeIdx)
			assert.is_true(state.includeCorrupted)
			assert.are.equal(1, state.augmentBehaviourIdx)
			assert.are.equal("Copy Current", state.augmentBehaviour)
		end)

		it("deep copies nested selections and affix keys", function()
			local saved = {
				requiredMods = { { label = "+# to Life", tradeId = "explicit.stat_1", value = 50 } },
				blockedMods = { { label = "Thorns", tradeId = "explicit.stat_2" } },
				preservedAffixKeys = { ["suffix:Strength:+ # to strength"] = true, stale = false },
			}
			local state = queryOptions.normalize(saved, { slotName = "Ring 1" })
			assert.are.same(saved.requiredMods, state.requiredMods)
			assert.are.same(saved.blockedMods, state.blockedMods)
			assert.are.same({ ["suffix:Strength:+ # to strength"] = true }, state.preservedAffixKeys)
			state.requiredMods[1].value = 99
			assert.are.equal(50, saved.requiredMods[1].value)
		end)

		it("salvages behavior choices by label or index", function()
			local state = queryOptions.normalize({ augmentBehaviour = "Remove", augmentBehaviourIdx = 1 }, { slotName = "Helmet" })
			assert.are.equal("Remove", state.augmentBehaviour)
			assert.are.equal(3, state.augmentBehaviourIdx)

			local state2 = queryOptions.normalize({ augmentBehaviourIdx = 2 }, { slotName = "Helmet" })
			assert.are.equal("Keep", state2.augmentBehaviour)
			assert.are.equal(2, state2.augmentBehaviourIdx)

			local state3 = queryOptions.normalize({ augmentBehaviourIdx = 99, augmentBehaviour = "bogus" }, { slotName = "Helmet" })
			assert.are.equal("Copy Current", state3.augmentBehaviour)
			assert.are.equal(1, state3.augmentBehaviourIdx)
		end)

		it("keeps corrupted mods disabled for corrupted slots even when saved true", function()
			local state = queryOptions.normalize({ includeCorrupted = true }, { unique = true, alreadyCorrupted = true })
			assert.is_false(state.includeCorrupted)
		end)

		it("converts numeric edit buffers and ignores malformed values", function()
			local state = queryOptions.normalize({ maxPrice = 25, maxLevel = 80, sockets = 3, jewelTypeIdx = 2, jewelSlotNodeId = "42" }, { slotName = "Ring 1" })
			assert.are.equal("25", state.maxPrice)
			assert.are.equal("80", state.maxLevel)
			assert.are.equal("3", state.sockets)
			assert.are.equal(2, state.jewelTypeIdx)
			assert.are.equal(42, state.jewelSlotNodeId)

			local malformed = queryOptions.normalize({ maxPrice = { }, maxLevel = false }, { slotName = "Ring 1" })
			assert.are.equal("", malformed.maxPrice)
			assert.are.equal("", malformed.maxLevel)
		end)

		it("returns defaults when saved state is not a table", function()
			local state = queryOptions.normalize("invalid", { slotName = "Ring 1" })
			assert.are.equal("", state.maxPrice)
			assert.are.same({ }, state.requiredMods)
		end)
	end)

	describe("validateModSelections", function()
		local modList = {
			{ label = "^7+ Add Required Stat" },
			{ label = "^7+# to maximum Life", tradeId = "explicit.stat_1" },
			{ label = "^7+#% to Fire Resistance", tradeId = "explicit.stat_2" },
		}

		it("keeps selections available in the current mod list", function()
			local validated = queryOptions.validateModSelections({
				{ label = "old label", tradeId = "explicit.stat_1", value = 50 },
				{ label = "missing", tradeId = "explicit.stat_999", value = 10 },
				{ label = "fire", tradeId = "explicit.stat_2" },
			}, modList)

			assert.are.equal(2, #validated)
			assert.are.equal("^7+# to maximum Life", validated[1].label)
			assert.are.equal("explicit.stat_1", validated[1].tradeId)
			assert.are.equal(50, validated[1].value)
			assert.are.equal("explicit.stat_2", validated[2].tradeId)
			assert.is_nil(validated[2].value)
		end)

		it("returns an empty list for nil or malformed inputs", function()
			assert.are.same({ }, queryOptions.validateModSelections(nil, modList))
			assert.are.same({ }, queryOptions.validateModSelections({ { tradeId = "explicit.stat_1" } }, nil))
		end)
	end)

	describe("mergeFilters", function()
		it("preserves presence-only filters and upgrades them when a value constraint exists", function()
			local merged = queryOptions.mergeFilters({
				{ id = "explicit.stat_1" },
				{ id = "explicit.stat_1", value = { min = 10 } },
				{ id = "explicit.stat_2", value = { min = 25 } },
				{ id = "explicit.stat_2" },
			})
			assert.are.same({
				{ id = "explicit.stat_1", value = { min = 10 } },
				{ id = "explicit.stat_2", value = { min = 25 } },
			}, merged)
		end)

		it("keeps the stricter minimum and maximum for duplicate ids", function()
			local merged = queryOptions.mergeFilters({
				{ id = "explicit.stat_1", value = { min = 10 } },
				{ id = "explicit.stat_1", value = { min = 25 } },
				{ id = "explicit.stat_1", value = { max = -50 } },
				{ id = "explicit.stat_1", value = { max = -10 } },
			})
			assert.are.same({ { id = "explicit.stat_1", value = { min = 25, max = -50 } } }, merged)
		end)

		it("preserves first-seen filter order", function()
			local merged = queryOptions.mergeFilters({
				{ id = "explicit.stat_2", value = { min = 1 } },
				{ id = "explicit.stat_1", value = { min = 2 } },
				{ id = "explicit.stat_2", value = { min = 3 } },
			})
			assert.are.equal("explicit.stat_2", merged[1].id)
			assert.are.equal("explicit.stat_1", merged[2].id)
			assert.are.equal(3, merged[1].value.min)
		end)

		it("ignores empty value tables and does not mutate inputs", function()
			local input = {
				{ id = "explicit.stat_1", value = { min = 10 } },
				{ id = "explicit.stat_1", value = { } },
			}
			local merged = queryOptions.mergeFilters(input)
			assert.are.same({ { id = "explicit.stat_1", value = { min = 10 } } }, merged)
			assert.are.equal(10, input[1].value.min)
			assert.are.same({ }, input[2].value)
		end)

		it("returns an empty list for malformed input", function()
			assert.are.same({ }, queryOptions.mergeFilters(nil))
			assert.are.same({ }, queryOptions.mergeFilters({ "invalid" }))
		end)
	end)

	describe("RequestQuery popup", function()
		local affixHelpers = LoadModule("Classes/TradeAffixHelpers")

		local helmetRaw = [[
Rarity: RARE
Test Helm
Rusted Greathelm
Implicits: 0
+25 to maximum Life
+18% to Fire Resistance]]

		local ringRaw = [[
Rarity: RARE
Test Ring
Ruby Ring
Implicits: 0
+25 to maximum Life]]

		local function equipItem(slotName, raw)
			local item = new("Item"):Item(raw)
			build.itemsTab:AddItem(item, true)
			build.itemsTab.slots[slotName]:SetSelItemId(item.id)
			return item
		end

		local function newGenerator()
			local generator = new("TradeQueryGenerator"):TradeQueryGenerator(build.itemsTab.tradeQuery)
			local captured
			generator.StartQuery = function(_, slot, options)
				captured = { slot = slot, options = options }
			end
			return generator, function()
				return captured
			end
		end

		local function openQueryOptions(slotName, slotTbl, statWeights)
			local generator, getCaptured = newGenerator()
			local slot = build.itemsTab.slots[slotName]
			local context = {
				slotTbl = slotTbl or { slotName = slotName },
				controls = { tradeTypeSelection = { selIndex = 1 } },
				row_idx = 1,
			}
			generator:RequestQuery(slot, context, statWeights or { }, function() end)
			return main.popups[1].controls, generator, context, getCaptured
		end

		local function findModSelectionIndex(dropdown)
			for index, entry in ipairs(dropdown.list) do
				if type(entry) == "table" and entry.tradeId then
					return index, entry
				end
			end
		end

		before_each(function()
			newBuild()
		end)

		after_each(function()
			while main.popups[1] do
				main:ClosePopup()
			end
		end)

		it("opens with defaults and saves the full state on Execute", function()
			local item = equipItem("Helmet", helmetRaw)
			local controls, _, _, getCaptured = openQueryOptions("Helmet")

			assert.is_true(controls.includeCorrupted.state)
			assert.is_true(controls.includeMirrored.state)
			assert.are.equal(1, controls.augmentBehaviour.selIndex)
			assert.are.equal("", controls.maxPrice.buf)
			assert.are.equal("", controls.maxLevel.buf)
			assert.are.equal("", controls.sockets.buf)
			assert.is_not_nil(controls.reset)
			assert.is_nil(build.itemsTab.tradeQuery.lastQueryOptionsBySlot["slot:Helmet"])

			controls.includeCorrupted.state = false
			controls.includeMirrored.state = false
			controls.augmentBehaviour:SetSel(2)
			controls.maxPrice:SetText("15", true)
			controls.maxPriceType:SetSel(3)
			controls.maxLevel:SetText("80", true)
			controls.sockets:SetText("2", true)

			local modIndex, modEntry = findModSelectionIndex(controls.modSelector1)
			assert.is_not_nil(modIndex)
			controls.modSelector1:SetSel(modIndex)
			controls.modSelectorMin1:SetText("50", true)

			local blockedIndex, blockedEntry = findModSelectionIndex(controls.modNotSelector1)
			assert.is_not_nil(blockedIndex)
			assert.is_not_nil(blockedEntry)
			controls.modNotSelector1:SetSel(blockedIndex)
			controls.modNotSelectorMin1:SetText("3", true)

			local entries = affixHelpers.collectAffixes(item)
			assert.are.equal(2, #entries)
			controls.affixCheckbox1.state = true
			controls.affixCheckbox1.changeFunc(true)

			controls.generateQuery.onClick()

			local captured = getCaptured()
			assert.is_not_nil(captured)
			assert.is_false(captured.options.includeCorrupted)
			assert.is_false(captured.options.includeMirrored)
			assert.is_true(captured.options.includeRunes)
			assert.are.equal(15, captured.options.maxPrice)
			assert.are.equal("chaos", captured.options.maxPriceType)
			assert.are.equal(80, captured.options.maxLevel)
			assert.are.equal(2, captured.options.sockets)
			assert.are.equal(1, #captured.options.requiredMods)
			assert.are.equal(modEntry.tradeId, captured.options.requiredMods[1].tradeId)
			assert.are.equal(50, captured.options.requiredMods[1].value)
			assert.are.equal(1, #captured.options.blockedMods)
			assert.are.equal(blockedEntry.tradeId, captured.options.blockedMods[1].tradeId)
			assert.are.equal(3, captured.options.blockedMods[1].value)
			assert.are.same({
				{ id = "explicit.stat_3299347043", value = { min = 25 } },
			}, captured.options.preservedAffixes.andFilters)

			local snapshot = build.itemsTab.tradeQuery.lastQueryOptionsBySlot["slot:Helmet"]
			assert.is_not_nil(snapshot)
			assert.is_false(snapshot.includeCorrupted)
			assert.is_false(snapshot.includeMirrored)
			assert.are.equal(2, snapshot.augmentBehaviourIdx)
			assert.are.equal("Keep", snapshot.augmentBehaviour)
			assert.are.equal("15", snapshot.maxPrice)
			assert.are.equal(3, snapshot.maxPriceTypeIdx)
			assert.are.equal("80", snapshot.maxLevel)
			assert.are.equal("2", snapshot.sockets)
			assert.are.equal(modEntry.tradeId, snapshot.requiredMods[1].tradeId)
			assert.are.equal(50, snapshot.requiredMods[1].value)
			assert.are.equal(blockedEntry.tradeId, snapshot.blockedMods[1].tradeId)
			assert.are.equal(3, snapshot.blockedMods[1].value)
			assert.is_true(snapshot.preservedAffixKeys[entries[1].key])

			controls, _, _, _ = openQueryOptions("Helmet")
			assert.is_false(controls.includeCorrupted.state)
			assert.is_false(controls.includeMirrored.state)
			assert.are.equal(2, controls.augmentBehaviour.selIndex)
			assert.are.equal("15", controls.maxPrice.buf)
			assert.are.equal(3, controls.maxPriceType.selIndex)
			assert.are.equal("80", controls.maxLevel.buf)
			assert.are.equal("2", controls.sockets.buf)
			assert.are.equal(2, controls.modSelector1.selIndex)
			assert.are.equal("50", controls.modSelectorMin1.buf)
			assert.are.equal(2, controls.modNotSelector1.selIndex)
			assert.are.equal("3", controls.modNotSelectorMin1.buf)
			assert.is_true(controls.affixCheckbox1.state)
		end)

		it("keeps separate snapshots per slot", function()
			equipItem("Helmet", helmetRaw)
			equipItem("Ring 1", ringRaw)

			local controls = openQueryOptions("Helmet")
			controls.includeMirrored.state = false
			controls.maxPrice:SetText("12", true)
			controls.generateQuery.onClick()

			controls = openQueryOptions("Ring 1")
			assert.is_true(controls.includeMirrored.state)
			assert.are.equal("", controls.maxPrice.buf)
			assert.are.equal(1, controls.modSelector1.selIndex)

			controls = openQueryOptions("Helmet")
			assert.is_false(controls.includeMirrored.state)
			assert.are.equal("12", controls.maxPrice.buf)
		end)

		it("discards edits on Cancel and restores the last executed state", function()
			equipItem("Helmet", helmetRaw)
			local controls = openQueryOptions("Helmet")
			controls.maxPrice:SetText("15", true)
			controls.generateQuery.onClick()

			controls = openQueryOptions("Helmet")
			controls.maxPrice:SetText("99", true)
			controls.includeMirrored.state = false
			controls.cancel.onClick()

			controls = openQueryOptions("Helmet")
			assert.are.equal("15", controls.maxPrice.buf)
			assert.is_true(controls.includeMirrored.state)
		end)

		it("resets all controls to defaults in place without writing the snapshot", function()
			local item = equipItem("Helmet", helmetRaw)
			local controls = openQueryOptions("Helmet")
			controls.includeCorrupted.state = false
			controls.includeMirrored.state = false
			controls.augmentBehaviour:SetSel(3)
			controls.maxPrice:SetText("15", true)
			controls.maxPriceType:SetSel(3)
			controls.maxLevel:SetText("80", true)
			controls.sockets:SetText("2", true)
			local modIndex = findModSelectionIndex(controls.modSelector1)
			controls.modSelector1:SetSel(modIndex)
			controls.modSelectorMin1:SetText("50", true)
			controls.affixCheckbox1.state = true
			controls.affixCheckbox1.changeFunc(true)
			controls.generateQuery.onClick()

			controls = openQueryOptions("Helmet")
			controls.maxPrice:SetText("99", true)
			controls.reset.onClick()

			assert.is_not_nil(main.popups[1])
			assert.are.equal(controls, main.popups[1].controls)
			assert.is_true(controls.includeCorrupted.state)
			assert.is_true(controls.includeMirrored.state)
			assert.are.equal(1, controls.augmentBehaviour.selIndex)
			assert.are.equal("", controls.maxPrice.buf)
			assert.are.equal(1, controls.maxPriceType.selIndex)
			assert.are.equal("", controls.maxLevel.buf)
			assert.are.equal("", controls.sockets.buf)
			assert.are.equal(1, controls.modSelector1.selIndex)
			assert.are.equal("", controls.modSelectorMin1.buf)
			assert.is_false(controls.affixCheckbox1.state)

			-- Reset does not persist until Execute is clicked.
			assert.are.equal("15", build.itemsTab.tradeQuery.lastQueryOptionsBySlot["slot:Helmet"].maxPrice)
			local entries = affixHelpers.collectAffixes(item)
			assert.is_true(build.itemsTab.tradeQuery.lastQueryOptionsBySlot["slot:Helmet"].preservedAffixKeys[entries[1].key])
		end)

		it("keeps the Preserve Affixes section inside the popup bounds", function()
			equipItem("Helmet", helmetRaw)
			local controls = openQueryOptions("Helmet")
			local popup = main.popups[1]
			local popupX, popupY = popup:GetPos()
			local popupWidth, popupHeight = popup:GetSize()
			local section = controls.affixSectionAnchor
			assert.is_not_nil(section)

			local sectionX, sectionY = section:GetPos()
			local sectionWidth, sectionHeight = section:GetSize()
			assert.is_true(sectionX >= popupX)
			assert.is_true(sectionX + sectionWidth <= popupX + popupWidth)
			assert.is_true(sectionY >= popupY)
			assert.is_true(sectionY + sectionHeight <= popupY + popupHeight)

			for index = 1, 2 do
				local checkbox = controls["affixCheckbox" .. index]
				assert.is_not_nil(checkbox)
				local checkboxX = checkbox:GetPos()
				local checkboxWidth = checkbox:GetSize()
				assert.is_true(checkboxX >= popupX)
				assert.is_true(checkboxX + checkboxWidth <= popupX + popupWidth)
			end
		end)

		it("forces corrupted mods off for already corrupted slots", function()
			equipItem("Helmet", helmetRaw)
			build.itemsTab.tradeQuery.lastQueryOptionsBySlot["unique:Megalomaniac"] = {
				includeCorrupted = true,
				includeMirrored = false,
			}
			local controls = openQueryOptions("Helmet", { slotName = "Megalomaniac", unique = true, alreadyCorrupted = true })
			assert.is_false(controls.includeCorrupted.state)
			assert.is_false(controls.includeCorrupted.enabled)
			assert.is_false(controls.includeMirrored.state)
			assert.is_not_nil(controls.reset)
		end)

		it("restores the selected jewel socket for unique jewel searches", function()
			build.itemsTab.sockets = {
				[10] = { nodeId = 10, label = "Jewel Socket A", inactive = false },
				[20] = { nodeId = 20, label = "Jewel Socket B", inactive = false },
			}
			build.itemsTab.build = {
				spec = {
					nodes = {
						[10] = { containJewelSocket = false },
						[20] = { containJewelSocket = false },
					},
				},
			}
			local generator, getCaptured = newGenerator()
			local context = {
				slotTbl = { slotName = "Megalomaniac", unique = true },
				controls = { tradeTypeSelection = { selIndex = 1 } },
				row_idx = 1,
			}
			generator:RequestQuery(nil, context, { }, function() end)
			local controls = main.popups[1].controls
			assert.are.equal(10, controls.jewelSlot:GetSelValue().nodeId)
			controls.jewelSlot:SetSel(2)
			controls.generateQuery.onClick()

			local captured = getCaptured()
			assert.is_not_nil(captured)
			assert.are.equal(20, captured.slot.nodeId)
			assert.are.equal(20, context.slotTbl.selectedJewelNodeId)
			local snapshot = build.itemsTab.tradeQuery.lastQueryOptionsBySlot["unique:Megalomaniac"]
			assert.are.equal(20, snapshot.jewelSlotNodeId)

			local reopenContext = {
				slotTbl = { slotName = "Megalomaniac", unique = true },
				controls = { tradeTypeSelection = { selIndex = 1 } },
				row_idx = 1,
			}
			generator:RequestQuery(nil, reopenContext, { }, function() end)
			controls = main.popups[1].controls
			assert.are.equal(2, controls.jewelSlot.selIndex)
			assert.are.equal(20, controls.jewelSlot:GetSelValue().nodeId)
		end)

		it("validates stale mod selections and affix keys against the current item", function()
			local item = equipItem("Helmet", helmetRaw)
			local entries = affixHelpers.collectAffixes(item)
			build.itemsTab.tradeQuery.lastQueryOptionsBySlot["slot:Helmet"] = {
				requiredMods = { { label = "stale", tradeId = "explicit.stat_999999", value = 10 } },
				blockedMods = { { label = "stale", tradeId = "explicit.stat_999998" } },
				preservedAffixKeys = {
					[entries[1].key] = true,
					["stale:key"] = true,
				},
			}

			local controls = openQueryOptions("Helmet")
			assert.are.equal(1, controls.modSelector1.selIndex)
			assert.are.equal("", controls.modSelectorMin1.buf)
			assert.is_true(controls.affixCheckbox1.state)
		end)

		it("clears snapshots when the items tab loads a build", function()
			build.itemsTab.tradeQuery.lastQueryOptionsBySlot["slot:Helmet"] = { maxPrice = "15" }
			build.itemsTab:Load({ attrib = {} })
			assert.are.same({ }, build.itemsTab.tradeQuery.lastQueryOptionsBySlot)
		end)
	end)
end)
