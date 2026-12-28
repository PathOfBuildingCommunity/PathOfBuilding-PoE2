describe("CompareTab item slot dropdowns", function()
	local items, tab, target, original, other
	local view = { x = 320, y = 40, width = 1600, height = 1800 }

	local function ring(title, life)
		return "Rarity: Rare\n" .. title .. "\nGold Ring\nImplicits: 0\n+" .. life .. " to maximum Life"
	end

	before_each(function()
		newBuild()
		items, tab = build.itemsTab, build.compareTab
		original = new("Item"):Item(ring("Dragon Loop", 30))
		other = new("Item"):Item(ring("Silver Loop", 60))
		items:AddItem(original, true)
		items:AddItem(other, true)
		items.slots["Ring 1"]:SetSelItemId(original.id)
		items:PopulateSlots()
		build.buildFlag = true
		runCallback("OnFrame")
		assert.is_true(tab:ImportBuild(build:SaveDB("test"), "Target"))
		target = tab:GetActiveCompare()
		tab.compareViewMode = "ITEMS"
		tab:Draw(view, {})
	end)

	local function selectItem(side, id)
		local ctrl = tab.controls[side .. "Slot:Ring 1"]
		local index = isValueInArray(ctrl.slot.items, id)
		assert.is_truthy(index)
		ctrl:SetSel(index)
		tab:Draw(view, {})
	end

	it("restores gear after Equip and keeps the other build unchanged", function()
		local undo = #items.undo
		selectItem("compare", other.id)
		assert.are.equal(original.id, items.slots["Ring 1"].selItemId)
		tab:CopyCompareItemToPrimary("Ring 1", target, true)
		tab:Draw(view, {})
		local equipped = items.slots["Ring 1"].selItemId
		assert.are.equal("Silver Loop", items.items[equipped].title)
		selectItem("primary", original.id)
		assert.are.equal(original.id, items.slots["Ring 1"].selItemId)
		assert.are.equal(other.id, target.itemsTab.slots["Ring 1"].selItemId)
		assert.are.equal(undo + 2, #items.undo)
		assert.is_not_nil(items.items[equipped])
	end)

	it("pastes only to inventory and filters each slot by compatibility", function()
		local paste = stub(_G, "Paste", function() return ring("Copper Loop", 90) end)
		tab.controls.pasteItem:Click()
		paste:revert()
		tab:Draw(view, {})
		local id = items.itemOrderList[#items.itemOrderList]
		assert.are.equal("Copper Loop", items.items[id].title)
		assert.are.equal(original.id, items.slots["Ring 1"].selItemId)
		assert.is_nil(target.itemsTab.items[id])
		assert.is_nil(tab.controls["primarySlot:Helmet"])
		selectItem("primary", id)
		assert.are.equal(id, items.activeItemSet["Ring 1"].selItemId)
		selectItem("primary", 0)
		assert.are.equal(0, items.slots["Ring 1"].selItemId)
	end)

	it("equips the target's actual quality and leaves incompatible gear in inventory", function()
		local robe = new("Item"):Item("Rarity: Rare\nTrial Robe\nElementalist Robe\nQuality: 5%\n+95 to maximum Life")
		target.itemsTab:AddItem(robe, true)
		target.itemsTab.slots["Body Armour"]:SetSelItemId(robe.id)
		target.itemsTab:PopulateSlots()
		tab:CopyCompareItemToPrimary("Body Armour", target, true)
		local equipped = items.items[items.slots["Body Armour"].selItemId]
		assert.are.equal(5, equipped.quality)
		assert.are.equal(5, robe.quality)
		local incompatible = new("Item"):Item(robe.raw)
		tab:AddPrimaryItem(incompatible, "Ring 1")
		assert.are.equal(original.id, items.slots["Ring 1"].selItemId)
		assert.are.equal(incompatible, items.items[incompatible.id])
	end)

	it("edits the selected set in expanded mode and removes hidden controls", function()
		local first = items.activeItemSet
		local second = items:CopyItemSet(first.id, "Second")
		items:SetActiveItemSet(second.id)
		tab.itemsExpandedMode = true
		tab:Draw(view, {})
		selectItem("primary", other.id)
		assert.are.equal(original.id, first["Ring 1"].selItemId)
		assert.are.equal(other.id, second["Ring 1"].selItemId)
		tab:Draw({ x = 0, y = 0, width = 1600, height = 400 }, {})
		assert.is_nil(tab.controls["primarySlot:Ring 1"])
	end)
end)
