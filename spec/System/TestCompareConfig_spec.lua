describe("CompareTab Match config", function()
	local tab, primary, target
	local helper = LoadModule("Classes/CompareConfig")
	local view = { x = 0, y = 0, width = 1280, height = 720 }

	before_each(function()
		newBuild()
		tab, primary = build.compareTab, build.configTab
		assert.is_true(tab:ImportBuild(build:SaveDB("test"), "Target"))
		target = tab:GetActiveCompare().configTab
		tab.compareViewMode = "CONFIG"
	end)

	local function review()
		tab:Draw(view, {})
		tab.controls.matchConfigBtn:Click()
		local dialog = main.popups[1]
		dialog:Draw(view)
		return dialog.controls
	end

	local function toggle(controls, var)
		for i, row in ipairs(helper.differences(tab, tab:GetActiveCompare())) do
			if (row.var or row.block) == var then
				local check = controls["change" .. i]
				check.state = not check.state
				check.changeFunc(check.state)
				return
			end
		end
		assert.fail("Missing setting " .. tostring(var))
	end

	it("reviews all differences despite a filter and cancels without changing either build", function()
		target.input.enemyIsBoss = "Uber"
		target.input.conditionCritRecently = true
		tab.controls.configSearchEdit:SetText("impossible search")
		local before, other = primary:CreateUndoState(), target:CreateUndoState()
		local undo = #primary.undo
		local controls = review()
		assert.are.equal(0, #tab.configSectionLayout)
		assert.are.equal("Apply 2 of 2", controls.apply:GetProperty("label"))
		controls.none:Click()
		assert.is_false(controls.apply:IsEnabled())
		controls.all:Click()
		assert.is_true(controls.change1.state)
		controls.cancel:Click()
		assert.same(before, primary:CreateUndoState())
		assert.same(other, target:CreateUndoState())
		assert.are.equal(undo, #primary.undo)
	end)

	it("matches checked settings, clears overrides and supports Undo and Redo", function()
		primary.input.enemyLevel = 72
		primary.input.conditionCritRecently = true
		target.input.enemyIsBoss = "Uber"
		target.input.enemyPhysicalReduction = 0
		target.input.conditionEnemyIgnited = true
		target.input.physMode = "FIRE"
		local before, other = primary:CreateUndoState(), target:CreateUndoState()
		local controls = review()
		toggle(controls, "enemyIsBoss")
		controls.apply:Click()
		assert.are.equal(before.input.enemyIsBoss, primary.input.enemyIsBoss)
		assert.is_nil(primary.input.enemyLevel)
		assert.is_falsy(primary.input.conditionCritRecently)
		assert.are.equal(0, primary.input.enemyPhysicalReduction)
		assert.is_true(primary.input.conditionEnemyIgnited)
		assert.are.equal("FIRE", primary.input.physMode)
		assert.same(other, target:CreateUndoState())
		assert.is_true(build.buildFlag)
		assert.is_true(primary.modFlag)
		local changes = helper.differences(tab, tab:GetActiveCompare())
		assert.are.equal(1, #changes)
		assert.are.equal("enemyIsBoss", changes[1].var)
		local after = primary:CreateUndoState()
		primary:Undo()
		assert.same(before, primary:CreateUndoState())
		primary:Redo()
		assert.same(after, primary:CreateUndoState())
	end)

	it("matches only the active set and reports when it already matches", function()
		local first = primary.input
		local second = primary:NewConfigSet(nil, "Trial")
		primary:SetActiveConfigSet(second.id)
		target.input.enemyLevel = 73
		local controls = review()
		controls.apply:Click()
		assert.are.equal(73, second.input.enemyLevel)
		assert.is_nil(first.enemyLevel)
		assert.are.equal(0, #helper.differences(tab, tab:GetActiveCompare()))
		local message = review()
		assert.is_nil(message.apply)
		message.close:Click()
	end)

	it("preserves unchecked custom groups when removing or copying others", function()
		local a, b = primary.configSets[primary.activeConfigSetId], target.configSets[target.activeConfigSetId]
		a.customModsList = {
			{ title = "Keep", text = "+5 to Strength", enabled = true },
			{ title = "Change", text = "+20 to maximum Life", enabled = true },
			{ title = "Remove", text = "+10 to Strength", enabled = false },
		}
		b.customModsList = {
			{ title = "Other", text = "+5 to Dexterity", enabled = true },
			{ title = "Change", text = "+10 to maximum Life", enabled = false },
		}
		local before = primary:CreateUndoState()
		local controls = review()
		toggle(controls, 1)
		controls.apply:Click()
		assert.are.equal(2, #a.customModsList)
		assert.are.equal("Keep", a.customModsList[1].title)
		assert.same(b.customModsList[2], a.customModsList[2])
		assert.is_false(b.customModsList[2] == a.customModsList[2])
		primary:Undo()
		assert.same(before, primary:CreateUndoState())
	end)

	it("does not silently reset a checked damage type when clearing a boss preset", function()
		primary.input.presetBossSkills = "Atziri Flameblast"
		primary:UpdateControls()
		primary:BuildModList()
		target.input.enemyDamageType = "Melee"
		local controls = review()
		controls.apply:Click()
		assert.are.equal("None", primary.input.presetBossSkills)
		assert.are.equal("Melee", primary.input.enemyDamageType)
	end)

	it("keeps the review open if a preset would override an unchecked damage type", function()
		target.input.presetBossSkills = "Atziri Flameblast"
		target:UpdateControls()
		target:BuildModList()
		local before = primary:CreateUndoState()
		local controls = review()
		toggle(controls, "enemyDamageType")
		controls.apply:Click()
		assert.same(before, primary:CreateUndoState())
		main.popups[1].controls.close:Click()
		assert.are.equal(controls, main.popups[1].controls)
		controls.all:Click()
		controls.apply:Click()
		assert.are.equal(target.input.enemyDamageType, primary.input.enemyDamageType)
	end)
end)
