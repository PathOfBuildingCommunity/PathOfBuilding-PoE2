describe("TestPassiveConditions", function()
	local function recalc(customMods)
		if customMods ~= nil then
			build.configTab.input.customMods = customMods
		end
		build.configTab:BuildModList()
		build.modFlag = true
		build.buildFlag = true
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")
	end

	local function equipItem(slotName, raw)
		build.itemsTab:CreateDisplayItemFromRaw(raw)
		local item = build.itemsTab.displayItem
		build.itemsTab:AddDisplayItem()
		build.itemsTab.slots[slotName]:SetSelItemId(item.id)
		build.itemsTab:PopulateSlots()
		recalc()
		return item
	end

	before_each(function()
		newBuild()
		runCallback("OnFrame")
	end)

	describe("consumed charge in the past # seconds", function()
		it("applies Endurance Charge bonuses only when an Endurance Charge can be consumed and caps at 1x", function()
			recalc([[
				20% increased Armour if you've consumed an Endurance Charge in the past 8 seconds
				Gain 15% of Damage as Extra Fire Damage if you've consumed an Endurance Charge in the past 8 seconds
			]])
			local modDB = build.calcsTab.mainEnv.player.modDB
			assert.are.equals(0, modDB:Sum("INC", nil, "Armour"))
			assert.are.equals(0, modDB:Sum("BASE", nil, "DamageGainAsFire"))

			build.configTab.input.useEnduranceCharges = true
			recalc()
			modDB = build.calcsTab.mainEnv.player.modDB
			assert.are.equals(20, modDB:Sum("INC", nil, "Armour"))
			assert.are.equals(15, modDB:Sum("BASE", nil, "DamageGainAsFire"))

			-- If Minimum == Maximum Endurance Charges, RemovableEnduranceCharge is 0
			recalc([[
				20% increased Armour if you've consumed an Endurance Charge in the past 8 seconds
				Gain 15% of Damage as Extra Fire Damage if you've consumed an Endurance Charge in the past 8 seconds
				+3 to Minimum Endurance Charges
			]])
			modDB = build.calcsTab.mainEnv.player.modDB
			assert.are.equals(0, modDB:Sum("INC", nil, "Armour"))
			assert.are.equals(0, modDB:Sum("BASE", nil, "DamageGainAsFire"))
		end)

		it("applies Frenzy Charge bonuses when Frenzy Charges are used", function()
			recalc([[
				15% increased Damage if you've consumed a Frenzy Charge in the past 8 seconds
				12% increased Skill Speed if you've consumed a Frenzy Charge in the past 8 seconds
			]])
			local modDB = build.calcsTab.mainEnv.player.modDB
			assert.are.equals(0, modDB:Sum("INC", nil, "Damage"))
			assert.are.equals(0, modDB:Sum("INC", nil, "Speed"))

			build.configTab.input.useFrenzyCharges = true
			recalc()
			modDB = build.calcsTab.mainEnv.player.modDB
			assert.are.equals(15, modDB:Sum("INC", nil, "Damage"))
			assert.are.equals(12, modDB:Sum("INC", nil, "Speed"))
		end)

		it("applies Gain as Extra from skills that have consumed a Frenzy Charge only when Frenzy Charges are used", function()
			recalc([[
				Skills that have consumed a Frenzy Charge Gain 15% of Damage as Extra Cold Damage
				Skills that have consumed a Frenzy Charge Gain 15% of Damage as Extra Fire Damage
				Skills that have consumed a Frenzy Charge Gain 15% of Damage as Extra Lightning Damage
			]])
			local modDB = build.calcsTab.mainEnv.player.modDB
			assert.are.equals(0, modDB:Sum("BASE", nil, "DamageGainAsCold"))
			assert.are.equals(0, modDB:Sum("BASE", nil, "DamageGainAsFire"))
			assert.are.equals(0, modDB:Sum("BASE", nil, "DamageGainAsLightning"))

			build.configTab.input.useFrenzyCharges = true
			recalc()
			modDB = build.calcsTab.mainEnv.player.modDB
			assert.are.equals(15, modDB:Sum("BASE", nil, "DamageGainAsCold"))
			assert.are.equals(15, modDB:Sum("BASE", nil, "DamageGainAsFire"))
			assert.are.equals(15, modDB:Sum("BASE", nil, "DamageGainAsLightning"))
		end)

		it("applies Power Charge bonuses when Power Charges are used", function()
			recalc("20% increased Critical Damage Bonus if you've consumed a Power Charge in the past 8 seconds")
			assert.are.equals(0, build.calcsTab.mainEnv.player.modDB:Sum("INC", nil, "CritMultiplier"))

			build.configTab.input.usePowerCharges = true
			recalc()
			assert.are.equals(20, build.calcsTab.mainEnv.player.modDB:Sum("INC", nil, "CritMultiplier"))
		end)
	end)

	describe("used a flask in the past # seconds", function()
		it("combines multi-line Mana Flask passive stats in ProcessStats", function()
			local manaBeforeLifeNode = {
				id = 1,
				sd = { "20% of Damage is taken from Mana before Life if you've\nused a Mana Flask in the past 8 seconds" },
			}
			build.spec.tree:ProcessStats(manaBeforeLifeNode)
			assert.is_nil(manaBeforeLifeNode.unknown)
			assert.is_nil(manaBeforeLifeNode.extra)
			assert.is_true(manaBeforeLifeNode.mods[2] and manaBeforeLifeNode.mods[2].combined == true)
			assert.are.equals(1, #manaBeforeLifeNode.mods[1].list)
			assert.are.equals("DamageTakenFromManaBeforeLife", manaBeforeLifeNode.mods[1].list[1].name)
			assert.are.equals(20, manaBeforeLifeNode.mods[1].list[1].value)

			local costEfficiencyNode = {
				id = 2,
				sd = { "30% increased Mana Cost Efficiency of Attacks if you've\nused a Mana Flask in the past 8 seconds" },
			}
			build.spec.tree:ProcessStats(costEfficiencyNode)
			assert.is_nil(costEfficiencyNode.unknown)
			assert.is_nil(costEfficiencyNode.extra)
			assert.is_true(costEfficiencyNode.mods[2] and costEfficiencyNode.mods[2].combined == true)
			assert.are.equals(1, #costEfficiencyNode.mods[1].list)
			assert.are.equals("ManaCostEfficiency", costEfficiencyNode.mods[1].list[1].name)
			assert.are.equals(30, costEfficiencyNode.mods[1].list[1].value)
		end)

		it("applies Mana Flask bonuses via Config or active Mana Flask and implies UsingFlask", function()
			build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
			local control = build.configTab.varControls.conditionUsingManaFlask
			assert.is_not_nil(control)
			assert.is_false(control.shown())

			recalc([[
				30% increased Spell Damage if you've used a Mana Flask in the past 8 seconds
				20% of Damage is taken from Mana before Life if you've used a Mana Flask in the past 8 seconds
				10% increased Attack Speed if you've used a Flask in the past 8 seconds
			]])
			assert.is_true(control.shown())
			local skill = build.calcsTab.mainEnv.player.mainSkill
			assert.are.equals(0, skill.skillModList:Sum("INC", skill.skillCfg, "Damage"))
			assert.are.equals(0, build.calcsTab.mainEnv.player.modDB:Sum("BASE", nil, "DamageTakenFromManaBeforeLife"))
			assert.are.equals(0, build.calcsTab.mainEnv.player.modDB:Sum("INC", { flags = ModFlag.Attack }, "Speed"))

			-- Activating a Life Flask alone does not satisfy UsingManaFlask, only UsingFlask
			equipItem("Flask 1", "Rarity: Normal\nLesser Life Flask")
			build.itemsTab.slots["Flask 1"].active = true
			recalc()
			skill = build.calcsTab.mainEnv.player.mainSkill
			assert.are.equals(0, skill.skillModList:Sum("INC", skill.skillCfg, "Damage"))
			assert.are.equals(10, build.calcsTab.mainEnv.player.modDB:Sum("INC", { flags = ModFlag.Attack }, "Speed"))

			-- Activating a Mana Flask satisfies UsingManaFlask automatically
			build.itemsTab.slots["Flask 1"].active = false
			equipItem("Flask 2", "Rarity: Normal\nLesser Mana Flask")
			build.itemsTab.slots["Flask 2"].active = true
			recalc()
			skill = build.calcsTab.mainEnv.player.mainSkill
			assert.are.equals(30, skill.skillModList:Sum("INC", skill.skillCfg, "Damage"))
			assert.are.equals(20, build.calcsTab.mainEnv.player.modDB:Sum("BASE", nil, "DamageTakenFromManaBeforeLife"))
			assert.are.equals(10, build.calcsTab.mainEnv.player.modDB:Sum("INC", { flags = ModFlag.Attack }, "Speed"))

			-- Deactivating the Mana Flask and toggling the Config option also enables both UsingManaFlask and UsingFlask
			build.itemsTab.slots["Flask 2"].active = false
			build.configTab.input.conditionUsingManaFlask = true
			recalc()
			skill = build.calcsTab.mainEnv.player.mainSkill
			assert.are.equals(30, skill.skillModList:Sum("INC", skill.skillCfg, "Damage"))
			assert.are.equals(20, build.calcsTab.mainEnv.player.modDB:Sum("BASE", nil, "DamageTakenFromManaBeforeLife"))
			assert.are.equals(10, build.calcsTab.mainEnv.player.modDB:Sum("INC", { flags = ModFlag.Attack }, "Speed"))
		end)

		it("applies Life Flask bonuses including Recover % maximum Life on Kill and implies UsingFlask", function()
			local control = build.configTab.varControls.conditionUsingLifeFlask
			assert.is_not_nil(control)
			assert.is_false(control.shown())

			recalc([[
				+1000 to maximum Life
				20% increased Damage if you've used a Life Flask in the past 8 seconds
				Recover 3% of maximum Life on Kill if you have used a Life Flask in the past 8 seconds
				10% increased Attack Speed if you've used a Flask in the past 8 seconds
			]])
			assert.is_true(control.shown())
			assert.are.equals(0, build.calcsTab.mainEnv.player.modDB:Sum("INC", nil, "Damage"))
			assert.are.equals(0, build.calcsTab.mainOutput.LifeOnKill)
			assert.are.equals(0, build.calcsTab.mainEnv.player.modDB:Sum("INC", { flags = ModFlag.Attack }, "Speed"))

			-- Activating a Mana Flask alone does not satisfy UsingLifeFlask, only UsingFlask
			equipItem("Flask 2", "Rarity: Normal\nLesser Mana Flask")
			build.itemsTab.slots["Flask 2"].active = true
			recalc()
			assert.are.equals(0, build.calcsTab.mainEnv.player.modDB:Sum("INC", nil, "Damage"))
			assert.are.equals(0, build.calcsTab.mainOutput.LifeOnKill)
			assert.are.equals(10, build.calcsTab.mainEnv.player.modDB:Sum("INC", { flags = ModFlag.Attack }, "Speed"))

			-- Toggling the Config option without an active Life Flask enables both UsingLifeFlask and UsingFlask
			build.itemsTab.slots["Flask 2"].active = false
			build.configTab.input.conditionUsingLifeFlask = true
			recalc()
			local output = build.calcsTab.mainOutput
			assert.are.equals(20, build.calcsTab.mainEnv.player.modDB:Sum("INC", nil, "Damage"))
			assert.is_true(output.LifeOnKill > 0)
			assert.are.equals(math.ceil(output.Life * 0.03), output.LifeOnKill)
			assert.are.equals(10, build.calcsTab.mainEnv.player.modDB:Sum("INC", { flags = ModFlag.Attack }, "Speed"))
		end)
	end)

	describe("while wielding a Martial Weapon", function()
		it("applies Spell Damage only while wielding a Martial Weapon and not unarmed or with caster weapons", function()
			build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
			recalc("30% increased Spell Damage while wielding a Martial Weapon")

			local function spellDamageInc()
				local skill = build.calcsTab.mainEnv.player.mainSkill
				return skill.skillModList:Sum("INC", skill.skillCfg, "Damage")
			end

			assert.are.equals(0, spellDamageInc())

			equipItem("Weapon 1", "Rarity: Normal\nWithered Wand")
			assert.are.equals(0, spellDamageInc())

			equipItem("Weapon 1", "Rarity: Normal\nAshen Staff")
			assert.are.equals(0, spellDamageInc())

			equipItem("Weapon 1", "Rarity: Normal\nWrapped Quarterstaff")
			assert.are.equals(30, spellDamageInc())

			equipItem("Weapon 1", "Rarity: Normal\nWooden Club")
			assert.are.equals(30, spellDamageInc())

			equipItem("Weapon 1", "Rarity: Normal\nCrude Bow")
			assert.are.equals(30, spellDamageInc())
		end)
	end)
end)
