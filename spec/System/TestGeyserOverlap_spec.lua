describe("TestGeyserOverlap", function()
	local function assertNear(expected, actual)
		assert.is_true(math.abs(expected - actual) <= math.max(math.abs(expected) * 1e-6, 1e-4),
			("expected %s, got %s"):format(tostring(expected), tostring(actual)))
	end

	local function geyserGroup()
		for _, group in ipairs(build.skillsTab.socketGroupList) do
			for _, gemInstance in ipairs(group.gemList) do
				if gemInstance.gemData and gemInstance.gemData.name == "Geyser" then
					return group
				end
			end
		end
	end

	local function selectGeyser()
		local group = geyserGroup()
		local groupIndex
		for index, candidate in ipairs(build.skillsTab.socketGroupList) do
			if candidate == group then
				groupIndex = index
				break
			end
		end
		for index, activeSkill in ipairs(group.displaySkillList or { }) do
			if activeSkill.activeEffect.grantedEffect.name == "Geyser" then
				build.mainSocketGroup = groupIndex
				build.calcsTab.input.skill_number = groupIndex
				group.mainActiveSkill = index
				group.mainActiveSkillCalcs = index
				break
			end
		end
		build.buildFlag = true
		build.modFlag = true
		runCallback("OnFrame")
		build.calcsTab:BuildOutput()
		return group
	end

	local function setOverlap(fixed, hits)
		build.configTab.input.geyserFixedOverlap = fixed
		build.configTab.input.geyserSimultaneousHits = hits
		build.configTab:BuildModList()
		return selectGeyser()
	end

	before_each(function()
		newBuild()
		build.skillsTab:PasteSocketGroup("skillId:GeyserPlayer Geyser 20/0  1")
		runCallback("OnFrame")
		selectGeyser()
	end)

	it("hits one target at the skill pulse rate", function()
		local output = build.calcsTab.mainOutput
		assert.are.equal(1, output.GeyserSimultaneousHits)
		assert.are.equal(15, output.GeyserSimultaneousHitLimit)
		assertNear(1 / 0.15, output.HitSpeed)
		assert.is_true(output.TotalDPS > 0)
		assert.is_true(output.AverageHit > 0)
	end)

	it("two geysers double hit DPS and leave average hit unchanged", function()
		local one = build.calcsTab.mainOutput
		local oneHit = one.AverageHit
		local oneDps = one.TotalDPS
		setOverlap(true, 2)
		local two = build.calcsTab.mainOutput
		assert.are.equal(2, two.GeyserSimultaneousHits)
		assertNear(oneHit, two.AverageHit)
		assertNear(oneDps * 2, two.TotalDPS)
		assertNear(one.HitSpeed, two.HitSpeed)
	end)

	it("caps the fixed count at the skill limit", function()
		local oneDps = build.calcsTab.mainOutput.TotalDPS
		setOverlap(true, 100)
		local capped = build.calcsTab.mainOutput
		assert.are.equal(15, capped.GeyserSimultaneousHits)
		assert.are.equal(15, capped.GeyserSimultaneousHitLimit)
		assertNear(oneDps * 15, capped.TotalDPS)
	end)

	it("ignores a stored count while the override is off", function()
		local oneDps = build.calcsTab.mainOutput.TotalDPS
		setOverlap(false, 8)
		local estimated = build.calcsTab.mainOutput
		assert.are.equal(1, estimated.GeyserSimultaneousHits)
		assertNear(oneDps, estimated.TotalDPS)
	end)

	it("does not change DPS from enemy radius", function()
		local oneDps = build.calcsTab.mainOutput.TotalDPS
		build.configTab.input.enemyRadius = 11
		build.configTab:BuildModList()
		selectGeyser()
		assertNear(oneDps, build.calcsTab.mainOutput.TotalDPS)
		assert.are.equal(1, build.calcsTab.mainOutput.GeyserSimultaneousHits)
	end)

	it("does not stack the fixed count with Full DPS count", function()
		local oneDps = build.calcsTab.mainOutput.TotalDPS
		local group = geyserGroup()
		group.includeInFullDPS = true
		group.groupCount = 2
		setOverlap(true, 2)
		local output = build.calcsTab.mainOutput
		assert.are.equal(2, output.GeyserSimultaneousHits)
		assertNear(oneDps, output.TotalDPS)
		assertNear(oneDps * 2, output.FullDPS)
	end)
end)
