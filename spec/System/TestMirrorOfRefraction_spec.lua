describe("TestMirrorOfRefraction", function()
	before_each(function()
		newBuild()
	end)

	local function setCopiesHit(value)
		build.configTab.input.mirrorOfRefractionCopiesHit = value
		build.configTab:BuildModList()
		runCallback("OnFrame")
	end

	local function setupSkills(mainSkill, withMirror)
		build.skillsTab:PasteSocketGroup(mainSkill .. " 20/0  1")
		if withMirror then
			build.skillsTab:PasteSocketGroup("Mirror of Refraction 20/0  1")
		end
		build.mainSocketGroup = 1
		runCallback("OnFrame")
	end

	it("adds copied projectile hits to spell projectile skills", function()
		setupSkills("Frostbolt", true)
		setCopiesHit(1)
		local output = build.calcsTab.mainOutput

		assert.are.equals(7, output.MirrorOfRefractionCopies)
		assert.is_true(math.abs(output.MirrorOfRefractionCooldown - 2) < 0.05)
		assert.are.equals(1 / output.MirrorOfRefractionCooldown, output.MirrorOfRefractionHitRate)
		assert.is_true(output.AverageDamage > 0)
		assert.are.equals(output.AverageDamage * output.MirrorOfRefractionHitRate, output.MirrorOfRefractionDPS)
		assert.is_true(math.abs(output.CombinedDPS - (output.TotalDPS + output.MirrorOfRefractionDPS)) < 0.01)
	end)

	it("scales with copies hitting and caps at the number of copies", function()
		setupSkills("Frostbolt", true)
		setCopiesHit(3)
		local output = build.calcsTab.mainOutput
		assert.are.equals(3 / output.MirrorOfRefractionCooldown, output.MirrorOfRefractionHitRate)

		setCopiesHit(20)
		output = build.calcsTab.mainOutput
		assert.are.equals(output.MirrorOfRefractionCopies / output.MirrorOfRefractionCooldown, output.MirrorOfRefractionHitRate)
	end)

	it("adds nothing when no copies hit", function()
		setupSkills("Frostbolt", true)
		setCopiesHit(0)
		assert.is_nil(build.calcsTab.mainOutput.MirrorOfRefractionDPS)
	end)

	it("adds nothing without Mirror of Refraction", function()
		setupSkills("Frostbolt", false)
		setCopiesHit(1)
		assert.is_nil(build.calcsTab.mainOutput.MirrorOfRefractionDPS)
	end)

	it("does not affect spells that are not projectiles", function()
		setupSkills("Ice Nova", true)
		setCopiesHit(1)
		assert.is_true(build.calcsTab.mainOutput.TotalDPS > 0)
		assert.is_nil(build.calcsTab.mainOutput.MirrorOfRefractionDPS)
	end)
end)
