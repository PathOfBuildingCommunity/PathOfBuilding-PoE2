describe("TestDecay", function()
	before_each(function()
		newBuild()
	end)

	local function selectStatSet(groupIndex, skillId, statSetIndex)
		build.skillsTab.socketGroupList[groupIndex].gemList[1].statSet = { [skillId] = statSetIndex }
		build.skillsTab.socketGroupList[groupIndex].gemList[1].statSetCalcs = { [skillId] = statSetIndex }
	end

	local function setMainGroup(groupIndex)
		build.mainSocketGroup = groupIndex
		build.buildFlag = true
		runCallback("OnFrame")
	end

	local function setConfig(var, value)
		build.configTab.input[var] = value
		build.configTab:BuildModList()
		build.buildFlag = true
		runCallback("OnFrame")
	end

	local function mainSkillData()
		return build.calcsTab.mainEnv.player.mainSkill.skillData
	end

	-- Essence Drain inflicts Decay from its Damage over Time stat set
	local function essenceDrainDecay()
		build.skillsTab:PasteSocketGroup("Essence Drain 20/0  1")
		local groupIndex = #build.skillsTab.socketGroupList
		selectStatSet(groupIndex, "EssenceDrainPlayer", 2)
		setMainGroup(groupIndex)
		return mainSkillData().decayPerSecond
	end

	it("parses increased Decay inflicted", function()
		for line, value in pairs({
			["17% increased Decay inflicted"] = 17,
			["41% increased Decay inflicted"] = 41,
			["31% increased amount of Decay Inflicted"] = 31,
		}) do
			local mods, extra = modLib.parseMod(line)
			assert.is_nil(extra)
			assert.are.equals(1, #mods)
			assert.are.equals("DecayInflicted", mods[1].name)
			assert.are.equals("INC", mods[1].type)
			assert.are.equals(value, mods[1].value)
		end
	end)

	it("inflicts the Decay per second of the skill", function()
		local decay = essenceDrainDecay()
		assert.True(decay > 0)
		local output = build.calcsTab.mainOutput
		assert.are.near(decay, output.DecayInflictedTotal, 1e-6)
		assert.are.near(decay, output.DecayInflicted, 1e-6)
		assert.are.equals(0, output.DecayRemovedTotal)
		assert.are.equals(100, output.DecayUptimeRatio)
	end)

	it("scales Decay with Decay inflicted modifiers, but not with damage modifiers", function()
		local decay = essenceDrainDecay()

		setConfig("customMods", "100% increased Damage\n50% more Damage")
		assert.are.near(decay, build.calcsTab.mainOutput.DecayInflictedTotal, 1e-6)

		setConfig("customMods", "100% increased Decay inflicted\n50% more Decay inflicted")
		assert.are.near(decay * 2 * 1.5, build.calcsTab.mainOutput.DecayInflictedTotal, 1e-6)
	end)

	it("applies the Decay support", function()
		local decay = essenceDrainDecay()
		local dot = build.calcsTab.mainOutput.ChaosDot

		build.skillsTab:PasteSocketGroup("Essence Drain 20/0  1\nDecay 1/0  1")
		selectStatSet(2, "EssenceDrainPlayer", 2)
		build.skillsTab.socketGroupList[1].enabled = false
		setMainGroup(2)
		local output = build.calcsTab.mainOutput
		assert.are.near(decay * 2, output.DecayInflictedTotal, 1e-6)
		assert.are.near(dot * 0.75, output.ChaosDot, 1e-6)
	end)

	it("counts Decay from a skill whose Decay stat set is not selected", function()
		local decay = essenceDrainDecay()

		selectStatSet(1, "EssenceDrainPlayer", 1)
		setMainGroup(1)
		assert.are.equals("Projectile", build.calcsTab.mainEnv.player.mainSkill.activeEffect.statSet.statSet.label)
		assert.are.near(decay, build.calcsTab.mainOutput.DecayInflictedTotal, 1e-6)
	end)

	it("stacks Decay from different skills, but not from the same skill", function()
		local essenceDrain = essenceDrainDecay()

		build.skillsTab:PasteSocketGroup("Contagion 20/0  1")
		setMainGroup(2)
		local contagion = mainSkillData().decayPerSecond
		assert.True(contagion > 0)
		assert.are.near(essenceDrain + contagion, build.calcsTab.mainOutput.DecayInflictedTotal, 1e-6)

		build.skillsTab:PasteSocketGroup("Essence Drain 20/0  1")
		setMainGroup(2)
		assert.are.near(essenceDrain + contagion, build.calcsTab.mainOutput.DecayInflictedTotal, 1e-6)
	end)

	it("inflicts Decay with the Profane Decay triggered by Decaying Hex", function()
		build.skillsTab:PasteSocketGroup("Despair 20/0  1\nDecaying Hex 1/0  1")
		setMainGroup(1)
		local output = build.calcsTab.mainOutput
		assert.True(output.DecayInflictedTotal > 0)
		assert.are.equals(0, output.DecayRemovedTotal)
	end)

	describe("with a skill that removes Decay", function()
		local function soulrend()
			build.skillsTab:PasteSocketGroup("skillId:SoulrendPlayer Soulrend 20/0  1")
			local groupIndex = #build.skillsTab.socketGroupList
			selectStatSet(groupIndex, "SoulrendPlayer", 2)
			setMainGroup(groupIndex)
			return groupIndex
		end

		it("adds no extra damage when the enemy has no Decay to remove", function()
			soulrend()
			local output = build.calcsTab.mainOutput
			assert.True(build.calcsTab.mainEnv.player.mainSkill.activeEffect.statSet.skillFlags.removesDecay)
			assert.True(mainSkillData().decayRemovedPerSecond > 0)
			assert.are.near(mainSkillData().decayRemovedPerSecond, output.DecayRemovedTotal, 1e-6)
			assert.are.equals(0, output.DecayInflictedTotal)
			assert.are.equals(0, output.DecayUptimeRatio)
			assert.are.equals(0, output.DecayBonusUptime)
		end)

		it("adds the full extra damage when the enemy always has Decay", function()
			soulrend()
			local skillData = mainSkillData()
			local dpsWithoutDecay = build.calcsTab.mainOutput.ChaosDot

			setConfig("conditionEnemyAlwaysDecayed", true)
			assert.are.equals(100, build.calcsTab.mainOutput.DecayUptimeRatio)
			assert.are.near(dpsWithoutDecay * (skillData.ChaosDot + skillData.ChaosDotIfDecay) / skillData.ChaosDot, build.calcsTab.mainOutput.ChaosDot, 1e-6)
		end)

		it("adds extra damage for the share of the time the inflicted Decay lasts", function()
			local groupIndex = soulrend()
			local skillData = mainSkillData()
			local dpsWithoutDecay = build.calcsTab.mainOutput.ChaosDot

			build.skillsTab:PasteSocketGroup("Essence Drain 20/0  1")
			setMainGroup(groupIndex)
			local output = build.calcsTab.mainOutput
			local uptime = output.DecayInflictedTotal / skillData.decayRemovedPerSecond
			assert.True(uptime > 0 and uptime < 1)
			assert.are.near(uptime * 100, output.DecayUptimeRatio, 1e-6)
			assert.are.near(dpsWithoutDecay * (skillData.ChaosDot + skillData.ChaosDotIfDecay * uptime) / skillData.ChaosDot, output.ChaosDot, 1e-6)
		end)

		it("caps the Decay uptime at 100%", function()
			soulrend()
			local removed = mainSkillData().decayRemovedPerSecond
			setConfig("decayInflictedPerSecond", removed / 2)
			assert.are.near(50, build.calcsTab.mainOutput.DecayUptimeRatio, 1e-6)

			setConfig("decayInflictedPerSecond", removed * 2)
			assert.are.equals(100, build.calcsTab.mainOutput.DecayUptimeRatio)
		end)

		it("works the same for Soul Extraction", function()
			build.skillsTab:PasteSocketGroup("Soul Extraction 20/0  1")
			setMainGroup(1)
			local skillData = mainSkillData()
			assert.True(skillData.decayRemovedPerSecond > 0 and skillData.ChaosDotIfDecay > 0)

			build.skillsTab:PasteSocketGroup("Essence Drain 20/0  1")
			setMainGroup(1)
			local output = build.calcsTab.mainOutput
			assert.are.near(output.DecayInflictedTotal / skillData.decayRemovedPerSecond * 100, output.DecayUptimeRatio, 1e-6)
			assert.True(output.DecayBonusUptime > 0)
		end)

		it("ignores Decay from inactive weapon-set and disabled skills", function()
			-- Weapon Set 1: Soul Extraction (removes Decay)
			build.skillsTab:PasteSocketGroup("Soul Extraction 20/0  1")
			local extractGroup = build.skillsTab.socketGroupList[1]
			extractGroup.set1 = true
			extractGroup.set2 = false

			-- Weapon Set 2 only: Essence Drain (inflicts Decay) must not leak onto Weapon Set 1
			build.skillsTab:PasteSocketGroup("Essence Drain 20/0  1")
			local drainGroup = build.skillsTab.socketGroupList[2]
			drainGroup.set1 = false
			drainGroup.set2 = true

			build.itemsTab.activeItemSet.weaponSet = 1
			setMainGroup(1)
			assert.are.equals(0, build.calcsTab.mainOutput.DecayInflictedTotal)
			assert.are.equals(0, build.calcsTab.mainOutput.DecayUptimeRatio)
			assert.are.equals(0, build.calcsTab.mainOutput.DecayBonusUptime)

			-- Positive control: enabling Essence Drain on Weapon Set 1 restores Decay infliction
			drainGroup.set1 = true
			setMainGroup(1)
			assert.True(build.calcsTab.mainOutput.DecayInflictedTotal > 0)
			assert.True(build.calcsTab.mainOutput.DecayUptimeRatio > 0)

			-- Disabled Decay skill (supported by two triggers -> skillFlags.disable) must not inflict Decay
			drainGroup.enabled = false
			build.skillsTab:PasteSocketGroup("Essence Drain 20/0  1\nCast on Critical 20/0  1\nCast on Elemental Ailment 20/0  1")
			setMainGroup(1)
			local disabledDrain
			for _, skill in ipairs(build.calcsTab.mainEnv.player.activeSkillList) do
				if skill.activeEffect.grantedEffect.id == "EssenceDrainPlayer" then
					disabledDrain = skill
					break
				end
			end
			assert.is_not_nil(disabledDrain)
			assert.is_true(disabledDrain.activeEffect.statSet.skillFlags.disable)
			assert.are.equals(0, build.calcsTab.mainOutput.DecayInflictedTotal)
		end)
	end)
end)
