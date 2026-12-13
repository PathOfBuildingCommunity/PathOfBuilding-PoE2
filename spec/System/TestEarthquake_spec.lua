describe("TestEarthquake", function()
	before_each(function()
		newBuild()
	end)

	teardown(function()
		-- newBuild() takes care of resetting everything in setup()
	end)

	-- statSetIndex 1 = Impact, 2 = Aftershock
	local function setupEarthquake(statSetIndex, customMods, weapons, gemLine)
		for _, weapon in ipairs(weapons or { "Wooden Club" }) do
			build.itemsTab:CreateDisplayItemFromRaw("New Item\n" .. weapon)
			build.itemsTab:AddDisplayItem()
		end
		build.skillsTab:PasteSocketGroup(gemLine or "Earthquake 20/0  1")
		local gemInstance = build.skillsTab.socketGroupList[1].gemList[1]
		gemInstance.statSet = { EarthquakePlayer = statSetIndex }
		gemInstance.statSetCalcs = { EarthquakePlayer = statSetIndex }
		build.mainSocketGroup = 1
		build.configTab.input.customMods = customMods or ""
		build.configTab:BuildModList()
		runCallback("OnFrame")
		return build.calcsTab.mainOutput
	end

	local function assertClose(expected, actual)
		assert.is_true(math.abs(expected - actual) < 0.001, string.format("expected %s, got %s", tostring(expected), tostring(actual)))
	end

	local fast = "500% increased Attack Speed"

	it("caps the Aftershock hit rate at the Jagged Ground limit per detonation time", function()
		-- A level 20 gem allows 4 patches with a 4s detonation time: at most one Aftershock per second
		local out = setupEarthquake(2, fast)
		assert.are.equals(4, out.ActiveEarthquakeLimit)
		assertClose(4, out.DetonationTime)
		assert.is_true(out.Speed > 1, "test assumes more than one attack per second")
		assertClose(1, out.HitSpeed)
		assertClose(out.AverageDamage * 1 * out.DpsMultiplier, out.TotalDPS)
		assert.is_falsy(build.calcsTab.mainEnv.player.mainSkill.skillData.showAverage)
	end)

	it("raises the cap with a higher limit", function()
		-- 4 from the gem + 4 to Limit = 8 patches over 4s: one Aftershock every 0.5s
		local out = setupEarthquake(2, fast .. "\nSkills have +4 to Limit")
		assert.are.equals(8, out.ActiveEarthquakeLimit)
		assert.is_true(out.Speed > 2, "test assumes more than two attacks per second")
		assertClose(2, out.HitSpeed)
	end)

	it("adds 1 to the limit per 10% gem quality", function()
		local out = setupEarthquake(2, fast, nil, "Earthquake 20/20  1")
		assert.are.equals(6, out.ActiveEarthquakeLimit)
		assertClose(1.5, out.HitSpeed)
	end)

	it("raises the cap with reduced detonation time", function()
		local out = setupEarthquake(2, fast .. "\n50% reduced Detonation Time")
		assertClose(2, out.DetonationTime)
		assertClose(2, out.HitSpeed)
	end)

	it("raises the cap with Short Fuse I", function()
		-- 40% less detonation time: 4 patches over 2.4s
		local base = setupEarthquake(2, fast)

		newBuild()
		local out = setupEarthquake(2, fast, nil, "Earthquake 20/0  1\nShort Fuse I 1/0  1")
		assertClose(2.4, out.DetonationTime)
		assertClose(4 / 2.4, out.HitSpeed)
		assertClose(base.AverageDamage, out.AverageDamage)
		assertClose(base.TotalDPS * 4 / 2.4, out.TotalDPS)
	end)

	it("raises the cap with Short Fuse II at the cost of damage", function()
		-- 80% less detonation time: 4 patches over 0.8s, with 30% less damage
		local base = setupEarthquake(2, fast)

		newBuild()
		local out = setupEarthquake(2, fast, nil, "Earthquake 20/0  1\nShort Fuse II 1/0  1")
		assertClose(0.8, out.DetonationTime)
		assert.is_true(out.Speed > 5, "test assumes more than five attacks per second")
		assertClose(5, out.HitSpeed)
		-- Damage rolls are rounded, so the 30% less damage is only approximately x0.7
		local damageRatio = out.AverageDamage / base.AverageDamage
		assert.is_true(math.abs(damageRatio - 0.7) < 0.01, string.format("expected about 0.7 times the damage, got %s", tostring(damageRatio)))
		assertClose(out.AverageDamage * 5 * out.DpsMultiplier, out.TotalDPS)
	end)

	it("explains the cap in the Calcs tab", function()
		setupEarthquake(2, fast .. "\nSkills have +1 to Limit")
		build.calcsTab:BuildOutput()
		local breakdown = build.calcsTab.calcsEnv.player.breakdown
		assert.is_not_nil(breakdown.HitTime)
		assert.is_not_nil(breakdown.ActiveEarthquakeLimit)
	end)

	it("does not tie the Aftershock hit rate to skill effect duration", function()
		local base = setupEarthquake(2, fast)

		newBuild()
		local out = setupEarthquake(2, fast .. "\n50% reduced Skill Effect Duration")
		assertClose(base.HitSpeed, out.HitSpeed)
		assertClose(base.TotalDPS, out.TotalDPS)
	end)

	it("uses the attack rate for Aftershock when attacking slower than the cap", function()
		local out = setupEarthquake(2, "50% reduced Attack Speed")
		assert.is_true(out.Speed < 1, "test assumes less than one attack per second")
		assertClose(out.Speed, out.HitSpeed)
		assertClose(out.AverageDamage * out.Speed * out.DpsMultiplier, out.TotalDPS)
	end)

	it("caps the Aftershock hit rate using the combined attack time when dual wielding", function()
		local weapons = { "Marauding Mace\n20% increased Attack Speed", "Marauding Mace" }
		local out = setupEarthquake(2, fast, weapons)
		assert.is_true(out.MainHand.Speed ~= out.OffHand.Speed, "test assumes the two weapons attack at different speeds")
		assert.is_true(out.Speed > 1, "test assumes more than one combined attack per second")
		assertClose(1, out.HitSpeed)

		newBuild()
		out = setupEarthquake(2, "50% reduced Attack Speed", weapons)
		assert.is_true(out.Speed < 1, "test assumes less than one combined attack per second")
		assert.is_true(out.Speed ~= out.MainHand.Speed, "test assumes the combined attack rate differs from the main hand rate")
		assertClose(out.Speed, out.HitSpeed)
		assertClose(out.AverageDamage * out.Speed * out.DpsMultiplier, out.TotalDPS)
	end)

	it("applies additional aftershock chance to the Aftershock but not to the Impact", function()
		local aftershockMod = "25% Surpassing chance for Slam Skills you use yourself to cause an Aftershock"
		local base = setupEarthquake(1)
		newBuild()
		local out = setupEarthquake(1, aftershockMod)
		assert.is_falsy(out.AftershockChance and out.AftershockChance > 0)
		assertClose(base.TotalDPS, out.TotalDPS)

		newBuild()
		base = setupEarthquake(2)
		newBuild()
		out = setupEarthquake(2, aftershockMod)
		assert.are.equals(25, out.AftershockChance)
		assertClose(base.TotalDPS * 1.25, out.TotalDPS)
	end)

	it("does not cap the Impact hit rate", function()
		local base = setupEarthquake(1)
		assert.is_nil(base.HitSpeed)

		newBuild()
		local out = setupEarthquake(1, fast)
		assert.is_nil(out.HitSpeed)
		assertClose(base.TotalDPS * out.Speed / base.Speed, out.TotalDPS)
	end)
end)
