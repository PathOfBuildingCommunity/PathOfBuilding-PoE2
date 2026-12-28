describe("Build comparison mechanics", function()
	local mechanics = LoadModule("Classes/CompareMechanics")
	local tab, target
	local view = { x = 0, y = 0, width = 1280, height = 720 }

	before_each(function()
		newBuild()
		tab = build.compareTab
		assert.is_true(tab:ImportBuild(build:SaveDB("test"), "Target"))
		target = tab:GetActiveCompare()
	end)

	local function recalc()
		target.configTab:UpdateControls()
		target.configTab:BuildModList()
		target:Rebuild()
	end

	local function source(rows, group, name)
		for _, row in ipairs(rows) do
			if row.group == group and row.name == name then
				return row.source
			end
		end
	end

	it("shows only target effects and active interactions, keeping both builds intact", function()
		assert.are.equal(0, #mechanics.differences(tab, target))
		local config = target.configTab
		config.input.buffOnslaught = true
		config.input.conditionEnemyIgnited = true
		config.input.usePowerCharges = true
		config.configSets[config.activeConfigSetId].customModsList[1].text =
			"Chaos Inoculation\n15% increased Damage against Ignited Enemies\n20% increased Damage if you have Crit Recently"
		target.skillsTab:PasteSocketGroup("Arctic Armour 20/0  1\nClarity I 1/0  1")
		target.skillsTab:PasteSocketGroup("Despair 10/0  1")
		target.skillsTab:PasteSocketGroup("Contagion 10/0  1")
		recalc()
		local before, other = build.configTab:CreateUndoState(), config:CreateUndoState()
		local rows = mechanics.differences(tab, target)
		assert.is_not_nil(source(rows, "Buff", "Clarity I"))
		assert.is_not_nil(source(rows, "Curse", "Despair"))
		assert.is_not_nil(source(rows, "Debuff", "Contagion"))
		assert.is_not_nil(source(rows, "Keystone", "Chaos Inoculation"))
		assert.is_not_nil(source(rows, "Combat", "Power Charges"))
		assert.are.equal("Config assumption", source(rows, "Combat buff", "Onslaught"))
		assert.are.equal("Config assumption", source(rows, "Enemy state", "Ignited"))
		assert.is_not_nil(source(rows, "Interaction", "Damage vs Ignited enemies"))
		assert.is_nil(source(rows, "Interaction", "Damage when Crit Recently"))
		local popup = mechanics.open(tab, target)
		popup:Draw(view)
		assert.are.equal(#rows, #popup.controls.list.list)
		popup.controls.close:Click()
		assert.same(before, build.configTab:CreateUndoState())
		assert.same(other, config:CreateUndoState())
		config.input.conditionCritRecently = true
		recalc()
		assert.is_not_nil(source(mechanics.differences(tab, target), "Interaction", "Damage when Crit Recently"))
	end)

	it("matches only shared fight settings and leaves skills, buffs, charges and custom groups alone", function()
		local primary, other = build.configTab, target.configTab
		primary.input.enemyLevel = 74
		other.input.enemyIsBoss = "Uber"
		other.input.multiplierNearbyEnemies = 4
		other.input.conditionCritRecently = true
		other.input.conditionEnemyIgnited = true
		other.input.buffOnslaught = true
		other.input.useFrenzyCharges = true
		other.input.demonFormStacks = 12
		other.input.multiplierWitheredStackCount = 6
		other.configSets[other.activeConfigSetId].customModsList[1].text = "+8 to Strength"
		local before, original = primary:CreateUndoState(), other:CreateUndoState()
		local dialog = mechanics.fairConfig(tab, target)
		dialog:Draw(view)
		assert.are.equal("Apply 5 of 5", dialog.controls.apply:GetProperty("label"))
		dialog.controls.apply:Click()
		assert.are.equal("Uber", primary.input.enemyIsBoss)
		assert.is_nil(primary.input.enemyLevel)
		assert.are.equal(4, primary.input.multiplierNearbyEnemies)
		assert.is_true(primary.input.conditionCritRecently)
		assert.is_true(primary.input.conditionEnemyIgnited)
		assert.are.equal(before.input.buffOnslaught, primary.input.buffOnslaught)
		assert.are.equal(before.input.useFrenzyCharges, primary.input.useFrenzyCharges)
		assert.are.equal(before.input.demonFormStacks, primary.input.demonFormStacks)
		assert.are.equal(before.input.multiplierWitheredStackCount, primary.input.multiplierWitheredStackCount)
		assert.same(before.customModsList, primary:CreateUndoState().customModsList)
		assert.same(original, other:CreateUndoState())
		local same = mechanics.fairConfig(tab, target)
		assert.is_nil(same.controls.apply)
		same.controls.close:Click()
		primary:Undo()
		assert.same(before, primary:CreateUndoState())
	end)

	it("can cancel or accept a subset on a simulated build", function()
		assert.is_true(tab:ImportBuild(build:SaveDB("test"), "Temporary"))
		local simulated = tab:GetActiveCompare()
		local compare = { primaryBuild = simulated }
		setmetatable(compare, { __index = tab })
		target.configTab.input.enemyLevel = 60
		target.configTab.input.conditionEnemyBleeding = true
		recalc()
		local before = build.configTab:CreateUndoState()
		mechanics.fairConfig(compare, target).controls.cancel:Click()
		assert.is_nil(simulated.configTab.input.enemyLevel)
		local dialog = mechanics.fairConfig(compare, target)
		dialog.controls.change1.state = false
		dialog.controls.change1.changeFunc(false)
		dialog.controls.apply:Click()
		assert.is_falsy(simulated.configTab.input.conditionEnemyBleeding)
		assert.are.equal(60, simulated.configTab.input.enemyLevel)
		assert.same(before, build.configTab:CreateUndoState())
		simulated:Rebuild()
		assert.is_not_nil(source(mechanics.differences(compare, target), "Enemy state", "Bleeding"))
	end)
end)
