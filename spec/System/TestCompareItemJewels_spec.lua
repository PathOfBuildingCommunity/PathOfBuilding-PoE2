describe("CompareTab item jewel sockets", function()
	local originalDrawString

	before_each(function()
		newBuild()
		originalDrawString = DrawString
	end)

	after_each(function()
		_G.DrawString = originalDrawString
	end)

	it("lists jewels socketed in items", function()
		local itemsTab = build.itemsTab
		local bodyArmour = new("Item"):Item("Rarity: Rare\nSix Socket Body\nGarment\nSockets: J J")
		itemsTab:AddItem(bodyArmour, true)
		itemsTab.slots["Body Armour"]:SetSelItemId(bodyArmour.id)
		local jewel = new("Item"):Item("Rarity: Rare\nSocketed Gleam\nSapphire\n+10 to Intelligence")
		itemsTab:AddItem(jewel, true)
		itemsTab.slots["Body Armour Jewel Socket 1"]:SetSelItemId(jewel.id)
		itemsTab:PopulateSlots()
		runCallback("OnFrame")

		local compareTab = build.compareTab
		assert.is_true(compareTab:ImportBuild(build:SaveDB("test"), "Copy"))
		compareTab.compareViewMode = "ITEMS"
		local drawnText = { }
		_G.DrawString = function(x, y, align, height, font, text)
			table.insert(drawnText, text)
		end
		compareTab:Draw({ x = 0, y = 0, width = 1600, height = 2000 }, { })
		local allText = table.concat(drawnText, "\n")

		local compareSlots = compareTab:GetActiveCompare().itemsTab.slots
		assert.are.equal("Socketed Gleam", compareTab:GetActiveCompare().itemsTab.items[compareSlots["Body Armour Jewel Socket 1"].selItemId].title)
		assert.truthy(allText:find("Six Socket Body", 1, true))
		assert.truthy(allText:find("Socketed Gleam", 1, true))
		local bodyArmourAt = allText:find("Body Armour:", 1, true)
		local jewelAt = allText:find("Jewel #1:", 1, true)
		local glovesAt = allText:find("Gloves:", 1, true)
		assert.truthy(bodyArmourAt and jewelAt and glovesAt and bodyArmourAt < jewelAt and jewelAt < glovesAt)
		assert.truthy(allText:find("Jewel #2:", 1, true))
		assert.falsy(allText:find("Jewel #3:", 1, true))

		itemsTab.slots["Body Armour"]:SetSelItemId(0)
		itemsTab:PopulateSlots()
		runCallback("OnFrame")
		drawnText = { }
		compareTab:Draw({ x = 0, y = 0, width = 1600, height = 2000 }, { })

		allText = table.concat(drawnText, "\n")
		assert.truthy(allText:find("Socketed Gleam", 1, true))
		assert.truthy(allText:find("Missing slot", 1, true))
	end)
end)
