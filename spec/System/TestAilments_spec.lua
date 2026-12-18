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

	-- Equips a quarterstaff that inflicts Bleeding and Poison, plus one extra line
	local function equipStaffWith(line)
		build.itemsTab:CreateDisplayItemFromRaw([[
			Rarity: RARE
			Test Staff
			Long Quarterstaff
			100% chance to inflict Bleeding on Hit
			100% chance to Poison on Hit
			]] .. line .. [[

		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")
		return build.calcsTab.mainOutput
	end

	it("weapon without magnitude lines has base ailment magnitude", function()
		local output = equipStaffWith("")
		assert.are.equals(1, output.BleedMagnitudeEffect)
		assert.are.equals(1, output.PoisonMagnitudeEffect)
	end)

	it("applies bleeding magnitude inflicted with this weapon", function()
		local output = equipStaffWith("100% increased Magnitude of Bleeding inflicted with this Weapon")
		assert.are.equals(2, output.BleedMagnitudeEffect)
		assert.are.equals(1, output.PoisonMagnitudeEffect)
	end)

	it("applies poison magnitude inflicted with this weapon", function()
		local output = equipStaffWith("100% increased Magnitude of Poison inflicted with this Weapon")
		assert.are.equals(1, output.BleedMagnitudeEffect)
		assert.are.equals(2, output.PoisonMagnitudeEffect)
	end)

	-- Equips a one-handed sword that inflicts Bleeding, plus one extra line, into the next empty weapon slot
	local function equipSwordWith(line)
		build.itemsTab:CreateDisplayItemFromRaw([[
			Rarity: RARE
			Test Sword
			Shortsword
			100% chance to inflict Bleeding on Hit
			]] .. line .. [[

		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")
		return build.calcsTab.mainOutput
	end

	it("applies magnitude inflicted with this weapon only to that weapon when dual wielding", function()
		equipSwordWith("")
		local output = equipSwordWith("")
		local baseBleedDPS = output.MainHand.BleedDPS
		assert.is_true(baseBleedDPS > 0)
		assert.are.equals(baseBleedDPS, output.OffHand.BleedDPS)

		newBuild()
		equipSwordWith("100% increased Magnitude of Bleeding inflicted with this Weapon")
		output = equipSwordWith("")
		assert.is.near(baseBleedDPS * 2, output.MainHand.BleedDPS, 0.0001)
		assert.is.near(baseBleedDPS, output.OffHand.BleedDPS, 0.0001)

		newBuild()
		equipSwordWith("")
		output = equipSwordWith("100% increased Magnitude of Bleeding inflicted with this Weapon")
		assert.is.near(baseBleedDPS, output.MainHand.BleedDPS, 0.0001)
		assert.is.near(baseBleedDPS * 2, output.OffHand.BleedDPS, 0.0001)
	end)
end)
