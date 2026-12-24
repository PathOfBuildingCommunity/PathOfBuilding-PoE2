describe("TestLeech", function()
	before_each(function()
		newBuild()
	end)

	local BASE_COMBAT_MODS = [[
		Nearby enemies have 100% less Armour
		Your hits can't be evaded
		Never deal Critical Hits
	]]

	---@return table mainOutput
	local function recalculate()
		build.buildFlag = true
		runCallback("OnFrame")
		return build.calcsTab.mainOutput
	end

	---@param mods string|nil
	---@param includeBaseCombatMods boolean|nil
	---@return table mainOutput
	local function setCustomMods(mods, includeBaseCombatMods)
		if includeBaseCombatMods == false then
			build.configTab.input.customMods = mods or ""
		else
			build.configTab.input.customMods = BASE_COMBAT_MODS .. "\n" .. (mods or "")
		end
		build.configTab:BuildModList()
		return recalculate()
	end

	---@param level number
	local function setEnemyLevel(level)
		build.configTab.input.enemyLevel = level
		build.configTab:BuildModList()
		build.buildFlag = true
	end

	---@param rawText string
	---@param slotName string|nil
	local function equipItem(rawText, slotName)
		build.itemsTab:CreateDisplayItemFromRaw(rawText)
		local item = build.itemsTab.displayItem
		build.itemsTab:AddDisplayItem(slotName ~= nil)
		if slotName then
			build.itemsTab.slots[slotName]:SetSelItemId(item.id)
		end
		build.buildFlag = true
	end

	---@param skillText string
	---@return table mainOutput
	local function addSkill(skillText)
		build.skillsTab:PasteSocketGroup(skillText)
		local idx = #build.skillsTab.socketGroupList
		build.mainSocketGroup = idx
		build.calcsTab.input.skill_number = idx
		return recalculate()
	end

	---@param level number
	---@return number effectiveMultiplier
	local function enemyLeechResMult(level)
		return (100 - data.monsterLeechResistanceTable[level] / 100) / 100
	end

	---@param minVal number
	---@param maxVal number
	---@param instances number
	---@return number expectedRoll
	local function expectedEffectiveRoll(minVal, maxVal, instances)
		if instances <= 0 then
			return 0
		end
		return minVal + (instances / (instances + 1)) * (maxVal - minVal)
	end

	---@param actual number
	---@param threshold number
	---@param label string
	local function assertGreater(actual, threshold, label)
		assert.is_true(actual > threshold, string.format("%s: expected %.4f > %.4f", label, actual, threshold))
	end

	---@param actual number
	---@param threshold number
	---@param label string
	local function assertLess(actual, threshold, label)
		assert.is_true(actual < threshold, string.format("%s: expected %.4f < %.4f", label, actual, threshold))
	end

	describe("basic functionality", function()
		it("averages Vampirism over supported Strikes and keeps its own boost interval", function()
			equipItem("Rarity: Normal\nWooden Club", "Weapon 1")
			local fire = "Adds 10 to 10 Fire Damage to Attacks"
			setCustomMods(fire)
			local normal = addSkill("Armour Breaker 20/0  1")
			assert.are.equals(0, normal.MainHand.LifeLeechFromPhysical)
			local avg = addSkill("Armour Breaker 20/0  1\nVampirism 1/0  1")
			local share = 1 / (6 * avg.Speed)
			assert.are.near(share * 100, avg.ExertedAttackUptimeRatio, 1e-6)
			assert.are.near(normal.MainHand.PhysicalHitAverage * (1 + 0.3 * share), avg.MainHand.PhysicalHitAverage, 0.5)
			assert.are.equals(normal.MainHand.FireHitAverage, avg.MainHand.FireHitAverage)
			assert.are.equals(0, avg.MainHand.LifeLeechFromFire)
			assert.are.near(30 * 1.3 * share / (1 + 0.3 * share), avg.MainHand.LifeLeechFromPhysical, 1e-6)

			local fast = setCustomMods(fire .. "\n100% increased Attack Speed")
			assertLess(fast.ExertedAttackUptimeRatio, avg.ExertedAttackUptimeRatio, "Faster Strikes")
			assert.are.near(100 / (6 * fast.Speed), fast.ExertedAttackUptimeRatio, 1e-6)

			local slow = setCustomMods(fire .. "\n95% less Attack Speed")
			assert.are.equals(100, slow.ExertedAttackUptimeRatio)
			assert.are.equals(30, slow.MainHand.LifeLeechFromPhysical)

			local empowered = setCustomMods(fire .. "\nEmpowered Attacks deal 100% increased Damage")
			assertGreater(empowered.MainHand.PhysicalHitAverage, avg.MainHand.PhysicalHitAverage, "Empowered damage")
			local always = setCustomMods(fire .. "\nAll Attacks count as Empowered Attacks")
			assert.are.equals(100, always.ExertedAttackUptimeRatio)
			assert.are.equals(avg.MainHand.PhysicalHitAverage, always.MainHand.PhysicalHitAverage)
			assert.are.equals(avg.MainHand.LifeLeechFromPhysical, always.MainHand.LifeLeechFromPhysical)

			build.configTab.input.warcryMode = "MAX"
			local boosted = setCustomMods(fire)
			assert.are.near(normal.MainHand.PhysicalHitAverage * 1.3, boosted.MainHand.PhysicalHitAverage, 0.5)
			assert.are.equals(30, boosted.MainHand.LifeLeechFromPhysical)
			local other = addSkill("Armour Breaker 20/0  1")
			assert.are.equals(normal.MainHand.PhysicalHitAverage, other.MainHand.PhysicalHitAverage)
			assert.are.equals(0, other.MainHand.LifeLeechFromPhysical)
		end)

		it("calculates leech for Life, Mana, and Energy Shield on attacks", function()
			equipItem([[
				Test Mace
				Marauding Mace
				Quality: 0
				Adds 100 to 100 Physical Damage
			]], "Weapon 1")
			setEnemyLevel(1)
			local output = setCustomMods([[
				Leech 5% of Physical Damage as Life
				Leech 4% of Physical Damage as Mana
				Leech 3% of Physical Damage as Energy Shield
			]])

			local resMult = enemyLeechResMult(1)
			local instances = output.Speed * data.misc.LeechBaseDuration
			local expectedEffDmg = expectedEffectiveRoll(output.MainHand.PhysicalMin, output.MainHand.PhysicalMax, instances)
			local uptime = math.min(instances, 1)

			assert.are.near(1, output.LifeLeechDuration, 1e-6, "LifeLeechDuration")
			assert.are.near(1, output.ManaLeechDuration, 1e-6, "ManaLeechDuration")
			assert.are.near(1, output.EnergyShieldLeechDuration, 1e-6, "EnergyShieldLeechDuration")

			local expectedLifeAmt = expectedEffDmg * 0.05 * resMult
			local expectedManaAmt = expectedEffDmg * 0.04 * resMult
			local expectedESAmt = expectedEffDmg * 0.03 * resMult

			assert.are.near(expectedLifeAmt, output.LifeLeechAmountTotal, 1e-4, "LifeLeechAmountTotal")
			assert.are.near(expectedLifeAmt * uptime, output.LifeLeechRateTotal, 1e-4, "LifeLeechRateTotal")
			assert.are.near(expectedManaAmt, output.ManaLeechAmountTotal, 1e-4, "ManaLeechAmountTotal")
			assert.are.near(expectedManaAmt * uptime, output.ManaLeechRateTotal, 1e-4, "ManaLeechRateTotal")
			assert.are.near(expectedESAmt, output.EnergyShieldLeechAmountTotal, 1e-4, "EnergyShieldLeechAmountTotal")
			assert.are.near(expectedESAmt * uptime, output.EnergyShieldLeechRateTotal, 1e-4, "EnergyShieldLeechRateTotal")
		end)

		it("calculates global leech on spells", function()
			addSkill("Bone Cage 10/0  1")
			setEnemyLevel(1)
			local output = setCustomMods([[
				Leech 5% of Physical Damage as Life
				Leech 5% of Physical Damage as Mana
				Leech 5% of Physical Damage as Energy Shield
			]])

			local resMult = enemyLeechResMult(1)
			local instances = output.Speed * data.misc.LeechBaseDuration
			local expectedEffDmg = expectedEffectiveRoll(output.PhysicalMin, output.PhysicalMax, instances)
			local expectedAmt = expectedEffDmg * 0.05 * resMult
			local expectedRate = expectedAmt * math.min(instances, 1)

			assertGreater(expectedAmt, 0, "expected spell leech amount")
			assert.are.near(expectedAmt, output.LifeLeechAmountTotal, 1e-4, "LifeLeechAmountTotal")
			assert.are.near(expectedRate, output.LifeLeechRateTotal, 1e-4, "LifeLeechRateTotal")
			assert.are.near(expectedAmt, output.ManaLeechAmountTotal, 1e-4, "ManaLeechAmountTotal")
			assert.are.near(expectedAmt, output.EnergyShieldLeechAmountTotal, 1e-4, "EnergyShieldLeechAmountTotal")
		end)

		it("treats 'Leeches X% of Physical Damage' on a weapon as local to that weapon", function()
			equipItem([[
				Leech Mace
				Marauding Mace
				Quality: 0
				Leeches 5% of Physical Damage as Life
				Leeches 4% of Physical Damage as Mana
			]], "Weapon 1")
			equipItem([[
				Plain Mace
				Marauding Mace
				Quality: 0
			]], "Weapon 2")
			addSkill("skillId:MeleeMaceMacePlayer Mace Strike 20/0  1")
			local output = setCustomMods("")

			assert.are.equals(5, output.MainHand.LifeLeechFromPhysical, "MainHand LifeLeechFromPhysical")
			assert.are.equals(4, output.MainHand.ManaLeechFromPhysical, "MainHand ManaLeechFromPhysical")
			assert.are.equals(0, output.OffHand.LifeLeechFromPhysical, "OffHand LifeLeechFromPhysical")
			assert.are.equals(0, output.OffHand.ManaLeechFromPhysical, "OffHand ManaLeechFromPhysical")

			-- Local weapon 'Leeches ...' must not apply to spells
			output = addSkill("Bone Cage 10/0  1")
			assert.are.equals(0, output.LifeLeechFromPhysical, "spell LifeLeechFromPhysical")
			assert.are.equals(0, output.LifeLeechRateTotal, "spell LifeLeechRateTotal")
			assert.are.equals(0, output.ManaLeechFromPhysical, "spell ManaLeechFromPhysical")
			assert.are.equals(0, output.ManaLeechRateTotal, "spell ManaLeechRateTotal")
		end)

		it("applies global 'Leech X% of Physical Damage' to both weapons and spells", function()
			equipItem([[
				Plain Mace 1
				Marauding Mace
				Quality: 0
			]], "Weapon 1")
			equipItem([[
				Plain Mace 2
				Marauding Mace
				Quality: 0
			]], "Weapon 2")
			addSkill("skillId:MeleeMaceMacePlayer Mace Strike 20/0  1")
			local output = setCustomMods("Leech 5% of Physical Damage as Life")

			assert.are.equals(5, output.MainHand.LifeLeechFromPhysical, "MainHand LifeLeechFromPhysical")
			assert.are.equals(5, output.OffHand.LifeLeechFromPhysical, "OffHand LifeLeechFromPhysical")

			output = addSkill("Bone Cage 10/0  1")
			assert.are.equals(5, output.LifeLeechFromPhysical, "spell LifeLeechFromPhysical")
			assertGreater(output.LifeLeechRateTotal, 0, "spell LifeLeechRateTotal")
		end)

		it("does not apply PoE1 max-pool leech rate caps", function()
			equipItem([[
				High Damage Mace
				Marauding Mace
				Quality: 0
				Adds 20000 to 20000 Physical Damage
			]], "Weapon 1")
			setEnemyLevel(1)
			local output = setCustomMods([[
				Leech 10% of Physical Damage as Life
				Leech 10% of Physical Damage as Mana
				Leech 10% of Physical Damage as Energy Shield
				+50 to maximum Energy Shield
			]])

			-- PoE1 caps would limit Life/Mana to 20% of max pool and ES to 10% of max pool
			assertGreater(output.LifeLeechRateTotal, output.Life * 0.2, "LifeLeechRateTotal vs PoE1 20% cap")
			assertGreater(output.ManaLeechRateTotal, output.Mana * 0.2, "ManaLeechRateTotal vs PoE1 20% cap")
			assertGreater(output.EnergyShieldLeechRateTotal, output.EnergyShield * 0.1, "EnergyShieldLeechRateTotal vs PoE1 10% cap")
		end)

		it("scales leech down with enemy level leech resistance without affecting Gain on Hit", function()
			equipItem([[
				Test Mace
				Marauding Mace
				Quality: 0
				Adds 1000 to 1000 Physical Damage
			]], "Weapon 1")
			setEnemyLevel(1)
			local lvl1Output = setCustomMods([[
				Leech 5% of Physical Damage as Life
				Gain 10 Life per Enemy Hit with Attacks
			]])
			local lvl1Amount = lvl1Output.LifeLeechAmountTotal
			local lvl1Rate = lvl1Output.LifeLeechRateTotal
			local lvl1OnHit = lvl1Output.LifeOnHit
			local lvl1OnHitRate = lvl1Output.LifeOnHitRate

			assertGreater(lvl1Amount, 0, "level 1 LifeLeechAmountTotal")
			assert.are.equals(10, lvl1OnHit, "level 1 LifeOnHit")

			setEnemyLevel(80)
			local lvl80Output = recalculate()
			local expectedRatio = enemyLeechResMult(80) / enemyLeechResMult(1)

			assertLess(lvl80Output.LifeLeechAmountTotal, lvl1Amount, "level 80 vs level 1 LifeLeechAmountTotal")
			assert.are.near(lvl1Amount * expectedRatio, lvl80Output.LifeLeechAmountTotal, 1e-4, "level 80 LifeLeechAmountTotal")
			assert.are.near(lvl1Rate * expectedRatio, lvl80Output.LifeLeechRateTotal, 1e-4, "level 80 LifeLeechRateTotal")
			assert.are.equals(lvl1OnHit, lvl80Output.LifeOnHit, "LifeOnHit unchanged by enemy level")
			assert.are.near(lvl1OnHitRate, lvl80Output.LifeOnHitRate, 1e-4, "LifeOnHitRate unchanged by enemy level")
		end)
	end)

	describe("modifiers and damage cap", function()
		it("scales leech amount and rate with increased/more amount of resource leeched", function()
			equipItem([[
				Test Mace
				Marauding Mace
				Quality: 0
				Adds 1000 to 1000 Physical Damage
			]], "Weapon 1")
			setEnemyLevel(1)
			local baseOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				Leech 5% of Physical Damage as Mana
				Leech 5% of Physical Damage as Energy Shield
			]])
			local baseLifeAmt, baseLifeRate = baseOutput.LifeLeechAmountTotal, baseOutput.LifeLeechRateTotal
			local baseManaAmt, baseManaRate = baseOutput.ManaLeechAmountTotal, baseOutput.ManaLeechRateTotal
			local baseESAmt, baseESRate = baseOutput.EnergyShieldLeechAmountTotal, baseOutput.EnergyShieldLeechRateTotal

			local scaledOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				Leech 5% of Physical Damage as Mana
				Leech 5% of Physical Damage as Energy Shield
				50% increased amount of Life Leeched
				20% more amount of Life Leeched
				40% increased amount of Mana Leeched
				30% increased amount of Energy Shield Leeched
			]])

			assert.are.near(1, scaledOutput.LifeLeechDuration, 1e-6, "LifeLeechDuration unchanged")
			assert.are.near(baseLifeAmt * 1.5 * 1.2, scaledOutput.LifeLeechAmountTotal, 1e-4, "LifeLeechAmountTotal")
			assert.are.near(baseLifeRate * 1.5 * 1.2, scaledOutput.LifeLeechRateTotal, 1e-4, "LifeLeechRateTotal")
			assert.are.near(baseManaAmt * 1.4, scaledOutput.ManaLeechAmountTotal, 1e-4, "ManaLeechAmountTotal")
			assert.are.near(baseManaRate * 1.4, scaledOutput.ManaLeechRateTotal, 1e-4, "ManaLeechRateTotal")
			assert.are.near(baseESAmt * 1.3, scaledOutput.EnergyShieldLeechAmountTotal, 1e-4, "EnergyShieldLeechAmountTotal")
			assert.are.near(baseESRate * 1.3, scaledOutput.EnergyShieldLeechRateTotal, 1e-4, "EnergyShieldLeechRateTotal")
		end)

		it("modifies leech duration and rate with faster/slower/more quickly/less quickly mods and clamps at 99% slower", function()
			equipItem([[
				Test Mace
				Marauding Mace
				Quality: 0
				Adds 1000 to 1000 Physical Damage
				100% increased Attack Speed
			]], "Weapon 1")
			setEnemyLevel(1)

			-- Use high attack speed so uptime stays 100% even with faster leech
			local baseOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				Leech 5% of Physical Damage as Mana
				Leech 5% of Physical Damage as Energy Shield
			]])
			assertGreater(baseOutput.Speed, 2, "attack speed high enough for 100% uptime")

			local fastOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				Leech 5% of Physical Damage as Mana
				Leech 5% of Physical Damage as Energy Shield
				Leech Life 25% faster
				Leech Mana 50% slower
				Leech Energy Shield 25% faster
				Leech Energy Shield 20% more quickly
			]])

			assert.are.near(1 / 1.25, fastOutput.LifeLeechDuration, 1e-6, "25% faster LifeLeechDuration")
			assert.are.near(1 / 0.5, fastOutput.ManaLeechDuration, 1e-6, "50% slower ManaLeechDuration")
			assert.are.near(1 / (1.25 * 1.2), fastOutput.EnergyShieldLeechDuration, 1e-6, "25% faster + 20% more quickly ESLeechDuration")
			assertGreater(fastOutput.LifeLeechRateOverTime, baseOutput.LifeLeechRateOverTime, "faster leech increases rate")
			assertLess(fastOutput.ManaLeechRateOverTime, baseOutput.ManaLeechRateOverTime, "slower leech decreases rate")

			-- Extreme slower leech (>= 100% slower) clamps to 0.01 speed (100s duration) without inf/nan
			local clampedOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				Leech Life 150% slower
			]])
			assert.are.near(100, clampedOutput.LifeLeechDuration, 1e-6, "clamped max LifeLeechDuration (100s)")
			assertGreater(clampedOutput.LifeLeechRateOverTime, 0, "clamped LifeLeechRateOverTime remains finite and positive")
			assert.is_true(clampedOutput.LifeLeechRateOverTime < math.huge, "clamped LifeLeechRateOverTime is not inf")
		end)

		it("scales over-time leech rate with Recovery Rate without changing leech amount or instant rate", function()
			equipItem([[
				Test Mace
				Marauding Mace
				Quality: 0
				Adds 1000 to 1000 Physical Damage
			]], "Weapon 1")
			setEnemyLevel(1)
			local baseOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				20% of Life Leech is Instant
			]])
			local baseAmt = baseOutput.LifeLeechAmountTotal
			local baseOverTimeRate = baseOutput.LifeLeechRateOverTime
			local baseInstantRate = baseOutput.LifeLeechRateInstant

			local recOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				20% of Life Leech is Instant
				50% increased Life Recovery Rate
			]])

			assert.are.near(baseAmt, recOutput.LifeLeechAmountTotal, 1e-4, "LifeLeechAmountTotal unaffected by Recovery Rate")
			assert.are.near(baseInstantRate, recOutput.LifeLeechRateInstant, 1e-4, "LifeLeechRateInstant unaffected by Recovery Rate")
			assert.are.near(baseOverTimeRate * 1.5, recOutput.LifeLeechRateOverTime, 1e-4, "LifeLeechRateOverTime scaled by 1.5x Recovery Rate")
		end)

		it("caps hit damage for leech at 40,000 while still scaling with leech % and leech amount", function()
			equipItem([[
				Capped Mace
				Marauding Mace
				Quality: 0
				Adds 50000 to 50000 Physical Damage
			]], "Weapon 1")
			setEnemyLevel(1)
			local cappedOutput = setCustomMods("Leech 5% of Physical Damage as Life")
			local expectedCappedAmt = data.misc.LeechDmgCap * 0.05 * enemyLeechResMult(1)

			assertGreater(cappedOutput.MainHand.PhysicalMin, data.misc.LeechDmgCap, "hit damage exceeds 40k cap")
			assert.are.near(expectedCappedAmt, cappedOutput.LifeLeechAmountTotal, 1e-4, "capped LifeLeechAmountTotal at 50k dmg")

			-- Adding even more physical damage above cap must not increase leech
			local higherDmgOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				100% more Physical Damage
			]])
			assert.are.near(expectedCappedAmt, higherDmgOutput.LifeLeechAmountTotal, 1e-4, "LifeLeechAmountTotal unchanged at 100k dmg")
			assert.are.near(cappedOutput.LifeLeechRateTotal, higherDmgOutput.LifeLeechRateTotal, 1e-4, "LifeLeechRateTotal unchanged at 100k dmg")

			-- Increasing leech % or leech amount above the 40k damage cap MUST still increase leech
			local morePctOutput = setCustomMods([[
				Leech 10% of Physical Damage as Life
				50% increased amount of Life Leeched
			]])
			assert.are.near(expectedCappedAmt * 2 * 1.5, morePctOutput.LifeLeechAmountTotal, 1e-4, "LifeLeechAmountTotal scales with leech % and leech amount above cap")
		end)

		it("reduces leech when adding non-leechable damage above the 40,000 damage cap", function()
			equipItem([[
				Capped Mace
				Marauding Mace
				Quality: 0
				Adds 50000 to 50000 Physical Damage
			]], "Weapon 1")
			setEnemyLevel(1)
			local purePhysOutput = setCustomMods("Leech 5% of Physical Damage as Life")
			local purePhysAmt = purePhysOutput.LifeLeechAmountTotal

			-- Add equal Lightning damage (cannot be leeched with Phys-only leech): both scale down proportionally under 40k cap
			local mixedOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				Adds 50000 to 50000 Lightning Damage to Attacks
				Nearby enemies have -100% to Lightning Resistance
			]])
			-- Verify actual ratio from post-mitigation rolls (including multi-instance expected roll on Phys range)
			local mh = mixedOutput.MainHand
			local physShareMin = mh.PhysicalMin / (mh.PhysicalMin + mh.LightningHitAverage)
			local physShareMax = mh.PhysicalMax / (mh.PhysicalMax + mh.LightningHitAverage)
			local expectedShare = expectedEffectiveRoll(physShareMin, physShareMax, mixedOutput.Speed * mixedOutput.LifeLeechDuration)
			local expectedMixedAmt = data.misc.LeechDmgCap * expectedShare * 0.05 * enemyLeechResMult(1)

			assertLess(mixedOutput.LifeLeechAmountTotal, purePhysAmt, "adding non-leechable damage above 40k cap reduces leech")
			assert.are.near(expectedMixedAmt, mixedOutput.LifeLeechAmountTotal, 1e-4, "mixed-type capped LifeLeechAmountTotal matches proportional share")
		end)

		it("calculates leech from post-mitigation hit damage", function()
			addSkill("Fireball 10/0  1")
			setEnemyLevel(1)
			local zeroResOutput = setCustomMods([[
				Leech 5% of Fire Damage as Life
			]])
			local zeroResAmt = zeroResOutput.LifeLeechAmountTotal

			local fiftyResOutput = setCustomMods([[
				Leech 5% of Fire Damage as Life
				Nearby enemies have +50% to Fire Resistance
			]])

			assertLess(fiftyResOutput.LifeLeechAmountTotal, zeroResAmt, "enemy resistance reduces leech")
			assert.are.near(zeroResAmt * 0.5, fiftyResOutput.LifeLeechAmountTotal, 1e-2, "50% enemy fire resistance halves fire leech")
		end)
	end)

	describe("instant leech", function()
		it("splits partial instant leech using average hit for instant and active instance for over-time", function()
			equipItem([[
				Wide Range Mace
				Marauding Mace
				Quality: 0
				Adds 100 to 1000 Physical Damage
				200% increased Attack Speed
			]], "Weapon 1")
			setEnemyLevel(1)
			local output = setCustomMods([[
				Leech 5% of Physical Damage as Life
				20% of Life Leech is Instant
			]])

			local resMult = enemyLeechResMult(1)
			local hitRate = output.Speed
			local instances = hitRate * output.LifeLeechDuration
			local expectedAvgHitBase = output.MainHand.PhysicalHitAverage * 0.05
			local expectedActiveBase = expectedEffectiveRoll(output.MainHand.PhysicalMin, output.MainHand.PhysicalMax, instances) * 0.05

			local expectedInstantPerHit = expectedAvgHitBase * resMult * 0.20
			local expectedInstantRate = expectedInstantPerHit * hitRate
			local expectedOverTimeAmt = expectedActiveBase * resMult * 0.80
			local expectedOverTimeRate = expectedOverTimeAmt / output.LifeLeechDuration

			assertGreater(instances, 2, "multiple active instances so active roll exceeds average")
			assert.are.near(1, output.LifeLeechDuration, 1e-6, "partial instant leech does not shorten duration")
			assert.are.near(expectedInstantPerHit, output.LifeLeechAmountInstant, 1e-4, "LifeLeechAmountInstant uses average hit")
			assert.are.near(expectedInstantRate, output.LifeLeechRateInstant, 1e-4, "LifeLeechRateInstant")
			assert.are.near(expectedOverTimeRate, output.LifeLeechRateOverTime, 1e-4, "LifeLeechRateOverTime uses strongest active instance")
			assert.are.near(expectedOverTimeAmt + expectedInstantPerHit, output.LifeLeechAmountTotal, 1e-4, "LifeLeechAmountTotal")
			assert.are.near(expectedInstantRate + expectedOverTimeRate, output.LifeLeechRateTotal, 1e-4, "LifeLeechRateTotal")
		end)

		it("clamps 100% and >100% instant leech and zeroes over-time rate", function()
			equipItem([[
				Test Mace
				Marauding Mace
				Quality: 0
				Adds 1000 to 1000 Physical Damage
			]], "Weapon 1")
			setEnemyLevel(1)
			local exactOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				Life Leech is Instant
			]])
			local expectedInstantPerHit = exactOutput.MainHand.PhysicalHitAverage * 0.05 * enemyLeechResMult(1)

			assert.are.equals(0, exactOutput.LifeLeechDuration, "100% instant zeroes LifeLeechDuration")
			assert.are.equals(0, exactOutput.LifeLeechRateOverTime, "100% instant zeroes LifeLeechRateOverTime")
			assert.are.near(exactOutput.MainHand.LifeLeechAmountAvg, exactOutput.MainHand.LifeLeechBaseEffective, 1e-4, "100% instant keeps LifeLeechBaseEffective at average hit")
			assert.are.near(expectedInstantPerHit, exactOutput.LifeLeechAmountInstant, 1e-4, "100% instant LifeLeechAmountInstant")
			assert.are.near(expectedInstantPerHit * exactOutput.Speed, exactOutput.LifeLeechRateTotal, 1e-4, "100% instant LifeLeechRateTotal")

			-- Stacking over 100% instant must clamp at 100%
			local overOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				Life Leech is Instant
				50% of Life Leech is Instant
			]])
			assert.are.near(exactOutput.LifeLeechRateTotal, overOutput.LifeLeechRateTotal, 1e-4, ">100% instant clamps at 100%")
		end)

		it("disables non-instant life leech while preserving instant life leech under UnaffectedByNonInstantLifeLeech", function()
			equipItem([[
				Test Mace
				Marauding Mace
				Quality: 0
				Adds 1000 to 1000 Physical Damage
			]], "Weapon 1")
			setEnemyLevel(1)
			local baseOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				20% of Life Leech is Instant
			]])
			local expectedInstantRate = baseOutput.LifeLeechRateInstant
			assertGreater(baseOutput.LifeLeechRateOverTime, 0, "baseline over-time rate > 0")
			assertGreater(expectedInstantRate, 0, "baseline instant rate > 0")

			local output = setCustomMods([[
				Leech 5% of Physical Damage as Life
				20% of Life Leech is Instant
				Life recovery from non-instant leech is not applied
			]])

			assert.are.equals(0, output.LifeLeechRateOverTime, "non-instant LifeLeechRateOverTime zeroed")
			assert.are.near(expectedInstantRate, output.LifeLeechRateInstant, 1e-4, "LifeLeechRateInstant preserved")
			assert.are.near(expectedInstantRate, output.LifeLeechRateTotal, 1e-4, "LifeLeechRateTotal equals instant rate")
			assert.are.near(output.LifeLeechAmountInstant, output.LifeLeechAmountTotal, 1e-4, "LifeLeechAmountTotal equals instant amount")
		end)
	end)

	describe("single-active-instance mechanics", function()
		it("scales over-time rate down by uptime when active instances < 1", function()
			equipItem([[
				Slow Mace
				Marauding Mace
				Quality: 0
				Adds 1000 to 1000 Physical Damage
				50% less Attack Speed
			]], "Weapon 1")
			setEnemyLevel(1)
			local output = setCustomMods("Leech 5% of Physical Damage as Life")

			local instances = output.Speed * output.LifeLeechDuration
			assertLess(instances, 1, "active instances < 1")
			assert.are.near(output.LifeLeechAmountTotal * instances, output.LifeLeechRateOverTime, 1e-4, "over-time rate scaled by uptime")
		end)

		it("increases effective base leech toward max roll as active instances increase", function()
			equipItem([[
				Wide Range Mace
				Marauding Mace
				Quality: 0
				Adds 100 to 2000 Physical Damage
			]], "Weapon 1")
			setEnemyLevel(1)

			local slowOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				20% of Life Leech is Instant
			]])
			local slowBase = slowOutput.MainHand.LifeLeechBaseEffective
			local slowInstantPerHit = slowOutput.LifeLeechAmountInstant

			local fastOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				20% of Life Leech is Instant
				300% increased Attack Speed
			]])

			assertGreater(fastOutput.MainHand.LifeLeechBaseEffective, slowBase, "higher hit rate increases effective base leech roll")
			assert.are.near(slowInstantPerHit, fastOutput.LifeLeechAmountInstant, 1e-4, "instant leech per hit stays at average hit")
		end)

		it("prioritizes crit instances across multiple active hits via 1 - (1 - crit)^N", function()
			equipItem([[
				Crit Mace
				Marauding Mace
				Quality: 0
				Adds 1000 to 1000 Physical Damage
				200% increased Attack Speed
			]], "Weapon 1")
			setEnemyLevel(1)
			local output = setCustomMods([[
				Nearby enemies have 100% less Armour
				Your hits can't be evaded
				Leech 5% of Physical Damage as Life
				+20% to Critical Hit Chance
			]], false)

			local critChance = output.CritChance / 100
			local instances = output.Speed * output.LifeLeechDuration
			local expectedCritActive = 1 - (1 - critChance) ^ instances
			local linearAvgBase = critChance * output.MainHand.LifeLeechAmountCritAvg + (1 - critChance) * output.MainHand.LifeLeechAmountHitAvg
			local expectedCritEff = expectedEffectiveRoll(output.MainHand.LifeLeechAmountCritMin, output.MainHand.LifeLeechAmountCritMax, instances * critChance)
			local expectedNonCritEff = expectedEffectiveRoll(output.MainHand.LifeLeechAmountHitMin, output.MainHand.LifeLeechAmountHitMax, instances)
			local expectedBaseEff = expectedCritActive * expectedCritEff + (1 - expectedCritActive) * expectedNonCritEff

			assertGreater(instances, 1, "multiple active instances")
			assertGreater(critChance, 0, "crit chance > 0")
			assertLess(critChance, 1, "crit chance < 1")
			assert.are.near(expectedCritActive, output.MainHand.LifeLeechCritActiveChance, 1e-4, "LifeLeechCritActiveChance")
			assert.are.near(expectedBaseEff, output.MainHand.LifeLeechBaseEffective, 1e-4, "LifeLeechBaseEffective uses N rolls in non-crit branch")
			assertGreater(output.MainHand.LifeLeechBaseEffective, linearAvgBase, "crit dominance raises effective base leech above linear crit average")
		end)

		it("does not gain extra leech from crits when non-crit damage already hits the 40,000 cap", function()
			equipItem([[
				Capped Crit Mace
				Marauding Mace
				Quality: 0
				Adds 50000 to 50000 Physical Damage
			]], "Weapon 1")
			setEnemyLevel(1)

			local noCritOutput = setCustomMods("Leech 5% of Physical Damage as Life")
			local alwaysCritOutput = setCustomMods([[
				Nearby enemies have 100% less Armour
				Your hits can't be evaded
				Leech 5% of Physical Damage as Life
				+100% to Critical Hit Chance
			]], false)

			assert.are.near(100, alwaysCritOutput.CritChance, 1e-4, "always critting")
			assert.are.near(noCritOutput.LifeLeechAmountTotal, alwaysCritOutput.LifeLeechAmountTotal, 1e-4, "capped crit leech equals capped non-crit leech")
		end)
	end)

	describe("dual-wielding modes", function()
		it("picks strongest active hand for overlapping alternating weapons with different attack speeds", function()
			equipItem([[
				Strong Fast Mace
				Marauding Mace
				Quality: 0
				Adds 500 to 500 Physical Damage
				150% increased Attack Speed
			]], "Weapon 1")
			equipItem([[
				Weak Slower Mace
				Marauding Mace
				Quality: 0
				50% increased Attack Speed
			]], "Weapon 2")
			addSkill("Armour Breaker 20/0  1")
			setEnemyLevel(1)
			local output = setCustomMods("Leech 5% of Physical Damage as Life")

			assertGreater(output.MainHand.Speed, output.OffHand.Speed, "weapons have different attack speeds")
			assertGreater(output.LifeLeechInstances, 1, "overlapping alternating hits (instances >= 1)")
			assertGreater(output.MainHand.LifeLeechBaseEffective, output.OffHand.LifeLeechBaseEffective, "MainHand stronger than OffHand")
			local expectedAmt = output.MainHand.LifeLeechBaseEffective * enemyLeechResMult(1)
			assert.are.near(expectedAmt, output.LifeLeechAmountTotal, 1e-4, "overlapping alternating picks MainHand")
			-- With strict alternating cycles (1 MH + 1 OH per cycle), both hands swing at harmonicMean / 2
			local expectedHandInstances = output.Speed * 0.5 * output.LifeLeechDuration
			assert.are.near(expectedHandInstances, output.MainHand.LifeLeechActiveInstances, 1e-4, "MainHand uses combined alternating hitRate / 2")
			assert.are.near(expectedHandInstances, output.OffHand.LifeLeechActiveInstances, 1e-4, "OffHand uses combined alternating hitRate / 2")
		end)

		it("uses instance-weighted average for non-overlapping alternating weapons", function()
			equipItem([[
				Strong Slow Mace
				Marauding Mace
				Quality: 0
				Adds 500 to 500 Physical Damage
				60% less Attack Speed
			]], "Weapon 1")
			equipItem([[
				Weak Slow Mace
				Marauding Mace
				Quality: 0
				60% less Attack Speed
			]], "Weapon 2")
			addSkill("Armour Breaker 20/0  1")
			setEnemyLevel(1)
			local output = setCustomMods("Leech 5% of Physical Damage as Life")

			local mhInst = output.MainHand.LifeLeechActiveInstances
			local ohInst = output.OffHand.LifeLeechActiveInstances
			local totalInst = mhInst + ohInst
			assertLess(totalInst, 1, "non-overlapping alternating hits (instances < 1)")

			local expectedRaw = (output.MainHand.LifeLeechBaseEffective * mhInst + output.OffHand.LifeLeechBaseEffective * ohInst) / totalInst
			local expectedAmt = expectedRaw * enemyLeechResMult(1)
			assert.are.near(expectedAmt, output.LifeLeechAmountTotal, 1e-4, "non-overlapping alternating uses weighted average")
			assert.are.near(expectedAmt * totalInst, output.LifeLeechRateOverTime, 1e-4, "non-overlapping rate scales by total uptime")
		end)

		it("uses alternating weapon hits for dual-wield expected leech", function()
			equipItem([[
				Leech Mace
				Marauding Mace
				Quality: 0
				Adds 500 to 500 Physical Damage
				Leeches 5% of Physical Damage as Life
			]], "Weapon 1")
			equipItem([[
				No Leech Mace
				Marauding Mace
				Quality: 0
				Adds 500 to 500 Physical Damage
			]], "Weapon 2")
			addSkill("skillId:MeleeMaceMacePlayer Mace Strike 20/0  1")
			setEnemyLevel(1)
			local output = setCustomMods("")

			local expectedAmt = output.MainHand.LifeLeechBaseEffective * enemyLeechResMult(1)
			assert.are.equals(0, output.OffHand.LifeLeechBaseEffective, "OffHand has 0 leech")
			assert.are.near(expectedAmt, output.LifeLeechAmountTotal, 1e-4, "alternating dual wield keeps full MainHand leech")

			-- Mace Strike alternates between weapons, so equal weapons retain the single-hand expected roll.
			newBuild()
			local wideMace = [[
				Wide Leech Mace
				Marauding Mace
				Quality: 0
				Adds 100 to 2000 Physical Damage
				Leeches 5% of Physical Damage as Life
			]]
			equipItem(wideMace, "Weapon 1")
			equipItem(wideMace, "Weapon 2")
			addSkill("skillId:MeleeMaceMacePlayer Mace Strike 20/0  1")
			setEnemyLevel(1)
			local dualOutput = setCustomMods("")
			local singleHandAmt = dualOutput.MainHand.LifeLeechBaseEffective * enemyLeechResMult(1)
			assert.are.near(singleHandAmt, dualOutput.LifeLeechAmountTotal, 1e-3, "alternating equal weapons retain single-hand expected leech")
		end)

		it("sums MH and OH leech below 40k cap and enforces a single 40k cap above it for combinesHitsWhenDualWielding", function()
			equipItem([[
				Small Mace 1
				Marauding Mace
				Quality: 0
				Adds 1000 to 1000 Physical Damage
			]], "Weapon 1")
			equipItem([[
				Small Mace 2
				Marauding Mace
				Quality: 0
				Adds 1000 to 1000 Physical Damage
			]], "Weapon 2")
			addSkill("Armour Breaker 20/0  1")
			setEnemyLevel(1)
			setCustomMods("Leech 5% of Physical Damage as Life")
			build.configTab.modList:NewMod("SkillData", "LIST", { key = "combinesHitsWhenDualWielding", value = true }, "Test")
			local underCapOutput = recalculate()

			local expectedSumAmt = (underCapOutput.MainHand.LifeLeechBaseEffective + underCapOutput.OffHand.LifeLeechBaseEffective) * enemyLeechResMult(1)
			assert.are.near(expectedSumAmt, underCapOutput.LifeLeechAmountTotal, 1e-4, "combined hits below 40k cap sum MH + OH leech")

			-- Above 40k combined (30k MH + 30k OH = 60k): must scale down to a single 40k cap
			newBuild()
			equipItem([[
				Big Mace 1
				Marauding Mace
				Quality: 0
				Adds 30000 to 30000 Physical Damage
			]], "Weapon 1")
			equipItem([[
				Big Mace 2
				Marauding Mace
				Quality: 0
				Adds 30000 to 30000 Physical Damage
			]], "Weapon 2")
			addSkill("Armour Breaker 20/0  1")
			setEnemyLevel(1)
			setCustomMods([[
				Leech 5% of Physical Damage as Life
				20% of Life Leech is Instant
			]])
			build.configTab.modList:NewMod("SkillData", "LIST", { key = "combinesHitsWhenDualWielding", value = true }, "Test")
			local overCapOutput = recalculate()

			local maxSingleHitAmt = data.misc.LeechDmgCap * 0.05 * enemyLeechResMult(1)
			assert.are.near(maxSingleHitAmt, overCapOutput.LifeLeechAmountTotal, 1e-2, "combined hits above 40k cap cannot exceed single 40k cap")
			assert.are.near(maxSingleHitAmt * 0.20, overCapOutput.LifeLeechAmountInstant, 1e-2, "combined hits instant leech also respects single 40k cap")
		end)
	end)

	describe("keystones, conversions, and edge cases", function()
		it("supports leech damage-type conversion (as well as / instead of physical)", function()
			equipItem([[
				Ele Mace
				Marauding Mace
				Quality: 0
				Adds 1000 to 1000 Fire Damage
			]], "Weapon 1")
			setEnemyLevel(1)

			-- 'as well as': both Physical and Elemental (Fire) leech apply
			local asWellAsOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				Life Leech recovers based on Elemental damage as well as Physical damage
			]])
			assert.are.equals(5, asWellAsOutput.MainHand.LifeLeechFromPhysical, "as well as keeps Physical leech %")
			assert.are.equals(5, asWellAsOutput.MainHand.LifeLeechFromFire, "as well as adds Fire leech %")
			assertGreater(asWellAsOutput.LifeLeechRateTotal, 0, "as well as leech rate > 0")

			-- 'instead of': Physical leech % becomes 0 while Fire leech % stays 5
			local insteadOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				Life Leech recovers based on Elemental damage instead of Physical damage
			]])
			assert.are.equals(0, insteadOutput.MainHand.LifeLeechFromPhysical, "instead disables Physical leech %")
			assert.are.equals(5, insteadOutput.MainHand.LifeLeechFromFire, "instead enables Fire leech %")
			assertLess(insteadOutput.LifeLeechAmountTotal, asWellAsOutput.LifeLeechAmountTotal, "instead drops physical contribution")
		end)

		it("redirects hit-based Life leech to Energy Shield with Ghost Reaver", function()
			addSkill("Bone Cage 10/0  1")
			setEnemyLevel(1)

			local baseOutput = setCustomMods([[
				+500 to maximum Life
				Leech 5% of Physical Damage as Life
			]])
			local baseLifeRate = baseOutput.LifeLeechRateTotal
			assertGreater(baseLifeRate, 0, "baseline LifeLeechRateTotal > 0")

			local grOutput = setCustomMods([[
				+500 to maximum Life
				Leech 5% of Physical Damage as Life
				Life Leech is Converted to Energy Shield Leech
			]])

			assert.are.equals(0, grOutput.LifeLeechFromPhysical, "Ghost Reaver zeroes LifeLeechFromPhysical")
			assert.are.equals(5, grOutput.EnergyShieldLeechFromPhysical, "Ghost Reaver redirects to EnergyShieldLeechFromPhysical")
			assert.are.equals(0, grOutput.LifeLeechRateTotal, "Ghost Reaver zeroes LifeLeechRateTotal")
			assert.are.near(baseLifeRate, grOutput.EnergyShieldLeechRateTotal, 1e-4, "Ghost Reaver transfers full rate to ES")
		end)

		it("redirects Life leech to Energy Shield with Immortal Ambition and respects UnaffectedByNonInstantLifeLeech", function()
			equipItem([[
				Test Mace
				Marauding Mace
				Quality: 0
				Adds 1000 to 1000 Physical Damage
			]], "Weapon 1")
			setEnemyLevel(1)
			build.configTab.input.conditionFullLife = true
			build.configTab.input.conditionLeechingLife = true

			local baseOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				20% of Life Leech is Instant
			]])
			local baseLifeTotalRate = baseOutput.LifeLeechRateTotal
			local baseLifeInstantRate = baseOutput.LifeLeechRateInstant

			local iaOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				20% of Life Leech is Instant
				Life Leech effects recover Energy Shield instead while on Full Life
			]])
			assert.are.equals(0, iaOutput.LifeLeechRateTotal, "Immortal Ambition zeroes LifeLeechRateTotal")
			assert.are.near(baseLifeTotalRate, iaOutput.EnergyShieldLeechRateTotal, 1e-4, "Immortal Ambition transfers Life leech rate to ES")

			-- With UnaffectedByNonInstantLifeLeech, only instant life leech should transfer to ES
			local combinedOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				20% of Life Leech is Instant
				Life recovery from non-instant leech is not applied
				Life Leech effects recover Energy Shield instead while on Full Life
			]])
			assert.are.equals(0, combinedOutput.LifeLeechRateTotal, "LifeLeechRateTotal zeroed")
			assert.are.near(baseLifeInstantRate, combinedOutput.EnergyShieldLeechRateTotal, 1e-4, "only instant Life leech transfers to ES")
		end)

		it("adds Mana instant leech proportion to Energy Shield under ManaLeechRecoversEnergyShield", function()
			equipItem([[
				Test Mace
				Marauding Mace
				Quality: 0
				Adds 1000 to 1000 Physical Damage
			]], "Weapon 1")
			setEnemyLevel(1)
			local output = setCustomMods([[
				Leech 5% of Physical Damage as Energy Shield
				25% of Mana Leech is Instant
				Mana Leech effects also recover Energy Shield
			]])

			assert.are.near(0.25, output.EnergyShieldLeechInstantProportion, 1e-6, "ES inherits 25% Mana instant leech proportion")
			assertGreater(output.EnergyShieldLeechRateInstant, 0, "ES instant leech rate > 0")
		end)

		it("blocks leech under CannotLeech, CannotGain, and enemy CannotLeechFromSelf flags", function()
			addSkill("Bone Cage 10/0  1")
			setEnemyLevel(1)

			local cannotLeechOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				Leech 5% of Physical Damage as Mana
				Cannot Leech Life
			]])
			assert.are.equals(0, cannotLeechOutput.LifeLeechRateTotal, "CannotLeechLife zeroes LifeLeechRateTotal")
			assertGreater(cannotLeechOutput.ManaLeechRateTotal, 0, "CannotLeechLife preserves ManaLeechRateTotal")

			local cannotGainOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				Cannot Gain Life
			]])
			assert.are.equals(0, cannotGainOutput.LifeLeechRateTotal, "CannotGainLife zeroes LifeLeechRateTotal")

			setCustomMods("Leech 5% of Physical Damage as Life")
			build.configTab.enemyModList:NewMod("CannotLeechLifeFromSelf", "FLAG", true, "Test")
			local enemyImmuneOutput = recalculate()
			assert.are.equals(0, enemyImmuneOutput.LifeLeechFromPhysical, "enemy CannotLeechLifeFromSelf zeroes hit-based LifeLeechFromPhysical")
		end)

		it("restricts totem leech to DamageLifeLeechToPlayer and disables totem Gain on Hit", function()
			equipItem([[
				Test Mace
				Marauding Mace
				Quality: 0
				Adds 1000 to 1000 Physical Damage
			]], "Weapon 1")
			addSkill("Shockwave Totem 10/0  1")
			local group = build.skillsTab.socketGroupList[build.mainSocketGroup]
			for idx, activeSkill in ipairs(group.displaySkillList or { }) do
				if activeSkill.activeEffect.grantedEffect.id == "ShockwaveTotemQuakePlayer" then
					group.mainActiveSkill = idx
					group.mainActiveSkillCalcs = idx
					break
				end
			end
			recalculate()
			setEnemyLevel(1)

			local normalLeechOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				Gain 10 Life per Enemy Hit with Attacks
			]])
			assert.are.equals(0, normalLeechOutput.LifeLeechRateTotal, "totem ignores normal player leech")
			assert.are.equals(0, normalLeechOutput.LifeOnHit, "totem ignores normal player Gain on Hit")

			local totemLeechOutput = setCustomMods("3% of damage dealt by your Totems is Leeched to you as Life")
			assertGreater(totemLeechOutput.LifeLeechRateTotal, 0, "totem applies DamageLifeLeechToPlayer")
		end)

		it("disables leech and gain on hit for fakeHit skills", function()
			equipItem([[
				Test Bow
				Crude Bow
				Quality: 0
				Adds 200 to 200 Physical Damage
			]], "Weapon 1")
			addSkill("Gas Arrow 10/0  1")
			setEnemyLevel(1)

			local arrowOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				Leech 5% of Physical Damage as Mana
				Leech 5% of Physical Damage as Energy Shield
				Gain 10 Life per Enemy Hit with Attacks
			]])
			assertGreater(arrowOutput.LifeLeechRateTotal, 0, "real hit statSet leeches Life")
			assert.are.equals(10, arrowOutput.LifeOnHit, "real hit statSet gains Life on Hit")

			-- StatSet 2 ("Gas Cloud") has fakeHit = true and must not leech or trigger Gain on Hit
			local group = build.skillsTab.socketGroupList[build.mainSocketGroup]
			local grantedEffectId = build.calcsTab.mainEnv.player.mainSkill.activeEffect.grantedEffect.id
			group.gemList[1].statSet = { [grantedEffectId] = 2 }
			group.gemList[1].statSetCalcs = { [grantedEffectId] = 2 }
			local gasOutput = recalculate()
			assert.is_true(build.calcsTab.mainEnv.player.mainSkill.activeEffect.statSet.skillFlags.fakeHit, "Gas Cloud statSet has fakeHit flag")
			assert.are.equals(0, gasOutput.LifeLeechRateTotal, "fakeHit zeroes LifeLeechRateTotal")
			assert.are.equals(0, gasOutput.LifeLeechAmountTotal, "fakeHit zeroes LifeLeechAmountTotal")
			assert.are.equals(0, gasOutput.ManaLeechRateTotal, "fakeHit zeroes ManaLeechRateTotal")
			assert.are.equals(0, gasOutput.EnergyShieldLeechRateTotal, "fakeHit zeroes EnergyShieldLeechRateTotal")
			assert.are.equals(0, gasOutput.LifeOnHit, "fakeHit zeroes LifeOnHit")
		end)

		it("models showAverage skills as a single use across rate, duration, dual-wield, and sidebar outputs", function()
			-- Single-weapon high-variance setup: showAverage must use 1 instance (50% roll), not attack-speed overlap
			equipItem([[
				Variance Mace
				Marauding Mace
				Quality: 0
				Adds 100 to 500 Physical Damage
				100% increased Attack Speed
			]], "Weapon 1")
			setEnemyLevel(1)

			setCustomMods("Leech 5% of Physical Damage as Life")
			build.configTab.modList:NewMod("SkillData", "LIST", { key = "showAverage", value = true }, "Test")
			local baseOutput = recalculate()
			local resMult = enemyLeechResMult(1)
			assert.are.equals(1, baseOutput.MainHand.LifeLeechInstances, "showAverage uses 1 instance per hand")
			assert.are.near(baseOutput.MainHand.LifeLeechAmountAvg, baseOutput.MainHand.LifeLeechBaseEffective, 1e-4, "Stage 1 uses single-hit average roll")
			assert.are.near(baseOutput.MainHand.LifeLeechAmountAvg * resMult, baseOutput.LifeLeechAmountTotal, 1e-4, "Stage 2 uses single-hit amount")
			assert.are.near(baseOutput.LifeLeechAmountTotal, baseOutput.LifeLeechRateTotal, 1e-4, "at 1s duration and 1x recovery rate, rate equals amount")
			assert.are.near(baseOutput.LifeLeechAmountTotal, baseOutput.LifeLeechAmountPerHit, 1e-4, "sidebar per-hit matches amount at 1x recovery rate")

			-- Faster leech halves duration and doubles rate while keeping amount and per-hit constant
			setCustomMods([[
				Leech 5% of Physical Damage as Life
				Leech Life 100% faster
			]])
			build.configTab.modList:NewMod("SkillData", "LIST", { key = "showAverage", value = true }, "Test")
			local fastOutput = recalculate()
			assert.are.near(0.5, fastOutput.LifeLeechDuration, 1e-6, "100% faster leech halves duration to 0.5s")
			assert.are.near(baseOutput.LifeLeechAmountTotal, fastOutput.LifeLeechAmountTotal, 1e-4, "faster leech preserves amount")
			assert.are.near(baseOutput.LifeLeechAmountTotal * 2, fastOutput.LifeLeechRateTotal, 1e-4, "faster leech doubles over-time rate")
			assert.are.near(baseOutput.LifeLeechAmountPerHit, fastOutput.LifeLeechAmountPerHit, 1e-4, "faster leech preserves per-hit total")

			-- Recovery rate scales both over-time rate and sidebar per-hit
			setCustomMods([[
				Leech 5% of Physical Damage as Life
				50% increased Life Recovery Rate
			]])
			build.configTab.modList:NewMod("SkillData", "LIST", { key = "showAverage", value = true }, "Test")
			local recOutput = recalculate()
			assert.are.near(baseOutput.LifeLeechAmountTotal * 1.5, recOutput.LifeLeechRateTotal, 1e-4, "recovery rate scales rate")
			assert.are.near(baseOutput.LifeLeechAmountTotal * 1.5, recOutput.LifeLeechAmountPerHit, 1e-4, "recovery rate scales sidebar per-hit")

			-- Dual-wield doubleHitsWhenDualWielding with partial instant leech
			equipItem([[
				Offhand Mace
				Marauding Mace
				Quality: 0
				Adds 100 to 500 Physical Damage
			]], "Weapon 2")
			addSkill("skillId:MeleeMaceMacePlayer Mace Strike 20/0  1")
			setCustomMods([[
				Leech 5% of Physical Damage as Life
				20% of Life Leech is Instant
				Gain 10 Life per Enemy Hit with Attacks
			]])
			build.configTab.modList:NewMod("SkillData", "LIST", { key = "showAverage", value = true }, "Test")
			build.configTab.modList:NewMod("SkillData", "LIST", { key = "doubleHitsWhenDualWielding", value = true }, "Test")
			local dwOutput = recalculate()
			local avgHandBase = (dwOutput.MainHand.LifeLeechAmountAvg + dwOutput.OffHand.LifeLeechAmountAvg) / 2
			local expectedInstant = (dwOutput.MainHand.LifeLeechAmountAvg + dwOutput.OffHand.LifeLeechAmountAvg) * resMult * 0.20
			assert.are.equals(1, dwOutput.MainHand.LifeLeechInstances, "DW showAverage MH uses 1 instance")
			assert.are.equals(1, dwOutput.OffHand.LifeLeechInstances, "DW showAverage OH uses 1 instance")
			assert.are.near(expectedInstant, dwOutput.LifeLeechAmountInstant, 1e-4, "doubleHits showAverage instant leech sums both weapons")
			assert.are.equals(0, dwOutput.LifeLeechRateInstant, "showAverage does not multiply instant leech by hitRate")
			assert.are.near(dwOutput.LifeLeechRateOverTime, dwOutput.LifeLeechRateTotal, 1e-4, "showAverage rate equals over-time rate")
			local overTimeAmt = dwOutput.LifeLeechAmountTotal - dwOutput.LifeLeechAmountInstant
			assertGreater(overTimeAmt, avgHandBase * resMult * 0.80, "doubleHits showAverage over-time uses stronger of the two simultaneous hits")
			assert.are.near(dwOutput.LifeLeechAmountTotal, dwOutput.LifeLeechAmountPerHit, 1e-4, "sidebar per-hit matches Stage 2 total at 1x recovery rate")
			assert.are.near(dwOutput.LifeLeechAmountPerHit + dwOutput.LifeOnHit, dwOutput.LifeLeechGainPerHit, 1e-4, "sidebar LeechGainPerHit = LeechAmountPerHit + OnHit")

			local dwBd = build.calcsTab.calcsEnv.player.breakdown
			assert.is_table(dwBd.MainHand.LifeLeechBase, "showAverage MH LifeLeechBase breakdown populated")
			assert.is_table(dwBd.OffHand.LifeLeechBase, "showAverage OH LifeLeechBase breakdown populated")
			assert.is_table(dwBd.LifeLeechAmount, "showAverage LifeLeechAmount breakdown populated")
			assert.is_table(dwBd.LifeLeech, "showAverage LifeLeech breakdown populated")
			assert.is_table(dwBd.LifeLeechGain, "showAverage LifeLeechGain breakdown populated")
			for _, line in ipairs(dwBd.MainHand.LifeLeechBase) do
				assert.is_nil(line:find("Overlapping Instances", 1, true), "showAverage Stage 1 omits Overlapping Instances")
			end

			-- Dual-wield alternating with showAverage averages MH and OH (50/50) instead of overlapping max
			newBuild()
			equipItem([[
				Strong Mace
				Marauding Mace
				Quality: 0
				Adds 500 to 500 Physical Damage
			]], "Weapon 1")
			equipItem([[
				Weak Mace
				Marauding Mace
				Quality: 0
				Adds 100 to 100 Physical Damage
			]], "Weapon 2")
			addSkill("skillId:MeleeMaceMacePlayer Mace Strike 20/0  1")
			setEnemyLevel(1)
			setCustomMods("Leech 5% of Physical Damage as Life")
			build.configTab.modList:NewMod("SkillData", "LIST", { key = "showAverage", value = true }, "Test")
			local altAvgOutput = recalculate()
			local expectedAltAmt = ((altAvgOutput.MainHand.LifeLeechAmountAvg + altAvgOutput.OffHand.LifeLeechAmountAvg) / 2) * resMult
			assert.are.near(expectedAltAmt, altAvgOutput.LifeLeechAmountTotal, 1e-4, "alternating showAverage uses 50/50 MH/OH average")
			assert.are.near(expectedAltAmt, altAvgOutput.LifeLeechRateTotal, 1e-4, "alternating showAverage rate matches 50/50 average at 1s duration")
		end)

		it("populates combined sidebar LeechGain outputs for both rate and showAverage modes", function()
			equipItem([[
				Test Mace
				Marauding Mace
				Quality: 0
				Adds 1000 to 1000 Physical Damage
			]], "Weapon 1")
			setEnemyLevel(1)
			local rateOutput = setCustomMods([[
				Leech 5% of Physical Damage as Life
				Gain 15 Life per Enemy Hit with Attacks
			]])
			assert.are.near(rateOutput.LifeLeechRateTotal + rateOutput.LifeOnHitRate, rateOutput.LifeLeechGainRate, 1e-4, "LifeLeechGainRate = LeechRateTotal + OnHitRate")

			build.configTab.modList:NewMod("SkillData", "LIST", { key = "showAverage", value = true }, "Test")
			local avgOutput = recalculate()
			assert.are.near(avgOutput.LifeLeechAmountPerHit + avgOutput.LifeOnHit, avgOutput.LifeLeechGainPerHit, 1e-4, "LifeLeechGainPerHit = LeechAmountPerHit + OnHit")
		end)

		it("generates CALCS leech breakdowns without errors for single, dual-wield, and instant setups", function()
			addSkill("Bone Cage 10/0  1")
			setEnemyLevel(1)
			setCustomMods([[
				+1000 to maximum Life
				Leech 5% of Physical Damage as Life
				20% of Life Leech is Instant
				Gain 10 Life per Enemy Hit
			]])

			local bd = build.calcsTab.calcsEnv.player.breakdown
			assert.is_table(bd.LifeLeechBase, "LifeLeechBase breakdown populated")
			assert.is_table(bd.LifeLeechDuration, "LifeLeechDuration breakdown populated")
			assert.is_table(bd.LifeLeechAmount, "LifeLeechAmount breakdown populated")
			assert.is_table(bd.LifeLeech, "LifeLeech breakdown populated")
			assert.is_table(bd.LifeLeechGain, "LifeLeechGain breakdown populated")
			assert.is_table(bd.LifeOnHitRate, "LifeOnHitRate breakdown populated")

			-- Dual-wield breakdown smoke check
			newBuild()
			equipItem([[
				Strong Mace
				Marauding Mace
				Quality: 0
				Adds 500 to 500 Physical Damage
			]], "Weapon 1")
			equipItem([[
				Weak Mace
				Marauding Mace
				Quality: 0
			]], "Weapon 2")
			addSkill("skillId:MeleeMaceMacePlayer Mace Strike 20/0  1")
			setCustomMods([[
				Leech 5% of Physical Damage as Life
				10% of Life Leech is Instant
			]])
			local dwBd = build.calcsTab.calcsEnv.player.breakdown
			assert.is_table(dwBd.MainHand.LifeLeechBase, "MainHand.LifeLeechBase breakdown populated")
			assert.is_table(dwBd.OffHand.LifeLeechBase, "OffHand.LifeLeechBase breakdown populated")
			assert.is_table(dwBd.LifeLeechAmount, "dual-wield LifeLeechAmount breakdown populated")
			assert.is_table(dwBd.LifeLeech, "dual-wield LifeLeech breakdown populated")
		end)
	end)
end)
