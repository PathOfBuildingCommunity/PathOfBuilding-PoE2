-- Expected Critical Damage Bonus multiplier from Inevitable Critical Hits, where each failed roll stacks the penalty
local function inevitableCritBonusMultiplier(critChance, failChance)
	local multiplier = 0
	local bonus = 1
	local rerolls = 0
	while bonus > 0 do
		multiplier = multiplier + bonus * failChance ^ rerolls * critChance
		rerolls = rerolls + 1
		bonus = 1 + data.inevitableCritDamageBonusPerReroll / 100 * rerolls
	end
	return multiplier
end

describe("TestAttacks", function()
	before_each(function()
		newBuild()
	end)

	teardown(function()
		-- newBuild() takes care of resetting everything in setup()
	end)

	it("uses both swords for Eviscerate's average burst damage", function()
		for _, base in ipairs({ "Kopis", "Shortsword" }) do
			build.itemsTab:CreateDisplayItemFromRaw("New Item\n" .. base)
			build.itemsTab:AddDisplayItem()
		end
		build.skillsTab:PasteSocketGroup("Eviscerate 20/0  1")
		build.configTab.input.useFrenzyCharges = true
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local output = build.calcsTab.mainOutput
		assert.True(output.AverageBurstHits > 1)
		assert.True(output.MainHand.AverageDamage > output.OffHand.AverageDamage)
		local average = (output.MainHand.AverageDamage + output.OffHand.AverageDamage) / 2
		assert.are.near(average * output.AverageBurstHits, output.AverageBurstDamage, 0.0001)
	end)

	it("adds Blade of Night's Ambushing attack speed to the gem's attack speed multiplier", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Glass Shank
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Blade of Night 20/0  1")
		build.mainSocketGroup = 1
		runCallback("OnFrame")
		local normalStrikesRate = build.calcsTab.mainOutput.Speed

		build.skillsTab.socketGroupList[1].gemList[1].statSet = { BladeOfNightPlayer = 2 }
		build.skillsTab.socketGroupList[1].gemList[1].statSetCalcs = { BladeOfNightPlayer = 2 }
		build.buildFlag = true
		runCallback("OnFrame")
		assert.are.equals("Ambushing", build.calcsTab.mainEnv.player.mainSkill.activeEffect.statSet.statSet.label)
		-- The gem's 20% less attack speed and Ambushing's 40% more make 20% more, not 0.8 times 1.4
		assert.are.near(1.2 / 0.8, build.calcsTab.mainOutput.Speed / normalStrikesRate, 0.0001)
	end)

	it("uses Explosive Concoction's own damage and attack time while keeping added attack damage", function()
		build.skillsTab:PasteSocketGroup("skillId:ExplosiveConcoctionPlayer Explosive Concoction 1/0  1")
		build.itemsTab:CreateDisplayItemFromRaw([[
			Rarity: Rare
			Test Ring
			Ruby Ring
			Adds 7 to 12 Physical Damage to Attacks
			Adds 3 to 5 Fire Damage to Attacks
		]])
		build.itemsTab:AddDisplayItem()
		build.configTab.input.customMods = "Adds 100 to 200 Physical Damage to Unarmed Attacks\n100% increased Attack Speed with Unarmed Attacks"
		build.configTab:BuildModList()
		runCallback("OnFrame")

		local output = build.calcsTab.mainOutput
		assert.are.equals(7, output.MainHand.PhysicalMinBase)
		assert.are.equals(12, output.MainHand.PhysicalMaxBase)
		assert.are.equals(17 + 3, output.MainHand.FireMinBase)
		assert.are.equals(25 + 5, output.MainHand.FireMaxBase)
		assert.are.near(0.85 / 0.714, output.Speed, 0.0001)
	end)

	it("shows DPS for one Explosive Concoction Mini Flask and prevents it from Igniting", function()
		build.skillsTab:PasteSocketGroup("skillId:ExplosiveConcoctionPlayer Explosive Concoction 20/0  1")
		runCallback("OnFrame")
		assert.is_true(build.calcsTab.mainOutput.IgniteDPS > 0)

		local gem = build.skillsTab.socketGroupList[1].gemList[1]
		gem.statSet = { ExplosiveConcoctionPlayer = 2 }
		local function miniFlaskDPS(quality)
			gem.quality = quality
			build.buildFlag = true
			runCallback("OnFrame")
			local output = build.calcsTab.mainOutput
			assert.are.equals(0, output.IgniteDPS or 0)
			assert.is_true(output.TotalDPS > 0)
			return output.TotalDPS
		end
		local baseDPS = miniFlaskDPS(0)
		assert.are.equals(baseDPS, miniFlaskDPS(20))
	end)

	it("ignores attack speed only when the skill fixes its attack time", function()
		local function attack(skill, weapons, mods, stages)
			newBuild()
			for _, weapon in ipairs(weapons) do
				build.itemsTab:CreateDisplayItemFromRaw("New Item\n" .. weapon)
				build.itemsTab:AddDisplayItem()
			end
			build.skillsTab:PasteSocketGroup(skill)
			build.mainSocketGroup = 1
			build.skillsTab.displayGroup.gemList[1].skillStageCount = stages
			build.configTab.input.customMods = mods
			build.configTab:BuildModList()
			runCallback("OnFrame")
			return build.calcsTab.mainOutput
		end

		local fastMaul = "Temple Maul\n25% increased Attack Speed"
		local speedMods = "20% increased Attack Speed\n30% more Attack Speed"
		local slam = attack("Supercharged Slam 20/0  1", { fastMaul }, speedMods)
		assert.are.near(0.85, slam.Time, 1e-6)
		assert.are.equal(1, slam.ChannelTime)
		assert.are.equal(1, slam.HitTime)

		local gem = build.skillsTab.displayGroup.gemList[1]
		gem.statSet = { SuperchargedSlamPlayer = 2 }
		gem.skillStageCount = 3
		build.buildFlag = true
		runCallback("OnFrame")
		local aftershock = build.calcsTab.mainOutput
		assert.are.near(2.55, aftershock.ChannelTime, 1e-6)
		assert.are.near(1 / 2.55, aftershock.HitSpeed, 1e-6)
		assert.are.near(aftershock.AverageDamage * aftershock.DpsMultiplier / 2.55, aftershock.TotalDPS, 1e-6)

		local hourglass = attack("Supercharged Slam 20/0  1\nHourglass 1/0  1", { "Oak Greathammer" }, "20% reduced Action Speed", 3)
		local channelTime = 3 * 0.85 / 0.8
		assert.are.near(channelTime, hourglass.ChannelTime, 1e-6)
		assert.are.near(1 / (channelTime + hourglass.Cooldown), hourglass.HitSpeed, 1e-6)

		local draw = attack("skillId:PerfectDrawPlayer Perfect Draw 20/0  1", { "Shortsword", "Shortsword\n25% increased Attack Speed" }, speedMods)
		assert.are.near(1 / 1.5, draw.MainHand.CastRate, 1e-6)
		assert.are.near(1 / 1.5, draw.OffHand.CastRate, 1e-6)
		assert.are.equal(1.5, build.calcsTab.calcsOutput.Time)
		assert.are.equal(math.ceil(8 * data.misc.ServerTickRate) / data.misc.ServerTickRate, draw.Cooldown)
		assert.are.near(1 / draw.Cooldown, draw.Speed, 1e-6)

		local strike = attack("skillId:Melee2HMacePlayer Mace Strike 20/0  1", { fastMaul }, speedMods)
		assert.are.near(1.2 * 1.25 * 1.2 * 1.3, strike.Speed, 1e-6)
		local wall = attack("Shield Wall 20/0  1", { "Shortsword", "Splintered Tower Shield" }, "20% increased Attack Speed")
		assert.are.near(1.2, wall.OffHand.Speed, 1e-6)
	end)

	it("creates an item and has the correct crit chance", function()
		assert.are.equals(build.calcsTab.mainOutput.CritChance, data.unarmedWeaponData[0].CritChance * build.calcsTab.mainOutput.HitChance / 100)
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Heavy Bow
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")
		assert.are.equals(build.calcsTab.mainOutput.CritChance, 5 * build.calcsTab.mainOutput.HitChance / 100)
	end)

	it("adds attack damage of any type equal to a percentage of maximum life", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			Rarity: Rare
			Test Ring
			Ruby Ring
			+1000 to maximum Life
			Attacks have added Chaos damage equal to 3% of maximum Life
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")
		local mainHand = build.calcsTab.mainOutput.MainHand
		local expected = build.calcsTab.mainOutput.Life * 3 / 100
		assert.True(mainHand.ChaosMinBase > 0)
		assert.are.equals(mainHand.ChaosMinBase, mainHand.ChaosMaxBase)
		assert.True(math.abs(mainHand.ChaosMinBase - expected) <= 1)
	end)

	it("creates an item and has the correct crit multi", function()
		assert.are.equals(2, build.calcsTab.mainOutput.CritMultiplier)
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Heavy Bow
			25% increased Critical Damage Bonus
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")
		assert.are.equals(2 + 0.25, build.calcsTab.mainOutput.CritMultiplier)
	end)

	it("local Critical Damage Bonus on a weapon does not apply to spells (issue #2199)", function()
		-- baseline: a spell's crit multi with a plain quarterstaff (no local crit damage)
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Razor Quarterstaff
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		build.mainSocketGroup = 1
		runCallback("OnFrame")
		local baseSpellCritMulti = build.calcsTab.mainOutput.CritMultiplier

		newBuild()

		-- same spell + quarterstaff, now with a local "+X% to Critical Damage Bonus" affix
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Razor Quarterstaff
			+50% to Critical Damage Bonus
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		build.mainSocketGroup = 1
		runCallback("OnFrame")

		-- the weapon-local crit damage must NOT reach the spell (it isn't using the weapon)
		assert.are.equals(baseSpellCritMulti, build.calcsTab.mainOutput.CritMultiplier)
	end)

	it("Glacial Cascade Final Burst deals more damage to Frozen enemies", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Wrapped Quarterstaff
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Glacial Cascade 19/0  1")
		build.mainSocketGroup = 1
		-- select the Final Burst stat set
		build.skillsTab.socketGroupList[1].gemList[1].statSet = { GlacialCascadePlayer = 2 }
		build.buildFlag = true
		runCallback("OnFrame")

		local mainSkill = build.calcsTab.mainEnv.player.mainSkill
		local statSet = mainSkill.activeEffect.statSet.statSet
		assert.are.equals("Final Burst", statSet.label)
		local consumeFreeze = statSet.levels[19][1]
		assert.True(consumeFreeze > 0)
		local baseMore = mainSkill.skillModList:More(mainSkill.skillCfg, "Damage")
		local baseHit = build.calcsTab.mainOutput.MainHand.AverageHit
		assert.True(baseHit > 0)

		build.configTab.input.conditionEnemyFrozen = true
		build.configTab:BuildModList()
		runCallback("OnFrame")

		mainSkill = build.calcsTab.mainEnv.player.mainSkill
		local frozenMore = mainSkill.skillModList:More(mainSkill.skillCfg, "Damage")
		assert.True(math.abs(frozenMore / baseMore - (1 + consumeFreeze / 100)) < 1e-9)
		-- hit damage is rounded, so only check it went up by roughly the same amount
		assert.True(build.calcsTab.mainOutput.MainHand.AverageHit / baseHit > 1 + consumeFreeze / 100 - 0.1)
	end)

	it("Herald of Blood explosion is affected by increased Area of Effect for Attacks (issue #2573)", function()
		-- the explosion needs a usable weapon equipped
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Heavy Bow
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Herald of Blood 20/0  1")
		build.mainSocketGroup = 1
		-- select the Explosion stat set
		build.skillsTab.socketGroupList[1].gemList[1].statSet = { HeraldOfBloodPlayer = 2 }
		build.buildFlag = true
		runCallback("OnFrame")

		local statSet = build.calcsTab.mainEnv.player.mainSkill.activeEffect.statSet
		assert.are.equals("Explosion", statSet.statSet.label)
		local skillFlags = statSet.skillFlags
		assert.is_true(skillFlags.nonWeaponAttack)
		assert.is_true(skillFlags.area)
		local baseAreaMod = build.calcsTab.mainOutput.AreaOfEffectMod
		local baseRadius = build.calcsTab.mainOutput.AreaOfEffectRadius

		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Ring
			50% increased Area of Effect for Attacks
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")

		assert.are.equals(baseAreaMod + 0.5, build.calcsTab.mainOutput.AreaOfEffectMod)
		assert.is_true(build.calcsTab.mainOutput.AreaOfEffectRadius > baseRadius)
	end)

	it("correctly converts spell damage per stat to attack damage", function()
		assert.are.equals(0, build.calcsTab.mainEnv.player.modDB:Sum("INC", { flags = ModFlag.Attack }, "Damage"))
		build.itemsTab:CreateDisplayItemFromRaw([[
		New Item
		Ring
		10% increased attack damage
		10% increased spell damage
		+20 to Intelligence
		1% increased spell damage per 10 intelligence
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")
		assert.are.equals(10, build.calcsTab.mainEnv.player.modDB:Sum("INC", { flags = ModFlag.Attack }, "Damage"))
		-- Scion starts with 20 Intelligence
		assert.are.equals(12, build.calcsTab.mainEnv.player.modDB:Sum("INC", { flags = ModFlag.Spell }, "Damage"))

		build.itemsTab:CreateDisplayItemFromRaw([[
		New Item
		Ring
		increases and reductions to spell damage also apply to attacks
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")
		assert.are.equals(22, build.calcsTab.mainEnv.player.mainSkill.skillModList:Sum("INC", { flags = ModFlag.Attack }, "Damage"))
	end)


	local integratedEfficiencyLoadout = function(modLine)
		-- Activate via custom mod text to simplify testing
		build.configTab.input.customMods = modLine
		build.configTab:BuildModList()
		runCallback("OnFrame")

		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Razor Quarterstaff
			Quality: 0
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")
		-- Add 2 skills with 1 red, 1 blue, 1 green support each
		-- Test against Quarterstaff Strike (skill slot 1)
		build.skillsTab:PasteSocketGroup("skillId:MeleeQuarterstaffPlayer Quarterstaff Strike 1/0  1\nArmour Break 1/0  1\nShock 1/0  1\nBiting Frost I 1/0  1")
		runCallback("OnFrame")
		build.skillsTab:PasteSocketGroup("Falling Thunder 1/0  1\nIgnite I 1/0  1\nDaze 1/0  1\nShock Conduction 1/0  1")
		runCallback("OnFrame")

		build.configTab:BuildModList()
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")
	end
	it("correctly calculates increased damage with gemling integrated efficiency", function()
		integratedEfficiencyLoadout("skills deal 99% increased damage per connected red support gem")
		local incDmg = build.calcsTab.mainEnv.player.activeSkillList[1].skillModList:Sum("INC", nil, "Damage")
		assert.are.equals(incDmg, 99)
	end)

	it("correctly calculates crit chance with gemling integrated efficiency", function()
		integratedEfficiencyLoadout("skills have 99% increased critical hit chance per connected blue support gem")
		local incCritChance = build.calcsTab.mainEnv.player.activeSkillList[1].skillModList:Sum("INC", nil, "CritChance")
		assert.are.equals(incCritChance, 99)
	end)

	it("correctly calculates increased skill speed with gemling integrated efficiency", function()
		integratedEfficiencyLoadout("skills have 99% increased skill speed per connected green support gem")
		local incSpeed = build.calcsTab.mainEnv.player.activeSkillList[1].skillModList:Sum("INC", nil, "Speed")
		assert.are.equals(incSpeed, 99)
	end)

	it("correctly calculates critical hit damage", function()
		-- Setup: Add weapon with no crit chance, and strip enemy defenses
		--   changing enemy mods seems to get overwritten when mods are calculated, so it's easiest to just strip their defenses here
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Heavy Bow
			-100% increased critical hit chance
			nearby enemies have 100% less armour
			nearby enemies have 100% less evasion
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")

		-- 1: Get base damage with no crits
		local critChance = 0
		local critMult = 2
		assert.are.equals(critChance, build.calcsTab.mainOutput.CritChance)
		assert.are.equals(critMult, build.calcsTab.mainOutput.CritMultiplier)

		local averageHit = build.calcsTab.mainOutput.MainHand.AverageHit

		-- 2: Add crits and validate crit damage
		build.configTab.input.customMods = "+10% to critical hit chance"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")

		local critChance = build.calcsTab.mainOutput.CritChance / 100
		local newAvgHit = (1 - critChance) * averageHit + critChance * averageHit * critMult
		assert.are.equals(newAvgHit, build.calcsTab.mainOutput.MainHand.AverageHit)
	end)

	it("correctly calculates critical hit damage with static values", function()
		-- Setup: Create a 1 damage weapon with no crit chance, and strip enemy defenses
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Heavy Bow
			Quality: 0
			-100% increased critical hit chance
			-100% increased physical damage
			adds 1 to 1 physical damage to attacks
			nearby enemies have 100% less armour
			nearby enemies have 100% less evasion
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")

		-- 1: Validate base damage = 1
		assert.are.equals(0, build.calcsTab.mainOutput.MainHand.CritChance)
		assert.are.equals(2, build.calcsTab.mainOutput.CritMultiplier)
		assert.are.equals(1, build.calcsTab.mainOutput.MainHand.AverageHit)

		-- 2: Add crits and validate new damage = 1.1 (for a 10% crit chance)
		build.configTab.input.customMods = "+10% to critical hit chance"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")

		assert.are.equals(1.1, build.calcsTab.mainOutput.MainHand.AverageHit)
	end)

	-- TODO: update
	-- it("matches in-game tooltip DPS for low-level spear skills", function()
	-- 	build.spec:SelectClass(build.spec.tree.classNameMap.Huntress)
	-- 	build.characterLevel = 11
	-- 	build.characterLevelAutoMode = false
	-- 	build.controls.characterLevel:SetText(11)
	-- 	build.configTab.input.customMods = [[
	-- 		10% increased Attack Damage
	-- 		+10000 to Accuracy Rating
	-- 		nearby enemies have 100% less armour
	-- 		nearby enemies have 100% less evasion
	-- 	]]
	-- 	build.configTab:BuildModList()
	-- 	build.itemsTab:CreateDisplayItemFromRaw([[
	-- 		Apocalypse Edge
	-- 		Ironhead Spear
	-- 		Item Level: 7
	-- 		Quality: 0
	-- 		LevelReq: 5
	-- 		Implicits: 1
	-- 		Grants Skill: Spear Throw
	-- 		Adds 2 to 4 Physical Damage
	-- 	]])
	-- 	build.itemsTab:AddDisplayItem()

	-- 	local skills = {
	-- 		{ gemId = "Metadata/Items/Gems/SkillGemPlayerDefaultSpear", level = 4, dps = 32.8 },
	-- 		{ gemId = "Metadata/Items/Gems/SkillGemWhirlingSlash", level = 1, dps = 11.8 },
	-- 		{ gemId = "Metadata/Items/Gems/SkillGemPlayerDefaultSpearThrow", level = 4, dps = 28.8 },
	-- 		{ gemId = "Metadata/Items/Gems/SkillGemTwister", level = 2, dps = 17.5 },
	-- 	}
	-- 	for _, skill in ipairs(skills) do
	-- 		local group = {
	-- 			enabled = true,
	-- 			gemList = { {
	-- 				gemId = skill.gemId,
	-- 				level = skill.level,
	-- 				quality = 0,
	-- 				enabled = true,
	-- 				count = 1,
	-- 				enableGlobal1 = true,
	-- 				enableGlobal2 = true,
	-- 			} },
	-- 		}
	-- 		table.insert(build.skillsTab.socketGroupList, group)
	-- 		build.skillsTab:ProcessSocketGroup(group)
	-- 		skill.groupIndex = #build.skillsTab.socketGroupList
	-- 	end

	-- 	for _, skill in ipairs(skills) do
	-- 		local group = build.skillsTab.socketGroupList[skill.groupIndex]
	-- 		build.mainSocketGroup = skill.groupIndex
	-- 		build.calcsTab.input.skill_number = skill.groupIndex
	-- 		group.mainActiveSkill = 1
	-- 		group.mainActiveSkillCalcs = 1
	-- 		build.buildFlag = true
	-- 		build.modFlag = true
	-- 		runCallback("OnFrame")
	-- 		build.calcsTab:BuildOutput()
	-- 		runCallback("OnFrame")

	-- 		assert.are.equals(skill.dps, round(build.calcsTab.mainOutput.TotalDPS, 1))
	-- 	end
	-- end)

	it("correctly calculates Garukhan's Resolve bifurcated critical hit damage", function()
		local function setup(socketGroup)
			newBuild()
			build.itemsTab:CreateDisplayItemFromRaw([[
				New Item
				Razor Quarterstaff
				Quality: 0
				This Weapon's Critical Hit Chance is 0%
				-100% increased physical damage
				adds 1 to 1 physical damage to attacks
				nearby enemies have 100% less armour
				nearby enemies have 100% less evasion
			]])
			build.itemsTab:AddDisplayItem()
			runCallback("OnFrame")
			build.skillsTab:PasteSocketGroup(socketGroup)
			runCallback("OnFrame")

			build.configTab.input.customMods = [[
				+50% to critical hit chance
				your critical damage bonus is 1000000%
				+4000 to accuracy
			]]
			build.configTab:BuildModList()
			runCallback("OnFrame")
			build.calcsTab:BuildOutput()
			runCallback("OnFrame")

			return build.calcsTab.mainOutput.MainHand
		end

		local normalOutput = setup("skillId:MeleeQuarterstaffPlayer Quarterstaff Strike 1/0  1")
		assert.are.equals(50, normalOutput.CritChance)
		assert.are.equals(10001, normalOutput.CritMultiplier)
		assert.are.equals(5001, normalOutput.AverageHit)

		local garukhanOutput = setup("skillId:MeleeQuarterstaffPlayer Quarterstaff Strike 1/0  1\nGarukhan's Resolve 1/0  1")
		assert.are.equals(50, garukhanOutput.PreBifurcateCritChance)
		assert.are.equals(75, garukhanOutput.CritChance)
		assert.is_true(math.abs(1 / 3 - (garukhanOutput.CritBifurcates - 1)) < 0.000001)
		assert.is_true(math.abs(10001 - garukhanOutput.AverageHit) < 0.01)
	end)

	it("correctly adds damage with oracle forced outcome", function()
		-- Setup: Add weapon with no crit chance, and strip enemy defenses
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Heavy Bow
			-100% increased Critical Hit Chance
			nearby enemies have 100% less armour
			nearby enemies have 100% less evasion
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")

		-- 1: Get base damage with no crits
		local critChance = 0.0
		local critMult = 2
		assert.are.equals(critChance, build.calcsTab.mainOutput.CritChance)
		assert.are.equals(critMult, build.calcsTab.mainOutput.CritMultiplier)

		local averageHit = build.calcsTab.mainOutput.MainHand.AverageHit

		-- 2: Add crits and forced outcome, and validate damage
		build.configTab.input.customMods = [[
			+10% to critical hit chance
			inevitable critical hits
		]]
		build.configTab:BuildModList()
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")

		critChance = 0.1
		local critBonusMultiplier = inevitableCritBonusMultiplier(critChance, 1 - critChance)

		-- When adding them as MORE mods, they get auto rounded after *100, so we need to do the same
		critBonusMultiplier = math.floor(critBonusMultiplier * 100 + 0.5)/100

		local critBonus = critMult - 1
		critBonus = critBonus * critBonusMultiplier
		critMult = 1 + critBonus

		local forcedExpectedAvgHit = averageHit * critMult
		assert.are.equals(forcedExpectedAvgHit, build.calcsTab.mainOutput.MainHand.AverageHit)
	end)

	it("does not force critical hits when critical hit chance is zero", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Heavy Bow
			Quality: 0
			-100% increased critical hit chance
			-100% increased physical damage
			adds 1 to 1 physical damage to attacks
			nearby enemies have 100% less armour
			nearby enemies have 100% less evasion
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")

		build.configTab.input.customMods = "inevitable critical hits"
		build.configTab:BuildModList()
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")

		assert.are.equals(0, build.calcsTab.mainOutput.MainHand.CritChance)
		assert.are.equals(1, build.calcsTab.mainOutput.MainHand.AverageHit)
	end)

	it("correctly calculates forced outcome with bifurcated critical hits", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Heavy Bow
			Quality: 0
			-100% increased critical hit chance
			-100% increased physical damage
			adds 1 to 1 physical damage to attacks
			nearby enemies have 100% less armour
			nearby enemies have 100% less evasion
		]])
		build.itemsTab:AddDisplayItem()
		runCallback("OnFrame")

		build.configTab.input.customMods = [[
			+10% to critical hit chance
			inevitable critical hits
			bifurcates critical hits
		]]
		build.configTab:BuildModList()
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")

		local critChance = 0.1
		local failedStageChance = (1 - critChance) ^ 2
		local critBonusMultiplier = 2 * inevitableCritBonusMultiplier(critChance, failedStageChance)
		critBonusMultiplier = math.floor(critBonusMultiplier * 100 + 0.5) / 100

		assert.are.equals(100, build.calcsTab.mainOutput.MainHand.CritChance)
		local bifurcateChance = (critChance * 100) ^ 2 / ((1 - failedStageChance) * 100)
		assert.is_true(math.abs(bifurcateChance - build.calcsTab.mainOutput.MainHand.CritBifurcates) < 0.000001)
		assert.are.equals(1 + critBonusMultiplier, build.calcsTab.mainOutput.MainHand.AverageHit)
	end)

	-- Dual Wield tests
	local setupDualWieldTestConditions = function()
		local slowHighDmgMace = [[  
			Slow High Crit High Damage Mace
			Marauding Mace
			Quality: 0
			200% increased physical damage
			100% increased critical hit chance
			-25% increased attack speed
		]]

		local fastLowDmgMace = [[  
			Fast Low Crit Low Damage Mace
			Marauding Mace
			Quality: 0
			-50% increased physical damage
			-100% increased critical hit chance
			50% increased attack speed
		]]
		
		build.itemsTab:CreateDisplayItemFromRaw(slowHighDmgMace)
		build.itemsTab:AddDisplayItem()
		build.itemsTab.slots["Weapon 1"]:SetSelItemId(build.itemsTab.items[1].id)

		build.itemsTab:CreateDisplayItemFromRaw(fastLowDmgMace)
		build.itemsTab:AddDisplayItem()
		build.itemsTab.slots["Weapon 2"]:SetSelItemId(build.itemsTab.items[2].id)

		build.configTab.input.customMods = [[
			nearby enemies have 100% less armour
			your hits can't be evaded
		]]
		build.configTab:BuildModList()
	end

	local function harmonicMean(a, b)
		return 2 / (1/a + 1/b)
	end
	
	it("correctly calculates dual wield DPS for alternating hits", function()
		setupDualWieldTestConditions()
		build.skillsTab:PasteSocketGroup("skillId:MeleeMaceMacePlayer Mace Strike 20/0  1")
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")

		-- Attack Speed
		local mainHandSpeed = build.calcsTab.mainOutput.MainHand.Speed
		local offHandSpeed = build.calcsTab.mainOutput.OffHand.Speed
		local combinedSpeed = harmonicMean(mainHandSpeed, offHandSpeed)
		assert.are.equals(round(combinedSpeed, 4), round(build.calcsTab.mainOutput.Speed, 4))

		-- Average Hit
		local mainHandAvgDmg = build.calcsTab.mainOutput.MainHand.AverageDamage
		local offHandAvgDmg = build.calcsTab.mainOutput.OffHand.AverageDamage
		local combinedAvgDmg = build.calcsTab.mainOutput.AverageDamage
		assert.are.equals(round((mainHandAvgDmg + offHandAvgDmg) / 2, 4), round(combinedAvgDmg, 4))

		-- Mace Strike alternates hands; combinedSpeed is the total hit rate.
		local combinedDPS = build.calcsTab.mainOutput.TotalDPS
		assert.are.equals(round(combinedAvgDmg * combinedSpeed, 4), round(combinedDPS, 4))
	end)

	it("correctly calculates dual wield crit chance for double hits", function()
		setupDualWieldTestConditions()
		build.skillsTab:PasteSocketGroup("skillId:MeleeMaceMacePlayer Mace Strike 20/0  1")
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")

		-- Double hits roll crit individually per weapon, so should be average
		local mainHandCritChance = build.calcsTab.mainOutput.MainHand.CritChance
		local offHandCritChance = build.calcsTab.mainOutput.OffHand.CritChance
		local combinedCritChance = (mainHandCritChance + offHandCritChance) / 2
		assert.are.equals(combinedCritChance, build.calcsTab.mainOutput.CritChance)
	end)

	it("correctly calculates dual wield DPS for alternating hits", function()
		setupDualWieldTestConditions()
		build.skillsTab:PasteSocketGroup("Armour Breaker 20/0  1")
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")

		-- Attack Speed
		local mainHandSpeed = build.calcsTab.mainOutput.MainHand.Speed
		local offHandSpeed = build.calcsTab.mainOutput.OffHand.Speed
		local combinedSpeed = harmonicMean(mainHandSpeed, offHandSpeed)
		assert.are.equals(round(combinedSpeed, 4), round(build.calcsTab.mainOutput.Speed, 4))

		-- Average Hit
		local mainHandAvgDmg = build.calcsTab.mainOutput.MainHand.AverageDamage
		local offHandAvgDmg = build.calcsTab.mainOutput.OffHand.AverageDamage
		local combinedAvgDmg = build.calcsTab.mainOutput.AverageDamage
		assert.are.equals(round((mainHandAvgDmg + offHandAvgDmg) / 2, 4), round(combinedAvgDmg, 4))

		-- DPS (hits once per attack)
		local combinedDPS = build.calcsTab.mainOutput.TotalDPS
		assert.are.equals(round(combinedAvgDmg * combinedSpeed, 4), round(combinedDPS, 4))
	end)

	it("correctly calculates dual wield crit chance for alternating hits", function()
		setupDualWieldTestConditions()
		build.skillsTab:PasteSocketGroup("Armour Breaker 20/0  1")
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")

		-- Alternating hits roll crit individually per weapon, so should be average
		local mainHandCritChance = build.calcsTab.mainOutput.MainHand.CritChance
		local offHandCritChance = build.calcsTab.mainOutput.OffHand.CritChance
		local combinedCritChance = (mainHandCritChance + offHandCritChance) / 2
		assert.are.equals(combinedCritChance, build.calcsTab.mainOutput.CritChance)
	end)

	it("scales Drillneck per-pierce damage and crit chance with times pierced", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Shortbow
		]])
		build.itemsTab:AddDisplayItem()
		build.itemsTab:CreateDisplayItemFromRaw([[
			Rarity: Unique
			Drillneck
			Penetrating Quiver
			Implicits: 0
			100% chance to Pierce an Enemy
			Projectiles Pierce an additional Target
			Projectiles deal 50% increased Damage with Hits for each time they have Pierced
			Projectiles have 50% increased Critical Hit chance for each time they have Pierced
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Lightning Arrow 1/0  1")
		build.mainSocketGroup = 1

		local function incAtPierceCount(count)
			build.configTab.input.skillPierceCount = count
			build.configTab:BuildModList()
			runCallback("OnFrame")
			local mainSkill = build.calcsTab.mainEnv.player.mainSkill
			assert.are.equals(count, build.calcsTab.mainOutput.PiercedCount)
			return mainSkill.skillModList:Sum("INC", mainSkill.skillCfg, "Damage"), mainSkill.skillModList:Sum("INC", mainSkill.skillCfg, "CritChance")
		end

		local baseDamage, baseCrit = incAtPierceCount(0)
		local damage1, crit1 = incAtPierceCount(1)
		local damage2, crit2 = incAtPierceCount(2)

		-- Each pierce adds the full 50% to both stats
		assert.are.equals(baseDamage + 50, damage1)
		assert.are.equals(baseDamage + 100, damage2)
		assert.are.equals(baseCrit + 50, crit1)
		assert.are.equals(baseCrit + 100, crit2)
	end)

	--[[
		NOTE: the following section contains tests for "combined hits", which PoE2 doesn't have as of 2026-06-02,
		which means the tests were written for a temporary test skill that will not be committed.
		The test can be updated by simply replacing `"skillId:MeleeMaceMacePlayerCombinedTEST Mace Strike TEST 20/0  1"`
		with actual skill data once available
	]]
	--[[ it("correctly calculates dual wield DPS for combined hits", function()
		setupDualWieldTestConditions()
		build.skillsTab:PasteSocketGroup("skillId:MeleeMaceMacePlayerCombinedTEST Mace Strike TEST 20/0  1")
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")

		-- Attack Speed
		local mainHandSpeed = build.calcsTab.mainOutput.MainHand.Speed
		local offHandSpeed = build.calcsTab.mainOutput.OffHand.Speed
		local combinedSpeed = harmonicMean(mainHandSpeed, offHandSpeed)
		assert.are.equals(round(combinedSpeed, 4), round(build.calcsTab.mainOutput.Speed, 4))

		-- Average Hit
		local mainHandAvgDmg = build.calcsTab.mainOutput.MainHand.AverageDamage
		local offHandAvgDmg = build.calcsTab.mainOutput.OffHand.AverageDamage
		local combinedAvgDmg = build.calcsTab.mainOutput.AverageDamage
		assert.are.equals(round((mainHandAvgDmg + offHandAvgDmg), 4), round(combinedAvgDmg, 4))

		-- DPS (hits twice per attack)
		local combinedDPS = build.calcsTab.mainOutput.TotalDPS
		assert.are.equals(round(combinedAvgDmg * combinedSpeed, 4), round(combinedDPS,4))
	end)

	it("correctly calculates dual wield crit chance for combined hits", function()
		setupDualWieldTestConditions()
		build.skillsTab:PasteSocketGroup("skillId:MeleeMaceMacePlayerCombinedTEST Mace Strike TEST 20/0  1")
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		runCallback("OnFrame")

		-- combined hits count whole attack as crit, as long as one hand rolls crit)
		local mainHandCritChance = build.calcsTab.mainOutput.MainHand.CritChance
		local offHandCritChance = build.calcsTab.mainOutput.OffHand.CritChance
		local combinedCritChance = mainHandCritChance + offHandCritChance - (mainHandCritChance * offHandCritChance / 100)
		assert.are.equals(combinedCritChance, build.calcsTab.mainOutput.CritChance)
	end) ]]

	it("scales Charged Slash and its readied projectiles with different damage modifiers", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Shortsword
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Charged Slash 20/0  1")
		build.mainSocketGroup = 1

		local function averageHit(index, mods)
			build.skillsTab.socketGroupList[1].gemList[1].statSet = { ChargedSlashPlayer = index }
			build.configTab.input.customMods = mods
			build.configTab:BuildModList()
			build.buildFlag = true
			runCallback("OnFrame")
			return build.calcsTab.mainOutput.MainHand.AverageHit
		end

		for index = 1, 3 do
			local base = averageHit(index, "")
			assert.is_true(base > 0)
			assert.are.equal(index ~= 3, averageHit(index, "100% increased Melee Damage") > base)
			assert.are.equal(index ~= 3, averageHit(index, "100% increased Area Damage") > base)
			assert.are.equal(index == 3, averageHit(index, "100% increased Projectile Damage") > base)
		end
	end)

	it("keeps Spear of Solaris hits separate from its ignited ground", function()
		build.itemsTab:CreateDisplayItemFromRaw([[
			New Item
			Hardwood Spear
		]])
		build.itemsTab:AddDisplayItem()
		build.skillsTab:PasteSocketGroup("Spear of Solaris 20/0  1")
		build.mainSocketGroup = 1

		for index = 1, 3 do
			build.skillsTab.socketGroupList[1].gemList[1].statSet = { SpearOfSolarisPlayer = index }
			build.buildFlag = true
			runCallback("OnFrame")
			local output = build.calcsTab.mainOutput
			assert.are.equal(index ~= 3, output.TotalDPS > 0)
			if index == 3 then
				assert.is_true(output.IgniteDPS > 0)
			end
		end
	end)

	it("builds the accuracy breakdown for long enemy distances", function()
		build.configTab.input.enemyDistance = 1005
		build.configTab:BuildModList()
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()

		local breakdown = build.calcsTab.calcsEnv.player.breakdown
		local accuracyBreakdown = breakdown.AccuracyHitChance or breakdown.MainHand.AccuracyHitChance
		assert.truthy(accuracyBreakdown)
		assert.truthy(accuracyBreakdown[#accuracyBreakdown]:find("100.5m: ", 1, true))
	end)
end)
