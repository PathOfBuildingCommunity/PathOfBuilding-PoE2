describe("TestAilments", function()
	before_each(function()
		newBuild()
	end)

	teardown(function()
		-- newBuild() takes care of resetting everything in setup()
	end)

	--TODO: Shock not supported currently
	--it("maximum shock value", function()
	--end)

	--TODO: Shock not supported currently
	--it("bleed is buffed by bleed chance", function()
	--end)

	it("does not double count chaos damage taken for chaos poison", function()
		build.skillsTab:PasteSocketGroup("skillId:WeaponGrantedChaosboltPlayer Chaos Bolt 1/0  1\nPoison I 1/0  1\n")
		runCallback("OnFrame")

		local baseEffMult = build.calcsTab.mainOutput.PoisonEffMult
		assert.True(baseEffMult and baseEffMult > 0)

		build.configTab.input.customMods = "Nearby enemies take 10% increased Chaos Damage"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(1.1, build.calcsTab.mainOutput.PoisonEffMult)
	end)

	it("applies Unbound Avatar to Comet only while Unbound and respects Elemental Focus", function()
		build.skillsTab:PasteSocketGroup("Comet 20/0  1\n")
		local spec = build.spec
		local invoker = spec.tree.ascendNameMap.Invoker
		spec:SelectClass(invoker.classId)
		spec:SelectAscendClass(invoker.ascendClassId)
		spec:AllocNode(spec.nodes[64031]) -- ...and I Shall Rage
		runCallback("OnFrame")

		local baseHit = build.calcsTab.mainOutput.AverageHit
		assert.True(baseHit > 0)
		assert.are.equal(0, build.calcsTab.mainOutput.ShockChanceOnHit or 0)

		build.configTab.input.Unbound = true
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local output = build.calcsTab.mainOutput
		-- Hit ranges round to integer damage before averaging.
		assert.near(1.5, output.AverageHit / baseHit, 0.001)
		assert.True((output.ShockChanceOnHit or 0) > 0)
		assert.True((output.IgniteDPS or 0) > 0)

		build.skillsTab:PasteSocketGroup("Comet 20/0  1\nElemental Focus 1/0  1\n")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		runCallback("OnFrame")
		assert.True(build.calcsTab.mainOutput.AverageHit > output.AverageHit)
		assert.are.equal(0, build.calcsTab.mainOutput.ShockChanceOnHit or 0)
		assert.are.equal(0, build.calcsTab.mainOutput.IgniteDPS or 0)
  end)
	it("aggravates Bleeding Concoction's own bleed without aggravating other attacks", function()
		build.skillsTab:PasteSocketGroup("skillId:BleedingConcoctionPlayer Bleeding Concoction 20/0  1")
		build.skillsTab:PasteSocketGroup("skillId:AcidicConcoctionPlayer Acidic Concoction 20/0  1")
		build.mainSocketGroup = 1
		runCallback("OnFrame")
		local output = build.calcsTab.mainOutput
		assert.are.equals(100, output.BleedChance)
		assert.are.equals(2, output.BleedMagnitudeEffect)

		build.configTab.input.conditionBleedAggravated = true
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.are.equals(output.BleedDPS, build.calcsTab.mainOutput.BleedDPS)

		build.mainSocketGroup = 2
		build.configTab.input.conditionBleedAggravated = false
		build.configTab.input.customMods = "100% chance to Bleed on Hit"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.are.equals(1, build.calcsTab.mainOutput.BleedMagnitudeEffect)
	end)

	it("applies Fulminating Concoction's Shock chance and scales Shock magnitude with quality", function()
		build.skillsTab:PasteSocketGroup("skillId:FulminatingConcoctionPlayer Fulminating Concoction 20/0  1")
		build.configTab.input.conditionEnemyShocked = true
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local output = build.calcsTab.mainOutput
		local baseChance = output.MainHand.LightningHitAverage / output.EnemyAilmentThreshold * data.gameConstants.ShockChanceMultiplier
		assert.are.near(3 * baseChance, output.MainHand.ShockChanceOnHit, 1e-9)
		assert.are.equals(30, output.CurrentShock)

		build.skillsTab.socketGroupList[1].gemList[1].quality = 20
		build.buildFlag = true
		runCallback("OnFrame")
		assert.are.equals(36, build.calcsTab.mainOutput.CurrentShock)
  end)
	it("separates Swift Affliction skill and ailment duration penalties", function()
		build.itemsTab:CreateDisplayItemFromRaw("New Item\nWarmonger Bow")
		build.itemsTab:AddDisplayItem()
		build.configTab.input.customMods = "50% reduced Skill Effect Duration"
		build.configTab:BuildModList()

		local function checkCloud(name, id, poisonDuration)
			build.skillsTab:PasteSocketGroup(name .. " 20/0  1\nSwift Affliction I 1/0  1")
			build.mainSocketGroup = #build.skillsTab.socketGroupList
			local group = build.skillsTab.socketGroupList[build.mainSocketGroup]
			group.gemList[1].statSet = { [id] = 2 }
			runCallback("OnFrame")

			local output = build.calcsTab.mainOutput
			assert.are.equals(0.4, output.DurationMod)
			assert.are.near(poisonDuration, output.PoisonDuration, 1e-9)
		end

		-- Both skills have 50% reduced and 20% less skill duration. Only Poisonburst applies these to its poison as well.
		checkCloud("Poisonburst Arrow", "PoisonBurstArrowPlayer", 4 * 0.5 * 0.8 * 0.8)
		checkCloud("Gas Arrow", "GasArrowPlayer", 4 * 0.8)
	end)

	it("uses damage after enemy resistance for the chance to Shock", function()
		build.skillsTab:PasteSocketGroup("Spark 20/0  1\n")
		build.configTab.input.enemyLightningResist = 0
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local chance = build.calcsTab.mainOutput.ShockChanceOnHit
		assert.True(chance > 0 and chance < 50)

		build.configTab.input.enemyLightningResist = 50
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.True(math.abs(chance / 2 - build.calcsTab.mainOutput.ShockChanceOnHit) < 1e-9)
	end)

	it("counts one Ignite per full Flameblast channel", function()
		build.skillsTab:PasteSocketGroup("Flameblast 20/0  1\n")
		build.skillsTab.socketGroupList[1].gemList[1].skillStageCount = 10
		build.configTab.input.customMods = "Hits always Ignite"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local output = build.calcsTab.mainOutput
		assert.are.equals(2.5, output.ChannelTime)
		assert.are.near(output.IgniteDuration / output.ChannelTime, output.IgniteStackPotential, 1e-9)
	end)

	it("applies Radiant Grief's light radius to all ignites and only Radiance's area", function()
		local helmet = new("Item"):Item([[
			Rarity: UNIQUE
			Radiant Grief
			Lace Hood
			Implicits: 1
			Grants Skill: Level 20 Radiance
			30% increased Light Radius
			Increases and Reductions to Light Radius also
			apply to Ignite Magnitude
		]])
		build.itemsTab:AddItem(helmet)
		build.itemsTab:EquipItemInSet(helmet, build.itemsTab.activeItemSetId)
		build.configTab.input.customMods = [[
			10% reduced Light Radius
			50% more Light Radius
			20% increased Area of Effect
		]]
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local radiance = build.calcsTab.mainOutput
		assert.are.equal(0, radiance.AverageHit)
		assert.are.equal(100, radiance.IgniteChance)
		assert.is_true(radiance.IgniteDPS > 0)
		assert.are.equal(radiance.IgniteDPS, radiance.CombinedDPS)
		assert.are.equal(1.2, radiance.IgniteMagnitudeEffect)
		assert.are.equal(1.4, radiance.AreaOfEffectMod)

		build.skillsTab:PasteSocketGroup("Firestorm 20/0  1")
		build.mainSocketGroup = 2
		runCallback("OnFrame")
		local firestorm = build.calcsTab.mainOutput
		assert.are.equal(1.2, firestorm.IgniteMagnitudeEffect)
		assert.are.equal(1.2, firestorm.AreaOfEffectMod)

		build.configTab.input.customMods = build.configTab.input.customMods .. "\nIncreases and Reductions to Light Radius also apply to Area of Effect at 40% of their value"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.are.equal(1.28, build.calcsTab.mainOutput.AreaOfEffectMod)
	end)

	it("adds Flammability from other hits in the last 8 seconds to the chance to Ignite", function()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1\n")
		build.configTab.input.customMods = "Never deal Critical Hits"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local output = build.calcsTab.mainOutput
		local hitRate = (output.HitSpeed or output.Speed) * output.DpsMultiplier * output.HitChance / 100
		local chance = output.IgniteChanceOnHit
		assert.True(chance > 0 and chance < 50)

		build.configTab.input.customMods = "Never deal Critical Hits\n100% more Cast Speed"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local fasterOutput = build.calcsTab.mainOutput
		assert.are.equals(2, (fasterOutput.HitSpeed or fasterOutput.Speed) / (output.HitSpeed or output.Speed))

		-- chance = magnitude * hits in the last 8 seconds, including this one
		assert.True(hitRate * 8 >= 1)
		local magnitude = chance / (hitRate * 8)
		assert.True(math.abs(magnitude * 2 * hitRate * 8 - fasterOutput.IgniteChanceOnHit) < 1e-9)
	end)

	it("parses magnitude of elemental ailments you inflict", function()
		local mods, extra = modLib.parseMod("21% increased Magnitude of Elemental Ailments you inflict")
		assert.is_nil(extra)
		assert.are.equals(3, #mods)
		assert.are.equals("AilmentMagnitude", mods[1].name)
		assert.are.equals(KeywordFlag.Ignite, mods[1].keywordFlags)
		assert.are.equals("EnemyShockMagnitude", mods[2].name)
		assert.are.equals("EnemyChillMagnitude", mods[3].name)
	end)

	it("parses minion magnitude of damaging ailments", function()
		local mods, extra = modLib.parseMod("Minions have 21% increased Magnitude of Damaging Ailments")
		assert.is_nil(extra)
		assert.are.equals("MinionModifier", mods[1].name)
		assert.are.equals("AilmentMagnitude", mods[1].value.mod.name)
		assert.are.equals(21, mods[1].value.mod.value)
	end)

	it("applies magnitude of elemental ailments with spells to spell ignite and shock", function()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1\n")
		runCallback("OnFrame")
		assert.are.equals(1, build.calcsTab.mainOutput.IgniteMagnitudeEffect)

		build.configTab.input.customMods = "21% increased Magnitude of Elemental Ailments you inflict with Spells"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.are.equals(1.21, build.calcsTab.mainOutput.IgniteMagnitudeEffect)

		newBuild()
		build.skillsTab:PasteSocketGroup("Spark 20/0  1\n")
		build.configTab.input.customMods = "21% increased Magnitude of Elemental Ailments you inflict with Spells"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.are.equals(1.21, build.calcsTab.mainOutput.ShockEffectMod)
	end)

	it("applies Searing Flame III hit damage and ignite magnitude modifiers", function()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1\n")
		runCallback("OnFrame")
		local baseHit = build.calcsTab.mainOutput.AverageHit
		assert.are.equals(1, build.calcsTab.mainOutput.IgniteMagnitudeEffect)

		newBuild()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1\nSearing Flame III 20/0  1\n")
		runCallback("OnFrame")
		assert.are.near(baseHit * 0.60, build.calcsTab.mainOutput.AverageHit, baseHit * 0.005)
		assert.are.near(2.5, build.calcsTab.mainOutput.IgniteMagnitudeEffect, 0.005)
	end)

	it("applies Herald of Blood buff increased Bleeding magnitude only to Bleeding while enabled", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			Rarity: Rare
			Test Sword
			Shortsword
			100% chance to inflict Bleeding on Hit
			100% chance to Poison on Hit
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Herald of Blood 20/0  1")
		runCallback("OnFrame")

		local heraldGroup
		for index, group in ipairs(build.skillsTab.socketGroupList) do
			if group.displayLabel == "Herald of Blood" then
				heraldGroup = group
			else
				build.mainSocketGroup = index
			end
		end
		assert.is_not_nil(heraldGroup)
		build.buildFlag = true
		runCallback("OnFrame")

		local withHerald = build.calcsTab.mainOutput
		assert.are.near(1.26, withHerald.BleedMagnitudeEffect, 0.0001)
		assert.are.equals(1, withHerald.PoisonMagnitudeEffect)

		heraldGroup.enabled = false
		build.buildFlag = true
		runCallback("OnFrame")

		local withoutHerald = build.calcsTab.mainOutput
		assert.are.equals(1, withoutHerald.BleedMagnitudeEffect)
		assert.are.equals(1, withoutHerald.PoisonMagnitudeEffect)
		assert.are.near(withoutHerald.BleedDPS * 1.26, withHerald.BleedDPS, 0.0001)
	end)
end)
