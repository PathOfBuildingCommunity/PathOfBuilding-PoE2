describe("TestDefence", function()
	before_each(function()
		newBuild()
	end)

	teardown(function()
		-- newBuild() takes care of resetting everything in setup()
	end)
	
	local function pob1and2Compat()
		build.configTab.input.customMods = build.configTab.input.customMods.."\n\z
		+18 to life\n\z
		-60% to chaos resistance\n\z
		+2 to mana\n\z
		"
		build.configTab:BuildModList()
		runCallback("OnFrame")
	end

	-- a small helper function to calculate damage taken from limited test parameters
	local function takenHitFromTypeMaxHit(type, enemyDamageMulti)
		return build.calcsTab.calcs.takenHitFromDamage(build.calcsTab.calcsOutput[type.."MaximumHitTaken"] * (enemyDamageMulti or 1), type, build.calcsTab.calcsEnv.player)
	end
	
	local function poolsRemainingAfterTypeMaxHit(type, enemyDamageMulti)
		local _, takenDamages = takenHitFromTypeMaxHit(type, enemyDamageMulti)
		return build.calcsTab.calcs.reducePoolsByDamage(nil, takenDamages, build.calcsTab.calcsEnv.player)
	end

	it("keeps scaled Life for both thresholds under Chaos Inoculation", function()
		local input = build.configTab.input
		input.customMods = "+100 to maximum Life\n50% increased maximum Life"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local life = build.calcsTab.mainOutput.Life

		input.customMods = input.customMods .. "\nChaos Inoculation\n+1000 to maximum Energy Shield\nAdd 20% of maximum Energy Shield to your Ailment Threshold\n100% increased Ailment Threshold"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local output = build.calcsTab.mainOutput
		assert.are.equal(1, output.Life)
		assert.are.equal(life, output.StunThreshold)
		assert.are.equal((math.ceil(life / 2) + 200) * 2, output.AilmentThreshold)
	end)

	it("keeps reserved Life without granting Low Life under Chaos Inoculation", function()
		build.configTab.input.customMods = "Chaos Inoculation\nReserves 25% of Life"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equal(1, build.calcsTab.mainOutput.LifeReserved)
		assert.are.equal(0, build.calcsTab.mainOutput.LifeUnreserved)
		assert.is_falsy(build.calcsTab.mainEnv.modDB:GetCondition("LowLife"))
	end)

	it("reserves Nightguard from Embrace the Night independently of Darkness", function()
		build.characterLevelAutoMode = false
		build.characterLevel = 50
		local node = build.spec.nodes[14793]
		node.alloc = true
		build.spec.allocNodes[node.id] = node
		build.configTab.input.customMods = "+5 to Maximum Darkness"
		build.configTab.input.reservedNightguard = 30
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local output = build.calcsTab.mainOutput
		assert.are.equal(100 + 10 * build.characterLevel, output.Nightguard)
		assert.are.equal(output.Nightguard - 30, output.UnreservedNightguard)
	end)

	it("requires both Low Life and a recent hit for Pain Attunement's damage buff", function()
		local input = build.configTab.input
		input.enemyCritChance = 100
		input.enemyCritDamage = 100
		input.customMods = "Pain Attunement\nHits against you have 20% reduced Critical Damage Bonus"

		local function check(lowLife, beenHit, damage)
			input.conditionLowLife = lowLife
			input.conditionBeenHitRecently = beenHit
			build.configTab:BuildModList()
			runCallback("OnFrame")
			assert.are.equal(damage, build.calcsTab.mainEnv.player.modDB:More(nil, "Damage"))
			assert.are.equal(2.2, build.calcsTab.mainOutput.EnemyCritEffect)
		end

		check(false, false, 1)
		check(true, false, 1)
		check(false, true, 1)
		check(true, true, 1.2)
	end)

	it("converts total energy shield modifiers to mana", function()
		build.configTab.input.customMods = "Convert 100% of maximum Energy Shield to maximum Mana\n100% increased maximum Mana"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local manaWithoutTotalEnergyShield = build.calcsTab.mainOutput.Mana
		local env = build.calcsTab.mainEnv
		local player = env.player

		player.modDB:NewMod("EnergyShieldTotal", "BASE", 100, "Test")
		player.output = { }
		build.calcsTab.calcs.defence(env, player)

		assert.are.equals(0, player.output.EnergyShield)
		assert.are.equals(0, player.modDB:Sum("BASE", nil, "ExtraMana"))
		assert.are.equals(100, player.modDB:Sum("BASE", nil, "ManaTotal"))
		assert.are.equals(manaWithoutTotalEnergyShield + 100, player.output.Mana)
	end)

	it("Geofri's Sanctuary mods work", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
		Geofri's Sanctuary
		Revered Vestments
		League: Runes of Aldur
		Implicits: 1
		+1% to all Maximum Elemental Resistances
		(150-200)% increased Armour
		+(10-20)% to all Elemental Resistances
		Your maximum Energy Shield is equal to (200-300)% of your Strength
		Maximum Energy Shield cannot be Converted
		Regenerate 2 Life per second for every 10 Intelligence
		Zealot's Oath]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")

		local output = build.calcsTab.mainOutput
		assert.are.equals(round(output.Str * 2.5), output.EnergyShield)

		local manaWithoutEldritchBattery = output.Mana
		build.configTab.input.customMods = "Converts all Energy Shield to Mana"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		output = build.calcsTab.mainOutput
		assert.are.equals(round(output.Str * 2.5), output.EnergyShield)
		assert.are.equals(manaWithoutEldritchBattery, output.Mana)
	end)
	it("applies energy shield modifiers to runic ward when redirected", function()
		build.configTab.input.customMods = [[
			+100 to maximum Runic Ward
			100% increased maximum Runic Ward
			100% increased maximum Energy Shield
			Increases and Reductions to maximum Energy Shield instead apply to Ward
		]]
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(300, build.calcsTab.mainOutput.Ward)
	end)

	it("does not apply energy shield more modifiers to redirected runic ward", function()
		build.configTab.input.customMods = [[
			+100 to maximum Runic Ward
			100% more maximum Energy Shield
			Increases and Reductions to maximum Energy Shield instead apply to Ward
		]]
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(100, build.calcsTab.mainOutput.Ward)
	end)

	it("applies mana regeneration to runic ward before mana degeneration", function()
		build.configTab.input.customMods = "+100 to maximum Runic Ward\nLose 5% of maximum Mana per Second"
		build.configTab:BuildModList()
		build.itemsTab:CreateDisplayItemFromRaw([[
			Test Wand
			Runic Fork
			Sockets: S
			Rune: Warding Rune of Equinox
			Implicits: 3
			{enchant}{rune}40% less Mana Regeneration Rate
			{enchant}{rune}Mana Recovery from Regeneration is also applied to Runic Ward
			{enchant}{rune}Bonded: 20% increased Runic Ward Regeneration Rate if you've dealt a Critical Hit Recently
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")

		local output = build.calcsTab.mainOutput
		assert.is_true(output.ManaDegen > 0)
		assert.are.near(output.ManaRegen, output.WardRecovery, 0.1)
		assert.are.near(output.ManaRegen - output.ManaDegen, output.ManaRegenRecovery, 0.1)
	end)

	it("applies life flask recovery to runic ward through Warding Rune of Nourishment", function()
		build.skillsTab:PasteSocketGroup("Ball Lightning 1/0  1")
		build.itemsTab:CreateDisplayItemFromRaw([[
			Test Gloves
			Runeforged Stocky Mitts
			Sockets: S
			Rune: Warding Rune of Nourishment
			Implicits: 2
			{enchant}{rune}15% Life Recovery from Flasks also applies to Runic Ward
			{enchant}{rune}Bonded: 15% increased Life Recovery from Flasks
		]])
		build.itemsTab:AddDisplayItem()
		build.itemsTab:CreateDisplayItemFromRaw([[
			Test Flask
			Ultimate Life Flask
			Life Flask Effects are not removed when Unreserved Life is Filled
		]])
		build.itemsTab:AddDisplayItem()
		build.itemsTab:EquipItemInSet(build.itemsTab.items[2], build.itemsTab.activeItemSetId)
		build.itemsTab.slots["Flask 1"].active = true
		runCallback("OnFrame")

		local output = build.calcsTab.calcsOutput
		assert.are.equals(15, build.calcsTab.calcsEnv.player.modDB:Sum("BASE", nil, "LifeFlaskRecoveryAppliesToWard"))
		assert.is_true(output.LifeRecovery > 0)
		assert.is_true(output.WardRecovery > 0)
		assert.are.near(output.LifeRecovery * 0.15, output.WardRecovery, 0.01)
	end)

	it("includes runic ward in comprehensive net recovery", function()
		build.configTab.input.customMods = "+100 to maximum Runic Ward"
		build.configTab.input.enemyDamageType = "DamageOverTime"
		build.configTab.input.enemyFireDamage = 100
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local output = build.calcsTab.calcsOutput
		assert.are.equals(output.ComprehensiveNetLifeRegen + output.ComprehensiveNetManaRegen + output.ComprehensiveNetWardRegen + output.ComprehensiveNetEnergyShieldRegen, output.ComprehensiveTotalNetRegen)
	end)

	it("does not count fully bypassed runic ward as a hit pool", function()
		build.configTab.input.customMods = "All damage taken bypasses Runic Ward"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local withoutWard = build.calcsTab.calcsOutput.FireTotalHitPool

		build.configTab.input.customMods = "+100 to maximum Runic Ward\nAll damage taken bypasses Runic Ward"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local output = build.calcsTab.calcsOutput
		assert.are.equals(withoutWard, output.FireTotalHitPool)
		assert.is_true(output.NumberOfDamagingHits < data.misc.ehpCalcMaxIterationsToCalc)
	end)

	it("adds non-bypassed runic ward to damage over time pool", function()
		build.configTab.input.customMods = ""
		build.configTab.input.enemyDamageType = "DamageOverTime"
		build.configTab.input.enemyFireDamage = 100
		build.configTab:BuildModList()
		runCallback("OnFrame")
		local withoutWard = build.calcsTab.calcsOutput.FireTotalPool

		build.configTab.input.customMods = "+100 to maximum Runic Ward"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(withoutWard + 100, build.calcsTab.calcsOutput.FireTotalPool)

		build.configTab.input.customMods = "+100 to maximum Runic Ward\nAll damage taken bypasses Runic Ward"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(withoutWard, build.calcsTab.calcsOutput.FireTotalPool)
	end)

	it("includes remaining runic ward in hit pool tracking", function()
		build.configTab.input.customMods = "+100 to maximum Runic Ward"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local output = build.calcsTab.calcsOutput
		local poolsRemaining = build.calcsTab.calcs.reducePoolsByDamage(nil, { Physical = 1 }, build.calcsTab.calcsEnv.player)

		assert.are.near(output.PhysicalTotalHitPool - 1, poolsRemaining.hitPoolRemaining, 0.01)

		build.configTab.input.customMods = "+100 to maximum Runic Ward\nAll damage taken bypasses Runic Ward"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		output = build.calcsTab.calcsOutput
		poolsRemaining = build.calcsTab.calcs.reducePoolsByDamage(nil, { Physical = 1 }, build.calcsTab.calcsEnv.player)
		assert.are.near(output.PhysicalTotalHitPool - 1, poolsRemaining.hitPoolRemaining, 0.01)
	end)

	it("no armour max hits", function()
		build.configTab.input.enemyIsBoss = "None"
		build.configTab.input.customMods = ""
		pob1and2Compat()

		assert.are.equals(60, build.calcsTab.calcsOutput.PhysicalMaximumHitTaken)
		assert.are.equals(38, build.calcsTab.calcsOutput.FireMaximumHitTaken)
		assert.are.equals(38, build.calcsTab.calcsOutput.ColdMaximumHitTaken)
		assert.are.equals(38, build.calcsTab.calcsOutput.LightningMaximumHitTaken)
		assert.are.equals(38, build.calcsTab.calcsOutput.ChaosMaximumHitTaken)

		build.configTab.input.customMods = "\z
		+200 to all resistances\n\z
		200% additional Physical Damage Reduction\n\z
		"
		pob1and2Compat()
		assert.are.equals(600, build.calcsTab.calcsOutput.PhysicalMaximumHitTaken)
		assert.are.equals(240, build.calcsTab.calcsOutput.FireMaximumHitTaken)
		assert.are.equals(240, build.calcsTab.calcsOutput.ColdMaximumHitTaken)
		assert.are.equals(240, build.calcsTab.calcsOutput.LightningMaximumHitTaken)
		assert.are.equals(240, build.calcsTab.calcsOutput.ChaosMaximumHitTaken)

		build.configTab.input.customMods = "\z
		+200 to all resistances\n\z
		+200 to all maximum resistances\n\z
		200% additional Physical Damage Reduction\n\z
		"
		build.configTab.input.enemyPhysicalOverwhelm = 15 -- should result 75% DR
		pob1and2Compat()
		assert.are.equals(240, build.calcsTab.calcsOutput.PhysicalMaximumHitTaken)
		assert.are.equals(600, build.calcsTab.calcsOutput.FireMaximumHitTaken)
		assert.are.equals(600, build.calcsTab.calcsOutput.ColdMaximumHitTaken)
		assert.are.equals(600, build.calcsTab.calcsOutput.LightningMaximumHitTaken)
		assert.are.equals(600, build.calcsTab.calcsOutput.ChaosMaximumHitTaken)

		build.configTab.input.customMods = "\z
		+200 to all resistances\n\z
		+200 to all maximum resistances\n\z
		50% reduced damage taken\n\z
		"
		pob1and2Compat()
		assert.are.equals(120, build.calcsTab.calcsOutput.PhysicalMaximumHitTaken)
		assert.are.equals(1200, build.calcsTab.calcsOutput.FireMaximumHitTaken)
		assert.are.equals(1200, build.calcsTab.calcsOutput.ColdMaximumHitTaken)
		assert.are.equals(1200, build.calcsTab.calcsOutput.LightningMaximumHitTaken)
		assert.are.equals(1200, build.calcsTab.calcsOutput.ChaosMaximumHitTaken)

		build.configTab.input.customMods = "\z
		+200 to all resistances\n\z
		+200 to all maximum resistances\n\z
		50% reduced damage taken\n\z
		50% less damage taken\n\z
		"
		pob1and2Compat()
		assert.are.equals(240, build.calcsTab.calcsOutput.PhysicalMaximumHitTaken)
		assert.are.equals(2400, build.calcsTab.calcsOutput.FireMaximumHitTaken)
		assert.are.equals(2400, build.calcsTab.calcsOutput.ColdMaximumHitTaken)
		assert.are.equals(2400, build.calcsTab.calcsOutput.LightningMaximumHitTaken)
		assert.are.equals(2400, build.calcsTab.calcsOutput.ChaosMaximumHitTaken)

		build.configTab.input.customMods = "\z
		+200 to all resistances\n\z
		+200 to all maximum resistances\n\z
		50% reduced damage taken\n\z
		50% less damage taken\n\z
		Nearby enemies deal 20% less damage\n\z
		"
		pob1and2Compat()
		assert.are.equals(300, build.calcsTab.calcsOutput.PhysicalMaximumHitTaken)
		assert.are.equals(3000, build.calcsTab.calcsOutput.FireMaximumHitTaken)
		assert.are.equals(3000, build.calcsTab.calcsOutput.ColdMaximumHitTaken)
		assert.are.equals(3000, build.calcsTab.calcsOutput.LightningMaximumHitTaken)
		assert.are.equals(3000, build.calcsTab.calcsOutput.ChaosMaximumHitTaken)
		local poolsRemaining = poolsRemainingAfterTypeMaxHit("Lightning", 0.8)
		assert.are.equals(0, floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))

		build.configTab.input.customMods = "\z
		+200 to all resistances\n\z
		+200 to all maximum resistances\n\z
		50% reduced damage taken\n\z
		50% less damage taken\n\z
		Nearby enemies deal 20% less damage\n\z
		Gain 100% of life as extra maximum energy shield\n\z
		intelligence provides no bonus to energy shield\n\z
		"
		pob1and2Compat()
		assert.are.equals(600, build.calcsTab.calcsOutput.PhysicalMaximumHitTaken)
		assert.are.equals(6000, build.calcsTab.calcsOutput.FireMaximumHitTaken)
		assert.are.equals(6000, build.calcsTab.calcsOutput.ColdMaximumHitTaken)
		assert.are.equals(6000, build.calcsTab.calcsOutput.LightningMaximumHitTaken)
		assert.are.equals(4500, build.calcsTab.calcsOutput.ChaosMaximumHitTaken)
		assert.are.equals(0, floor(poolsRemaining.EnergyShield))
		assert.are.equals(0, floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))
	end)

	it("armoured max hits", function()
		build.configTab.input.enemyIsBoss = "None"
		build.configTab.input.customMods = "\z
		+940 to maximum life\n\z
		+10000 to armour\n\z
		" -- hit of 2000 on 10000 armour results in 50% DR which reduces the damage to 1000 - total HP
		pob1and2Compat()
		assert.are.equals(1000, takenHitFromTypeMaxHit("Physical"))
		assert.are.equals(625, build.calcsTab.calcsOutput.FireMaximumHitTaken)
		assert.are.equals(625, build.calcsTab.calcsOutput.ColdMaximumHitTaken)
		assert.are.equals(625, build.calcsTab.calcsOutput.LightningMaximumHitTaken)
		assert.are.equals(625, build.calcsTab.calcsOutput.ChaosMaximumHitTaken)

		build.configTab.input.customMods = "\z
		+940 to maximum life\n\z
		+100000 to armour\n\z
		" -- hit of 5000 on 100000 armour results in 80% DR which reduces the damage to 1000 - total HP
		pob1and2Compat()
		assert.are.equals(1000, takenHitFromTypeMaxHit("Physical"))
		assert.are.equals(625, build.calcsTab.calcsOutput.FireMaximumHitTaken)
		assert.are.equals(625, build.calcsTab.calcsOutput.ColdMaximumHitTaken)
		assert.are.equals(625, build.calcsTab.calcsOutput.LightningMaximumHitTaken)
		assert.are.equals(625, build.calcsTab.calcsOutput.ChaosMaximumHitTaken)

		build.configTab.input.customMods = "\z
		+940 to maximum life\n\z
		+1000000000 to armour\n\z
		" -- 90% DR cap
		pob1and2Compat()
		assert.are.equals(1000, takenHitFromTypeMaxHit("Physical"))
		assert.are.equals(625, build.calcsTab.calcsOutput.FireMaximumHitTaken)
		assert.are.equals(625, build.calcsTab.calcsOutput.ColdMaximumHitTaken)
		assert.are.equals(625, build.calcsTab.calcsOutput.LightningMaximumHitTaken)
		assert.are.equals(625, build.calcsTab.calcsOutput.ChaosMaximumHitTaken)

		build.configTab.input.customMods = "\z
		+940 to maximum life\n\z
		+1000000000 to armour\n\z
		" -- 90% DR cap
		build.configTab.input.enemyPhysicalOverwhelm = 15 -- should result 75% DR
		pob1and2Compat()
		assert.are.equals(1000, takenHitFromTypeMaxHit("Physical"))
		assert.are.equals(625, build.calcsTab.calcsOutput.FireMaximumHitTaken)
		assert.are.equals(625, build.calcsTab.calcsOutput.ColdMaximumHitTaken)
		assert.are.equals(625, build.calcsTab.calcsOutput.LightningMaximumHitTaken)
		assert.are.equals(625, build.calcsTab.calcsOutput.ChaosMaximumHitTaken)

		build.configTab.input.customMods = "\z
		+940 to maximum life\n\z
		+10000 to armour\n\z
		+60% to all elemental resistances\n\z
		Armour applies to Fire, Cold and Lightning Damage taken from Hits instead of Physical Damage\n\z
		" -- with no resistances results should be same as physical
		pob1and2Compat()
		assert.are.equals(1000, build.calcsTab.calcsOutput.PhysicalMaximumHitTaken)
		assert.are.equals(1000, takenHitFromTypeMaxHit("Fire"))
		assert.are.equals(1000, takenHitFromTypeMaxHit("Cold"))
		assert.are.equals(1000, takenHitFromTypeMaxHit("Lightning"))
		assert.are.equals(625, build.calcsTab.calcsOutput.ChaosMaximumHitTaken)

		build.configTab.input.customMods = "\z
		+940 to maximum life\n\z
		+10000 to armour\n\z
		+110% to all elemental resistances\n\z
		Armour applies to Fire, Cold and Lightning Damage taken from Hits instead of Physical Damage\n\z
		" -- max hit should be 4000
		-- [max] [res]     [armour] [armour]      [max]  [res]
		-- 4000 * 0.5 * (1 - 10000 / (10000 + 5 * 4000 * 0.5)) = 1000
		pob1and2Compat()
		assert.are.equals(1000, build.calcsTab.calcsOutput.PhysicalMaximumHitTaken)
		assert.are.equals(1000, takenHitFromTypeMaxHit("Fire"))
		assert.are.equals(1000, takenHitFromTypeMaxHit("Cold"))
		assert.are.equals(1000, takenHitFromTypeMaxHit("Lightning"))
		assert.are.equals(625, build.calcsTab.calcsOutput.ChaosMaximumHitTaken)

		build.configTab.input.customMods = "\z
		+940 to maximum life\n\z
		+10000 to armour\n\z
		+110% to all elemental resistances\n\z
		Armour applies to Fire, Cold and Lightning Damage taken from Hits instead of Physical Damage\n\z
		50% less damage taken\n\z
		" -- max hit should be 6472
		-- [max] [res]     [armour] [armour]      [max]  [res]  [less]
		-- 6472 * 0.5 * (1 - 10000 / (10000 + 5 * 6472 * 0.5)) * 0.5 = 1000
		pob1and2Compat()
		assert.are.equals(2000, build.calcsTab.calcsOutput.PhysicalMaximumHitTaken)
		assert.are.equals(1000, takenHitFromTypeMaxHit("Fire"))
		assert.are.equals(1000, takenHitFromTypeMaxHit("Cold"))
		assert.are.equals(1000, takenHitFromTypeMaxHit("Lightning"))
		assert.are.equals(1250, build.calcsTab.calcsOutput.ChaosMaximumHitTaken)
	end)
	
	local function withinTenPercent(value, otherValue)
		local ratio = otherValue / value
		return 0.9 < ratio and ratio < 1.1
	end

	it("damage conversion max hits", function()
		build.configTab.input.enemyIsBoss = "None"

		build.configTab.input.customMods = "\z
		+940 to maximum life\n\z
		+200 to all resistances\n\z
		+200 to all maximum resistances\n\z
		50% reduced damage taken\n\z
		50% less damage taken\n\z
		50% of physical damage taken as fire\n\z
		"
		pob1and2Compat()
		assert.is.not_false(withinTenPercent(1000, takenHitFromTypeMaxHit("Physical")))

		build.configTab.input.customMods = "\z
		+940 to maximum life\n\z
		+200 to all resistances\n\z
		+200 to all maximum resistances\n\z
		50% reduced damage taken\n\z
		50% less damage taken\n\z
		50% of physical damage taken as fire\n\z
		50% of cold damage taken as fire\n\z
		"
		pob1and2Compat()
		assert.is.not_false(withinTenPercent(1000, takenHitFromTypeMaxHit("Physical")))
		assert.is.not_false(withinTenPercent(1000, takenHitFromTypeMaxHit("Cold")))

		build.configTab.input.customMods = "\z
		+940 to maximum life\n\z
		+10000 to armour\n\z
		+110% to all elemental resistances\n\z
		Armour applies to Fire, Cold and Lightning Damage taken from Hits instead of Physical Damage\n\z
		50% of physical damage taken as fire\n\z
		50% of cold damage taken as fire\n\z
		"
		pob1and2Compat()
		assert.is.not_false(withinTenPercent(1000, takenHitFromTypeMaxHit("Physical")))
		assert.is.not_false(withinTenPercent(1000, takenHitFromTypeMaxHit("Cold")))

		build.configTab.input.customMods = "\z
		+940 to maximum life\n\z
		+10000 to armour\n\z
		+110% to all elemental resistances\n\z
		Armour applies to Fire, Cold and Lightning Damage taken from Hits instead of Physical Damage\n\z
		50% of physical damage taken as fire\n\z
		50% of cold damage taken as fire\n\z
		50% less fire damage taken\n\z
		"
		pob1and2Compat()
		assert.is.not_false(withinTenPercent(1000, takenHitFromTypeMaxHit("Physical")))
		assert.is.not_false(withinTenPercent(1000, takenHitFromTypeMaxHit("Cold")))

		build.configTab.input.customMods = "\z
		+940 to maximum life\n\z
		+10000 to armour\n\z
		+110% to fire resistance\n\z
		Armour applies to Fire, Cold and Lightning Damage taken from Hits instead of Physical Damage\n\z
		100% of cold damage taken as fire\n\z
		50% of lightning damage taken as fire\n\z
		50% less fire damage taken\n\z
		"
		pob1and2Compat()
		assert.is.not_false(withinTenPercent(1000, takenHitFromTypeMaxHit("Physical")))
		assert.is.not_false(withinTenPercent(1000, takenHitFromTypeMaxHit("Cold")))

		build.configTab.input.customMods = "\z
		+99 to energy shield\n\z
		100% less attributes\n\z
		+60% to all elemental resistances\n\z
		25% of Elemental Damage from Hits taken as Chaos Damage\n\z
		Chaos Inoculation\n\z
		"
		pob1and2Compat()
		local poolsRemaining = poolsRemainingAfterTypeMaxHit("Cold")
		assert.are.equals(0, floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))
	end)
	
	it("damage conversion to different size pools", function()
		-- conversion into a smaller pool
		build.configTab.input.customMods = "\z
		+40 to maximum life\n\z
		+950 to mana\n\z
		+10000 to armour\n\z
		+110% to all elemental resistances\n\z
		Armour applies to Fire, Cold and Lightning Damage taken from Hits instead of Physical Damage\n\z
		100% of Lightning Damage is taken from Mana before Life\n\z
		10% of lightning damage taken as cold damage\n\z
		"   -- Small amount of conversion into a smaller pool leads to the higher pool damage type (lightning) draining it's own excess pool (mana), and then joining back on the shared pools (life)
		pob1and2Compat()
		local poolsRemaining = poolsRemainingAfterTypeMaxHit("Lightning")
		assert.are.equals(0, floor(poolsRemaining.Mana))
		assert.are.equals(0, floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))

		build.configTab.input.customMods = "\z
		+140 to maximum life\n\z
		+950 to mana\n\z
		+10000 to armour\n\z
		+110% to all elemental resistances\n\z
		Armour applies to Fire, Cold and Lightning Damage taken from Hits instead of Physical Damage\n\z
		100% of Lightning Damage is taken from Mana before Life\n\z
		20% of lightning damage taken as cold damage\n\z
		"   -- This is a case where cold damage drains the whole life pool and lightning damage drains the entire mana pool, leaving nothing
		pob1and2Compat()
		poolsRemaining = poolsRemainingAfterTypeMaxHit("Lightning")
		assert.are.equals(0, floor(poolsRemaining.Mana))
		assert.are.equals(0, floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))

		build.configTab.input.customMods = "\z
		+40 to maximum life\n\z
		+1950 to mana\n\z
		+10000 to armour\n\z
		+110% to all elemental resistances\n\z
		Armour applies to Fire, Cold and Lightning Damage taken from Hits instead of Physical Damage\n\z
		100% of Lightning Damage is taken from Mana before Life\n\z
		20% of lightning damage taken as cold damage\n\z
		"   -- Any extra mana in this case will not help and be left over after death, since life hits 0 from the cold damage alone
		pob1and2Compat()
		poolsRemaining = poolsRemainingAfterTypeMaxHit("Lightning")
		assert.are.not_false(1000 < round(poolsRemaining.Mana))
		assert.are.equals(0, floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))

		-- conversion into a bigger pool
		build.configTab.input.customMods = "\z
		+40 to maximum life\n\z
		+950 to mana\n\z
		+10000 to armour\n\z
		+110% to all elemental resistances\n\z
		Armour applies to Fire, Cold and Lightning Damage taken from Hits instead of Physical Damage\n\z
		100% of Lightning Damage is taken from Mana before Life\n\z
		90% of cold damage taken as lightning damage\n\z
		"   -- With inverted conversion amounts the behaviour of converting into a bigger pool should be exactly the same as converting into a lower one.
		pob1and2Compat()
		poolsRemaining = poolsRemainingAfterTypeMaxHit("Cold")
		assert.are.equals(0, floor(poolsRemaining.Mana))
		assert.are.equals(0, floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))

		build.configTab.input.customMods = "\z
		+140 to maximum life\n\z
		+950 to mana\n\z
		+10000 to armour\n\z
		+110% to all elemental resistances\n\z
		Armour applies to Fire, Cold and Lightning Damage taken from Hits instead of Physical Damage\n\z
		100% of Lightning Damage is taken from Mana before Life\n\z
		80% of cold damage taken as lightning damage\n\z
		"
		pob1and2Compat()
		poolsRemaining = poolsRemainingAfterTypeMaxHit("Cold")
		assert.are.equals(0, floor(poolsRemaining.Mana))
		assert.are.equals(0, floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))

		build.configTab.input.customMods = "\z
		+40 to maximum life\n\z
		+1950 to mana\n\z
		+10000 to armour\n\z
		+110% to all elemental resistances\n\z
		Armour applies to Fire, Cold and Lightning Damage taken from Hits instead of Physical Damage\n\z
		100% of Lightning Damage is taken from Mana before Life\n\z
		80% of cold damage taken as lightning damage\n\z
		"
		pob1and2Compat()
		poolsRemaining = poolsRemainingAfterTypeMaxHit("Cold")
		assert.are.not_false(1000 < round(poolsRemaining.Mana))
		assert.are.equals(0, floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))

		build.configTab.input.customMods = "\z
		+940 to maximum life\n\z
		+950 to mana\n\z
		+1000 to energy shield\n\z
		+10000 to armour\n\z
		+110% to all elemental resistances\n\z
		Armour applies to Fire, Cold and Lightning Damage taken from Hits instead of Physical Damage\n\z
		100% of Lightning Damage is taken from Mana before Life\n\z
		80% of cold damage taken as lightning damage\n\z
		50% of fire damage taken as chaos damage\n\z
		"
		pob1and2Compat()
		poolsRemaining = poolsRemainingAfterTypeMaxHit("Cold")
		assert.are.equals(0, floor(poolsRemaining.EnergyShield))
		assert.are.equals(0, floor(poolsRemaining.Mana))
		assert.are.not_false(1 >= floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))
		poolsRemaining = poolsRemainingAfterTypeMaxHit("Fire")
		assert.are.equals(0, floor(poolsRemaining.EnergyShield))
		assert.are.equals(1000, floor(poolsRemaining.Mana))
		assert.are.not_false(1 >= floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))
	end)

	it("energy shield bypass tests #pet", function()
		build.configTab.input.enemyIsBoss = "None"
		build.configTab.input.customMods = [[
			+40 to maximum life
			+300 to energy shield
			50% of damage taken bypasses energy shield
			You have no intelligence
			+60% to all resistances
		]]
		pob1and2Compat()
		local poolsRemaining = poolsRemainingAfterTypeMaxHit("Chaos")
		assert.are.equals(100, round(poolsRemaining.EnergyShield))
		assert.are.equals(0, floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))
		assert.are.equals(200, build.calcsTab.calcsOutput.FireMaximumHitTaken)
		assert.are.equals(200, build.calcsTab.calcsOutput.ChaosMaximumHitTaken)

		-- Make sure we can't reach over 100% bypass
		build.configTab.input.customMods = [[
			+40 to maximum life
			+100 to energy shield
			physical damage taken bypasses energy shield
			You have no intelligence
			+60% to all resistances
		]]
		pob1and2Compat()
		assert.are.equals(100, build.calcsTab.calcsOutput.PhysicalMaximumHitTaken)
		assert.are.equals(200, build.calcsTab.calcsOutput.FireMaximumHitTaken)
		assert.are.equals(150, build.calcsTab.calcsOutput.ChaosMaximumHitTaken)
		poolsRemaining = poolsRemainingAfterTypeMaxHit("Physical")
		assert.are.equals(100, floor(poolsRemaining.EnergyShield))
		assert.are.equals(0, floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))
		poolsRemaining = poolsRemainingAfterTypeMaxHit("Chaos")
		assert.are.equals(0, floor(poolsRemaining.EnergyShield))
		assert.are.equals(0, floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))
		-- Chaos damage should still bypass
		build.configTab.input.customMods = build.configTab.input.customMods .. "\nAll damage taken bypasses energy shield"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.are.equals(100, build.calcsTab.calcsOutput.PhysicalMaximumHitTaken)
		assert.are.equals(100, build.calcsTab.calcsOutput.FireMaximumHitTaken)
		assert.are.equals(100, build.calcsTab.calcsOutput.ChaosMaximumHitTaken)
		poolsRemaining = poolsRemainingAfterTypeMaxHit("Physical")
		assert.are.equals(100, floor(poolsRemaining.EnergyShield))
		assert.are.equals(0, floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))
		poolsRemaining = poolsRemainingAfterTypeMaxHit("Chaos")
		assert.are.equals(100, round(poolsRemaining.EnergyShield))
		assert.are.equals(0, floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))

		-- Bypass + MoM
		build.configTab.input.customMods = [[
			+40 to maximum life
			+50 to mana
			+200 to energy shield
			50% of damage taken bypasses energy shield
			50% of Lightning Damage is taken from Mana before Life
			intelligence provides no bonus to energy shield
			+60% to all resistances
		]]
		pob1and2Compat()
		assert.are.equals(400, build.calcsTab.calcsOutput.LightningMaximumHitTaken)
		assert.are.equals(200, build.calcsTab.calcsOutput.FireMaximumHitTaken)
		assert.are.equals(200, build.calcsTab.calcsOutput.ChaosMaximumHitTaken)
		poolsRemaining = poolsRemainingAfterTypeMaxHit("Chaos")
		assert.are.equals(0, round(poolsRemaining.EnergyShield))
		assert.are.equals(0, floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))
		poolsRemaining = poolsRemainingAfterTypeMaxHit("Fire")
		assert.are.equals(100, round(poolsRemaining.EnergyShield))
		assert.are.equals(0, floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))
		poolsRemaining = poolsRemainingAfterTypeMaxHit("Lightning")
		assert.are.equals(0, round(poolsRemaining.EnergyShield))
		assert.are.equals(0, floor(poolsRemaining.Mana))
		assert.are.equals(0, floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))

		build.configTab.input.customMods = [[
			+40 to maximum life
			+150 to mana
			+300 to energy shield
			50% of damage taken bypasses energy shield
			50% of Lightning Damage is taken from Mana before Life
			intelligence provides no bonus to energy shield
			+60% to all resistances
		]]
		pob1and2Compat()
		assert.are.equals(400, build.calcsTab.calcsOutput.LightningMaximumHitTaken)
		assert.are.equals(200, build.calcsTab.calcsOutput.FireMaximumHitTaken)
		assert.are.equals(200, build.calcsTab.calcsOutput.ChaosMaximumHitTaken)
		poolsRemaining = poolsRemainingAfterTypeMaxHit("Chaos")
		assert.are.equals(100, round(poolsRemaining.EnergyShield))
		assert.are.equals(0, floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))
		poolsRemaining = poolsRemainingAfterTypeMaxHit("Fire")
		assert.are.equals(200, round(poolsRemaining.EnergyShield))
		assert.are.equals(0, floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))
		poolsRemaining = poolsRemainingAfterTypeMaxHit("Lightning")
		assert.are.equals(100, round(poolsRemaining.EnergyShield))
		assert.are.equals(100, floor(poolsRemaining.Mana))
		assert.are.equals(0, floor(poolsRemaining.Life))
		assert.are.equals(0, floor(poolsRemaining.OverkillDamage))
	end)
	
	it("uses ordinary block chance against blockable spell hits", function()
		build.configTab.input.enemyIsBoss = "None"
		build.configTab.input.enemyDamageType = "SpellProjectile"
		build.configTab.input.customMods = [[
			20% chance to block
		]]
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(20, build.calcsTab.calcsOutput.EffectiveBlockChance)
		assert.are.equals(20, build.calcsTab.calcsOutput.EffectiveProjectileBlockChance)
		assert.are.equals(20, build.calcsTab.calcsOutput.EffectiveSpellProjectileBlockChance)
		assert.are.equals(80, build.calcsTab.calcsOutput.ConfiguredDamageChance)
		build.configTab.input.enemyDamageType = "Spell"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.are.equals(20, build.calcsTab.calcsOutput.EffectiveSpellBlockChance)
		assert.are.equals(80, build.calcsTab.calcsOutput.ConfiguredDamageChance)

		build.configTab.input.customMods = [[
			20% chance to block
			+10% chance to block spells
		]]
		build.configTab:BuildModList()
		runCallback("OnFrame")
		assert.are.equals(30, build.calcsTab.calcsOutput.EffectiveSpellBlockChance)
		assert.are.equals(70, build.calcsTab.calcsOutput.ConfiguredDamageChance)

		build.configTab.input.enemyDamageType = "Average"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		assert.are.equals(25, build.calcsTab.calcsOutput.EffectiveAverageBlockChance)
		assert.are.equals(75, build.calcsTab.calcsOutput.ConfiguredDamageChance)
	end)

	it("uses the ordinary block cap and respects unblockable spell hits", function()
		build.configTab.input.enemyDamageType = "Spell"
		build.configTab.input.customMods = "+70% to Block chance\n+10% to maximum Block chance"
		build.configTab:BuildModList()
		build.calcsTab:BuildOutput()

		local output = build.calcsTab.calcsOutput
		assert.are.equals(60, output.EffectiveSpellBlockChance)
		assert.are.equals(60, output.SpellBlockChanceMax)
		assert.are.equals(0, output.SpellBlockChanceOverCap)
		assert.are.equals(40, output.ConfiguredDamageChance)

		build.configTab.enemyModList:NewMod("CannotBeBlocked", "FLAG", true, "Test")
		build.calcsTab:BuildOutput()

		output = build.calcsTab.calcsOutput
		assert.are.equals(0, output.EffectiveSpellBlockChance)
		assert.are.equals(100, output.ConfiguredDamageChance)
	end)

	describe("life loss prevention and Runic Ward", function()
		local function hit(life, ward, damage, prevent, preventBelowHalf, maxLife)
			prevent = prevent or 0
			preventBelowHalf = preventBelowHalf or 0
			local modDB = new("ModDB"):ModDB()
			modDB:NewMod("LifeLossBelowHalfPrevented", "BASE", preventBelowHalf, "Test")
			local effectiveBelowHalf = (1 - prevent / 100) * preventBelowHalf
			local output = {
				Life = maxLife or life,
				LifeRecoverable = life,
				Ward = ward,
				EnergyShieldRecoveryCap = 0,
				sharedMindOverMatter = 0,
				preventedLifeLoss = prevent,
				preventedLifeLossBelowHalf = effectiveBelowHalf,
				preventedLifeLossTotal = prevent + effectiveBelowHalf,
			}
			for damageType in pairs(damage) do
				output[damageType .. "EnergyShieldBypass"] = 0
				output[damageType .. "MindOverMatter"] = 0
			end
			return build.calcsTab.calcs.reducePoolsByDamage(nil, damage, { output = output, modDB = modDB })
		end

		it("exhausts fractional Life exactly at the lethal damage threshold", function()
			local life = 639.75302400000044
			local pools = hit(life, 0, { Physical = life / 0.8 }, 20)
			assert.are.equal(0, pools.Life)
			assert.are.near(0, pools.OverkillDamage, 1e-9)
			assert.are.near(life / 4, pools.LifeLossLostOverTime, 1e-9)
		end)

		it("counts lethal overkill without deferring it as Life loss", function()
			local life = 639.75302400000044
			local pools = hit(life, 0, { Physical = life / 0.8 + 100 }, 20)
			assert.are.equal(0, pools.Life)
			assert.are.near(100, pools.OverkillDamage, 1e-9)
			assert.are.near(life / 4, pools.LifeLossLostOverTime, 1e-9)
			local physical = pools.resourcesLostToTypeDamage.Physical
			assert.are.near(life, physical.life, 1e-9)
			assert.are.near(life / 4, physical.lifeLossPrevented, 1e-9)
			assert.are.near(100, physical.overkill, 1e-9)
		end)

		it("caps below-half prevention at the Life available to lose", function()
			local pools = hit(40, 0, { Physical = 100 }, 0, 50, 100)
			assert.are.equal(0, pools.Life)
			assert.are.near(20, pools.OverkillDamage, 1e-9)
			assert.are.equal(0, pools.LifeLossLostOverTime)
			assert.are.near(40, pools.LifeBelowHalfLossLostOverTime, 1e-9)
		end)

		it("combines general and below-half prevention on a lethal hit", function()
			local pools = hit(40, 0, { Physical = 120 }, 20, 50, 100)
			assert.are.equal(0, pools.Life)
			assert.are.near(20, pools.OverkillDamage, 1e-9)
			assert.are.near(20, pools.LifeLossLostOverTime, 1e-9)
			assert.are.near(40, pools.LifeBelowHalfLossLostOverTime, 1e-9)
		end)

		it("lands on half Life exactly and applies below-half prevention to excess damage", function()
			local life, maxLife = 6.8, 7
			local damageToHalf = (life - maxLife / 2) / 0.8
			local atHalf = hit(life, 0, { Physical = damageToHalf }, 20, 50, maxLife)
			assert.are.equal(3.5, atHalf.Life)
			assert.are.near(0.825, atHalf.LifeLossLostOverTime, 1e-9)
			assert.are.equal(0, atHalf.LifeBelowHalfLossLostOverTime)

			local pastHalf = hit(life, 0, { Physical = damageToHalf + 2 }, 20, 50, maxLife)
			assert.are.near(2.7, pastHalf.Life, 1e-9)
			assert.are.equal(0, pastHalf.OverkillDamage)
			assert.are.near(1.225, pastHalf.LifeLossLostOverTime, 1e-9)
			assert.are.near(0.8, pastHalf.LifeBelowHalfLossLostOverTime, 1e-9)
			assert.are.near(4.1, pastHalf.resourcesLostToTypeDamage.Physical.life, 1e-9)
		end)

		it("spends fractional Life without Ward", function()
			local pools = hit(0.5, 0, { Physical = 2 }, 20)
			assert.are.equal(0, pools.Life)
			assert.are.near(1.375, pools.OverkillDamage, 1e-9)
			assert.are.near(0.125, pools.LifeLossLostOverTime, 1e-9)
			local physical = pools.resourcesLostToTypeDamage.Physical
			assert.are.near(0.5, physical.life, 1e-9)
			assert.are.near(0.125, physical.lifeLossPrevented, 1e-9)
		end)

		it("does not increase fractional Life or overspend Ward on a Ward-only hit", function()
			local pools = hit(0.5, 32, { Physical = 2 }, 20)
			assert.are.equal(0.5, pools.Life)
			assert.are.equal(30, pools.Ward)
			assert.are.equal(0, pools.LifeLossLostOverTime)
			assert.are.equal(0, pools.OverkillDamage)
			assert.are.equal(0, pools.resourcesLostToTypeDamage.Physical.life or 0)
			assert.are.equal(2, pools.resourcesLostToTypeDamage.Physical.runicWard)
		end)

		it("spends Ward and the final Life on a large single-type hit", function()
			local pools = hit(1, 32, { Physical = 100 }, 20)
			assert.are.equal(0, pools.Life)
			assert.are.equal(0, pools.Ward)
			assert.are.near(0.25, pools.LifeLossLostOverTime, 1e-9)
			assert.are.near(66.75, pools.OverkillDamage, 1e-9)
			local physical = pools.resourcesLostToTypeDamage.Physical
			assert.are.equal(1, physical.life)
			assert.are.equal(32, physical.runicWard)
			assert.are.near(0.25, physical.lifeLossPrevented, 1e-9)
			assert.are.near(66.75, physical.overkill, 1e-9)
		end)

		it("attributes Ward, the final Life and overkill to each type in a mixed hit", function()
			-- Chaos, Fire and Cold leave 0.5 Ward for Lightning, which then exhausts Life.
			local pools = hit(1, 32, { Physical = 10, Lightning = 2, Cold = 11.5, Fire = 10, Chaos = 10 }, 20)
			assert.are.equal(0, pools.Life)
			assert.are.equal(0, pools.Ward)
			assert.are.near(0.25, pools.LifeLossLostOverTime, 1e-9)
			assert.are.near(10.25, pools.OverkillDamage, 1e-9)
			local losses = pools.resourcesLostToTypeDamage
			for damageType, wardSpent in pairs({ Chaos = 10, Fire = 10, Cold = 11.5 }) do
				assert.are.equal(wardSpent, losses[damageType].runicWard)
				assert.are.equal(0, losses[damageType].life or 0)
				assert.is_nil(losses[damageType].lifeLossPrevented)
				assert.is_nil(losses[damageType].overkill)
			end
			assert.are.near(0.5, losses.Lightning.runicWard, 1e-9)
			assert.are.equal(1, losses.Lightning.life)
			assert.are.near(0.25, losses.Lightning.lifeLossPrevented, 1e-9)
			assert.are.near(0.25, losses.Lightning.overkill, 1e-9)
			assert.is_nil(losses.Physical.runicWard)
			assert.are.equal(0, losses.Physical.life or 0)
			assert.is_nil(losses.Physical.lifeLossPrevented)
			assert.are.equal(10, losses.Physical.overkill)
		end)
	end)

	local function buildChaosWardPlayer(extraMods)
		build.characterLevel = 1
		build.characterLevelAutoMode = false
		build.configTab.input.customMods = [[
			+32 to maximum Runic Ward
			+1500 to maximum Energy Shield
		]] .. extraMods
		build.configTab:BuildModList()
		build.configTab.modList:NewMod("Life", "OVERRIDE", 65, "Test")
		build.calcsTab:BuildOutput()
		return build.calcsTab.calcsEnv.player
	end

	it("lets Runic Ward absorb the remaining Chaos damage after partial Energy Shield bypass", function()
		local player = buildChaosWardPlayer("10% of Damage taken bypasses Energy Shield")
		local pools = build.calcsTab.calcs.reducePoolsByDamage(nil, { Chaos = 683 }, player)
		local losses = pools.resourcesLostToTypeDamage.Chaos
		assert.are.near(270.6, pools.EnergyShield, 1e-9)
		assert.are.equal(1, pools.Life)
		assert.are.near(27.7, pools.Ward, 1e-9)
		assert.are.equal(0, pools.OverkillDamage)
		assert.are.near(1229.4, losses.energyShield, 1e-9)
		assert.are.equal(64, losses.life)
		assert.are.near(4.3, losses.runicWard, 1e-9)
		assert.are.near(847, player.output.ChaosTotalHitPool, 1e-9)
	end)

	it("excludes bypassed Runic Ward from the Chaos Energy Shield cap", function()
		local player = buildChaosWardPlayer([[
			10% of Damage taken bypasses Energy Shield
			All damage taken bypasses Runic Ward
		]])
		local pools = build.calcsTab.calcs.reducePoolsByDamage(nil, { Chaos = 683 }, player)
		assert.are.equal(650, player.output.ChaosTotalHitPool)
		assert.are.equal(330, pools.EnergyShield)
		assert.are.equal(0, pools.Life)
		assert.are.equal(32, pools.Ward)
		assert.are.equal(33, pools.OverkillDamage)
	end)

	it("exhausts the Chaos hit pool with Ward, life loss prevention and partial ES bypass", function()
		local player = buildChaosWardPlayer([[
			+1000 to maximum Mana
			20% of Damage is taken from Mana before Life
			50% of Damage taken bypasses Energy Shield
			20% of Life Loss from Hits is prevented, then that much Life is lost over 4 seconds instead
		]])
		local calcs = build.calcsTab.calcs
		assert.are.equal(65, player.output.LifeRecoverable)
		local hitPool = player.output.ChaosTotalHitPool
		-- The bypassed half must exhaust Life, MoM and Ward together, giving (65 / 0.8 / 0.8 + 32) / 0.5.
		assert.are.near(267.125, hitPool, 1e-9)

		local pools = calcs.reducePoolsByDamage(nil, { Chaos = hitPool }, player)
		assert.are.equal(0, pools.Life)
		assert.are.equal(0, pools.Ward)
		assert.are.near(0, pools.OverkillDamage, 1e-9)
		assert.are.equal(0, pools.hitPoolRemaining)

		local sublethalDamage = hitPool - 1
		local surviving = calcs.reducePoolsByDamage(nil, { Chaos = sublethalDamage }, player)
		assert.is_true(surviving.Life > 0)
		assert.are.equal(0, surviving.OverkillDamage)
		local losses = surviving.resourcesLostToTypeDamage.Chaos
		-- Chaos consumes two Energy Shield per point of damage absorbed.
		local absorbedDamage = losses.energyShield / 2 + losses.mana + losses.runicWard + losses.life + losses.lifeLossPrevented
		assert.are.near(sublethalDamage, absorbedDamage, 1e-9)
	end)

	it("limits EHP speedup when hit damage is delayed", function()
		local function assertClose(actual, expected)
			assert.is_true(math.abs(actual - expected) < 0.01)
		end

		local function calcEHP(extraMods)
			build.configTab.input.enemyPhysicalDamage = "500"
			build.configTab.input.enemyFireDamage = "500"
			build.configTab.input.enemyColdDamage = "500"
			build.configTab.input.enemyLightningDamage = "500"
			build.configTab.input.enemyChaosDamage = "0"
			build.configTab.input.customMods = [[
				+4000 to maximum Life
				75% of Life Loss from Hits is prevented, then that much Life is lost over 4 seconds instead
				+75% to all Elemental Resistances
				+75% to Chaos Resistance
				]] .. (extraMods or "")
			pob1and2Compat()
			runCallback("OnFrame")
			runCallback("OnFrame")
			local calcsOutput = build.calcsTab.calcsOutput
			return {
				TotalEHP = calcsOutput.TotalEHP,
				EffectiveBlockChance = calcsOutput.EffectiveBlockChance,
				NumberOfMitigatedDamagingHits = calcsOutput.NumberOfMitigatedDamagingHits,
			}
		end

		local base = calcEHP()
		local block = calcEHP("\n+10% to Block chance\n")

		newBuild()

		assertClose(base.TotalEHP, 17582.417582418)
		assertClose(block.TotalEHP, 19536.01953602)
		assertClose(block.EffectiveBlockChance, 10)
		assert.is_true(block.TotalEHP > base.TotalEHP)
	end)

	it("matches hit-by-hit Warbringer EHP and hits as Life increases (#2656)", function()
		-- Reproduce the calculated hit and pool inputs from the reported build.
		local damageTaken = { Physical = 12.1, Fire = 3.146, Cold = 3.146, Lightning = 3.388, Chaos = 1.7472 }
		local resistances = { Fire = 74, Cold = 74, Lightning = 72, Chaos = 74 }
		local configTab = build.configTab
		configTab.input.enemyIsBoss = "None"
		configTab.input.enemyDamageType = "Untyped"
		configTab.input.enemyCritChance = 0
		configTab.input.DisableEHPGainOnBlock = true
		for damageType in pairs(damageTaken) do
			configTab.input["enemy" .. damageType .. "Damage"] = damageType == "Chaos" and 48 or 121
			configTab.input["enemy" .. damageType .. "Pen"] = 0
		end
		configTab:BuildModList()
		local mods = configTab.modList
		mods:NewMod("Mana", "OVERRIDE", 1047, "Test")
		mods:NewMod("Ward", "BASE", 32, "Test")
		mods:NewMod("DamageTakenFromManaBeforeLife", "BASE", 15, "Test")
		mods:NewMod("LifeLossPrevented", "BASE", 20, "Test")
		mods:NewMod("AvoidAllDamageFromHitsChance", "BASE", 2, "Test")
		for damageType, resistance in pairs(resistances) do
			mods:NewMod(damageType .. "Resist", "OVERRIDE", resistance, "Test")
		end
		for damageType in pairs(damageTaken) do
			mods:NewMod("ArmourDoesNotApplyTo" .. damageType .. "DamageTaken", "FLAG", true, "Test")
			mods:NewMod(damageType .. "DamageTakenWhenHit", "MORE", damageType == "Chaos" and -86 or -90, "Test")
		end

		local calcs = build.calcsTab.calcs
		local previousHits, previousEHP = 0, 0
		for _, life in ipairs({ 2629, 2641, 2653, 2689, 2749, 2869, 3109, 3349 }) do
			mods:ReplaceMod("Life", "OVERRIDE", life, "Test")
			local player = calcs.buildOutput(build, "MAIN").player
			local batched = player.output
			local context = string.format("at %d Life", life)

			assert.are.equal(life, batched.LifeRecoverable)
			assert.are.equal(32, batched.Ward)
			assert.are.equal(1047, batched.ManaUnreserved)
			assert.are.equal(15, batched.sharedMindOverMatter)
			assert.are.equal(0, batched.EnergyShieldRecoveryCap)
			assert.are.equal(20, batched.preventedLifeLossTotal)
			assert.are.equal(532, batched.totalEnemyDamageIn)
			assert.are.near(2, batched.ConfiguredNotHitChance, 1e-9)
			assert.are.near(100, batched.ConfiguredDamageChance, 1e-9)
			local hit, hitDamage = {}, 0
			for damageType, taken in pairs(damageTaken) do
				hit[damageType] = batched[damageType .. "TakenHit"]
				assert.are.near(taken, hit[damageType], 1e-9)
				hitDamage = hitDamage + hit[damageType]
			end

			local pools, hitCount = nil, 0
			repeat
				pools = calcs.reducePoolsByDamage(pools, hit, player)
				hitCount = hitCount + 1
			until pools.Life == 0 or hitCount == 512
			assert.are.equal(0, pools.Life, "Hit-by-hit simulation did not exhaust Life " .. context)

			local damagingHits = hitCount - pools.OverkillDamage / hitDamage
			local totalHits = damagingHits / 0.98
			local ehp = totalHits * 532
			assert.are.near(damagingHits, batched.NumberOfDamagingHits, 1e-7, "Damaging hits " .. context)
			assert.are.near(totalHits, batched.TotalNumberOfHits, 1e-7, "Hits " .. context)
			assert.are.near(ehp, batched.TotalEHP, 1e-4, "EHP " .. context)
			assert.is_true(batched.TotalNumberOfHits < math.huge and batched.TotalNumberOfHits > previousHits, "Hits " .. context)
			assert.is_true(batched.TotalEHP < math.huge and batched.TotalEHP > previousEHP, "EHP " .. context)
			previousHits, previousEHP = batched.TotalNumberOfHits, batched.TotalEHP
		end
	end)

	describe("damage taken from spectres' life before you", function()
		it("sums spectre life automatically", function()
			build.skillsTab:PasteSocketGroup("Spectre: Lightless Abomination 20/0  1")
			build.configTab:BuildModList()
			build.configTab.modList:NewMod("TakenFromSpectresBeforeYou", "BASE", 15, "Test")
			build.calcsTab:BuildOutput()

			local output = build.calcsTab.mainOutput
			assert.are.equals(15, output.SpectreAllyDamageMitigation)
			local spectreLife = build.calcsTab.mainEnv.player.spectreLifeList[1].life
			assert.are.equals(spectreLife, output.TotalSpectreLife)
		end)

		it("uses configured spectre life as an override", function()
			build.skillsTab:PasteSocketGroup("Spectre: Lightless Abomination 20/0  1")
			build.configTab.input.TotalSpectreLife = 1000
			build.configTab:BuildModList()
			build.configTab.modList:NewMod("TakenFromSpectresBeforeYou", "BASE", 15, "Test")
			build.calcsTab:BuildOutput()

			assert.are.equals(1000, build.calcsTab.mainOutput.TotalSpectreLife)
		end)
	end)

	describe("damage taken from companion's life before you", function()
		it("redirects damage to the configured companion life pool", function()
			build.configTab.input.enemyIsBoss = "None"
			build.configTab.input.customMods = ""
			pob1and2Compat()
			local baseMaxHit = build.calcsTab.calcsOutput.PhysicalMaximumHitTaken

			build.configTab.input.customMods = "15% of Damage from Hits is taken from your Damageable Companion's Life before you"
			build.configTab.input.TotalCompanionLife = 1000
			pob1and2Compat()

			local output = build.calcsTab.calcsOutput
			assert.are.equals(15, output.CompanionAllyDamageMitigation)
			assert.are.equals(1000, output.TotalCompanionLife)
			assert.is_true(output.PhysicalMaximumHitTaken > baseMaxHit)

			local totalTaken = takenHitFromTypeMaxHit("Physical")
			local pools = poolsRemainingAfterTypeMaxHit("Physical")
			local drained = 1000 - pools.AlliesTakenBeforeYou["companion"].remaining
			assert.are.near(totalTaken * 0.15, drained, 1)
		end)

		it("stacks redirect sources additively", function()
			build.configTab.input.enemyIsBoss = "None"
			build.configTab.input.customMods = "\z
			5% of Damage from Hits is taken from your Damageable Companion's Life before you\n\z
			15% of Damage from Hits is taken from your Damageable Companion's Life before you\n\z
			"
			build.configTab.input.TotalCompanionLife = 100
			pob1and2Compat()

			assert.are.equals(20, build.calcsTab.calcsOutput.CompanionAllyDamageMitigation)
		end)

		it("scales the deflected-hits redirect by deflect chance", function()
			build.configTab.input.enemyIsBoss = "None"
			build.configTab.input.customMods = "\z
			10% of Damage from Deflected Hits is taken from Damageable Companion's Life before you\n\z
			+1000 to Deflection Rating\n\z
			"
			build.configTab.input.TotalCompanionLife = 500
			pob1and2Compat()

			local output = build.calcsTab.calcsOutput
			assert.is_true(output.DeflectChance > 0)
			assert.are.near(10 * output.DeflectChance / 100, output.CompanionAllyDamageMitigation, 0.001)
		end)

		it("sums companion life automatically and applies Loyalty's redirect and life penalty", function()
			build.skillsTab:PasteSocketGroup("Companion: Lightless Abomination 20/0  1")
			runCallback("OnFrame")
			local unsupportedLife = build.calcsTab.calcsEnv.minion.output.Life

			newBuild()
			build.skillsTab:PasteSocketGroup("Companion: Lightless Abomination 20/0  1\nLoyalty 1/0  1")
			runCallback("OnFrame")

			local output = build.calcsTab.calcsOutput
			local companionLife = build.calcsTab.calcsEnv.minion.output.Life
			assert.are.equals(10, output.CompanionAllyDamageMitigation)
			assert.are.equals(companionLife, output.TotalCompanionLife)
			assert.are.near(unsupportedLife * 0.7, companionLife, 1)
		end)

		it("sums companion life when the companion is not the main skill", function()
			build.skillsTab:PasteSocketGroup("Companion: Lightless Abomination 20/0  1\nLoyalty 1/0  1")
			runCallback("OnFrame")
			local mainSkillCompanionLife = build.calcsTab.calcsOutput.TotalCompanionLife

			newBuild()
			build.skillsTab:PasteSocketGroup("skillId:MeleeQuarterstaffPlayer Quarterstaff Strike 20/0  1")
			build.skillsTab:PasteSocketGroup("Companion: Lightless Abomination 20/0  1\nLoyalty 1/0  1")
			build.mainSocketGroup = 1
			runCallback("OnFrame")

			local output = build.calcsTab.calcsOutput
			assert.are.equals(10, output.CompanionAllyDamageMitigation)
			assert.are.near(mainSkillCompanionLife, output.TotalCompanionLife, 1)
		end)

		it("shares Loyalty's redirect across supported companions", function()
			build.skillsTab:PasteSocketGroup("Companion: Lightless Abomination 20/0  1\nLoyalty 1/0  1")
			runCallback("OnFrame")
			local firstLife = build.calcsTab.calcsOutput.TotalCompanionLife

			build.skillsTab:PasteSocketGroup("Companion: Lightless Moray 20/0  1\nLoyalty 1/0  1")
			runCallback("OnFrame")

			local output = build.calcsTab.calcsOutput
			assert.are.equals(10, output.CompanionAllyDamageMitigation)
			assert.is_true(output.TotalCompanionLife > firstLife)

			build.skillsTab.socketGroupList[2].gemList[2].enabled = false
			build.buildFlag = true
			runCallback("OnFrame")
			assert.are.equals(firstLife, build.calcsTab.calcsOutput.TotalCompanionLife)

			build.configTab.input.customMods = "5% of Damage from Hits is taken from your Damageable Companion's Life before you"
			build.configTab:BuildModList()
			runCallback("OnFrame")
			output = build.calcsTab.calcsOutput
			assert.are.equals(15, output.CompanionAllyDamageMitigation)
			local secondLife = build.calcsTab.calcsEnv.player.companionLifeList[2].life
			assert.are.near(firstLife + secondLife / 3, output.TotalCompanionLife, 0.001)
		end)

		it("does not count global companion redirect once per companion skill", function()
			build.configTab.input.customMods = "5% of Damage from Hits is taken from your Damageable Companion's Life before you"
			build.skillsTab:PasteSocketGroup("Companion: Lightless Abomination 20/0  1")
			build.skillsTab:PasteSocketGroup("Companion: Lightless Abomination 20/0  1")
			pob1and2Compat()

			assert.are.equals(5, build.calcsTab.calcsOutput.CompanionAllyDamageMitigation)
		end)

		it("has no effect with no companions and no config override", function()
			build.configTab.input.enemyIsBoss = "None"
			build.configTab.input.customMods = ""
			pob1and2Compat()
			local baseMaxHit = build.calcsTab.calcsOutput.PhysicalMaximumHitTaken

			build.configTab.input.customMods = "15% of Damage from Hits is taken from your Damageable Companion's Life before you"
			pob1and2Compat()

			assert.are.equals(0, build.calcsTab.calcsOutput.TotalCompanionLife)
			assert.are.equals(baseMaxHit, build.calcsTab.calcsOutput.PhysicalMaximumHitTaken)
		end)
	end)

	it("counts equipped items with a resistance modifier", function()
		local function equip(slotName, raw)
			build.itemsTab:CreateDisplayItemFromRaw(raw)
			local item = build.itemsTab.displayItem
			build.itemsTab:AddDisplayItem()
			build.itemsTab.slots[slotName]:SetSelItemId(item.id)
		end
		equip("Ring 1", "Rarity: Rare\nLightning Ring\nTopaz Ring\nImplicits: 0\n+30% to Lightning Resistance")
		equip("Amulet", "Rarity: Rare\nAll Res Amulet\nJade Amulet\nImplicits: 0\n+10% to all Elemental Resistances")
		equip("Body Armour", "Rarity: Rare\nChaos Body\nRusted Cuirass\nImplicits: 0\n+13% to Chaos Resistance")
		runCallback("OnFrame")
		local baseFire = build.calcsTab.mainOutput.FireResist
		local baseCold = build.calcsTab.mainOutput.ColdResist

		equip("Ring 2", "Rarity: Rare\nFire Cold Ring\nGold Ring\nImplicits: 0\n+7% to Fire and Cold Resistances per Equipped Item with a Lightning Resistance Modifier")
		runCallback("OnFrame")
		-- The lightning ring and the all-res amulet count; the chaos body armour and the ring itself do not
		assert.are.equals(baseFire + 14, build.calcsTab.mainOutput.FireResist)
		assert.are.equals(baseCold + 14, build.calcsTab.mainOutput.ColdResist)
	end)

	describe("energy shield added to defensive thresholds", function()
		it("adds percentages of maximum Energy Shield to Stun, Ailment, and Freeze Thresholds", function()
			build.configTab.input.customMods = "+1000 to maximum Energy Shield"
			build.configTab:BuildModList()
			runCallback("OnFrame")

			local baseOutput = build.calcsTab.calcsOutput
			local baseStun = baseOutput.StunThreshold
			local baseAilment = baseOutput.AilmentThreshold
			assert.are.equals(1000, baseOutput.EnergyShield)
			assert.are.equals(0, build.calcsTab.calcsEnv.player.modDB:Sum("BASE", nil, "FreezeThreshold"))

			build.configTab.input.customMods = "\z
				+1000 to maximum Energy Shield\n\z
				Add 8% of maximum Energy Shield to your Stun Threshold\n\z
				Add 12% of maximum Energy Shield to your Stun Threshold\n\z
				Add 8% of maximum Energy Shield to your Ailment Threshold\n\z
				Add 12% of maximum Energy Shield to your Ailment Threshold\n\z
				Add 15% of maximum Energy Shield to your Freeze Threshold\n\z
				Add 50% of maximum Energy Shield to your Freeze Threshold\n\z
			"
			build.configTab:BuildModList()
			runCallback("OnFrame")

			local output = build.calcsTab.calcsOutput
			assert.are.equals(baseStun + 200, output.StunThreshold)
			assert.are.equals(baseAilment + 200, output.AilmentThreshold)
			assert.are.equals(650, build.calcsTab.calcsEnv.player.modDB:Sum("BASE", nil, "FreezeThreshold"))

			build.configTab.input.customMods = build.configTab.input.customMods .. "\z
				100% increased Stun Threshold\n\z
				100% increased Ailment Threshold\n\z
			"
			build.configTab:BuildModList()
			runCallback("OnFrame")

			output = build.calcsTab.calcsOutput
			assert.are.equals((baseStun + 200) * 2, output.StunThreshold)
			assert.are.equals((baseAilment + 200) * 2, output.AilmentThreshold)
		end)
	end)
end)
