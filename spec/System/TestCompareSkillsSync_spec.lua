describe("CompareTab Match skills", function()
	local skills = LoadModule("Classes/CompareSkills")
	local tab, source, dest, entry

	before_each(function()
		newBuild()
		tab, dest = build.compareTab, build.skillsTab
		dest:PasteSocketGroup("Spark 10/0  1\nControlled Destruction 1/0  1")
		dest:PasteSocketGroup("Essence Drain 10/0  1\nWithering Touch 1/0  1")
		runCallback("OnFrame")
		assert.is_true(tab:ImportBuild(build:SaveDB("test"), "Target"))
		entry = tab:GetActiveCompare()
		source = entry.skillsTab
	end)

	local function review()
		local popup = skills.open(tab, entry)
		popup:Draw({ x = 0, y = 0, width = 1280, height = 720 })
		return popup.controls
	end

	local function uncheck(controls, kind)
		for i, row in ipairs(skills.differences(tab, entry)) do
			if row.kind == kind then
				local check = controls["change" .. i]
				check.state = false
				check.changeFunc(false)
				return
			end
		end
		assert.fail("Missing setting " .. kind)
	end

	it("allows cancellation and matching a level without changing quality or the target", function()
		local current, target = dest.socketGroupList[1].gemList[1], source.socketGroupList[1].gemList[1]
		target.level, target.quality = 16, 20
		local undo = #dest.undo
		review().cancel:Click()
		assert.are.equal(10, current.level)
		assert.are.equal(undo, #dest.undo)
		local controls = review()
		uncheck(controls, "quality")
		controls.apply:Click()
		assert.are.equal(16, current.level)
		assert.are.equal(0, current.quality)
		assert.are.equal(20, target.quality)
		assert.is_true(build.buildFlag)
		assert.is_true(tab.comparePowerDirty)
		assert.are.equal("quality", skills.differences(tab, entry)[1].kind)
	end)

	it("matches supports by gem identity, preserving unrelated groups and the target", function()
		local targetGem = source.socketGroupList[2].gemList[2]
		source.socketGroupList[1].gemList[2] = targetGem
		table.remove(source.socketGroupList, 2)
		local controls = review()
		uncheck(controls, "removeGem")
		controls.apply:Click()
		local list = dest.socketGroupList[1].gemList
		assert.are.equal("Controlled Destruction", list[2].nameSpec)
		assert.are.equal("Withering Touch", list[3].nameSpec)
		assert.is_false(list[3] == targetGem)
		assert.are.equal("Essence Drain", dest.socketGroupList[2].gemList[1].nameSpec)
		review().apply:Click()
		assert.are.equal(2, #list)
		assert.are.equal("Withering Touch", list[2].nameSpec)
		assert.are.equal(0, #skills.differences(tab, entry))
	end)

	it("adds a new main group with its supports and restores the previous setup in one Undo", function()
		source:PasteSocketGroup("Skeletal Sniper 15/7  1\nWithering Touch 1/0  1")
		entry.mainSocketGroup = 3
		entry:Rebuild()
		review().apply:Click()
		runCallback("OnFrame")
		assert.are.equal(3, build.mainSocketGroup)
		assert.are.equal(3, build.calcsTab.input.skill_number)
		local list = dest.socketGroupList[3].gemList
		assert.are.equal("Skeletal Sniper", list[1].nameSpec)
		assert.are.equal(7, list[1].quality)
		assert.are.equal("Withering Touch", list[2].nameSpec)
		assert.is_false(list[1].statSet == source.socketGroupList[3].gemList[1].statSet)
		assert.are.equal(0, #skills.differences(tab, entry))
		dest:Undo()
		assert.are.equal(2, #dest.socketGroupList)
		assert.are.equal(1, build.mainSocketGroup)
		dest:Redo()
		assert.are.equal(3, #dest.socketGroupList)
		assert.are.equal(3, build.mainSocketGroup)
	end)

	it("does not apply other changes if a selected main group was excluded", function()
		source:PasteSocketGroup("Skeletal Sniper 15/7  1")
		entry.mainSocketGroup = 3
		source.socketGroupList[1].gemList[1].level = 17
		local controls = review()
		uncheck(controls, "addGroup")
		controls.apply:Click()
		main.popups[1].controls.close:Click()
		assert.are.equal(controls, main.popups[1].controls)
		assert.are.equal(10, dest.socketGroupList[1].gemList[1].level)
		assert.are.equal(2, #dest.socketGroupList)
		controls.cancel:Click()
	end)

	it("distinguishes repeated skills by support links when the group order changes", function()
		dest:PasteSocketGroup("Spark 10/0  1\nWithering Touch 1/0  1")
		source:PasteSocketGroup("Spark 19/0  1\nWithering Touch 1/0  1")
		local list = source.socketGroupList
		list[1], list[3] = list[3], list[1]
		entry.mainSocketGroup = 3
		local changes = skills.differences(tab, entry)
		assert.are.equal(1, #changes)
		assert.are.equal(3, changes[1].group)
		review().apply:Click()
		assert.are.equal(10, dest.socketGroupList[1].gemList[1].level)
		assert.are.equal(19, dest.socketGroupList[3].gemList[1].level)
	end)

	it("leaves generated source gems alone and changes only their editable supports", function()
		for _, list in ipairs({ dest.socketGroupList, source.socketGroupList }) do
			list[1].source = "Default Attack"
			list[1].slot = "Weapon 1"
		end
		source.socketGroupList[1].gemList[1].level = 18
		source.socketGroupList[1].gemList[2].enabled = false
		local changes = skills.differences(tab, entry)
		assert.are.equal(1, #changes)
		assert.are.equal(2, changes[1].gem)
		review().apply:Click()
		assert.are.equal(10, dest.socketGroupList[1].gemList[1].level)
		assert.is_false(dest.socketGroupList[1].gemList[2].enabled)
	end)

	it("can evaluate individual changes on a comparison clone without touching the real build", function()
		source.socketGroupList[1].gemList[1].level = 18
		local changes = skills.differences(tab, entry)
		assert.is_true(tab:ImportBuild(build:SaveDB("test"), "Trial"))
		local trial = tab:GetActiveCompare()
		local undo = #trial.skillsTab.undo
		assert.is_true(skills.apply({ primaryBuild = trial }, entry, changes, true))
		trial:Rebuild()
		assert.are.equal(18, trial.skillsTab.socketGroupList[1].gemList[1].level)
		assert.are.equal(10, dest.socketGroupList[1].gemList[1].level)
		assert.are.equal(undo, #trial.skillsTab.undo)
		assert.is_true(trial.calcsTab.mainOutput.TotalDPS > build.calcsTab.mainOutput.TotalDPS)
	end)
end)
