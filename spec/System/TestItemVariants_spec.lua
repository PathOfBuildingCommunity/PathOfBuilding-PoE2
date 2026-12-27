describe("Versioned item variants", function()
	local groupedRaw = [[
		Rarity: Unique
		Grouped Test Item
		Gold Ring
		Version: Pre 0.4.0
		Version: Current
		Variant: Life
		Variant: Energy Shield
		Variant: Mana
		Variant: Armour
		Implicits: 0
		{version:1}{variant:1}{group:1,2}{tags:life}+10 to maximum Life
		{version:2}{variant:2}{group:1,2}{tags:defences}+20 to maximum Energy Shield
		{variant:3}{group:1,2}{tags:mana}+30 to maximum Mana
		{variant:4}{group:1,2}{tags:defences}+40 to Armour
	]]
	local ungroupedRaw = [[
		Rarity: Unique
		Ungrouped Variant Test Item
		Gold Ring
		Version: Legacy
		Version: Current
		Selected Variant: 2
		Variant: Life
		Variant: Mana
		Variant: Unreferenced
		Implicits: 0
		{variant:1}{tags:life}+10 to maximum Life
		{variant:2}{tags:mana}+20 to maximum Mana
	]]

	it("defaults to the current version with distinct options from a shared pool", function()
		local item = new("Item"):Item(groupedRaw)
		assert.same({ "Pre 0.4.0", "Current" }, item.versionList)
		assert.equals(2, item.selectedVersion)
		assert.same({ 2, 3 }, item.variantGroupSelections)
		assert.same({ 2, 3, 4 }, item:GetVariantGroupOptions(1, false))
		assert.same({ 2, 4 }, item:GetVariantGroupOptions(1, true))
		assert.equals(0, item.baseModList:Sum("BASE", nil, "Life"))
		assert.equals(20, item.baseModList:Sum("BASE", nil, "EnergyShield"))
		assert.equals(30, item.baseModList:Sum("BASE", nil, "Mana"))
		assert.is_false(item:FindModifierSubstring("life", "Ring 1"))
		assert.is_true(item:FindModifierSubstring("mana", "Ring 1"))
	end)

	it("ignores disabled modifiers in the selected variant groups", function()
		local item = new("Item"):Item(groupedRaw)
		local manaLine
		for _, modLine in ipairs(item.explicitModLines) do
			if modLine.line:find("maximum Mana", 1, true) then
				manaLine = modLine
				break
			end
		end
		assert.is_not_nil(manaLine)
		manaLine.disabled = true
		assert.is_true(item:CheckModLineVariant(manaLine))
		assert.is_false(item:FindModifierSubstring("mana", "Ring 1"))
	end)

	it("keeps an independent variant selection when versions and variants exist", function()
		local item = new("Item"):Item(ungroupedRaw)
		assert.is_true(item:HasIndependentVariants())
		assert.is_false(item:HasVariantGroups())
		assert.equals(2, item.selectedVersion)
		assert.equals(2, item.variant)
		assert.same({ }, item.variantGroupSelections)
		assert.same({ }, item.variantGroups)
		assert.equals(0, item.baseModList:Sum("BASE", nil, "Life"))
		assert.equals(20, item.baseModList:Sum("BASE", nil, "Mana"))
		item:BuildAndParseRaw()
		assert.is_nil(item.raw:find("{group:", 1, true))
		assert.matches("Selected Variant: 2", item.raw, 1, true)
		assert.equals(2, item.variant)
	end)

	it("normalises an invalid independent variant selection", function()
		local item = new("Item"):Item(ungroupedRaw:gsub("Selected Variant: 2", "Selected Variant: 99"))
		assert.equals(3, item.variant)
		assert.matches("Selected Variant: 3", item:BuildRaw(), 1, true)
	end)

	it("keeps ungrouped variants available independently of version", function()
		local item = new("Item"):Item([[
			Rarity: Unique
			Implicit Availability Test
			Gold Ring
			Version: Legacy
			Version: Current
			Variant: Life
			Variant: Mana
			Variant: Always Available
			Implicits: 0
			{version:1}{variant:1}+10 to maximum Life
			{version:2}{variant:2}+20 to maximum Mana
		]])
		assert.equals(3, item.variant)
		item.selectedVersion = 1
		item:NormaliseVariantSelections()
		assert.equals(3, item.variant)
		item.variant = 1
		item:BuildAndParseRaw()
		assert.equals(10, item.baseModList:Sum("BASE", nil, "Life"))
	end)

	it("preserves eligible selections and replaces unavailable selections when changing version", function()
		local item = new("Item"):Item(groupedRaw)
		item.variantGroupSelections = { 3, 2 }
		item.selectedVersion = 1
		item:NormaliseVariantSelections()
		assert.same({ 3, 1 }, item.variantGroupSelections)
		item:BuildAndParseRaw()
		assert.equals(10, item.baseModList:Sum("BASE", nil, "Life"))
		assert.equals(0, item.baseModList:Sum("BASE", nil, "EnergyShield"))
		assert.equals(30, item.baseModList:Sum("BASE", nil, "Mana"))
	end)

	it("round trips selected versions, groups, catalyst tags and ranges", function()
		local item = new("Item"):Item(groupedRaw)
		item.selectedVersion = 1
		item.variantGroupSelections = { 1, 4 }
		item.explicitModLines[1].line = "+(10-20) to maximum Life"
		item.explicitModLines[1].range = 0.25
		item:BuildAndParseRaw()
		assert.matches("Selected Version: 1", item.raw, 1, true)
		assert.matches("Selected Variant Group: 1=1", item.raw, 1, true)
		assert.matches("{version:1}{variant:1}{group:1,2}{tags:life}", item.raw, 1, true)
		local restored = new("Item"):Item(item.raw)
		assert.same({ 1, 4 }, restored.variantGroupSelections)
		assert.same({ "life" }, restored.explicitModLines[1].modTags)
		assert.equals(0.25, restored.explicitModLines[1].range)
		assert.equals(item.baseModList:Sum("BASE", nil, "Life"), restored.baseModList:Sum("BASE", nil, "Life"))
	end)

	it("preserves selection tags on each line of a multiline modifier", function()
		local item = new("Item"):Item([[
			Rarity: Unique
			Multiline Test
			Diamond
			Version: Legacy
			Version: Current
			Variant: Effect
			Implicits: 0
			{version:2}{variant:1}{group:1}100% increased Effect of Jewel Socket Passive Skills
			{version:2}{variant:1}{group:1}containing Corrupted Magic Jewels
		]])
		assert.equals(1, #item.explicitModLines)
		item:BuildAndParseRaw()
		assert.matches("\n{version:2}{variant:1}{group:1}containing Corrupted Magic Jewels", item.raw, 1, true)
		assert.is_nil(item.explicitModLines[1].extra)
	end)

	it("supports groups without versions and sparse group IDs", function()
		local item = new("Item"):Item([[
			Rarity: Unique
			Sparse Test
			Gold Ring
			Variant: Life
			Variant: Mana
			Implicits: 0
			{variant:1}{group:2}+10 to maximum Life
			{variant:2}{group:4}+20 to maximum Mana
		]])
		assert.is_nil(item.selectedVersion)
		assert.same({ [2] = 1, [4] = 2 }, item.variantGroupSelections)
		assert.equals(10, item.baseModList:Sum("BASE", nil, "Life"))
		assert.equals(20, item.baseModList:Sum("BASE", nil, "Mana"))
		item:BuildAndParseRaw()
		assert.same({ [2] = 1, [4] = 2 }, new("Item"):Item(item.raw).variantGroupSelections)
	end)

	it("supports version-only items and clamps invalid saved versions", function()
		local item = new("Item"):Item([[
			Rarity: Unique
			Version Test
			Gold Ring
			Version: Legacy
			Version: Current
			Selected Version: 99
			Implicits: 0
			{version:1}+10 to maximum Life
			{version:2}+20 to maximum Life
		]])
		assert.equals(2, item.selectedVersion)
		assert.equals(20, item.baseModList:Sum("BASE", nil, "Life"))
		item:BuildAndParseRaw()
		assert.equals(20, new("Item"):Item(item.raw).baseModList:Sum("BASE", nil, "Life"))
	end)

	it("applies the selected version's modifier magnitude on the first parse", function()
		local item = new("Item"):Item([[
			Rarity: Unique
			Magnitude Test
			Gold Ring
			Version: Legacy
			Version: Current
			Implicits: 0
			{version:1}{range:0.5}100% increased explicit modifier magnitudes
			{version:2}{range:0.5}200% increased explicit modifier magnitudes
			{tags:life}+(10-10) to maximum Life
		]])
		assert.equals(30, item.baseModList:Sum("BASE", nil, "Life"))
		item.selectedVersion = 1
		item:BuildAndParseRaw()
		assert.equals(20, item.baseModList:Sum("BASE", nil, "Life"))
	end)

	it("selects versioned bases and preserves their tags without variants", function()
		local item = new("Item"):Item([[
			Rarity: Unique
			Base Test
			Version: Legacy
			Version: Current
			Selected Version: 99
			{version:1}Gold Ring
			{version:2}Iron Ring
			Implicits: 0
			+10 to maximum Life
		]])
		assert.equals("Iron Ring", item.baseName)
		item.selectedVersion = 1
		item:BuildAndParseRaw()
		assert.equals("Gold Ring", item.baseName)
		assert.matches("{version:2}Iron Ring", item.raw, 1, true)
		assert.equals("Gold Ring", new("Item"):Item(item.raw).baseName)
	end)

	it("selects grouped bases on the first parse", function()
		local item = new("Item"):Item([[
			Rarity: Unique
			Base Test
			{variant:1}{group:1}Gold Ring
			{variant:2}{group:1}Iron Ring
			Variant: Gold
			Variant: Iron
			Selected Variant Group: 1=99
			Implicits: 0
			+10 to maximum Life
		]])
		assert.equals("Gold Ring", item.baseName)
		assert.equals(10, item.baseModList:Sum("BASE", nil, "Life"))
		item.variantGroupSelections[1] = 2
		item:BuildAndParseRaw()
		assert.equals("Iron Ring", item.baseName)
	end)

	it("selects a base from independent version and variant dimensions", function()
		local item = new("Item"):Item([[
			Rarity: Unique
			Independent Base Test
			{version:1}{variant:1}Gold Ring
			{version:2}{variant:2}Iron Ring
			Version: Legacy
			Version: Current
			Selected Version: 2
			Variant: Gold
			Variant: Iron
			Selected Variant: 2
			Implicits: 0
			+10 to maximum Life
		]])
		assert.equals("Iron Ring", item.baseName)
		item.selectedVersion = 1
		item.variant = 1
		item:BuildAndParseRaw()
		assert.equals("Gold Ring", item.baseName)
	end)

	it("applies grouped rune socket overrides on the first parse", function()
		local item = new("Item"):Item([[
			Rarity: Unique
			Rune Test
			Grand Regalia
			Variant: Weapon
			Variant: Armour
			Implicits: 0
			{variant:1}{group:1}This item gains bonuses from Socketed Items as though it was a Weapon
			{variant:2}{group:1}This item gains bonuses from Socketed Items as though it was Body Armour
		]])
		assert.equals("weapon", item.socketedAugmentTypeOverride)
		item.variantGroupSelections[1] = 2
		item:BuildAndParseRaw()
		assert.equals("body armour", item.socketedAugmentTypeOverride)
	end)

	it("keeps Controlled Metamorphosis radius independent of its version", function()
		local raw
		for _, unique in ipairs(data.uniques.jewel) do
			if unique:match("^Controlled Metamorphosis\n") then
				raw = unique
				break
			end
		end
		assert.is_not_nil(raw)
		assert.is_nil(raw:find("{group:", 1, true))
		local item = new("Item"):Item(raw)
		assert.equals(2, item.selectedVersion)
		assert.equals(4, item.variant)
		assert.same({ }, item.variantGroupSelections)
		assert.equals(0, item.baseModList:Sum("BASE", nil, "ChaosResist"))
		for radius = 1, 8 do
			item.variant = radius
			item.selectedVersion = 2
			item:BuildAndParseRaw()
			local radiusIndex = item.jewelData.radiusIndex
			assert.is_not_nil(radiusIndex)
			item.selectedVersion = 1
			item:BuildAndParseRaw()
			assert.equals(radiusIndex, item.jewelData.radiusIndex)
			assert.equals(radiusIndex, item.jewelRadiusIndex)
			assert.is_true(item.baseModList:Sum("BASE", nil, "ChaosResist") < 0)
			assert.equals(radius, new("Item"):Item(item.raw).variant)
		end
	end)

	describe("item editor", function()
		before_each(newBuild)

		it("shows independent version and variant dropdowns", function()
			build.itemsTab:CreateDisplayItemFromRaw(ungroupedRaw)
			local controls = build.itemsTab.controls
			assert.is_true(controls.displayItemVersion:IsShown())
			assert.is_true(controls.displayItemVariant:IsShown())
			assert.is_nil(controls.displayItemVariant.variantGroupId)
			assert.equals(3, #controls.displayItemVariant.list)
			assert.equals("Mana", controls.displayItemVariant.list[2])
			controls.displayItemVariant:SetSel(1)
			assert.equals(1, build.itemsTab.displayItem.variant)
			assert.equals(10, build.itemsTab.displayItem.baseModList:Sum("BASE", nil, "Life"))
			controls.displayItemVersion:SetSel(1)
			assert.equals(1, build.itemsTab.displayItem.variant)
			assert.equals(10, build.itemsTab.displayItem.baseModList:Sum("BASE", nil, "Life"))
			assert.is_nil(build.itemsTab.displayItem.raw:find("{group:", 1, true))
			local tooltip = new("Tooltip"):Tooltip()
			build.itemsTab:AddItemTooltip(tooltip, build.itemsTab.displayItem, nil, true)
			local text = ""
			for _, line in ipairs(tooltip.lines) do
				text = text .. (line.text or "") .. "\n"
			end
			assert.matches("Version: Legacy", text, 1, true)
			assert.matches("Variant: Life", text, 1, true)
		end)

		it("updates reusable pools when changing version or selection", function()
			build.itemsTab:CreateDisplayItemFromRaw(groupedRaw)
			local controls = build.itemsTab.controls
			local version = controls.displayItemVersion
			local group1 = controls.displayItemVariant
			local group2 = controls.displayItemAltVariant
			assert.is_true(version:IsShown())
			assert.equals(2, version.selIndex)
			assert.equals("Energy Shield", group1.list[1].label)
			assert.equals("Mana", group2.list[1].label)
			group2:SetSel(2)
			group1:SetSel(2)
			assert.same({ 3, 4 }, build.itemsTab.displayItem.variantGroupSelections)
			version:SetSel(1)
			assert.same({ 3, 4 }, build.itemsTab.displayItem.variantGroupSelections)
			assert.equals("Life", group1.list[1].label)
			assert.equals("Life", group2.list[1].label)
			local tooltip = new("Tooltip"):Tooltip()
			build.itemsTab:AddItemTooltip(tooltip, build.itemsTab.displayItem, nil, true)
			local text = ""
			for _, line in ipairs(tooltip.lines) do
				text = text .. (line.text or "") .. "\n"
			end
			assert.matches("Version: Pre 0.4.0", text, 1, true)
			assert.matches("Variants: Mana, Armour", text, 1, true)
		end)

		it("disables exhausted pools and restores legacy controls", function()
			build.itemsTab:CreateDisplayItemFromRaw([[
				Rarity: Unique
				Exhausted Pool
				Gold Ring
				Variant: Life
				Implicits: 0
				{variant:1}{group:1,2}+10 to maximum Life
			]])
			local controls = build.itemsTab.controls
			assert.is_true(controls.displayItemAltVariant:IsShown())
			assert.is_false(controls.displayItemAltVariant:IsEnabled())
			assert.equals("No available variants", controls.displayItemAltVariant.list[1].label)
			assert.equals(10, build.itemsTab.displayItem.baseModList:Sum("BASE", nil, "Life"))
			build.itemsTab:CreateDisplayItemFromRaw([[
				Rarity: Unique
				Legacy Test
				Gold Ring
				Variant: Life
				Variant: Mana
				Implicits: 0
				{variant:1}+10 to maximum Life
				{variant:2}+20 to maximum Mana
			]])
			assert.is_false(controls.displayItemVersion:IsShown())
			assert.is_true(controls.displayItemVariant:IsEnabled())
			assert.is_falsy(controls.displayItemAltVariant:IsShown())
			controls.displayItemVariant:SetSel(1)
			assert.equals(10, build.itemsTab.displayItem.baseModList:Sum("BASE", nil, "Life"))
		end)

		it("hides inactive groups and restores their selections when changing version", function()
			build.itemsTab:CreateDisplayItemFromRaw([[
				Rarity: Unique
				Changing Pools
				Gold Ring
				Version: Legacy
				Version: Current
				Variant: Life
				Variant: Mana
				Variant: Armour
				Implicits: 0
				{version:1}{variant:1}{group:2}+10 to maximum Life
				{version:2}{variant:2}{group:4}+20 to maximum Mana
				{variant:3}{group:7}+30 to Armour
			]])
			local controls = build.itemsTab.controls
			assert.equals(4, controls.displayItemVariant.variantGroupId)
			assert.equals(7, controls.displayItemAltVariant.variantGroupId)
			controls.displayItemVersion:SetSel(1)
			assert.equals(2, controls.displayItemVariant.variantGroupId)
			assert.equals(7, controls.displayItemAltVariant.variantGroupId)
			assert.equals("Life", controls.displayItemVariant.list[1].label)
			controls.displayItemVersion:SetSel(2)
			assert.equals(4, controls.displayItemVariant.variantGroupId)
			assert.equals("Mana", controls.displayItemVariant.list[1].label)
			assert.equals(2, build.itemsTab.displayItem.variantGroupSelections[4])
		end)

		it("saves and loads group selections in build XML", function()
			build.itemsTab:CreateDisplayItemFromRaw(groupedRaw)
			local item = build.itemsTab.displayItem
			item.selectedVersion = 1
			item.variantGroupSelections = { 4, 1 }
			item:BuildAndParseRaw()
			build.itemsTab:AddDisplayItem()
			local xml = { }
			build.itemsTab:Save(xml)
			newBuild()
			build.itemsTab:Load(xml)
			local restored = build.itemsTab.items[build.itemsTab.itemOrderList[1]]
			assert.equals(1, restored.selectedVersion)
			assert.same({ 4, 1 }, restored.variantGroupSelections)
			assert.equals(10, restored.baseModList:Sum("BASE", nil, "Life"))
		end)
	end)

	describe("Base Variant selection (separate from mod variants)", function()
		it("requires both base and ordinary mod variant selections to match", function()
			local item = new("Item"):Item([[
				Rarity: Unique
				Combined Tag Test
				{base:1}Gold Ring
				{base:2}Iron Ring
				Base Variant: Gold
				Base Variant: Iron
				Selected Base Variant: 1
				Variant: Life
				Variant: Mana
				Selected Variant: 2
				Implicits: 0
				{base:1}{variant:1}+10 to maximum Life
				{base:1}{variant:2}+20 to maximum Mana
			]])
			assert.equals(0, item.baseModList:Sum("BASE", nil, "Life"))
			assert.equals(20, item.baseModList:Sum("BASE", nil, "Mana"))

			item.variant = 1
			item:BuildAndParseRaw()
			assert.equals(10, item.baseModList:Sum("BASE", nil, "Life"))
			assert.equals(0, item.baseModList:Sum("BASE", nil, "Mana"))

			item.selectedBase = 2
			item:BuildAndParseRaw()
			assert.equals(0, item.baseModList:Sum("BASE", nil, "Life"))
			assert.equals(0, item.baseModList:Sum("BASE", nil, "Mana"))
		end)

		it("selects a base independently from an independent variant", function()
			local item = new("Item"):Item([[
				Rarity: Unique
				Base Variant Independent Test
				{base:1}Gold Ring
				{base:2}Iron Ring
				Base Variant: Gold
				Base Variant: Iron
				Selected Base Variant: 2
				Variant: Life
				Variant: Mana
				Selected Variant: 2
				Implicits: 0
				{variant:1}+10 to maximum Life
				{variant:2}+20 to maximum Mana
			]])
			assert.equals("Iron Ring", item.baseName)
			assert.equals(0, item.baseModList:Sum("BASE", nil, "Life"))
			assert.equals(20, item.baseModList:Sum("BASE", nil, "Mana"))

			-- Changing the mod variant does not affect the selected base
			item.variant = 1
			item:BuildAndParseRaw()
			assert.equals("Iron Ring", item.baseName)
			assert.equals(10, item.baseModList:Sum("BASE", nil, "Life"))

			-- Changing the base variant does not affect the selected mod variant
			item.selectedBase = 1
			item:BuildAndParseRaw()
			assert.equals("Gold Ring", item.baseName)
			assert.equals(10, item.baseModList:Sum("BASE", nil, "Life"))

			assert.matches("Base Variant: Gold", item.raw, 1, true)
			assert.matches("Base Variant: Iron", item.raw, 1, true)
			assert.matches("Selected Base Variant: 1", item.raw, 1, true)
			assert.matches("{base:1}Gold Ring", item.raw, 1, true)
			assert.matches("{base:2}Iron Ring", item.raw, 1, true)

			local restored = new("Item"):Item(item.raw)
			assert.equals("Gold Ring", restored.baseName)
			assert.equals(1, restored.variant)
		end)

		it("selects a base independently from the selected version", function()
			local item = new("Item"):Item([[
				Rarity: Unique
				Versioned Base Variant Test
				{version:1}{base:1}Gold Ring
				{version:1}{base:2}Iron Ring
				{version:2}Ruby Ring
				Version: Legacy
				Version: Current
				Selected Version: 1
				Base Variant: Gold
				Base Variant: Iron
				Selected Base Variant: 2
				Implicits: 0
				{version:1}+10 to maximum Life
				{version:2}+20 to maximum Life
			]])
			assert.equals("Iron Ring", item.baseName)
			assert.equals(10, item.baseModList:Sum("BASE", nil, "Life"))

			-- Changing the base variant does not affect the selected version's mods
			item.selectedBase = 1
			item:BuildAndParseRaw()
			assert.equals("Gold Ring", item.baseName)
			assert.equals(10, item.baseModList:Sum("BASE", nil, "Life"))

			-- A version without per-base lines falls back to its one base regardless of the base variant selection
			item.selectedVersion = 2
			item:BuildAndParseRaw()
			assert.equals("Ruby Ring", item.baseName)
			assert.equals(20, item.baseModList:Sum("BASE", nil, "Life"))

			item.selectedVersion = 1
			item:BuildAndParseRaw()
			assert.matches("{base:1}{version:1}Gold Ring", item.raw, 1, true)
			assert.matches("Selected Base Variant: 1", item.raw, 1, true)

			local restored = new("Item"):Item(item.raw)
			assert.equals("Gold Ring", restored.baseName)
			assert.equals(1, restored.selectedVersion)
		end)

		it("selects a base independently from grouped variants", function()
			local item = new("Item"):Item([[
				Rarity: Unique
				Grouped Base Variant Test
				{base:1}Gold Ring
				{base:2}Iron Ring
				Base Variant: Gold
				Base Variant: Iron
				Selected Base Variant: 2
				Variant: Life
				Variant: Mana
				Implicits: 0
				{variant:1}{group:1}+10 to maximum Life
				{variant:2}{group:1}+20 to maximum Mana
			]])
			assert.equals("Iron Ring", item.baseName)
			assert.same({ 1 }, item.variantGroupSelections)
			assert.equals(10, item.baseModList:Sum("BASE", nil, "Life"))

			-- Changing the variant group selection does not affect the selected base
			item.variantGroupSelections[1] = 2
			item:BuildAndParseRaw()
			assert.equals("Iron Ring", item.baseName)
			assert.equals(20, item.baseModList:Sum("BASE", nil, "Mana"))

			-- Changing the base variant does not affect the variant group selection
			item.selectedBase = 1
			item:BuildAndParseRaw()
			assert.equals("Gold Ring", item.baseName)
			assert.equals(20, item.baseModList:Sum("BASE", nil, "Mana"))

			assert.matches("{base:1}Gold Ring", item.raw, 1, true)
			assert.matches("Selected Base Variant: 1", item.raw, 1, true)

			local restored = new("Item"):Item(item.raw)
			assert.equals("Gold Ring", restored.baseName)
			assert.same({ 2 }, restored.variantGroupSelections)
		end)
	end)
	describe("unique database runeforging bases", function()
		local function dbItem(key)
			while main.uniqueDB.loading do
				runCallback("OnFrame")
			end
			local entry = main.uniqueDB.list[key]
			assert.is_not_nil(entry)
			return new("Item"):Item(entry.raw)
		end

		it("adds a base variant for each runeforging craft of the item's base", function()
			local item = dbItem("Apron of Emiran, Hermit Garb")
			assert.same({ "Regular Base", "Runeforged", "Runemastered" }, item.baseList)
			assert.equals(1, item.selectedBase)
			assert.equals("Hermit Garb", item.baseName)

			item.selectedBase = 2
			item:BuildAndParseRaw()
			assert.equals("Runeforged Hermit Garb", item.baseName)

			item.selectedBase = 3
			item:BuildAndParseRaw()
			assert.equals("Runemastered Hermit Garb", item.baseName)
		end)

		it("takes the craft base names from the craft data instead of prefixing the original base", function()
			local item = dbItem("Voll's Protector, Plated Vestments")
			assert.same({ "Regular Base", "Runeforged", "Runemastered" }, item.baseList)

			item.selectedBase = 3
			item:BuildAndParseRaw()
			assert.equals("Runemastered Ironclad Vestments", item.baseName)
		end)

		it("offers each same-named craft base and resolves the selected one", function()
			-- Serle's Grit, Duality and Twisted Empyrean have crafts that share implicits and only differ in weapon stats
			for _, key in ipairs({ "Headhunter, Heavy Belt", "Serle's Grit, Kalguuran Forgehammer", "Duality, Warding Quarterstaff", "Twisted Empyrean, Aberrant Sledge" }) do
				local item = dbItem(key)
				local expectedIds = { }
				local seen = { [item.base.id] = true }
				for _, craft in ipairs(data.runeforgingCrafts[item.baseName]) do
					if data.itemBases[craft.baseTypeId] and not seen[craft.baseTypeId] then
						seen[craft.baseTypeId] = true
						table.insert(expectedIds, craft.baseTypeId)
					end
				end
				assert.equals(#expectedIds + 1, #item.baseList)
				for index, expectedId in ipairs(expectedIds) do
					item.selectedBase = index + 1
					item:BuildAndParseRaw()
					assert.equals(expectedId, item.base.id)
					assert.equals(expectedId, new("Item"):Item(item.raw).base.id)
				end
			end
		end)

		it("leaves bases without runeforging crafts alone", function()
			assert.is_nil(data.runeforgingCrafts["Gold Ring"])
			local item = dbItem("Andvarius, Gold Ring")
			assert.is_nil(item.baseList)
			assert.is_nil(item.selectedBase)
			assert.equals("Gold Ring", item.baseName)
		end)

		it("preserves legacy bases when switching versions and crafting choices", function()
			for _, case in ipairs({
				{ "The Surrender, Vaal Tower Shield", "Stone Tower Shield", "Vaal Tower Shield" },
				{ "Voll's Protector, Plated Vestments", "Ironclad Vestments", "Plated Vestments" },
			}) do
				local item = dbItem(case[1])
				local selection = item.versionList and "selectedVersion" or "variant"
				local options = item.versionList or item.variantList
				item[selection] = 1
				item:BuildAndParseRaw()
				assert.equals(case[2], item.baseName)
				item.selectedBase = 3
				item:BuildAndParseRaw()
				assert.matches("Runemastered", item.baseName, 1, true)
				item.selectedBase = 1
				item:BuildAndParseRaw()
				assert.equals(case[2], item.baseName)
				item[selection] = #options
				item:BuildAndParseRaw()
				assert.equals(case[3], item.baseName)
				item.selectedBase = 3
				item:BuildAndParseRaw()
				item.selectedBase = 1
				item:BuildAndParseRaw()
				assert.equals(case[3], item.baseName)
				assert.equals(case[3], new("Item"):Item(item.raw).baseName)
			end
		end)

		it("adds and removes crafted implicits when changing base choices", function()
			local item = dbItem("Wanderlust, Wrapped Sandals")
			for _, baseId in ipairs({ 1, 3, 2, 3, 1 }) do
				item.selectedBase = baseId
				item:BuildAndParseRaw()
				local expectedSpeed = baseId == 3 and 25 or 20
				assert.equals(expectedSpeed, item.baseModList:Sum("INC", nil, "MovementSpeed"))
				assert.equals(expectedSpeed, new("Item"):Item(item.raw).baseModList:Sum("INC", nil, "MovementSpeed"))
			end
		end)

		it("preserves shared base implicits and unique implicits across crafting choices", function()
			local item = new("Item"):Item([[
				Rarity: Unique
				Craft Implicit Test
				Warpick
				Implicits: 2
				+(5-10)% to Critical Damage Bonus
				+17 to maximum Life
			]])
			item.implicitModLines[1].range = 0.2
			itemLib.addRuneforgingBaseVariants(item)
			for _, baseId in ipairs({ 1, 2, 1 }) do
				item.selectedBase = baseId
				item:BuildAndParseRaw()
				assert.equals(17, item.baseModList:Sum("BASE", nil, "Life"))
				local active = { }
				for _, modLine in ipairs(item.implicitModLines) do
					if item:CheckModLineVariant(modLine) then
						active[modLine.line] = true
					end
					if modLine.line == "+(5-10)% to Critical Damage Bonus" then
						assert.equals(0.2, modLine.range)
					end
				end
				assert.is_true(active["+(5-10)% to Critical Damage Bonus"])
				assert.equals(baseId == 2 or nil, active["(30-40)% increased effect of Fully Broken Armour"])
			end
		end)

		it("replaces changed base implicits while preserving unique implicits", function()
			local item = new("Item"):Item([[
				Rarity: Unique
				Craft Implicit Test
				Adorned Coat
				Implicits: 2
				You are Immune to Bleeding
				+17 to maximum Life
			]])
			itemLib.addRuneforgingBaseVariants(item)
			for _, baseId in ipairs({ 1, 3, 1 }) do
				item.selectedBase = baseId
				item:BuildAndParseRaw()
				assert.equals(17, item.baseModList:Sum("BASE", nil, "Life"))
				local active = { }
				for _, modLine in ipairs(item.implicitModLines) do
					if item:CheckModLineVariant(modLine) then
						active[modLine.line] = true
					end
				end
				assert.equals(baseId == 1 or nil, active["You are Immune to Bleeding"])
				assert.equals(baseId == 3 or nil, active["(30-40)% increased Elemental Ailment Threshold"])
			end
		end)

		it("preserves duplicate Mageblood legacies while switching charm slot versions", function()
			local item = dbItem("Mageblood, Utility Belt")
			item.variantAlt = item.variant
			for version, slots in ipairs({ "Has (1-3) Charm Slot", "Has (1-2) Charm Slot" }) do
				item.selectedVersion = version
				item:BuildAndParseRaw()
				item = new("Item"):Item(item.raw)
				assert.equals(version, item.selectedVersion)
				assert.equals(2, item.baseModList:Sum("BASE", nil, "LegacyOfAmethyst"))
				assert.equals(3, item.variantAlt2)
				assert.equals(4, item.variantAlt3)
				local active = { }
				for _, line in ipairs(item.implicitModLines) do
					if line.line:match("Charm Slot") and item:CheckModLineVariant(line) then
						table.insert(active, line.line)
					end
				end
				assert.same({ slots }, active)
			end
		end)

		local function activeLines(item, lines, pattern)
			local active = { }
			for _, line in ipairs(lines) do
				if line.line:match(pattern) and item:CheckModLineVariant(line) then
					table.insert(active, line.line)
				end
			end
			return active
		end

		it("restores Runemastered implicits without duplicating legacy rolls", function()
			for _, case in ipairs({
				{ "Cospri's Will, Assassin Garb", "Movement Speed" },
				{ "Hyrri's Ire, Adorned Coat", "Elemental Ailment Threshold" },
				{ "Sacrosanctum, Corvus Mantle", "to Spirit" },
				{ "Silks of Veneration, Arcane Raiment", "Mana Regeneration Rate" },
				{ "The Coming Calamity, Heroic Armour", "to maximum Life" },
			}) do
				local item = dbItem(case[1])
				local current = #item.versionList
				item.selectedBase = 3
				item:BuildAndParseRaw()
				local expected = { item.base.implicit }
				assert.same(expected, activeLines(item, item.implicitModLines, case[2]), case[1])
				item = new("Item"):Item(item.raw)
				item.selectedVersion = 1
				item:BuildAndParseRaw()
				assert.same(expected, activeLines(item, item.implicitModLines, case[2]), case[1])
				item.selectedVersion, item.selectedBase = current, 1
				item:BuildAndParseRaw()
				assert.same({ }, activeLines(item, item.implicitModLines, case[2]), case[1])
			end
		end)

		it("keeps Raise Shield on the correct Runemastered Eyes of the Runefather base", function()
			local item = dbItem("Eyes of the Runefather, Venerable Defender")
			for _, baseId in ipairs({ 2, 3, 4, 1 }) do
				item.selectedBase = baseId
				item:BuildAndParseRaw()
				local skill = baseId == 2 and "Raise Shield" or "Parry"
				assert.same({ "Grants Skill: " .. skill }, activeLines(item, item.implicitModLines, "^Grants Skill:"))
			end
		end)

		it("keeps implicit and explicit Dexterity separate on Surefooted Sigil", function()
			local item = dbItem("Surefooted Sigil, Jade Amulet")
			for version, dex in ipairs({ "+(5-15) to Dexterity", "+(10-15) to Dexterity" }) do
				item.selectedVersion = version
				item:BuildAndParseRaw()
				assert.same({ "+(10-15) to Dexterity" }, activeLines(item, item.implicitModLines, "Dexterity"))
				assert.same({ dex }, activeLines(item, item.explicitModLines, "Dexterity"))
				assert.equals(version - 1, #activeLines(item, item.explicitModLines, "Agility"))
			end
		end)

		it("keeps the current Reckoning and flask effects implicit", function()
			local hammer = dbItem("Nebuloch, Execratus Hammer")
			assert.equals(1, #activeLines(hammer, hammer.implicitModLines, "Reckoning"))
			hammer.selectedVersion = 1
			hammer:BuildAndParseRaw()
			assert.same({ }, activeLines(hammer, hammer.implicitModLines, "Reckoning"))
			for _, key in ipairs({ "Darkness Enthroned, Fine Belt", "Shavronne's Satchel, Fine Belt", "Midnight Braid, Linen Belt", "Umbilicus Immortalis, Rawhide Belt" }) do
				local item = dbItem(key)
				for version = 1, 2 do
					item.selectedVersion = version
					item:BuildAndParseRaw()
					local pattern = item.baseName == "Fine Belt" and "^Flasks gain" or "Recovery from Flasks$"
					assert.equals(1, #activeLines(item, item.implicitModLines, pattern))
					assert.equals(0, #activeLines(item, item.explicitModLines, pattern))
				end
			end
		end)

		it("preserves legacy poison, critical chance and block rolls", function()
			local ring = dbItem("Icefang Orbit, Iron Ring")
			assert.same({ }, activeLines(ring, ring.explicitModLines, "chance to Poison"))
			ring.selectedVersion = 1
			ring:BuildAndParseRaw()
			assert.same({ "(10-20)% chance to Poison on Hit" }, activeLines(ring, ring.explicitModLines, "chance to Poison"))
			local spear = dbItem("Tangletongue, Forked Spear")
			local shield = dbItem("Redblade Banner, Heraldric Tower Shield")
			for version, range in ipairs({ "(10-20)", "(5-8)", "(4-6)" }) do
				spear.selectedVersion = version
				spear:BuildAndParseRaw()
				shield.selectedVersion = version
				shield:BuildAndParseRaw()
				assert.same({ "+" .. range .. "% to Critical Hit Chance" }, activeLines(spear, spear.explicitModLines, "Critical Hit Chance"))
				assert.same({ (version == 2 and "(10-15)" or "(20-30)") .. "% increased Block chance" }, activeLines(shield, shield.explicitModLines, "Block chance"))
			end
		end)

		it("retains the selected curse while switching between increased and more spell damage", function()
			local item = dbItem("Cursecarver, Acrid Wand")
			item.variant = 3
			for version, damage in ipairs({ "(80-100)% increased Spell Damage", "(34-44)% more Spell Damage" }) do
				item.selectedVersion = version
				item:BuildAndParseRaw()
				item = new("Item"):Item(item.raw)
				assert.same({ damage }, activeLines(item, item.explicitModLines, "Spell Damage"))
				assert.same({ "+4 to Level of Despair Skills" }, activeLines(item, item.explicitModLines, "Level of"))
			end
		end)

		it("keeps the second line of a selected Loreweave modifier", function()
			local item = dbItem("Loreweave, Ornate Ringmail")
			for index, name in ipairs(item.variantList) do
				if name == "Andvarius 1" then
					item.variant = index
					item:BuildAndParseRaw()
					assert.equals(1, #activeLines(item, item.explicitModLines, "Your other Modifiers to Rarity"))
					return
				end
			end
			assert(false, "Loreweave Andvarius option not found")
		end)

		it("keeps both fixed Grip of Kulemak penalties with alternate variants", function()
			local item = dbItem("Grip of Kulemak, Abyssal Signet")
			item.variant = #item.variantList
			item:BuildAndParseRaw()
			assert.same({ "(20-30)% reduced Presence Area of Effect" }, activeLines(item, item.explicitModLines, "reduced Presence"))
			assert.same({ "(20-30)% reduced Light Radius" }, activeLines(item, item.explicitModLines, "reduced Light Radius"))
			assert.equals(1, #item.implicitModLines)
		end)

		it("selects the correct Storm Caster effect for grouped and imported Byrnabas belts", function()
			local item = dbItem("Byrnabas, Wide Belt")
			for variant, element in ipairs({ "Lightning", "Cold" }) do
				item.variantGroupSelections[1] = variant
				item:BuildAndParseRaw()
				item = new("Item"):Item(item.raw)
				local expected = "ByrnabasTornado" .. element .. "Player"
				assert.equals(1, #item.grantedSkills)
				assert.equals(expected, item.grantedSkills[1].skillId)
				local imported = new("Item"):Item("Rarity: Unique\nByrnabas\nWide Belt\nImplicits: 1\nGrants Skill: Level 11 Storm Caster\nCannot be " .. (variant == 1 and "Shocked" or "Chilled"))
				assert.equals(expected, imported.grantedSkills[1].skillId)
			end
			item.selectedVersion = 2
			item:BuildAndParseRaw()
			assert.equals(0, #item.grantedSkills)
		end)

		it("uses the selected Beetlebite base level in both directions and after reload", function()
			local item = dbItem("Beetlebite, Threaded Shoes")
			for version, level in ipairs({ 54, 16 }) do
				item.selectedVersion = version
				item:BuildAndParseRaw()
				assert.equals(level, item.requirements.level)
				item = new("Item"):Item(item.raw)
				assert.equals(level, item.requirements.level)
			end
		end)

		it("can still load a saved shield with the redundant third version", function()
			local item = new("Item"):Item([[
				Rarity: Unique
				The Surrender
				{version:1}Stone Tower Shield
				{version:2,3}Vaal Tower Shield
				Version: Pre 0.4.0
				Version: Pre 1.0.0
				Version: Current
				Selected Version: 3
				Implicits: 1
				Grants Skill: Raise Shield
			]])
			assert.equals(3, item.selectedVersion)
			item.selectedVersion = 2
			item:BuildAndParseRaw()
			assert.equals("Vaal Tower Shield", new("Item"):Item(item.raw).baseName)
		end)

		it("selects each affinity tier independently on Pale Sovereign's Demand", function()
			local item = dbItem("Pale Sovereign's Demand, Diamond")
			local selected = { }
			for group, tier in ipairs({ "Lesser", "Moderate", "Greater" }) do
				local expected = { }
				for id, name in ipairs(item.variantList) do
					if name:match("^" .. tier .. " ") then
						table.insert(expected, id)
						selected[group] = id
					elseif group == 3 and name == "No Greater Affinity" then
						table.insert(expected, id)
					end
				end
				assert.is_not_nil(selected[group])
				assert.same(expected, item:GetVariantGroupOptions(group, false))
			end
			item.variantGroupSelections = copyTable(selected)
			item:BuildAndParseRaw()
			assert.same(selected, new("Item"):Item(item.raw).variantGroupSelections)
		end)

		it("finds renamed uniques without changing the saved title", function()
			local current = dbItem("Vow of Naoma, Wayfarer Jacket")
			local legacy = new("Item"):Item((current.raw:gsub("Vow of Naoma", "The Dancing Mirage")))
			assert.equals("The Dancing Mirage", legacy.title)
			assert.equals(current.name, legacy:GetUniqueDBItem().name)
		end)

		it("does not duplicate shared implicits or augment an item twice", function()
			local item = dbItem("The Surrender, Vaal Tower Shield")
			assert.equals(2, #item.versionList)
			for version = 1, #item.versionList do
				item.selectedVersion = version
				for baseId = 1, #item.baseList do
					item.selectedBase = baseId
					item:BuildAndParseRaw()
					local active = { }
					for _, modLine in ipairs(item.implicitModLines) do
						if modLine.line:match("^Grants Skill: .*Raise Shield$") and item:CheckModLineVariant(modLine) then
							table.insert(active, modLine.line)
						end
					end
					assert.same({ "Grants Skill: Raise Shield" }, active)
				end
			end
			local raw = item.raw
			itemLib.addRuneforgingBaseVariants(item)
			assert.equals(raw, item.raw)
		end)
	end)
end)
