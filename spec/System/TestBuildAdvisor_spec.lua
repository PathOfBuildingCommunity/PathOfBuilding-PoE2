describe("Build advisor", function()
	local advisor = LoadModule("Modules/BuildAdvisor")
	local profiles = LoadModule("Data/BuildAdvisor")

	it("ranks matching characters by coverage and movement or standard boss damage", function()
		local maps = advisor.find("Ranger", "Deadeye")
		assert.are.equal("Lightning Arrow", maps[1].label)
		local bosses = advisor.find("Ranger", "Deadeye", nil, true)
		assert.are.equal("Ice Shot · penetración", bosses[1].label)
		assert.are.equal(0, #advisor.find("Ranger", "Deadeye", "Spark"))
		assert.are.equal(0, #advisor.find("Warrior", "Deadeye"))
	end)

	it("retains ascendancy choices when returning to a class and opens the selected variant", function()
		main:SetMode("LIST")
		runCallback("OnFrame")
		main.modes.LIST.controls.advisor:Click()
		local popup = main.popups[1]
		popup:Draw(main.viewPort)
		local controls = popup.controls
		local function choose(key, value, field)
			local control = controls[key]
			control:SelByValue(value, field)
			control.selFunc()
		end
		choose("class", "Warrior", "label")
		choose("asc", "Titan")
		choose("gem", "Spark")
		assert.is_false(controls.open:IsEnabled())
		popup:Draw(main.viewPort)
		choose("class", "Ranger", "label")
		choose("asc", "Deadeye")
		choose("gem", "Ice Shot")
		controls.priority:SetSel(2)
		assert.are.equal("Ice Shot · penetración", controls.result.list[1].label)
		controls.open:Click()
		runCallback("OnFrame")
		assert.are.equal("Deadeye", build.spec.curAscendClassName)
		local saved = assert(build:SaveDB("advisor"))
		loadBuildFromXML(saved, "advisor")
		assert.are.equal(180985, math.floor(build.calcsTab.mainOutput.CombinedDPS + 0.5))
	end)

	for _, profile in ipairs(profiles) do
		for _, variant in ipairs(profile.variants) do
			it("loads " .. profile.asc .. " with " .. (variant.title or variant.skill) .. " and its measured boss configuration", function()
				local match = { profile = profile, variant = variant }
				loadBuildFromXML(assert(advisor.buildXML(match)), variant.skill)
				assert.are.equal(profile.class, build.spec.curClassName)
				assert.are.equal(profile.asc, build.spec.curAscendClassName)
				local skill = build.calcsTab.mainEnv.player.mainSkill
				assert.are.equal(variant.skill, skill.activeEffect.grantedEffect.name)
				assert.is_true(#build.skillsTab.socketGroupList[build.mainSocketGroup].gemList >= 2)
				if variant.swap then
					local group = build.skillsTab.socketGroupList[build.mainSocketGroup]
					assert.are.equal("Cold Penetration", group.gemList[3].nameSpec)
				end
				local out = build.calcsTab.mainOutput
				assert.are.equal(variant.dps, math.floor(out.CombinedDPS + 0.5))
				assert.is_true(math.abs(profile.movement - (out.EffectiveMovementSpeedMod - 1) * 100) < 0.1)
				assert.is_true(out.SpiritUnreserved >= 0)
				assert.is_truthy(build.notesTab.controls.edit.buf:find(profile.source, 1, true))
				for _, warning in ipairs(build.controls.warnings.lines) do
					assert.is_falsy(warning:find("too many"), warning)
				end
				local requiredBuildLevel = build.characterLevel
				build.characterLevelAutoMode = true
				build:EstimatePlayerProgress()
				assert.is_true(build.characterLevel <= requiredBuildLevel)
			end)
		end
	end
end)
