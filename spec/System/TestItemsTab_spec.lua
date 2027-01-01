describe("TestItemsTab", function()
	before_each(function()
		newBuild()

		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Elementalist Robe
			Energy Shield: 116
			+95 to maximum Life
		]])
		build.itemsTab:AddDisplayItem(true)

		build.itemsTab:CreateDisplayItemFromRaw("New Item\nClasped Sceptre")
		build.itemsTab:AddDisplayItem(true)

		runCallback("OnFrame")
	end)

	it("applies a sixth active charm and caps charm capacity at six", function()
		local itemsTab = build.itemsTab
		local baseFireResist = build.calcsTab.mainOutput.FireResist
		local belt = new("Item"):Item("Rarity: Normal\nRawhide Belt\nImplicits: 1\nHas 7 Charm Slots")
		itemsTab:AddItem(belt)
		build.buildFlag = true
		runCallback("OnFrame")
		assert.is_true(itemsTab.slots["Charm 6"]:IsShown())
		local charmBases = { "Thawing Charm", "Staunching Charm", "Antidote Charm", "Dousing Charm", "Grounding Charm", "Ruby Charm" }
		for index, baseName in ipairs(charmBases) do
			local item = new("Item"):Item("Rarity: Normal\n" .. baseName)
			itemsTab:AddItem(item)
			itemsTab.slots["Charm " .. index].controls.activate.changeFunc(true)
		end
		runCallback("OnFrame")

		assert.are.equal(6, build.calcsTab.calcsOutput.CharmLimit)
		assert.are.equal(0, build.calcsTab.mainOutput.EmptyCharms)
		assert.are.equal(25, build.calcsTab.mainOutput.FireResist - baseFireResist)

		local sixthId = itemsTab.slots["Charm 6"].selItemId
		local smallerBelt = new("Item"):Item("Rarity: Normal\nRawhide Belt\nImplicits: 1\nHas 4 Charm Slots")
		itemsTab:EquipItemInSet(smallerBelt, itemsTab.activeItemSetId)
		runCallback("OnFrame")
		assert.is_true(itemsTab.slots["Charm 4"]:IsShown())
		assert.are.equal(0, build.calcsTab.mainOutput.EmptyCharms)
		assert.is_false(itemsTab.slots["Charm 5"]:IsShown())
		assert.are.equal(0, itemsTab.slots["Charm 5"].selItemId)
		assert.are.equal(0, itemsTab.activeItemSet["Charm 6"].selItemId)
		assert.is_false(itemsTab.slots["Charm 6"].active)
		assert.is_not_nil(itemsTab.items[sixthId])
		assert.are.equal(baseFireResist, build.calcsTab.mainOutput.FireResist)

		itemsTab:Undo()
		build.buildFlag = true
		runCallback("OnFrame")
		assert.are.equal(sixthId, itemsTab.slots["Charm 6"].selItemId)
		assert.are.equal(25, build.calcsTab.mainOutput.FireResist - baseFireResist)

		itemsTab.slots.Belt:SetSelItemId(0)
		build.buildFlag = true
		runCallback("OnFrame")
		assert.is_true(itemsTab.slots["Charm 3"]:IsShown())
		assert.is_false(itemsTab.slots["Charm 4"]:IsShown())
		for index = 1, 6 do
			assert.are.equal(0, itemsTab.slots["Charm " .. index].selItemId)
		end
	end)

	it("computes EmptyCharms before applying per-empty-charm CharmEffect modifiers", function()
		local itemsTab = build.itemsTab
		local baseFireResist = build.calcsTab.mainOutput.FireResist
		local belt = new("Item"):Item("Rarity: Normal\nRawhide Belt\nImplicits: 1\nHas 3 Charm Slots")
		itemsTab:AddItem(belt)
		local rubyCharm = new("Item"):Item("Rarity: Normal\nRuby Charm")
		itemsTab:AddItem(rubyCharm)
		itemsTab.slots["Charm 1"].controls.activate.changeFunc(true)
		build.configTab.input.customMods = "100% increased Effect of Charms for each of your empty Charm slots"
		build.configTab:BuildModList()
		build.buildFlag = true
		runCallback("OnFrame")

		assert.are.equal(3, build.calcsTab.mainOutput.CharmLimit)
		assert.are.equal(2, build.calcsTab.mainOutput.EmptyCharms)
		-- 25% base Fire Resistance * (1 + 2 * 100%) = 75%
		assert.are.equal(75, build.calcsTab.mainOutput.FireResist - baseFireResist)

		-- Filling the remaining two slots drops EmptyCharms to 0 and restores base 25% Fire Resistance.
		itemsTab:AddItem(new("Item"):Item("Rarity: Normal\nThawing Charm"))
		itemsTab:AddItem(new("Item"):Item("Rarity: Normal\nStaunching Charm"))
		build.buildFlag = true
		runCallback("OnFrame")
		assert.are.equal(0, build.calcsTab.mainOutput.EmptyCharms)
		assert.are.equal(25, build.calcsTab.mainOutput.FireResist - baseFireResist)
	end)

	it("colours complete multiline rune modifiers without joining normal and Bonded lines", function()
		local firstLine = { line = "Increases and Reductions to Spell Damage also", bonded = false }
		local continuation = { line = " apply to Attacks", bonded = false }
		local supported = { line = "+10 to maximum Life", bonded = false }
		local function bonded(modLine)
			return { line = modLine.line, bonded = true }
		end
		local blue, red = colorCodes.MAGIC, colorCodes.UNSUPPORTED
		local cases = {
			{ lines = { firstLine, continuation, supported }, colours = { blue, blue, blue } },
			{ lines = { firstLine, continuation }, displayLines = { "First display line", "Continuation display line" }, colours = { blue, blue } },
			{ lines = { bonded(firstLine), bonded(continuation), supported }, colours = { blue, blue, blue } },
			{ lines = { firstLine, bonded(continuation) }, colours = { red, red } },
			{ lines = { bonded(firstLine), continuation }, colours = { red, red } },
			{ lines = { firstLine, supported, bonded(supported), continuation }, colours = { red, blue, blue, red } },
		}
		local comparison = stub(build.itemsTab, "AddModComparisonTooltip")
		for _, case in ipairs(cases) do
			local tooltip = new("Tooltip"):Tooltip()
			local value = { name = "Test Rune", req = 1, lines = { }, modLines = case.lines }
			for _, modLine in ipairs(case.lines) do
				table.insert(value.lines, (modLine.bonded and "Bonded: " or "") .. modLine.line)
			end
			value.lines = case.displayLines or value.lines
			build.itemsTab.controls.displayItemRune1.tooltipFunc(tooltip, "HOVER", 1, value)
			assert.are.equal(#case.lines + 1, #tooltip.lines)
			for index, line in ipairs(value.lines) do
				assert.are.equal(case.colours[index] .. line, tooltip.lines[index + 1].text)
			end
		end
		comparison:revert()
	end)

	it("filters Craft Item bases by label, implicit and charm buff", function()
		build.itemsTab:CraftItem()
		local controls = main.popups[1].controls
		main:ClosePopup()

		local function search(itemType, query)
			local base = controls.base
			base:ResetSearch()
			controls.type:SetSel(isValueInArray(controls.type.list, itemType))
			for char in query:gmatch(".") do
				base:OnSearchChar(char)
			end
			local labels = { }
			for index = 1, base:GetDropCount() do
				labels[index] = base.list[base:DropIndexToListIndex(index)].label
			end
			return labels
		end

		assert.same({ "Ruby Ring" }, search("Ring", "ruby fire resistance"))
		assert.same({ "Thawing Charm" }, search("Charm", "immune to freeze"))
		assert.same({ "Runeforged Ornate Buckler (Level 65)", "Runeforged Ornate Buckler (Level 54)" }, search("Buckler: Evasion", "runeforged ornate buckler"))
		assert.same({ "Runeforged Ornate Buckler (Level 54)" }, search("Buckler: Evasion", "runeforged ornate buckler level 54 parry"))
	end)

	describe("Crafted affix limits", function()
		local cannon = [[Rarity: RARE
Test Cannon
Trarthan Cannon
Crafted: true
Sockets: S S
]]
		local serle = "Serle's Triumph"
		local dexId, dexLine = "Dexterity4", "+20 to Dexterity"
		local tab, controls

		before_each(function()
			tab = build.itemsTab
			controls = tab.controls
		end)

		local function preview(extra)
			tab:CreateDisplayItemFromRaw(cannon .. (extra or ""), true)
			return tab.displayItem
		end

		local function selectRune(name)
			local control = controls.displayItemRune2
			for index, rune in ipairs(control.list) do
				if rune.name == name then
					control:SetSel(index)
					return
				end
			end
			error("Rune not offered: " .. name)
		end

		local function affixIndex(control, modId)
			for index, entry in ipairs(control.list) do
				if type(entry) == "table" and entry.modList and isValueInArray(entry.modList, modId) then
					return index
				end
			end
		end

		local function selectAffix(control, modId)
			local index = affixIndex(control, modId)
			assert.is_not_nil(index)
			control:SetSel(index)
		end

		local function explicitLine(item, text)
			for _, modLine in ipairs(item.explicitModLines) do
				if modLine.line == text then
					return modLine
				end
			end
		end

		local function dexterityFrom(item)
			local calculate = build.calcsTab:GetMiscCalculator()
			local slot = item:GetPrimarySlot()
			item:BuildModList()
			return calculate({ repSlotName = slot, repItem = item }).Dex - calculate({ repSlotName = slot }).Dex
		end

		it("keeps saved affixes visible but prevents adding another roll from the same family", function()
			tab:CreateDisplayItemFromRaw([[Rarity: RARE
Test Amulet
Crimson Amulet
Crafted: true
Suffix: GlobalSpellGemsLevel3
Suffix: GlobalProjectileSkillGemLevel3
]], true)
			local first, second = controls.displayItemAffix4, controls.displayItemAffix5
			local spell, projectile = "GlobalSpellGemsLevel3", "GlobalProjectileSkillGemLevel3"
			assert.are.equal(first.selIndex, affixIndex(first, spell))
			assert.are.equal(second.selIndex, affixIndex(second, projectile))

			second:SetSel(1) -- None
			assert.is_nil(affixIndex(second, projectile))
			assert.is_not_nil(affixIndex(second, "Strength1"))
			assert.is_not_nil(affixIndex(first, projectile))

			first:SetSel(1)
			assert.is_not_nil(affixIndex(second, projectile))
		end)

		it("excludes shared families between corruption slots independently of normal affixes", function()
			tab:CreateDisplayItemFromRaw("Rarity: RARE\nTest Staff\nGelid Staff\nCrafted: true\n", true)
			selectAffix(controls.displayItemAffix1, "GlobalSpellGemsLevelTwoHandWeaponPrefix1")
			controls.displayItemCorrupt.onClick()
			local popup = main.popups[1].controls
			local function indexFor(control, mod)
				for i, entry in ipairs(control.list) do
					if entry.mod == mod then
						return i
					end
				end
			end
			local mods = data.itemMods.Corruption
			local cold, chaos = mods.CorruptionGlobalColdSpellGemsLevel1, mods.CorruptionGlobalChaosSpellGemsLevel1
			popup.enchant1:SetSel(indexFor(popup.enchant1, cold))
			assert.is_nil(indexFor(popup.enchant2, chaos))
			assert.is_not_nil(indexFor(popup.enchant2, mods.CorruptionIncreasedCastSpeed1))
			popup.enchant1:SetSel(1)
			popup.enchant2:SetSel(indexFor(popup.enchant2, chaos))
			assert.is_nil(indexFor(popup.enchant1, cold))
			main:ClosePopup()
		end)

		local function cannonWithFourthSuffix()
			local item = preview()
			selectRune(serle)
			assert.are.equal(7, item.affixLimit)
			assert.are.equal(4, item.suffixes.limit)
			selectAffix(controls.displayItemAffix7, dexId)
			assert.are.equal(dexId, item.suffixes[4].modId)
			assert.is_not_nil(explicitLine(item, dexLine))
			return item
		end

		local cases = {
			{
				name = "removing the rune",
				shrink = function() selectRune("None") end,
			},
			{
				name = "replacing the rune",
				shrink = function() selectRune("Perfect Iron Rune") end,
			},
			{
				name = "disabling the rune modifier",
				shrink = function(item) tab:ToggleDisplayItemModLine(item.runeModLines[1]) end,
				restore = function(item) tab:ToggleDisplayItemModLine(item.runeModLines[1]) end,
			},
			{
				name = "reducing the socket count",
				shrink = function() controls.displayItemSocketRuneEdit:SetText(1, true) end,
				restore = function()
					controls.displayItemSocketRuneEdit:SetText(2, true)
					selectRune(serle)
				end,
			},
		}
		for _, case in ipairs(cases) do
			it("trims the fourth suffix after " .. case.name, function()
				local item = cannonWithFourthSuffix()
				assert.are.equal(20, dexterityFrom(item))
				for index = 4, 6 do
					assert.is_nil(affixIndex(controls["displayItemAffix" .. index], dexId))
				end

				case.shrink(item)
				assert.are.equal(6, item.affixLimit)
				assert.is_nil(item.suffixes[4])
				assert.is_false(controls.displayItemAffix7:IsShown())
				assert.is_nil(explicitLine(item, dexLine))
				assert.are.equal(0, dexterityFrom(item))
				for index = 4, 6 do
					assert.is_not_nil(affixIndex(controls["displayItemAffix" .. index], dexId))
				end

				selectAffix(controls.displayItemAffix4, dexId)
				if case.restore then
					case.restore(item)
				else
					selectRune(serle)
				end
				assert.are.equal(7, item.affixLimit)
				assert.are.equal(dexId, item.suffixes[1].modId)
				assert.are.equal("None", item.suffixes[4].modId)
				assert.are.equal("None", controls.displayItemAffix7:GetSelValue())
				item:Craft()
				assert.are.equal(20, dexterityFrom(item))
			end)
		end

		it("round-trips the fourth suffix in build XML only while it fits", function()
			local function reload(item)
				tab:AddDisplayItem(true)
				local xml = assert(build:SaveDB("Crafted affix limits"))
				loadBuildFromXML(xml)
				tab = build.itemsTab
				controls = tab.controls
				local saved = assert(tab.items[item.id])
				tab:SetDisplayItem(saved)
				return saved, xml
			end

			local item = cannonWithFourthSuffix()
			local roll = item.suffixes[4].range
			item = reload(item)
			assert.are.equal(7, item.affixLimit)
			assert.are.equal(dexId, item.suffixes[4].modId)
			assert.are.equal(roll, item.suffixes[4].range)
			assert.is_not_nil(explicitLine(item, dexLine))

			selectRune("None")
			local saved, xml = reload(item)
			assert.is_nil(xml:find(dexId, 1, true))
			assert.is_nil(xml:find(dexLine, 1, true))
			assert.are.equal(6, saved.affixLimit)
			assert.is_nil(saved.suffixes[4])
			assert.is_nil(explicitLine(saved, dexLine))
			assert.are.equal(0, dexterityFrom(saved))
			selectRune(serle)
			assert.are.equal("None", controls.displayItemAffix7:GetSelValue())
			assert.are.equal(0, dexterityFrom(saved))
		end)

		it("trims the fourth prefix when its capacity modifier is disabled", function()
			local item = preview("Implicits: 1\n+1 Prefix Modifier allowed")
			assert.are.equal(7, item.affixLimit)
			assert.are.equal(4, item.prefixes.limit)
			selectAffix(controls.displayItemAffix4, "LocalIncreasedPhysicalDamagePercent4")
			local affix = item.prefixes[4]
			local text = itemLib.applyRange(item.affixes[affix.modId][1], affix.range)
			assert.is_not_nil(explicitLine(item, text))

			tab:ToggleDisplayItemModLine(item.implicitModLines[1])
			assert.are.equal(6, item.affixLimit)
			assert.is_nil(item.prefixes[4])
			assert.is_nil(explicitLine(item, text))
			assert.are.equal("suffixes", controls.displayItemAffix4.outputTable)
			tab:ToggleDisplayItemModLine(item.implicitModLines[1])
			assert.are.equal("prefixes", controls.displayItemAffix4.outputTable)
			assert.are.equal("None", controls.displayItemAffix4:GetSelValue())
		end)

		it("preserves custom and surviving fractured mods while trimming a fractured fourth suffix", function()
			local item = preview([[Rune: None
Rune: Serle's Triumph
Suffix: {fractured}{range:1}Strength4
Suffix: None
Suffix: None
Suffix: {fractured}{range:1}Dexterity4
Implicits: 0
{custom}+31 to maximum Life
{custom}{desecrated}+19 to Intelligence]])
			item:Craft()
			assert.is_true(explicitLine(item, dexLine).fractured)

			selectRune("None")
			assert.is_nil(item.suffixes[4])
			assert.is_nil(explicitLine(item, dexLine))
			assert.are.equal("Strength4", item.suffixes[1].modId)
			assert.is_true(item.suffixes[1].fractured)
			assert.is_true(explicitLine(item, "+20 to Strength").fractured)
			assert.is_true(explicitLine(item, "+31 to maximum Life").custom)
			local desecrated = explicitLine(item, "+19 to Intelligence")
			assert.is_true(desecrated.custom)
			assert.is_true(desecrated.desecrated)
		end)

		for _, extraSuffixes in ipairs({ 1, 3 }) do
			local total = 9 + extraSuffixes
			it("exposes all " .. total .. " crafted affix rows", function()
				local item = preview("Implicits: 2\n+3 Prefix Modifiers allowed\n+" .. extraSuffixes .. " Suffix Modifiers allowed")
				assert.are.equal(total, item.affixLimit)
				local last = controls["displayItemAffix" .. total]
				assert.is_truthy(last:IsShown())
				assert.are.equal("suffixes", last.outputTable)
				assert.are.equal(3 + extraSuffixes, last.outputIndex)
				selectAffix(last, dexId)
				assert.is_truthy(controls["displayItemAffixLabel" .. total]:IsShown())
				assert.is_truthy(controls["displayItemAffixRange" .. total]:IsShown())
				assert.is_not_nil(explicitLine(item, dexLine))
			end)
		end
	end)

	it("clears the rune tooltip when there is no dropdown value", function()
		local tooltip = new("Tooltip"):Tooltip()
		tooltip:AddLine(16, "Previous rune")
		build.itemsTab.controls.displayItemRune1.tooltipFunc(tooltip, "BODY", 1, nil)
		assert.are.equal(0, #tooltip.lines)
	end)

	it("sorts and previews affixes on the edited offhand when another item set uses it as a main hand", function()
		local tab = build.itemsTab
		local mainHand = new("Item"):Item("Rarity: RARE\nStone Fist\nWooden Club\n+30 to Strength")
		local offHand = new("Item"):Item("Rarity: RARE\nEcho Strike\nWooden Club\nCrafted: true")
		tab:AddItem(mainHand, true)
		tab:AddItem(offHand, true)
		tab.activeItemSet.weaponSet = 2
		tab.slots["Weapon 1 Swap"]:SetSelItemId(mainHand.id)
		tab.slots["Weapon 2 Swap"]:SetSelItemId(offHand.id)
		tab:NewItemSet(2, "Other")["Weapon 1"].selItemId = offHand.id
		tab:PopulateSlots()
		build.buildFlag = true
		runCallback("OnFrame")

		tab.controls.itemList:OnSelClick(0, offHand.id, true)
		local sorting = tab.controls.craftingSorting
		sorting:SelByValue("Life", "stat")
		sorting.selFunc()
		local suffix = tab.controls.displayItemAffix4
		assert.is_true(suffix.list[2].sortValue > build.calcsTab.mainOutput.Life)
		local tooltip = new("Tooltip"):Tooltip()
		local popup = main.popups[1]
		main.popups[1] = nil
		suffix.tooltipFunc(tooltip, "HOVER", 2, suffix.list[2])
		main.popups[1] = popup
		local lifeLine = isValueInArrayPred(tooltip.lines, function(line)
			return line.text and line.text:match("%+%d+ Total Life")
		end)
		assert.is_not_nil(lifeLine)

		tab:EditDisplayItemText()
		local controls = main.popups[1].controls
		controls.edit:SetText(controls.edit.buf:gsub("Echo Strike", "Echo Smash"))
		controls.save.onClick()
		assert.are.equal(build.calcsTab.mainOutput.Life, suffix.list[3].sortValue)

		build.viewMode = "ITEMS"
		tab:SetActiveItemSet(2)
		runCallback("OnFrame")
		assert.are.equal(build.calcsTab.mainOutput.Life, suffix.list[3].sortValue)
	end)

	it("uses the calculated weapon set for equipped items and primary slot fallbacks", function()
		local tab = build.itemsTab
		local club = new("Item"):Item("New Item\nWooden Club")
		tab:AddItem(club, true)
		tab.slots["Weapon 1"]:SetSelItemId(club.id)
		tab.slots["Weapon 2 Set 3"]:SetSelItemId(club.id)
		tab.activeItemSet.weaponSet = 3
		build.skillsTab:PasteSocketGroup("Spark 20/0  1")
		local group = build.skillsTab.displayGroup
		build.mainSocketGroup = isValueInArray(build.skillsTab.socketGroupList, group)
		group.set1, group.set2, group.set3 = false, true, true
		build.buildFlag = true
		runCallback("OnFrame")
		assert.are.equal("Weapon 2 Set 3", tab:GetComparisonSlotNameForItem(club))
		assert.are.equal("Weapon 1", tab:GetComparisonSlotNameForItem(club, true))

		group.set3 = false
		build.buildFlag = true
		runCallback("OnFrame")
		assert.are.equal("Weapon 1 Swap", tab:GetComparisonSlotNameForItem(club))
	end)

	it("compares weapons in the skill's assigned set, with Both following the Items tab", function()
		build.skillsTab:PasteSocketGroup("Spark 20/0  1")
		local group = build.skillsTab.displayGroup
		build.mainSocketGroup = isValueInArray(build.skillsTab.socketGroupList, group)
		local staff = new("Item"):Item("New Item\nWrapped Quarterstaff")
		local slots
		build.calcsTab.GetMiscCalculator = function()
			return function(override)
				slots[override.repSlotName] = true
				return { }
			end, { }
		end
		build.AddStatComparesToTooltip = function() end
		local slotOnlyTooltips = main.slotOnlyTooltips
		for _, case in ipairs({
			{ true, true, false, "Weapon 1" },
			{ true, true, true, "Weapon 1 Swap" },
			{ true, false, true, "Weapon 1" },
			{ false, true, false, "Weapon 1 Swap" },
		}) do
			group.set1, group.set2 = case[1], case[2]
			build.itemsTab.activeItemSet.weaponSet = case[3] and 2 or 1
			build.buildFlag = true
			runCallback("OnFrame")
			for _, slotOnly in ipairs({ false, true }) do
				main.slotOnlyTooltips = slotOnly
				slots = { }
				local shownSlot = case[3] and "Weapon 1 Swap" or "Weapon 1"
				build.itemsTab:AddItemTooltip(new("Tooltip"):Tooltip(), staff, slotOnly and shownSlot or nil, true)
				main.slotOnlyTooltips = slotOnlyTooltips
				assert.are.same({ [case[4]] = true }, slots)
				if slotOnly then
					main.slotOnlyTooltips = true
					slots = { }
					build.itemsTab:AddItemTooltip(new("Tooltip"):Tooltip(), new("Item"):Item("New Item\nRuby"), shownSlot .. " Jewel Socket 1", true)
					main.slotOnlyTooltips = slotOnlyTooltips
					assert.are.same({ [case[4] .. " Jewel Socket 1"] = true }, slots)
				end
			end
		end
	end)

	it("keeps item tooltips for socket slots without note buttons", function()
		local item = new("Item"):Item([[Rarity: RARE
Test Jewel
Ruby]])
		build.itemsTab:AddItem(item, true)
		build.itemsTab:PopulateSlots()

		local socket, itemIndex
		for _, candidate in pairs(build.itemsTab.sockets) do
			for index, itemId in ipairs(candidate.items) do
				if itemId == item.id then
					socket, itemIndex = candidate, index
					break
				end
			end
			if socket then break end
		end
		assert.is_not_nil(socket)
		assert.is_nil(socket.controls.noteButton)

		local checkCalled = false
		local clearCalled = false
		local tooltip = {
			Clear = function()
				clearCalled = true
			end,
			CheckForUpdate = function()
				checkCalled = true
				return false
			end,
		}
		local popup = main.popups[1]
		local selControl = build.itemsTab.selControl
		main.popups[1] = nil
		build.itemsTab.selControl = nil
		socket.tooltipFunc(tooltip, "IN", itemIndex, item.id)
		main.popups[1] = popup
		build.itemsTab.selControl = selControl

		assert.is_true(checkCalled)
		assert.is_false(clearCalled)
	end)

	describe("ItemsTab", function()
		describe("NewItemSet", function()
			it("Creates a new item set with specified ID", function()
				local itemSetName = "New Item Set"
				local setId = 2
				build.itemsTab:NewItemSet(setId, itemSetName)

				assert.are.equals(itemSetName, build.itemsTab.itemSets[setId].title)
				assert.are.equals(setId, build.itemsTab.itemSets[setId].id)
			end)

			it("Assigns auto-incremented ID when not specified", function()
				local itemSetName = "Auto ID Item Set"
				local setId1 = build.itemsTab:NewItemSet()
				local setId2 = build.itemsTab:NewItemSet(nil, itemSetName)

				assert.are.equals(2, setId1.id)
				assert.are.equals(3, setId2.id)
				assert.are.equals(itemSetName, build.itemsTab.itemSets[setId2.id].title)
			end)

			it("Adds set to order list", function()
				local newTitle = "New Item"

				build.itemsTab:NewItemSet(nil, newTitle)

				assert.are.equals(2, #build.itemsTab.itemSetOrderList)
				assert.are.equals(2, build.itemsTab.itemSetOrderList[2])
			end)

			it("Sets mod flag when creating new item set", function()
				local newTitle = "New Item"
				build.itemsTab.modFlag = false

				build.itemsTab.modFlag = false

				build.itemsTab:NewItemSet(nil, newTitle)

				assert.is_true(build.itemsTab.modFlag)
			end)

			it("does not copy equipment notes into a new item set", function()
				build.itemsTab.slots.Belt.note = "Active set note"

				local newItemSet = build.itemsTab:NewItemSet(nil, "New Item Set")

				assert.is_nil(newItemSet.Belt.note)
			end)
		end)

		describe("CopyItemSet", function()
			it("Copies an item set with a new name", function()
				local newTitle = "Copied Item Set"
				local newItemSet = build.itemsTab:CopyItemSet(1, newTitle)

				assert.is_not.same(build.itemsTab.itemSets[1], newItemSet)
				assert.are.equals(newTitle, newItemSet.title)
			end)

			it("Returns copied item set with next ID", function()
				local newTitle = "Copied Item"

				local newItemSet = build.itemsTab:CopyItemSet(1, newTitle)

				assert.are.equals(2, newItemSet.id)
			end)

			it("Adds copied item set to order list", function()
				local newTitle = "Copied Item"

				build.itemsTab:CopyItemSet(1, newTitle)

				assert.are.equals(2, #build.itemsTab.itemSetOrderList)
				assert.are.equals(2, build.itemsTab.itemSetOrderList[2])
			end)

			it("Updates the mod flag", function()
				local newTitle = "Copied Item"
				build.itemsTab.modFlag = false

				build.itemsTab:CopyItemSet(1, newTitle)

				assert.is_true(build.itemsTab.modFlag)
			end)
		end)

		describe("RenameItemSet", function()
			it("Renames an item set", function()
				local newTitle = "Renamed Item Set"
				build.itemsTab:RenameItemSet(1, newTitle)

				assert.are.equals(newTitle, build.itemsTab.itemSets[1].title)
			end)

			it("Updates the mod flag", function()
				local newTitle = "Renamed Item"
				build.itemsTab.modFlag = false

				build.itemsTab:RenameItemSet(1, newTitle)

				assert.is_true(build.itemsTab.modFlag)
			end)

			it("Does not error on invalid item set ID", function()
				build.itemsTab.modFlag = false

				build.itemsTab:RenameItemSet(999, "Should Not Error")

				assert.is_false(build.itemsTab.modFlag)
			end)
		end)

		describe("DeleteItemSet", function()
			it("Deletes an item set and removes from order list", function()
				local itemSetName = "Item Set To Delete"
				build.itemsTab:NewItemSet(2, itemSetName)

				build.itemsTab:DeleteItemSet(2, 2)

				assert.is_nil(build.itemsTab.itemSets[2])
				assert.are.equals(1, #build.itemsTab.itemSetOrderList)
			end)

			it("Updates the mod flag", function()
				build.itemsTab:NewItemSet(2, "ToDelete")
				build.itemsTab.modFlag = false

				build.itemsTab:DeleteItemSet(2, 2)

				assert.is_true(build.itemsTab.modFlag)
			end)

			it("allows deletion of the last item set", function()
				local lastConfig = 1

				assert.are.equals(1, #build.itemsTab.itemSetOrderList)
				build.itemsTab:DeleteItemSet(lastConfig, 1)

				assert.are.equals(0, #build.itemsTab.itemSetOrderList)
				assert.is_nil(build.itemsTab.itemSets[lastConfig])
			end)
		end)
	end)

	describe("SetActiveItemSet", function()
		it("Switches to a valid item set", function()
			local itemSetName = "New Item Set"
			build.itemsTab:NewItemSet(2, itemSetName)

			build.itemsTab:SetActiveItemSet(2)

			assert.are.equals(2, build.itemsTab.activeItemSetId)
			assert.are.same(build.itemsTab.itemSets[2], build.itemsTab.activeItemSet)
		end)

		it("Defaults to first item set if invalid ID provided", function()
			build.itemsTab:SetActiveItemSet(999)

			assert.are.equals(1, build.itemsTab.activeItemSetId)
		end)

		it("Sets buildFlag", function()
			local itemSetName = "New Item Set"
			build.itemsTab:NewItemSet(2, itemSetName)

			build.buildFlag = false

			build.itemsTab:SetActiveItemSet(2, true)

			assert.are.equals(2, build.itemsTab.activeItemSetId)
			assert.is_true(build.buildFlag)
		end)
	end)

	describe("ItemSetListControl", function()
		it("adds an imported shared item set to the build once", function()
			local itemSetList = new("ItemSetListControl"):ItemSetListControl(nil, { 0, 0, 300, 200 }, build.itemsTab)

			itemSetList:ReceiveDrag("SharedItemList", { title = "Shared Set", slots = {} })

			assert.are.equals(2, #build.itemsTab.itemSetOrderList)
			assert.are.equals("Shared Set", build.itemsTab.itemSets[build.itemsTab.itemSetOrderList[2]].title)
		end)
	end)

	describe("ItemSetService", function()
		local itemSetService
		before_each(function()
			itemSetService = new("ItemSetService"):ItemSetService(build.itemsTab)
		end)

		describe("NewItemSet", function()
			it("Creates a new item set via service", function()
				local itemSetName = "Service New Item"
				itemSetService:NewItemSet(itemSetName)

				assert.are.equals(2, #build.itemsTab.itemSetOrderList)
				assert.are.equals(itemSetName, build.itemsTab.itemSets[2].title)
			end)

			it("Sets newly created item set as active", function()
				itemSetService:NewItemSet("New From Service")

				assert.are.equals(2, build.itemsTab.activeItemSetId)
			end)

			it("Adds an undo state", function()
				local newTitle = "New Item"

				local undoCountBefore = #build.itemsTab.undo
				itemSetService:NewItemSet(newTitle)

				assert.are.equals(#build.itemsTab.undo, undoCountBefore + 1)
			end)
		end)

		describe("CopyItemSet", function()
			it("Copies a item set via service", function()
				local itemName = "Copied via Service"
				itemSetService:CopyItemSet(1, itemName)
				local setId = build.itemsTab.itemSetOrderList[2]

				assert.are.equals(itemName, build.itemsTab.itemSets[setId].title)
			end)

			it("Sets copied item set as active via service", function()
				itemSetService:NewItemSet("Item")
				itemSetService:CopyItemSet(1, "Service Copy")
				local setId = build.itemsTab.itemSetOrderList[3]

				assert.are.equals(setId, build.itemsTab.activeItemSetId)
			end)

			it("Adds an undo state when copying a item set", function()
				local undoCountBefore = #build.itemsTab.undo
				itemSetService:CopyItemSet(1, "Copied Item")

				assert.are.equals(#build.itemsTab.undo, undoCountBefore + 1)
			end)
		end)

		describe("RenameItemSet", function()
			it("Renames a item set via service", function()
				local itemName = "Original Name"
				itemSetService:NewItemSet(itemName)
				local setId = build.itemsTab.itemSetOrderList[2]

				itemSetService:RenameItemSet(setId, "New Name")

				assert.are.equals("New Name", build.itemsTab.itemSets[setId].title)
			end)

			it("Does not rename non-existent item set", function()
				itemSetService:RenameItemSet(10, "Non-existent")

				assert.is_nil(build.itemsTab.itemSets[10])
			end)

			it("Adds an undo state when renaming", function()
				local itemSetName = "Item To Rename"
				itemSetService:NewItemSet(itemSetName)
				local setId = build.itemsTab.itemSetOrderList[2]

				local undoCountBefore = #build.itemsTab.undo
				itemSetService:RenameItemSet(setId, "Renamed Item")

				assert.are.equals(#build.itemsTab.undo, undoCountBefore + 1)
			end)
		end)

		describe("DeleteItemSet", function()
			it("Deletes a item set via service", function()
				itemSetService:NewItemSet("Service Delete Me")

				itemSetService:DeleteItemSet(2, 2)

				assert.is_nil(build.itemsTab.itemSets[2])
				assert.is_nil(build.itemsTab.itemSetOrderList[2])
			end)


			it("Switches active item set when deleting current", function()
				itemSetService:NewItemSet("Service Delete Me")
				local itemToKeep = 1
				local itemToDelete = 2

				assert.are.equals(itemToDelete, build.itemsTab.activeItemSetId)

				itemSetService:DeleteItemSet(itemToDelete, 2)

				assert.are.equals(itemToKeep, build.itemsTab.activeItemSetId)
			end)

			it("Does not delete last item set via service", function()
				itemSetService:NewItemSet("Last One")

				itemSetService:DeleteItemSet(1, 1)

				assert.are.equals(1, #build.itemsTab.itemSetOrderList)
			end)

			it("Adds an undo state when deleting", function()
				local undoCountBefore = #build.itemsTab.undo
				local undoCountAfterNew = #build.itemsTab.undo
				itemSetService:NewItemSet("Undo Delete Test")

				itemSetService:DeleteItemSet(2, 2)

				assert.are.equals(#build.itemsTab.undo, undoCountBefore + 2)
			end)
		end)

		describe("Integration", function()
			it("Completes a item set lifecycle", function()
				local item1Name = "First Item"
				local item2Name = "Second Item"

				itemSetService:NewItemSet(item1Name)
				assert.are.equals("First Item", build.itemsTab.itemSets[2].title)

				itemSetService:CopyItemSet(2, item2Name)
				assert.are.equals("Second Item", build.itemsTab.itemSets[3].title)
			end)
		end)
	end)

	describe("ItemStateManagement", function()
		local itemSetService

		before_each(function()
			itemSetService = new("ItemSetService"):ItemSetService(build.itemsTab)
		end)

		describe("Item set persistence across switches", function()
			it("Preserves item assignments when switching between item sets", function()
				local itemSetName1 = "Set 1"
				local itemSetName2 = "Set 2"

				itemSetService:NewItemSet(itemSetName1)
				itemSetService:NewItemSet(itemSetName2)

				local setId1 = 2
				local setId2 = 3

				build.itemsTab:SetActiveItemSet(setId1)
				build.itemsTab:EquipItemInSet(build.itemsTab.items[1], setId1)

				build.itemsTab:SetActiveItemSet(setId2)
				build.itemsTab:EquipItemInSet(build.itemsTab.items[2], setId2)

				build.itemsTab:SetActiveItemSet(setId1)
				assert.are.equals(1, build.itemsTab.activeItemSet["Body Armour"].selItemId)

				build.itemsTab:SetActiveItemSet(setId2)
				assert.are.equals(2, build.itemsTab.activeItemSet["Weapon 1"].selItemId)
			end)

			it("Preserves weapon set flags when switching between item sets", function()
				itemSetService:NewItemSet("First Set")
				itemSetService:NewItemSet("Set with Weapon Swap")

				build.itemsTab.activeItemSet.weaponSet = 2

				build.itemsTab:SetActiveItemSet(2)
				assert.are.equals(1, build.itemsTab.activeItemSet.weaponSet)

				build.itemsTab:SetActiveItemSet(3)
				assert.are.equals(2, build.itemsTab.activeItemSet.weaponSet)
			end)

			it("Loads the legacy useSecondWeaponSet flag", function()
				local xml = build:SaveDB("test"):gsub(' weaponSet="%d"', ' useSecondWeaponSet="true"')
				loadBuildFromXML(xml)
				assert.are.equals(2, build.itemsTab.activeItemSet.weaponSet)
			end)

			it("Preserves active slot flags when switching between item sets", function()
				itemSetService:NewItemSet("First Set")
				itemSetService:NewItemSet("Second Set")

				build.itemsTab.slots["Weapon 1"].active = true
				build.itemsTab.activeItemSet["Weapon 1"].active = true

				build.itemsTab:SetActiveItemSet(2)
				assert.is_not.truthy(build.itemsTab.activeItemSet["Weapon 1"].active)

				build.itemsTab:SetActiveItemSet(3)
				assert.is_true(build.itemsTab.activeItemSet["Weapon 1"].active)
			end)
		end)

		describe("Default values", function()
			it("Initializes new item sets with default placeholder states", function()
				assert.is_not_nil(build.itemsTab.itemSets[1])
				assert.is.same(build.itemsTab.itemSets[1]["Weapon 1"], { selItemId = 0 })
			end)

			it("Copies placeholder states when copying item sets", function()
				build.itemsTab.itemSets[1]["Weapon 1"].selItemId = 1

				local newItemSet = build.itemsTab:CopyItemSet(1, "Copy Test")

				assert.are.equals(1, newItemSet["Weapon 1"].selItemId)
			end)
		end)
	end)

	describe("TestCopyAnointsAndAugments", function ()
		before_each(function ()
			newBuild()
		end)

		-- Equips an item into the active item set's appropriate slot
		local function equip(raw)
			local item = new("Item"):Item(raw)
			build.itemsTab:AddItem(item)
			build.itemsTab:EquipItemInSet(item, build.itemsTab.activeItemSetId)
			return item
		end

		describe("Anoints", function ()
			it("copies an anoint from the equipped item onto a new item", function ()
				equip([[
					Rarity: RARE
					Equipped
					Crimson Amulet
					Allocates Serrated Edges (enchant)
				]])

				local newItem = new("Item"):Item([[
					Rarity: RARE
					New
					Azure Amulet
				]])
				build.itemsTab:CopyAnointsAndAugments(newItem, false, false)

				assert.are.equals(1, #newItem.enchantModLines)
			end)

			it("does not overwrite an existing anoint when overwrite is false", function ()
				equip([[
					Rarity: RARE
					Equipped
					Crimson Amulet
					Allocates Serrated Edges (enchant)
				]])

				local newItem = new("Item"):Item([[
					Rarity: RARE
					New
					Azure Amulet
					Allocates Unbound Forces (enchant)
				]])
				build.itemsTab:CopyAnointsAndAugments(newItem, false, false)

				assert.are.equals(1, #newItem.enchantModLines)
				assert.is_not_nil(newItem.enchantModLines[1].line:find("Unbound Forces"))
			end)

			it("overwrites an existing anoint when overwrite is true", function ()
				equip([[
					Rarity: RARE
					Equipped
					Crimson Amulet
					Allocates Serrated Edges (enchant)
				]])

				local newItem = new("Item"):Item([[
					Rarity: RARE
					New
					Azure Amulet
					Allocates Unbound Forces (enchant)
				]])
				build.itemsTab:CopyAnointsAndAugments(newItem, false, true)

				assert.are.equals(1, #newItem.enchantModLines)
				assert.is_not_nil(newItem.enchantModLines[1].line:find("Serrated Edges"))
			end)

			it("does not modify a corrupted item", function ()
				equip([[
					Rarity: RARE
					Equipped
					Crimson Amulet
					Allocates Serrated Edges (enchant)
				]])

				for _, status in ipairs({ "Corrupted", "Mirrored", "Sanctified" }) do
					local newItem = new("Item"):Item(string.format([[
						Rarity: RARE
						New
						Azure Amulet
						%s
					]], status))
					build.itemsTab:CopyAnointsAndAugments(newItem, false, false)

					assert.are.equals(0, #newItem.enchantModLines)
				end
			end)
		end)

		describe("Augments", function ()
			local function darknessEnthroned()
				for _, rawUnique in ipairs(data.uniques.belt) do
					if rawUnique:match("^Darkness Enthroned") then
						return rawUnique
					end
				end
				error("Darkness Enthroned not found")
			end

			local rune = "Greater Robust Rune"

			local existingItemText = string.format([[
					Rarity: RARE
					Equipped
					Stocky Mitts
					Sockets: S
					Rune: %s
				]], rune)

			local newItemText = [[
					Rarity: RARE
					New
					Stocky Mitts
				]]

			it("copies runes from the equipped item when copyAugments is true", function ()
				equip(existingItemText)

				local newItem = new("Item"):Item([[
					Rarity: RARE
					New
					Stocky Mitts
				]])
				build.itemsTab:CopyAnointsAndAugments(newItem, true, false)

				assert.are.equals(rune, newItem.runes[1])
			end)

			it("adds sockets to the new item to fit the copied runes", function ()
				equip(existingItemText)

				local newItem = new("Item"):Item(newItemText)
				assert.are.equals(0, #newItem.sockets)

				build.itemsTab:CopyAnointsAndAugments(newItem, true, false)

				assert.are.equals(1, #newItem.sockets)
			end)

			it("does not copy runes when copyAugments is false", function ()
				equip(existingItemText)

				local newItem = new("Item"):Item(newItemText)
				build.itemsTab:CopyAnointsAndAugments(newItem, false, false)

				assert.are.equals(0, #newItem.sockets)
			end)

			it("does not replace socket bound runes", function ()
				equip(existingItemText)

				local newItem = new("Item"):Item([[
					Rarity: RARE
					Equipped
					Stocky Mitts
					Sockets: S
					Rune: Kolr's Hunt
				]])
				build.itemsTab:CopyAnointsAndAugments(newItem, true, true)
				assert.are.equals(newItem.runes[1], "Kolr's Hunt")

				local newItem = new("Item"):Item([[
					Rarity: RARE
					Equipped
					Stocky Mitts
					Sockets: S S
					Rune: Kolr's Hunt
				]])
				build.itemsTab:CopyAnointsAndAugments(newItem, true, true)
				assert.are.equals(newItem.runes[1], "Kolr's Hunt")
				assert.are.equals(newItem.runes[2], rune)
			end)

			it("replaces runes when overwrite is true", function ()
				equip(existingItemText)

				local newItem = new("Item"):Item([[
					Rarity: RARE
					Equipped
					Stocky Mitts
					Sockets: S S
					Rune: Lesser Robust Rune
				]])
				build.itemsTab:CopyAnointsAndAugments(newItem, true, true)
				assert.are.equals(newItem.runes[1], rune)
				assert.are.equals(newItem.runes[2], "None")
			end)

			it("identifies socket bound runes", function ()
				local item = new("Item"):Item([[
					Rarity: RARE
					Equipped
					Stocky Mitts
					Sockets: S S
					Rune: Kolr's Hunt
					Rune: Lesser Robust Rune
				]])
				local validRunes = build.itemsTab:GetValidRunesForItem(item)

				assert.is_true(build.itemsTab:IsSocketBoundRune(item, item.runes[1], validRunes))
				assert.is_false(build.itemsTab:IsSocketBoundRune(item, item.runes[2], validRunes))
			end)

			it("uses variant socket types for valid augments", function ()
				for _, itemRaw in ipairs({ darknessEnthroned(), data.uniques.body[1] }) do
					local item = new("Item"):Item(itemRaw)
					build.itemsTab:SetDisplayItem(item)
					build.itemsTab.controls.displayItemVariant:SetSel(1) -- Helmet
					item = build.itemsTab.displayItem

					local foundHelmetSoulCore = false
					for _, rune in ipairs(build.itemsTab:GetValidRunesForItem(item)) do
						if rune.name == "Quipolatl's Soul Core of Flow" then
							foundHelmetSoulCore = true
							break
						end
					end
					assert.is_true(foundHelmetSoulCore)

					item.runes[1] = "Quipolatl's Soul Core of Flow"
					item:UpdateRunes()

					assert.are.equals(2, #item.runeModLines)
					assert.are.equals("8% increased Skill Effect Duration", item.runeModLines[1].line)
					assert.are.equals("8% increased Cooldown Recovery Rate", item.runeModLines[2].line)
				end
			end)

			it("restricts augments that cannot be socketed in unique items", function()
				local item = new("Item"):Item("Rarity: UNIQUE\nTest Unique\nSlayer Armour\nSockets: S")
				local validRunes = { }
				for _, rune in ipairs(build.itemsTab:GetValidRunesForItem(item)) do
					validRunes[rune.name] = true
				end

				assert.is_nil(validRunes["Serle's Triumph"])
				assert.is_true(validRunes["Aldur's Legacy"])
			end)

			it("restricts augments that cannot be socketed in jewellery", function()
				local item = new("Item"):Item(darknessEnthroned())
				assert.matches("Darkness Enthroned", item.name, nil, true)
				item.variant = 2 -- Body Armour
				item:BuildModList()
				local validRunes = { }
				for _, rune in ipairs(build.itemsTab:GetValidRunesForItem(item)) do
					validRunes[rune.name] = true
				end

				assert.is_nil(validRunes["Aldur's Legacy"])
				assert.is_true(validRunes["Desert Rune"])
			end)

			it("refreshes valid augments when the item variant changes", function ()
				local item = new("Item"):Item(data.uniques.body[1])
				item.variantGroupSelections[1] = 3 -- Boots
				item:BuildModList()
				build.itemsTab:SetDisplayItem(item)
				assert.is_true(build.itemsTab.displayItem.socketedSoulCoreTypes["boots"])
				assert.is_nil(build.itemsTab.displayItem.socketedSoulCoreTypes["helmet"])

				build.itemsTab.controls.displayItemVariant:SetSel(1) -- Helmet
				assert.is_true(build.itemsTab.displayItem.socketedSoulCoreTypes["helmet"])
				assert.is_nil(build.itemsTab.displayItem.socketedSoulCoreTypes["boots"])

				local foundMaximumRage = false
				for _, rune in ipairs(build.itemsTab.controls.displayItemRune1.list) do
					if rune.name == "Tzamoto's Soul Core of Ferocity" then
						foundMaximumRage = true
						break
					end
				end
				assert.is_true(foundMaximumRage)
			end)

			it("refreshes affix controls when an augment changes affix limits", function ()
				build.itemsTab:CreateDisplayItemFromRaw([[
					Rarity: RARE
					New
					Stocky Mitts
					Crafted: true
					Sockets: S
				]], true)

				local runeControl = build.itemsTab.controls.displayItemRune1
				local serlesIndex
				for index, rune in ipairs(runeControl.list) do
					if rune.name == "Serle's Triumph" then
						serlesIndex = index
						break
					end
				end
				assert.is_not_nil(serlesIndex)
				runeControl:SetSel(serlesIndex)

				local affixControl = build.itemsTab.controls.displayItemAffix7
				assert.are.equals(7, build.itemsTab.displayItem.affixLimit)
				assert.are.equals("suffixes", affixControl.outputTable)
				assert.are.equals("None", affixControl.list[1])
				affixControl.tooltipFunc({ Clear = function() end }, "BODY", affixControl.selIndex, affixControl.list[affixControl.selIndex])
			end)

			it("keeps Darkness Enthroned's socket editor available at zero sockets", function ()
				build.itemsTab:CreateDisplayItemFromRaw([[
					Item Class: Belts
					Rarity: Unique
					Darkness Enthroned
					Fine Belt
					--------
					Sockets: S S
					--------
					This item gains bonuses from Socketed Items as though it was a Helmet
					81% increased effect of Socketed Augment Items
				]], true)

				assert.are.equals(2, build.itemsTab.displayItem.itemSocketCount)
				build.itemsTab.controls.displayItemSocketRuneEdit:SetText(0, true)
				assert.is_true(build.itemsTab.controls.displayItemSocketRune:IsShown())
				build.itemsTab.controls.displayItemSocketRuneEdit:SetText(2, true)
				assert.are.equals(2, build.itemsTab.displayItem.itemSocketCount)
			end)

			it("selects inferred augments from an advanced copy of Darkness Enthroned", function ()
				build.itemsTab:CreateDisplayItemFromRaw([[
					Item Class: Belts
					Rarity: Unique
					Darkness Enthroned
					Fine Belt
					--------
					Requires: Level 62
					--------
					Sockets: S S
					--------
					Item Level: 86
					--------
					+83 to Spirit (rune)
					Other Idols socketed in this item gain the benefits of their Bonded modifiers (rune)
					-1 to Spirit per 2 Levels (rune)
					Bonded: +8% to Quality of all Skills (rune)
					--------
					{ Implicit Modifier }
					Flasks gain 0.17 charges per Second
					{ Implicit Modifier — Charm }
					Has 1(1-3) Charm Slot
					--------
					{ Unique Modifier }
					This item gains bonuses from Socketed Items as though it was a Body Armour — Unscalable Value
					{ Unique Modifier }
					66(50-100)% increased effect of Socketed Augment Items — Unscalable Value
				]], true)

				assert.are.same({ "Rune of the Blossom", "Fox Idol" }, build.itemsTab.displayItem.runes)
				assert.are.equals("Rune of the Blossom", build.itemsTab.controls.displayItemRune1.list[build.itemsTab.controls.displayItemRune1.selIndex].name)
				assert.are.equals("Fox Idol", build.itemsTab.controls.displayItemRune2.list[build.itemsTab.controls.displayItemRune2.selIndex].name)
			end)

			it("deduplicates valid augments by socketed item name", function ()
				local item = new("Item"):Item(data.uniques.body[1])
				item.variantGroupSelections[1] = 4 -- Shield
				item:BuildModList()

				local ticabaCount = 0
				local ticabaRune
				for _, rune in ipairs(build.itemsTab:GetValidRunesForItem(item)) do
					if rune.name == "Soul Core of Ticaba" then
						ticabaCount = ticabaCount + 1
						ticabaRune = rune
					end
				end
				assert.are.equals(1, ticabaCount)
				assert.are.equals(2, #ticabaRune.lines)
				assert.are.equals("Hits against you have 50% reduced Critical Damage Bonus", ticabaRune.lines[1])
				assert.are.equals("Hits against you have 50% reduced Critical Damage Bonus", ticabaRune.lines[2])
				assert.are.same({
					{ line = ticabaRune.lines[1], bonded = false },
					{ line = ticabaRune.lines[2], bonded = false },
				}, ticabaRune.modLines)
			end)

			it("keeps pure Bonded slot entries and uses the regular rune mod as the dropdown label", function ()
				local runeMods = data.itemMods.Runes["Perfect Resolve Rune"]
				assert.are.same({ "Adds 6 to 10 Physical Damage to Attacks", "Adds 5 to 8 Cold damage to Attacks" }, { unpack(runeMods.weapon.bonded) })
				assert.are.same({ "+50 to maximum Energy Shield" }, { unpack(runeMods.wand.bonded) })

				local item = new("Item"):Item([[
					Test Wand
					Runic Fork
				]])

				for _, rune in ipairs(build.itemsTab:GetValidRunesForItem(item)) do
					if rune.name == "Perfect Resolve Rune" then
						assert.are.equals("+15 to Intelligence", rune.label)
						assert.are.equal(#rune.lines, #rune.modLines)
						local bondedLines = { }
						for index, modLine in ipairs(rune.modLines) do
							assert.are.equal((modLine.bonded and "Bonded: " or "") .. modLine.line, rune.lines[index])
							if modLine.bonded then
								table.insert(bondedLines, modLine.line)
							else
								assert.are.equal("+15 to Intelligence", modLine.line)
							end
						end
						assert.are.same({ "+50 to maximum Energy Shield" }, bondedLines)
						return
					end
				end
				assert.fail("Perfect Resolve Rune was not valid for a wand")
			end)
		end)

		it("does nothing when no matching item is equipped", function ()
			local newItem = new("Item"):Item([[
				Rarity: RARE
				New
				Azure Amulet
				+8 to Strength (enchant)
			]])
			build.itemsTab:CopyAnointsAndAugments(newItem, true, false)

			assert.are.equals(1, #newItem.enchantModLines)
		end)
	end)
	describe("TestMartialArtistRunes", function()
		before_each(function()
			newBuild()
		end)

		local function enableSlots()
			build.configTab.input.customMods = "Can tattoo runes onto your body, gaining"
			build.configTab:BuildModList()
			build.buildFlag = true
			runCallback("OnFrame")
		end

		local function selectRune(slotName, runeName)
			enableSlots()
			local slot = build.itemsTab.runeSlots[slotName]
			slot:SelByValue(runeName, "name")
			slot.selFunc(slot.selIndex, slot:GetSelValue())
			build.buildFlag = true
			runCallback("OnFrame")
		end


		it("creates the expected character rune slots", function()
			local expected = {
				"Helmet Rune #1",
				"Body Armour Rune #1",
				"Body Armour Rune #2",
				"Gloves Rune #1",
				"Boots Rune #1",
			}
			for _, slotName in ipairs(expected) do
				assert.is_not_nil(build.itemsTab.runeSlots[slotName])
			end
		end)

		it("only lists global runes that can be socketed in Chakra slots", function()
			local slot = build.itemsTab.runeSlots["Helmet Rune #1"]
			assert.are.equals("None", slot.list[1].label)
			for _, rune in ipairs(slot.list) do
				assert.is_not_nil(rune.mods)
				if rune.name ~= "None" then
					assert.is_true(rune.canSocketInChakraSlots)
				end
			end
		end)

		it("applies a global armour rune's mods to the character", function()
			local baseFireRes = build.calcsTab.mainOutput.FireResistTotal
			selectRune("Helmet Rune #1", "Desert Rune")
			assert.are.equals(baseFireRes + 14, build.calcsTab.mainOutput.FireResistTotal)
		end)

		it("shows character rune attributes in the sidebar breakdown", function()
			selectRune("Boots Rune #1", "Lesser Resolve Rune")
			local intelligenceLine
			for _, line in ipairs(build.controls.statBox.list) do
				if line.breakdown == "Int" then
					intelligenceLine = line
					break
				end
			end

			assert.has_no.errors(function()
				build:SetDisplayStat({ line = intelligenceLine, x = 0, y = 0, width = 300 }, false)
			end)
		end)

		it("calculates a hovered character rune without treating it as an item", function()
			enableSlots()
			local slot = build.itemsTab.runeSlots["Helmet Rune #1"]
			slot:SelByValue("Desert Rune", "name")
			local rune = slot:GetSelValue()
			local calcFunc = build.calcsTab:GetMiscCalculator()

			assert.has_no.errors(function()
				calcFunc({ repSlotName = "Helmet Rune #1", repRune = rune })
			end)
		end)

		it("caches hovered rune calculations until the build changes", function()
			local slot = build.itemsTab.runeSlots["Helmet Rune #1"]
			slot:SelByValue("Desert Rune", "name")
			local rune = slot:GetSelValue()
			slot:SelByValue("None", "name")
			local calcCount = 0
			build.calcsTab.GetMiscCalculator = function()
				return function()
					calcCount = calcCount + 1
					return { }
				end, { }
			end
			build.AddStatComparesToTooltip = function() end

			slot.tooltipFunc(slot.tooltip, "HOVER", 1, rune)
			slot.tooltipFunc(slot.tooltip, "HOVER", 1, rune)
			assert.are.equals(1, calcCount)
			build.outputRevision = build.outputRevision + 1
			slot.tooltipFunc(slot.tooltip, "HOVER", 1, rune)
			assert.are.equals(2, calcCount)
		end)

		it("selecting None applies no rune mods", function()
			local baseFireRes = build.calcsTab.mainOutput.FireResistTotal
			selectRune("Helmet Rune #1", "Desert Rune")
			assert.are.equals(baseFireRes + 14, build.calcsTab.mainOutput.FireResistTotal)
			selectRune("Helmet Rune #1", "None")
			assert.are.equals(baseFireRes, build.calcsTab.mainOutput.FireResistTotal)
		end)

		it("stacks runes from independent character slots", function()
			local baseFireRes = build.calcsTab.mainOutput.FireResistTotal
			selectRune("Helmet Rune #1", "Desert Rune")
			selectRune("Boots Rune #1", "Desert Rune")
			assert.are.equals(baseFireRes + 28, build.calcsTab.mainOutput.FireResistTotal)
		end)

		it("restores rune selections with undo and redo", function()
			build.itemsTab:ResetUndo()
			selectRune("Helmet Rune #1", "Desert Rune")
			assert.are.equals("Desert Rune", build.itemsTab.activeItemSet["Helmet Rune #1"].runeName)

			build.itemsTab:Undo()
			assert.are.equals("None", build.itemsTab.runeSlots["Helmet Rune #1"]:GetSelValue().name)
			assert.are.equals("None", build.itemsTab.activeItemSet["Helmet Rune #1"].runeName)

			build.itemsTab:Redo()
			assert.are.equals("Desert Rune", build.itemsTab.runeSlots["Helmet Rune #1"]:GetSelValue().name)
			assert.are.equals("Desert Rune", build.itemsTab.activeItemSet["Helmet Rune #1"].runeName)
		end)

		it("keeps rune selections with their item set", function()
			selectRune("Helmet Rune #1", "Desert Rune")
			local secondSet = build.itemsTab:NewItemSet(nil, "Second")

			build.itemsTab:SetActiveItemSet(secondSet.id)
			assert.are.equals("None", build.itemsTab.runeSlots["Helmet Rune #1"]:GetSelValue().name)
			selectRune("Helmet Rune #1", "Glacial Rune")

			build.itemsTab:SetActiveItemSet(1)
			assert.are.equals("Desert Rune", build.itemsTab.runeSlots["Helmet Rune #1"]:GetSelValue().name)
			build.itemsTab:SetActiveItemSet(secondSet.id)
			assert.are.equals("Glacial Rune", build.itemsTab.runeSlots["Helmet Rune #1"]:GetSelValue().name)
		end)

		it("saves and loads character rune selections", function()
			selectRune("Helmet Rune #1", "Desert Rune")
			local xml = { }
			build.itemsTab:Save(xml)

			newBuild()
			build.itemsTab:Load(xml)

			assert.are.equals("Desert Rune", build.itemsTab.runeSlots["Helmet Rune #1"]:GetSelValue().name)
			assert.are.equals("Desert Rune", build.itemsTab.activeItemSet["Helmet Rune #1"].runeName)
		end)

		it("ignores plural character socket descriptions", function()
			local mods, extra = modLib.parseMod("2 Body Armour sockets")
			assert.are.same({}, mods)
			assert.is_nil(extra)
		end)

		it("sets the SocketRunesOnCharacter flag when granted by a mod", function()
			assert.is_nil(build.calcsTab.mainEnv.modDB:Flag(nil, "SocketRunesOnCharacter"))

			build.configTab.input.customMods = "Can tattoo runes onto your body, gaining"
			build.configTab:BuildModList()
			build.buildFlag = true
			runCallback("OnFrame")

			assert.truthy(build.calcsTab.mainEnv.modDB:Flag(nil, "SocketRunesOnCharacter"))
		end)

		it("warns when a limited rune exceeds its augment limit", function()
			selectRune("Body Armour Rune #1", "Craiceann's Rune of Warding")
			selectRune("Body Armour Rune #2", "Craiceann's Rune of Warding")

			local warnings = build.controls.warnings.lines
			assert.is_not_nil(warnings)
			assert.equal("You are exceeding augment limit with: Craiceann's Rune of Warding", warnings[1])
		end)

		it("groups runes that share a named augment limit", function()
			selectRune("Helmet Rune #1", "Emergent Protection")
			assert.are.equals("Emergent Protection", build.itemsTab.runeSlots["Helmet Rune #1"]:GetSelValue().name)
			assert.are.equals(0, #build.controls.warnings.lines)

			selectRune("Body Armour Rune #1", "Emergent Vigour")
			assert.are.equals("Emergent Vigour", build.itemsTab.runeSlots["Body Armour Rune #1"]:GetSelValue().name)

			local warnings = build.controls.warnings.lines
			assert.is_not_nil(warnings)
			assert.equal("You are exceeding augment limit with: Emergent Protection, Emergent Vigour", warnings[1])

			selectRune("Body Armour Rune #1", "None")
			assert.are.equals(0, #build.controls.warnings.lines)
		end)

		it("does not group unrelated individually limited runes", function()
			selectRune("Boots Rune #1", "Farrul's Rune of Grace")
			selectRune("Body Armour Rune #1", "Craiceann's Rune of Warding")

			assert.are.equals(0, #build.controls.warnings.lines)
		end)
	end)
	it("keeps mod rolls on items with a rune after reloading the build", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
Item Class: Gloves
Rarity: Unique
Doedre's Tenure
Runemastered Stitched Gloves
--------
Sockets: S
--------
Item Level: 66
--------
50% increased Glory generation (rune)
--------
19(25-15)% reduced Cast Speed
100% increased Spell Damage
+11(10-15) to Intelligence
+26(20-30) to maximum Energy Shield
]], true)
		local item = build.itemsTab.displayItem
		build.itemsTab:AddDisplayItem(true)
		assert.is_true(#item.runeModLines > 0)
		local xml = build:SaveDB("test")
		local ranges = { }
		for i, modLine in ipairs(item.explicitModLines) do
			ranges[i] = modLine.range
		end

		loadBuildFromXML(xml)

		local loaded = build.itemsTab.items[item.id]
		assert.are.equal(#ranges, #loaded.explicitModLines)
		for i, modLine in ipairs(loaded.explicitModLines) do
			assert.are.equal(ranges[i], modLine.range, modLine.line)
		end
	end)
end)
