describe("TestAilments", function()
	before_each(function()
		newBuild()
	end)

	teardown(function()
		-- newBuild() takes care of resetting everything in setup()
	end)

	it("scales only Acidic Concoction's Gas Cloud with the number of Poisons converted", function()
		build.skillsTab:PasteSocketGroup("skillId:AcidicConcoctionPlayer Acidic Concoction 20/20  1")
		local gem = build.skillsTab.socketGroupList[1].gemList[1]
		build.configTab.input.multiplierPoisonOnEnemy = 5
		local function calculate(part, converted)
			gem.statSet = { AcidicConcoctionPlayer = part }
			build.configTab.input.multiplierPoisonsConverted = converted
			build.configTab:BuildModList()
			build.buildFlag = true
			runCallback("OnFrame")
			return build.calcsTab.mainOutput
		end

		local cloud = calculate(2, 0)
		assert.are.equal(0, cloud.TotalDPS)
		assert.is_true(cloud.PoisonDPS > 0)
		assert.are.equal(15, cloud.AreaOfEffectRadius)
		local boosted = calculate(2, 2)
		-- Poison damage uses rounded hit values.
		assert.are.near(1.6 * cloud.PoisonDPS, boosted.PoisonDPS, 0.2)
		assert.are.equal(1.6, boosted.AreaOfEffectMod)
		assert.are.equal(18, boosted.AreaOfEffectRadius)

		local flask = calculate(1, 0)
		assert.are.equal(22, flask.AreaOfEffectRadius)
		assert.is_true(flask.TotalDPS > 0)
		local boostedFlask = calculate(1, 2)
		assert.are.equal(flask.TotalDPS, boostedFlask.TotalDPS)
		assert.are.equal(flask.AreaOfEffectRadius, boostedFlask.AreaOfEffectRadius)
		local explosion = calculate(3, 0)
		assert.is_true(explosion.TotalDPS > 0)
		assert.are.equal(explosion.TotalDPS, calculate(3, 2).TotalDPS)
	end)

	it("scales Shattering Concoction's Exposure on another skill with quality", function()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		build.skillsTab:PasteSocketGroup("skillId:ShatteringConcoctionPlayer Shattering Concoction 20/0  1")
		build.mainSocketGroup = 1
		build.configTab.input.enemyIsBoss = "None"
		build.configTab.input.conditionEnemyFireExposure = true
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.are.equal(-30, build.calcsTab.mainEnv.enemyDB:Sum("BASE", nil, "FireResist"))

		build.skillsTab.socketGroupList[2].gemList[1].quality = 20
		build.buildFlag = true
		runCallback("OnFrame")
		assert.are.equal(-39, build.calcsTab.mainEnv.enemyDB:Sum("BASE", nil, "FireResist"))
	end)

	it("counts only the strongest gas cloud alongside regular poison", function()
		build.itemsTab:CreateDisplayItemFromRaw("New Item\nWarmonger Bow")
		build.itemsTab:AddDisplayItem()
		build.configTab.input.customMods = [[
			Targets can be affected by +3 of your Poisons at the same time
			Adds 100 to 200 Fire Damage to Attacks
			100% chance to Bleed on Hit
			100% chance to Poison on Hit
		]]
		build.configTab:BuildModList()
		local function addCloud(name, id)
			build.skillsTab:PasteSocketGroup(name .. " 20/0  1")
			build.mainSocketGroup = #build.skillsTab.socketGroupList
			local group = build.skillsTab.socketGroupList[build.mainSocketGroup]
			group.gemList[1].statSet = { [id] = 2 }
			group.includeInFullDPS = true
			runCallback("OnFrame")
			return build.calcsTab.mainOutput
		end
		local gas = addCloud("Gas Arrow", "GasArrowPlayer")
		assert.are.equal(1, gas.PoisonStacksMax)
		assert.is_true(gas.PoisonDPS > 0)
		assert.are.equal(0, gas.IgniteDPS or 0)
		assert.are.equal(0, gas.BleedDPS or 0)
		local gasDPS, speed = gas.PoisonDPS, gas.Speed
		build.configTab.input.customMods = build.configTab.input.customMods .. "\n100% increased Attack Speed"
		build.configTab:BuildModList()
		local faster = addCloud("Gas Arrow", "GasArrowPlayer")
		assert.is_true(faster.Speed > speed)
		assert.are.near(gasDPS, faster.PoisonDPS, 0.001)
		local regular = addCloud("Poisonburst Arrow", "PoisonBurstArrowPlayer")
		assert.are.equal(4, regular.PoisonStacksMax)
		assert.are.near(gasDPS + regular.PoisonDPS, regular.FullDPS, 0.001)

		build.mainSocketGroup = 1
		build.skillsTab.socketGroupList[1].gemList[1].statSet.GasArrowPlayer = 1
		build.buildFlag = true
		runCallback("OnFrame")
		local hit = build.calcsTab.mainOutput
		assert.is_true(hit.IgniteDPS > 0 and hit.BleedDPS > 0 and hit.PoisonDPS > 0)
	end)

	it("only ignites with Explosive Spear's frenzy-charged fake hit", function()
		build.itemsTab:CreateDisplayItemFromRaw("New Item\nHardwood Spear")
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Explosive Spear 20/0  1")
		build.skillsTab.socketGroupList[1].gemList[1].statSet = { ExplosiveSpearPlayer = 3 }
		build.configTab.input.customMods = "Adds 100 to 200 Chaos Damage to Attacks\n100% chance to Poison on Hit"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local output = build.calcsTab.mainOutput
		assert.is_true(output.IgniteDPS > 0)
		assert.are.equal(0, output.TotalDPS)
		assert.are.equal(0, output.PoisonDPS or 0)
	end)

	it("Viper Strike gains an extra poison stack only while dual wielding", function()
		build.skillsTab:PasteSocketGroup("Viper Strike 20/0  1")
		for hand = 1, 2 do
			local dagger = new("Item"):Item("New Item\nSimple Dagger")
			build.itemsTab:AddItem(dagger)
			build.itemsTab.slots["Weapon "..hand].selItemId = dagger.id
			build.buildFlag = true
			runCallback("OnFrame")
			assert.are.equal(hand, build.calcsTab.mainOutput.PoisonStacksMax)
		end
	end)

	it("adds uncapped Necrotic Poison from each skill instance", function()
		build.skillsTab:PasteSocketGroup("skillId:AcidicConcoctionPlayer Acidic Concoction 20/0  1")
		local group = build.skillsTab.socketGroupList[1]
		group.includeInFullDPS = true
		group.gemList[1].count = 2
		build.configTab.input.customMods = "100% chance to Poison on Hit"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local output = build.calcsTab.mainOutput
		assert.are.equal(math.huge, output.PoisonStacksMax)
		assert.is_true(output.PoisonDPS > 0)
		assert.are.near(2 * (output.TotalDPS + output.PoisonDPS), output.FullDPS, 0.001)
	end)

	it("applies Chill to the enemy once, and Slowing Potency reduces the slow", function()
		local function enemyActionSpeed()
			return build.calcsTab.calcs.actionSpeedMod(build.calcsTab.mainEnv.player.enemy)
		end
		build.configTab.input.conditionEnemyChilled = true
		build.configTab.input.enemyIsBoss = "None"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local chill = build.calcsTab.mainOutput.CurrentChill
		assert.is_true(chill > 0)
		assert.are.near(1 - chill / 100, enemyActionSpeed(), 0.001)

		-- Unique enemies have 50% less Slowing Potency, which halves the slow but not the Chill magnitude
		build.configTab.input.enemyIsBoss = "Pinnacle"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.are.equals(chill, build.calcsTab.mainOutput.CurrentChill)
		assert.are.near(1 - chill / 200, enemyActionSpeed(), 0.001)

		build.configTab.input.conditionChilled = true
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local playerChilled = build.calcsTab.mainOutput.ActionSpeedMod
		assert.is_true(playerChilled < 1)
		build.configTab.input.customMods = "50% reduced Slowing Potency of Debuffs on You"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.are.near(1 - (1 - playerChilled) / 2, build.calcsTab.mainOutput.ActionSpeedMod, 0.001)
	end)

	it("correctly applies effects dependent on 'Condition:Slowed'", function()
		build.skillsTab:PasteSocketGroup("skillId:WeaponGrantedChaosboltPlayer Chaos Bolt 1/0  1\n")
		runCallback("OnFrame")

		local defaultDmg = build.calcsTab.mainOutput.TotalDPS
		assert.True(defaultDmg > 0, "build should deal damage")
		
		build.configTab.input.customMods = "100% increased damage against slowed enemies"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		
		-- no effect yet
		local nonSlowedDmg = build.calcsTab.mainOutput.TotalDPS
		assert.are.equals(nonSlowedDmg, defaultDmg, "damage should be unchanged until enemy is slowed")
		
		-- action speed
		build.configTab.input.customMods = [[
			100% increased damage against slowed enemies
			Nearby enemies have 10% reduced action speed
		]]
			
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local actionSlowedDmg = build.calcsTab.mainOutput.TotalDPS
		assert.True(actionSlowedDmg > nonSlowedDmg, "damage should be higher vs. reduced action speed")

		-- movement speed
		build.configTab.input.customMods = [[
			100% increased damage against slowed enemies
			Nearby enemies have 10% reduced movement speed
		]]
			
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local movementSlowedDmg = build.calcsTab.mainOutput.TotalDPS
		assert.True(movementSlowedDmg > nonSlowedDmg, "damage should be higher vs. reduced movement speed")

		-- specific slowing debuffs checks
		-- NOTE: there might be more conditions that should be checked here, feel free to add more
		for _, debuff in ipairs({"chilled", "maimed", "hindered"}) do
			build.configTab.input.customMods = [[
				100% increased damage against slowed enemies
				nearby enemies are ]] .. debuff .. [[
			]]
			
			build.configTab:BuildModList()
			runCallback("OnFrame")
			local debuffSlowedDmg = build.calcsTab.mainOutput.TotalDPS
			assert.True(debuffSlowedDmg > nonSlowedDmg, "damage should be higher vs. " .. debuff .. " enemies")
		end

		-- temporal chains curse
		build.configTab.input.customMods = [[
			100% increased damage against slowed enemies
		]]
		build.skillsTab:PasteSocketGroup("Temporal Chains 20/0  1\n")
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local temporalChainsSlowedDmg = build.calcsTab.mainOutput.TotalDPS
		assert.True(temporalChainsSlowedDmg > nonSlowedDmg, "damage should be higher with Temporal Chains curse")
	end)

	it("scales damage over time with Withered and adds fire hits with Blackflame", function()
		build.skillsTab:PasteSocketGroup("Flame Wall 15/0  1")
		build.skillsTab:PasteSocketGroup("Essence Drain 15/0  1")
		build.skillsTab:PasteSocketGroup("Withering Presence 15/0  1")
		build.skillsTab:PasteSocketGroup("Fireball 15/0  1")

		local function outputAtStacks(group, stacks)
			build.mainSocketGroup = group
			build.configTab.input.multiplierWitheredStackCount = stacks
			build.configTab:BuildModList()
			runCallback("OnFrame")
			return build.calcsTab.mainOutput
		end

		local baseFireDot = outputAtStacks(1, 0).TotalDot
		local baseChaosHit = outputAtStacks(2, 0).AverageHit
		assert.is_true(baseFireDot > 0 and baseChaosHit > 0)
		assert.near(baseFireDot * 1.05, outputAtStacks(1, 1).TotalDot, 0.0001)
		assert.near(baseFireDot * 1.5, outputAtStacks(1, 10).TotalDot, 0.0001)
		assert.near(baseFireDot * 1.5, outputAtStacks(1, 15).TotalDot, 0.0001)
		assert.are.equal(10, build.calcsTab.mainEnv.enemy.modDB:GetMultiplier("WitheredStack"))
		assert.are.equal(baseChaosHit, outputAtStacks(2, 10).AverageHit)
		assert.are.equal(outputAtStacks(4, 0).AverageHit, outputAtStacks(4, 10).AverageHit)

		local ring = new("Item"):Item([[
			Rarity: UNIQUE
			Blackflame
			Amethyst Ring
			Implicits: 0
			Ignite you inflict deals Chaos Damage instead of Fire Damage
			Withered you inflict also increases Fire Hit Damage Taken
		]])
		build.itemsTab:AddItem(ring)
		build.itemsTab:EquipItemInSet(ring, build.itemsTab.activeItemSetId)
		build.configTab.input.enemyChaosResist = 25
		build.configTab.input.customMods = "20% increased Withered Magnitude"
		local base = outputAtStacks(4, 0)
		local withered = outputAtStacks(4, 10)
		assert.is_true(base.AverageHit > 0 and base.IgniteDPS > 0)
		assert.is_true(build.calcsTab.mainEnv.player.mainSkill.skillData.IgniteToChaos)
		assert.near(0.75, base.IgniteEffMult, 0.0001)
		assert.near(base.AverageHit * 1.6, withered.AverageHit, 0.0001)
		assert.near(base.IgniteDPS * 1.6, withered.IgniteDPS, 0.0001)
		assert.are.equal(outputAtStacks(2, 0).AverageHit, outputAtStacks(2, 10).AverageHit)
	end)

	it("adds chaos hit damage taken to the player's Withered with Withering Disintegration", function()
		build.skillsTab:PasteSocketGroup("Essence Drain 15/0  1")
		build.skillsTab:PasteSocketGroup("Fireball 15/0  1")
		build.skillsTab:PasteSocketGroup("Withering Presence 15/0  1")
		build.skillsTab:PasteSocketGroup("Flame Wall 15/0  1")
		build.configTab.input.customMods = [[
			100% chance to Poison on Hit
		]]

		local function outputAtStacks(group, stacks)
			build.mainSocketGroup = group
			build.configTab.input.multiplierWitheredStackCount = stacks
			build.configTab:BuildModList()
			runCallback("OnFrame")
			return build.calcsTab.mainOutput
		end

		local essenceDrain = outputAtStacks(1, 0)
		local baseChaosHit = essenceDrain.AverageHit
		local baseFireHit = outputAtStacks(2, 0).AverageHit
		assert.is_true(baseChaosHit > 0 and essenceDrain.PoisonDPS > 0)
		assert.is_true(baseFireHit > 0)
		assert.is_true(outputAtStacks(4, 0).TotalDot > 0)

		build.configTab.input.customMods = build.configTab.input.customMods .. [[
			Withered you inflict also increases Chaos Hit Damage Taken
			You deal no Damage over Time
		]]
		local zeroStacks = outputAtStacks(1, 0)
		assert.near(baseChaosHit, zeroStacks.AverageHit, 0.0001)
		assert.are.equal(0, zeroStacks.TotalDotDPS)
		assert.near(baseChaosHit * 1.05, outputAtStacks(1, 1).AverageHit, 0.0001)
		assert.near(baseChaosHit * 1.5, outputAtStacks(1, 10).AverageHit, 0.0001)
		assert.near(baseChaosHit * 1.5, outputAtStacks(1, 15).AverageHit, 0.0001)
		assert.near(baseFireHit, outputAtStacks(2, 10).AverageHit, 0.0001)
		assert.are.equal(0, outputAtStacks(4, 10).TotalDot)

		build.configTab.input.customMods = build.configTab.input.customMods .. "\n20% increased Withered Magnitude"
		assert.near(baseChaosHit * 1.6, outputAtStacks(1, 10).AverageHit, 0.0001)
	end)

	it("keeps minion-only Withered and minion damage over time when the player takes Withering Disintegration", function()
		build.skillsTab:PasteSocketGroup("Skeletal Sniper 15/0  1\nWithering Touch 1/0  1")
		build.configTab.input.multiplierWitheredStackCount = 10
		build.configTab.input.customMods = [[
			Minions gain 100% of Physical Damage as Extra Chaos Damage
			Minions poison Enemies on Hit
		]]

		local function minionOutput()
			build.configTab:BuildModList()
			runCallback("OnFrame")
			return build.calcsTab.mainOutput.Minion
		end

		local baseline = minionOutput()
		assert.is_true(baseline.TotalDPS > 0 and baseline.TotalDotDPS > 0)
		assert.is_true(build.calcsTab.mainEnv.enemy.modDB:Sum("INC", nil, "DamageTakenOverTime") > 0)
		build.configTab.input.customMods = build.configTab.input.customMods .. [[
			Withered you inflict also increases Chaos Hit Damage Taken
			You deal no Damage over Time
		]]
		local withKeystone = minionOutput()
		assert.near(baseline.TotalDPS, withKeystone.TotalDPS, 0.0001)
		assert.near(baseline.TotalDotDPS, withKeystone.TotalDotDPS, 0.0001)
	end)

	it("increases the Withered player's damage taken over time without scaling hits", function()
		build.configTab.input.enemyChaosDamage = 100

		local function outputAtStacks(stacks)
			build.configTab.input.multiplierWitheredStackCountSelf = stacks
			build.configTab:BuildModList()
			local profane = data.mapMods.AffixData.Profane
			profane.apply(2, 0, 1, profane.values, build.configTab.modList, build.configTab.enemyModList)
			runCallback("OnFrame")
			return build.calcsTab.mainOutput
		end

		local baseline = outputAtStacks(0)
		local baseFireDot, baseChaosHit = baseline.FireTakenDotMult, baseline.ChaosTakenHit
		assert.is_true(baseFireDot > 0 and baseChaosHit > 0)
		assert.are.equal(baseFireDot, outputAtStacks(-1).FireTakenDotMult)
		assert.near(baseFireDot * 1.05, outputAtStacks(1).FireTakenDotMult, 0.0001)
		local capped = outputAtStacks(15)
		assert.near(baseFireDot * 1.5, capped.FireTakenDotMult, 0.0001)
		assert.are.equal(baseChaosHit, capped.ChaosTakenHit)
	end)

	it("adds Critical Weakness after percentage crit scaling and caps the stack count", function()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		build.itemsTab:AddItem(new("Item"):Item([[
Rarity: NORMAL
Omen Sceptre
Implicits: 1
Grants Skill: Level 15 Malice
]]))
		build.configTab.input.customMods = "200% increased Critical Hit Chance"

		local function critChance(enabled, stacks)
			build.configTab.input.conditionEnemyCriticalWeakness = enabled
			build.configTab.input.enemyCriticalWeaknessStacks = stacks
			build.configTab:BuildModList()
			runCallback("OnFrame")
			return build.calcsTab.mainOutput.CritChance
		end

		local baseline = critChance(false, 10)
		assert.is_true(build.calcsTab.mainEnv.player.modDB:Flag(nil, "ApplyCriticalWeakness"))
		assert.are.equal(21, baseline)
		assert.are.equal(baseline, critChance(true, 0))
		assert.are.equal(baseline + 1, critChance(true, 1))
		assert.are.equal(baseline + 10, critChance(true, 10))
		assert.are.equal(baseline + 10, critChance(true, 20))
		assert.are.equal(baseline + 10, critChance(true, nil))

		build.configTab.input.customMods = "1300% increased Critical Hit Chance"
		assert.are.equal(98, critChance(false, 10))
		assert.are.equal(100, critChance(true, 10))
	end)

	it("converts millisecond ExposureDuration skill stats to seconds while keeping InflictExposure boolean", function()
		local function checkSupport(skillLine, supportLine, condVar, expectedDuration)
			newBuild()
			build.skillsTab:PasteSocketGroup(skillLine .. "\n" .. supportLine)
			build.mainSocketGroup = 1
			if condVar then
				-- Negative control: condition off -> 0 duration, no InflictExposure
				build.configTab:BuildModList()
				runCallback("OnFrame")
				local offSkill = build.calcsTab.mainEnv.player.mainSkill
				assert.are.equal(0, offSkill.skillModList:Sum("BASE", offSkill.skillCfg, "ExposureDuration"))
				assert.is_false(not not offSkill.skillModList:Flag(offSkill.skillCfg, "InflictExposure"))

				build.configTab.input[condVar] = true
				build.configTab:BuildModList()
			end
			runCallback("OnFrame")
			local skill = build.calcsTab.mainEnv.player.mainSkill
			assert.are.equal(expectedDuration, skill.skillModList:Sum("BASE", skill.skillCfg, "ExposureDuration"))
			assert.is_true(skill.skillModList:Flag(skill.skillCfg, "InflictExposure"))
		end

		checkSupport("Arc 20/0  1", "Lightning Exposure 1/0  1", "conditionEnemyShocked", 8)
		checkSupport("Frostbolt 20/0  1", "Cold Exposure 1/0  1", "conditionEnemyFrozen", 8)
		checkSupport("Fireball 20/0  1", "Fire Exposure 1/0  1", "conditionEnemyIgnited", 8)
		checkSupport("Seismic Cry 20/0  1", "Exposing Cry 1/0  1", nil, 5)
	end)
end)
