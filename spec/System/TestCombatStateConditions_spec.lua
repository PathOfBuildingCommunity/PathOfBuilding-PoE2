describe("TestCombatStateConditions", function()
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

	it("gates and toggles Stealth movement speed, mana regen, and broken-stealth evasion", function()
		assertCleanParse("8% increased Movement Speed while in Stealth")
		assertCleanParse("40% increased Mana Regeneration rate while in Stealth")
		assertCleanParse("30% increased Evasion Rating if Stealth has broken Recently")

		local stealthCtrl = build.configTab.varControls.conditionInStealth
		local brokenCtrl = build.configTab.varControls.conditionStealthBrokenRecently
		assert.is_not_nil(stealthCtrl)
		assert.is_not_nil(brokenCtrl)
		assert.False(stealthCtrl.shown())
		assert.False(brokenCtrl.shown())

		local baseOut = recalc([[
			+100 to Evasion Rating
			8% increased Movement Speed while in Stealth
			40% increased Mana Regeneration rate while in Stealth
			30% increased Evasion Rating if Stealth has broken Recently
		]])
		assert.True(stealthCtrl.shown())
		assert.True(brokenCtrl.shown())

		local baseMoveSpeed = baseOut.MovementSpeedMod
		local baseManaRegen = baseOut.ManaRegen
		local baseEvasion = baseOut.Evasion

		build.configTab.input.conditionInStealth = true
		local stealthOut = recalc()
		assert.is_true(math.abs((stealthOut.MovementSpeedMod - baseMoveSpeed) - 0.08) < 1e-6)
		assert.is_true(stealthOut.ManaRegen > baseManaRegen)
		assert.are.equals(baseEvasion, stealthOut.Evasion)

		build.configTab.input.conditionInStealth = false
		build.configTab.input.conditionStealthBrokenRecently = true
		local brokenOut = recalc()
		assert.are.equals(baseMoveSpeed, brokenOut.MovementSpeedMod)
		assert.is_true(brokenOut.Evasion > baseEvasion)
		assert.is_true(math.abs(brokenOut.Evasion / baseEvasion - 1.3) < 1e-3)
	end)

	it("gates the Blazing Critical attack buff separately from a recent critical hit", function()
		build.itemsTab:CreateDisplayItemFromRaw("New Item\nMarauding Mace\nQuality: 0")
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Earthquake 20/0  1")
		build.skillsTab:PasteSocketGroup("Spark 20/0  1\nBlazing Critical 1/0  1")
		build.mainSocketGroup = 1

		build.configTab.input.conditionCritRecently = true
		assert.are.equals(0, recalc().MainHand.FireMin)
		assert.True(build.configTab.varControls.conditionBlazingCritical.shown())

		build.configTab.input.conditionCritRecently = false
		build.configTab.input.conditionBlazingCritical = true
		assert.is_true(recalc().MainHand.FireMin > 0)

		build.mainSocketGroup = 2
		assert.are.equals(0, recalc().FireMin)
	end)

	it("requires a Blinded enemy to remain in Presence for Stolen Sight and scales it with Blind Effect", function()
		const input = build.configTab.input
		recalc("You have Stolen Sight while a Blinded enemy is in your presence")
		const baseModDB = build.calcsTab.mainEnv.modDB
		const baseAccuracy = baseModDB:More(nil, "Accuracy")
		const baseEvasion = baseModDB:More(nil, "Evasion")
		const baseCritChance = baseModDB:Sum("INC", nil, "CritChance")
		assert.is_not_true(baseModDB:Flag(nil, "StolenSight"))

		input.conditionEnemyBlinded = true
		input.enemyMultiplierEnemyPresenceSeconds = 1
		const activeOut = recalc()
		const activeModDB = build.calcsTab.mainEnv.modDB
		const activeAccuracy = activeModDB:More(nil, "Accuracy")
		const activeEvasion = activeModDB:More(nil, "Evasion")
		const activeCritChance = activeModDB:Sum("INC", nil, "CritChance")
		assert.is_true(activeModDB:Flag(nil, "StolenSight"))
		assert.is_true(activeAccuracy > baseAccuracy)
		assert.is_true(activeEvasion > baseEvasion)
		assert.is_true(activeCritChance > baseCritChance)

		build.configTab.input.customMods ..= "\n20% increased Blind Effect"
		const effectOut = recalc()
		const effectModDB = build.calcsTab.mainEnv.modDB
		const effectAccuracy = effectModDB:More(nil, "Accuracy")
		const effectEvasion = effectModDB:More(nil, "Evasion")
		const effectCritChance = effectModDB:Sum("INC", nil, "CritChance")
		assert.is_true(effectModDB:Flag(nil, "StolenSight"))
		assert.is_true(effectAccuracy > activeAccuracy)
		assert.is_true(effectEvasion > activeEvasion)
		assert.is_true(effectCritChance > activeCritChance)
	end)

	it("gates and toggles Ready Stance recently condition and implies UsedSkillRecently", function()
		assertCleanParse("15% increased Damage if you have used a skill from Ready Stance Recently")

		local readyStanceCtrl = build.configTab.varControls.conditionUsedSkillFromReadyStanceRecently
		assert.is_not_nil(readyStanceCtrl)
		assert.False(readyStanceCtrl.shown())

		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		local baseOut = recalc([[
			15% increased Damage if you have used a skill from Ready Stance Recently
			10% increased Cast Speed if you have used a Skill Recently
		]])
		assert.True(readyStanceCtrl.shown())

		local baseDamage = baseOut.AverageDamage
		local baseSpeed = baseOut.Speed

		build.configTab.input.conditionUsedSkillFromReadyStanceRecently = true
		local activeOut = recalc()
		assert.is_true(activeOut.AverageDamage > baseDamage)
		assert.is_true(math.abs(activeOut.AverageDamage / baseDamage - 1.15) < 1e-3)
		assert.is_true(activeOut.Speed > baseSpeed)
		assert.is_true(math.abs(activeOut.Speed / baseSpeed - 1.10) < 1e-3)
	end)

	it("gates and toggles Readied skill modifiers and movement speed penalty reduction", function()
		assertCleanParse("Skills used while Readied have 50% increased Critical Damage Bonus")
		assertCleanParse("Skills used while Readied have 10% increased Area of Effect")
		assertCleanParse("Skills used while Readied Gain 5% of Damage as Extra Physical Damage")
		assertCleanParse("Skills used while Readied have 30% increased amount Leeched")
		assertCleanParse("Skills used while Readied have 40% increased Bleeding Magnitude")
		assertCleanParse("25% reduced Movement Speed Penalty while Readied")

		local readiedCtrl = build.configTab.varControls.conditionReadied
		assert.is_not_nil(readiedCtrl)
		assert.False(readiedCtrl.shown())

		build.skillsTab:PasteSocketGroup("Ice Nova 20/0  1")
		local baseOut = recalc([[
			Skills used while Readied have 50% increased Critical Damage Bonus
			Skills used while Readied have 10% increased Area of Effect
			Skills used while Readied Gain 5% of Damage as Extra Physical Damage
			Skills used while Readied have 30% increased amount Leeched
			Skills used while Readied have 40% increased Bleeding Magnitude
			25% reduced Movement Speed Penalty while Readied
		]])
		assert.True(readiedCtrl.shown())

		local baseCritMult = baseOut.CritMultiplier
		local baseAoeMod = baseOut.AreaOfEffectMod
		local basePhysMin = baseOut.PhysicalMin or 0
		local baseMovePenaltyPct = baseOut.MovementSpeedWhileUsingSkillPercent
		local baseModDB = build.calcsTab.mainEnv.modDB
		assert.are.equals(1, baseAoeMod)
		assert.is_true(math.abs(baseMovePenaltyPct - 30) < 1e-6)
		assert.are.equals(0, baseModDB:Sum("INC", nil, "LifeLeechAmount"))
		assert.are.equals(0, baseModDB:Sum("INC", nil, "ManaLeechAmount"))
		assert.are.equals(0, baseModDB:Sum("INC", nil, "EnergyShieldLeechAmount"))
		assert.are.equals(0, baseModDB:Sum("INC", { keywordFlags = KeywordFlag.Bleed }, "AilmentMagnitude"))
		assert.are.equals(0, baseModDB:Sum("INC", nil, "MovementSpeedPenalty"))

		build.configTab.input.conditionReadied = true
		local activeOut = recalc()
		local activeModDB = build.calcsTab.mainEnv.modDB

		assert.is_true(activeOut.CritMultiplier > baseCritMult)
		assert.is_true(math.abs(activeOut.AreaOfEffectMod - 1.1) < 1e-6)
		assert.is_true((activeOut.PhysicalMin or 0) > basePhysMin)
		assert.are.equals(30, activeModDB:Sum("INC", nil, "LifeLeechAmount"))
		assert.are.equals(30, activeModDB:Sum("INC", nil, "ManaLeechAmount"))
		assert.are.equals(30, activeModDB:Sum("INC", nil, "EnergyShieldLeechAmount"))
		assert.are.equals(40, activeModDB:Sum("INC", { keywordFlags = KeywordFlag.Bleed }, "AilmentMagnitude"))
		assert.are.equals(-25, activeModDB:Sum("INC", nil, "MovementSpeedPenalty"))
		assert.is_true(math.abs(activeOut.MovementSpeedWhileUsingSkillPercent - 47.5) < 1e-6)
	end)

	it("gates and scales Buried Blade threshold and per-blade modifiers", function()
		assertCleanParse("12% increased Damage while a Buried Blade is in your Presence")
		assertCleanParse("35% increased Damage while at least 5 Buried Blades are in your Presence")
		assertCleanParse("35% increased Lightning Damage while at least 5 Buried Blades are in your Presence")
		assertCleanParse("2% increased Magnitude of Shock you inflict per Buried Blade in your Presence")
		assertCleanParse("2% increased Rage effect per Buried Blade in your Presence")

		local bladeCtrl = build.configTab.varControls.multiplierBuriedBladesInPresence
		assert.is_not_nil(bladeCtrl)
		assert.False(bladeCtrl.shown())

		build.skillsTab:PasteSocketGroup("Spark 20/0  1")
		local zeroOut = recalc([[
			12% increased Damage while a Buried Blade is in your Presence
			35% increased Damage while at least 5 Buried Blades are in your Presence
			35% increased Lightning Damage while at least 5 Buried Blades are in your Presence
			2% increased Magnitude of Shock you inflict per Buried Blade in your Presence
			2% increased Rage effect per Buried Blade in your Presence
		]])
		assert.True(bladeCtrl.shown())

		local zeroDamage = zeroOut.AverageDamage
		local zeroModDB = build.calcsTab.mainEnv.modDB
		assert.are.equals(0, zeroModDB:Sum("INC", nil, "Damage"))
		assert.are.equals(0, zeroModDB:Sum("INC", nil, "LightningDamage"))
		assert.are.equals(0, zeroModDB:Sum("INC", nil, "EnemyShockMagnitude"))
		assert.are.equals(0, zeroModDB:Sum("INC", nil, "RageEffect"))

		build.configTab.input.multiplierBuriedBladesInPresence = 1
		local oneOut = recalc()
		local oneModDB = build.calcsTab.mainEnv.modDB
		assert.are.equals(12, oneModDB:Sum("INC", nil, "Damage"))
		assert.are.equals(0, oneModDB:Sum("INC", nil, "LightningDamage"))
		assert.are.equals(2, oneModDB:Sum("INC", nil, "EnemyShockMagnitude"))
		assert.are.equals(2, oneModDB:Sum("INC", nil, "RageEffect"))
		assert.is_true(oneOut.AverageDamage > zeroDamage)

		build.configTab.input.multiplierBuriedBladesInPresence = 5
		local fiveOut = recalc()
		local fiveModDB = build.calcsTab.mainEnv.modDB
		assert.are.equals(47, fiveModDB:Sum("INC", nil, "Damage"))
		assert.are.equals(35, fiveModDB:Sum("INC", nil, "LightningDamage"))
		assert.are.equals(10, fiveModDB:Sum("INC", nil, "EnemyShockMagnitude"))
		assert.are.equals(10, fiveModDB:Sum("INC", nil, "RageEffect"))
		assert.is_true(fiveOut.AverageDamage > oneOut.AverageDamage)
	end)

	it("gates and toggles Opening Blow damage, crit bonus, and life on hit", function()
		assertCleanParse("Opening Blows deal 60% increased Damage")
		assertCleanParse("Opening Blows have 45% increased Critical Damage Bonus")
		assertCleanParse("Gain 10 Life on dealing an Opening Blow")

		local openingCtrl = build.configTab.varControls.conditionOpeningBlow
		assert.is_not_nil(openingCtrl)
		assert.False(openingCtrl.shown())

		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		local baseOut = recalc([[
			Opening Blows deal 60% increased Damage
			Opening Blows have 45% increased Critical Damage Bonus
			Gain 10 Life on dealing an Opening Blow
		]])
		assert.True(openingCtrl.shown())

		local baseDamage = baseOut.AverageDamage
		local baseCritMult = baseOut.CritMultiplier
		local baseLifeOnHit = baseOut.LifeOnHit or 0

		build.configTab.input.conditionOpeningBlow = true
		local activeOut = recalc()
		assert.is_true(activeOut.AverageDamage > baseDamage)
		assert.is_true(activeOut.CritMultiplier > baseCritMult)
		assert.are.equals(baseLifeOnHit + 10, activeOut.LifeOnHit)
	end)

	it("does not apply Opening Blow hit damage to pure DoT skills", function()
		build.skillsTab:PasteSocketGroup("Contagion 20/0  1")
		local baseOut = recalc([[
			Opening Blows deal 60% increased Damage
		]])
		local baseDot = baseOut.TotalDot
		assert.is_true(baseDot and baseDot > 0)

		build.configTab.input.conditionOpeningBlow = true
		local activeOut = recalc()
		assert.are.equals(baseDot, activeOut.TotalDot)
	end)
end)
