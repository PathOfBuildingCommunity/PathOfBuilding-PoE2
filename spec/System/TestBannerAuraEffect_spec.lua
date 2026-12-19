describe("Banner aura effect", function()
	local increasedModifiers = [[
		Aura Skills have 50% increased Magnitudes
		Banner Skills have 20% increased Aura Magnitudes
	]]

	local function calculateAura(skillName, modifiers)
		newBuild()
		build.skillsTab:PasteSocketGroup(skillName .. " 19/20  1")
		build.mainSocketGroup = 1
		build.calcsTab.input.skill_number = 1
		build.calcsTab.input.misc_buffMode = "EFFECTIVE"
		build.configTab.input.bannerPlanted = true
		build.configTab.input.customMods = modifiers .. "\n+100 to Spirit"
		build.configTab:BuildModList()
		build.buildFlag = true
		runCallback("OnFrame")
		return build.calcsTab.calcsEnv.player
	end

	for _, skillName in ipairs({ "Dread Banner", "Defiance Banner", "War Banner" }) do
		it("adds global and banner-specific increases for " .. skillName, function()
			local player = calculateAura(skillName, increasedModifiers)
			assert.near(1.70, player.output.AuraEffectMod, 0.00001)
		end)
	end

	it("applies the same scaling to Defiance Banner's armour buff", function()
		local player = calculateAura("Defiance Banner", increasedModifiers)
		assert.near(1.51, player.modDB:More(nil, "Armour"), 0.00001)
	end)

	it("still multiplies a more modifier with the combined increases", function()
		local player = calculateAura("Dread Banner", increasedModifiers .. "\nBanner Skills have 25% more Aura Magnitudes")
		assert.near(2.125, player.output.AuraEffectMod, 0.00001)
	end)

	it("preserves aura scaling for non-banner skills", function()
		local player = calculateAura("Discipline", increasedModifiers .. "\nAura Skills have 20% increased Aura Magnitudes")
		assert.near(1.80, player.output.AuraEffectMod, 0.00001)
	end)
end)
