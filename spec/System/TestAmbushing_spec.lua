describe("TestAmbushing", function()
	before_each(function()
		newBuild()
		runCallback("OnFrame")
	end)

	local function recalc(customMods)
		if customMods ~= nil then
			build.configTab.input.customMods = customMods
		end
		build.configTab:BuildModList()
		build.buildFlag = true
		runCallback("OnFrame")
		return build.calcsTab.mainOutput
	end

	local function assertCleanParse(line)
		local modList, extra = modLib.parseMod(line)
		assert.is_nil(extra)
		assert.is_true(modList ~= nil and #modList > 0)
		return modList
	end

	local function equip(slot, raw)
		build.itemsTab:CreateDisplayItemFromRaw(raw)
		build.itemsTab:AddDisplayItem()
		local items = build.itemsTab.items
		build.itemsTab.slots[slot]:SetSelItemId(items[#items].id)
	end

	local function setAmbushing(state)
		build.configTab.input.conditionAmbushing = state
	end

	local function dagger(base, implicit)
		return "Rarity: Normal\n" .. base .. "\nImplicits: 1\n" .. implicit
	end

	local function setupDaggerStab(mainHand, offHand)
		equip("Weapon 1", mainHand)
		if offHand then
			equip("Weapon 2", offHand)
		end
		build.skillsTab:PasteSocketGroup("skillId:MeleeDaggerPlayer Dagger Stab 20/0  1")
		runCallback("OnFrame")
	end

	it("parses every supported Ambushing line without leftover text", function()
		assertCleanParse("20% increased Damage with Ambushing Skills")
		assertCleanParse("50% increased Critical Hit chance with Ambushing Skills")
		assertCleanParse("40% increased Critical Damage Bonus with Ambushing Skills")
		assertCleanParse("30% increased Immobilisation Buildup with Ambushing Skills")
		assertCleanParse("Damage of Ambushing Hits with this weapon is Lucky")
		assertCleanParse("Ambushing Hits with this weapon inflict Bleeding")
		assertCleanParse("Ambushing Strikes are Lunaris Boosted")
	end)

	it("only applies 'with Ambushing Skills' modifiers while the Ambushing config is enabled", function()
		local ctrl = build.configTab.varControls.conditionAmbushing
		assert.is_not_nil(ctrl)
		assert.False(ctrl.shown())

		setupDaggerStab("Rarity: Normal\nGlass Shank")
		local baseOut = recalc([[
			100% increased Damage with Ambushing Skills
			100% increased Critical Damage Bonus with Ambushing Skills
		]])
		assert.True(ctrl.shown())
		local baseHit = baseOut.MainHand.AverageHit
		local baseMulti = baseOut.MainHand.CritMultiplier
		assert.True(baseHit > 0)

		setAmbushing(true)
		local onOut = recalc()
		assert.True(math.abs(onOut.MainHand.AverageHit / baseHit - 2) < 0.2) -- 100% increased damage, plus the extra crit multiplier
		assert.True(onOut.MainHand.CritMultiplier > baseMulti)

		setAmbushing(false)
		local offOut = recalc()
		assert.are.equals(baseHit, offOut.MainHand.AverageHit)
		assert.are.equals(baseMulti, offOut.MainHand.CritMultiplier)
	end)

	it("'with Ambushing Skills' modifiers do not apply to spells", function()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		local baseOut = recalc("100% increased Damage with Ambushing Skills")
		local baseDamage = baseOut.AverageDamage
		assert.True(baseDamage > 0)
		setAmbushing(true)
		assert.are.equals(baseDamage, recalc().AverageDamage)
	end)

	it("makes Ambushing Hits lucky only for the weapon that carries the modifier", function()
		-- Engraved Knife carries "Damage of Ambushing Hits with this weapon is Lucky" as its implicit
		local lucky = dagger("Engraved Knife", "Damage of Ambushing Hits with this weapon is Lucky")
		setupDaggerStab(lucky)
		local baseHit = recalc("").MainHand.AverageHit
		setAmbushing(true)
		assert.True(recalc().MainHand.AverageHit > baseHit)

		-- The lucky dagger in the off hand must not affect Stabs made with the main hand dagger
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(0)
		build.itemsTab.slots["Weapon 2"]:SetSelItemId(0)
		setAmbushing(false)
		equip("Weapon 1", "Rarity: Normal\nGlass Shank")
		equip("Weapon 2", lucky)
		local plainOut = recalc()
		setAmbushing(true)
		local ambushOut = recalc()
		assert.are.equals(plainOut.MainHand.AverageHit, ambushOut.MainHand.AverageHit)
	end)

	it("Lunaris Boosted Ambushing Strikes convert Physical to Cold and double Freeze buildup", function()
		local lunaris = dagger("Moon Dagger", "Ambushing Strikes are Lunaris Boosted")
		setupDaggerStab(lunaris)
		local baseOut = recalc("")
		assert.True(baseOut.MainHand.PhysicalHitAverage > 0)
		assert.are.equals(0, baseOut.MainHand.ColdHitAverage)

		setAmbushing(true)
		local onOut = recalc()
		assert.are.equals(0, onOut.MainHand.PhysicalHitAverage)
		assert.True(onOut.MainHand.ColdHitAverage > 0)
		local boostedFreeze = onOut.FreezeBuildupAvg
		assert.True(boostedFreeze > 0)

		-- the same conversion without the 100% increased Freeze buildup
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(0)
		equip("Weapon 1", dagger("Moon Dagger", "100% of Physical Damage Converted to Cold Damage"))
		local convertedFreeze = recalc().FreezeBuildupAvg
		assert.True(math.abs(boostedFreeze / convertedFreeze - 2) < 1e-6)
	end)

	it("Ambushing Hits inflict Bleeding from the weapon only while Ambushing", function()
		setupDaggerStab(dagger("Obsidian Dagger", "Ambushing Hits with this weapon inflict Bleeding"))
		assert.are.equals(0, recalc("").MainHand.BleedChanceOnHit)
		setAmbushing(true)
		assert.are.equals(100, recalc().MainHand.BleedChanceOnHit)
	end)
end)
