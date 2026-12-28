describe("Build comparison simulation and upgrades", function()
	local snapshot = LoadModule("Classes/CompareSnapshot")
	local ranking = LoadModule("Classes/CompareUpgrades")
	local tab, entry
	local vp = { x = 320, y = 40, width = 1600, height = 920 }

	local function ring(mods)
		return new("Item"):Item("Rarity: Rare\nTrial Loop\nGold Ring\nImplicits: 0\n" .. mods)
	end

	before_each(function()
		newBuild()
		local items = build.itemsTab
		items:AddItem(ring("+10 to maximum Life"), true)
		items:AddItem(ring("+50 to maximum Life"), true)
		items.slots["Ring 1"]:SetSelItemId(1)
		items:PopulateSlots()
		build.skillsTab:PasteSocketGroup("Spark 10/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		build.buildFlag = true
		runCallback("OnFrame")
		tab = build.compareTab
		assert.is_true(tab:ImportBuild(snapshot.xml(build), "Target"))
		entry = tab:GetActiveCompare()
		entry.itemsTab.slots["Ring 1"]:SetSelItemId(2)
		entry.itemsTab:PopulateSlots()
		entry.configTab.input.enemyLevel = 62
		entry.configTab:BuildModList()
		local group = entry.skillsTab.socketGroupList[entry.mainSocketGroup]
		group.gemList[1].level = 15
		entry.skillsTab:ProcessSocketGroup(group)
		entry:Rebuild()
	end)

	it("runs both sides on temporary copies and reverts gear, passives, skills and configuration together", function()
		local original, target = snapshot.sections(build), snapshot.sections(entry)
		local itemsUndo, skillsUndo, configUndo = #build.itemsTab.undo, #build.skillsTab.undo, #build.configTab.undo
		local cache, assignments = GlobalCache.cachedData, GlobalGemAssignments
		tab.controls.simulate:Click()
		local trial, other = tab.primaryBuild, tab:GetActiveCompare()
		assert.is_false(trial == build)
		assert.is_false(other == entry)
		assert.is_false(tab.controls.compareBuildSelect:IsEnabled())
		assert.is_false(tab.controls.removeBtn:IsEnabled())
		tab.compareViewMode = "ITEMS"
		tab:Draw(vp, {})
		tab:CopyCompareItemToPrimary("Ring 1", other, true)
		tab:Draw(vp, {})
		assert.is_true(trial.calcsTab.mainOutput.Life > build.calcsTab.mainOutput.Life)
		tab.compareViewMode = "TREE"
		tab:CopyCompareSpecToPrimary(true)
		tab:Draw(vp, {})
		assert.are.equal(#build.treeTab.specList + 1, #trial.treeTab.specList)
		tab.controls.matchSkills:Click()
		main.popups[1].controls.apply:Click()
		tab.compareViewMode = "SKILLS"
		tab:Draw(vp, {})
		assert.are.equal(15, trial.skillsTab.socketGroupList[trial.mainSocketGroup].gemList[1].level)
		tab.controls.fairComparison:Click()
		main.popups[1].controls.apply:Click()
		tab.compareViewMode = "CONFIG"
		tab:Draw(vp, {})
		assert.are.equal(62, trial.configTab.input.enemyLevel)
		other.configTab.input.enemyLevel = 90
		assert.are.equal(62, entry.configTab.input.enemyLevel)
		tab.controls.simulate:Click()
		tab:Draw(vp, {})
		assert.are.equal(build, tab.primaryBuild)
		assert.are.equal(entry, tab:GetActiveCompare())
		assert.are.equal(cache, GlobalCache.cachedData)
		assert.are.equal(assignments, GlobalGemAssignments)
		assert.same(original, snapshot.sections(build))
		assert.same(target, snapshot.sections(entry))
		assert.are.equal(itemsUndo, #build.itemsTab.undo)
		assert.are.equal(skillsUndo, #build.skillsTab.undo)
		assert.are.equal(configUndo, #build.configTab.undo)
	end)

	it("keeps the six actions inside a narrow comparison view", function()
		tab.compareViewMode = "ITEMS"
		for _, width in ipairs({ 740, 1024, 1580 }) do
			local view = { x = 10, y = 40, width = width, height = 650 }
			tab:Draw(view, {})
			local lastY, lastX
			for _, control in ipairs(tab.compareTools) do
				local x, y = control:GetPos()
				assert.is_true(x >= view.x and x + control.width <= view.x + width)
				assert.is_true(not lastY or y > lastY or x >= lastX)
				assert.is_true(y + control.height < tab.controls.itemsExpandedCheck.y)
				lastX, lastY = x + control.width, y
			end
		end
	end)

	it("tests same-name item rolls, gem levels and passives independently without editing either side", function()
		entry.spec:AllocNode(entry.spec.nodes[56651])
		entry:Rebuild()
		local original, target = snapshot.sections(build), snapshot.sections(entry)
		local cache, assignments = GlobalCache.cachedData, GlobalGemAssignments
		local job = ranking.start(tab, entry)
		while not job.finished do
			job:step()
			assert.are.equal(cache, GlobalCache.cachedData)
			assert.are.equal(assignments, GlobalGemAssignments)
		end
		assert.is_nil(job.error)
		local found = {}
		for _, row in ipairs(job.rows) do
			found[row.kind] = row
		end
		assert.is_true(found.Item.ehp > 0)
		assert.are.equal(0, found.Item.dps)
		assert.is_true(found.Gem.dps > 0)
		assert.are.equal(0, found.Gem.ehp)
		assert.is_true(found.Passive.dps > 0)
		assert.same(original, snapshot.sections(build))
		assert.same(target, snapshot.sections(entry))
	end)

	it("sorts by damage or effective hit pool and can include losses", function()
		local items = entry.itemsTab
		items:AddItem(ring("-5 to maximum Life"), true)
		items.slots["Ring 2"]:SetSelItemId(3)
		items:PopulateSlots()
		entry:Rebuild()
		tab.controls.rankUpgrades:Click()
		local dialog = main.popups[1]
		local c = dialog.controls
		for i = 1, 50 do
			dialog:Draw(vp)
			if #c.upgrades.list > 0 then break end
		end
		assert.are.equal("Gem", c.upgrades.list[1].kind)
		c.defence:Click()
		assert.are.equal("Item", c.upgrades.list[1].kind)
		assert.are.equal(2, #c.upgrades.list)
		c.losses.state = true
		c.losses.changeFunc(true)
		assert.are.equal(3, #c.upgrades.list)
		assert.is_true(c.upgrades.list[3].ehp < 0)
		c.close:Click()
	end)
end)
