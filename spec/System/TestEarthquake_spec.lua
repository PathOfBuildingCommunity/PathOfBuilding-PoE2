describe("TestEarthquake", function()
	before_each(function()
		newBuild()
	end)

	teardown(function()
		-- newBuild() takes care of resetting everything in setup()
	end)

	-- statSetIndex 1 = Impact, 2 = Aftershock
	local function setupEarthquake(statSetIndex, customMods, weapons)
		for _, weapon in ipairs(weapons or { "Wooden Club" }) do
			build.itemsTab:CreateDisplayItemFromRaw("New Item\n" .. weapon)
			build.itemsTab:AddDisplayItem()
		end
		build.skillsTab:PasteSocketGroup("Earthquake 20/0  1")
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
end)
