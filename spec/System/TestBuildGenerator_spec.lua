describe("Local build generator", function()
	local generator = LoadModule("Modules/BuildGenerator")

	it("rejects a mismatched ascendancy or a support as the main gem", function()
		assert.is_falsy(generator.generate("Ranger", "Titan", "Ice Shot", true))
		assert.is_falsy(generator.generate("Ranger", "Deadeye", "Fork", true))
	end)

	it("meets a bow's secondary attribute requirement after reopening a boss build", function()
		local xml = assert(generator.generate("Sorceress", "Stormweaver", "Lightning Arrow", false))
		loadBuildFromXML(xml, "local bow")
		local output = build.calcsTab.mainOutput
		assert.is_true(output.Str >= (output.ReqStr or 0))
		assert.is_true(output.CombinedDPS > 0)
		local group = build.skillsTab.socketGroupList[build.mainSocketGroup]
		assert.are.equal("Lightning Arrow", group.gemList[1].nameSpec)
	end)

	it("can cancel a search and then generate an editable build outside the catalogue", function()
		main:SetMode("LIST")
		runCallback("OnFrame")
		local previousPopup = main.popups[1]
		main.modes.LIST.controls.advisor:Click()
		local popup = main.popups[1]
		local controls = popup.controls
		assert.is_false(controls.generate:IsEnabled())
		local function choose(key, value, field)
			controls[key]:SelByValue(value, field)
			controls[key].selFunc()
		end
		choose("class", "Sorceress", "label")
		choose("asc", "Stormweaver")
		choose("gem", "Arc")
		assert.is_false(controls.open:IsEnabled())
		assert.is_true(controls.generate:IsEnabled())
		controls.generate:Click()
		main.onFrameFuncs.buildGenerator()
		main.popups[1]:Draw(main.viewPort)
		main.popups[1].controls.cancel:Click()
		main.onFrameFuncs.buildGenerator()
		assert.are.equal(popup, main.popups[1])
		assert.is_falsy(main.onFrameFuncs.buildGenerator)

		controls.generate:Click()
		for _ = 1, 2000 do
			if not main.onFrameFuncs.buildGenerator then break end
			main.onFrameFuncs.buildGenerator()
		end
		runCallback("OnFrame")
		assert.are.equal(previousPopup, main.popups[1])
		assert.are.equal("Stormweaver", build.spec.curAscendClassName)
		local saved = assert(build:SaveDB("local-generator"))
		loadBuildFromXML(saved, "local-generator")
		assert.are.equal(90, build.characterLevel)
		assert.are.equal("Boss", build.configTab.input.enemyIsBoss)
		local group = build.skillsTab.socketGroupList[build.mainSocketGroup]
		assert.are.equal("Arc", group.gemList[1].nameSpec)
		assert.is_true(#group.gemList > 1 and #group.gemList <= 5)
		local passive, ascendancy = build.spec:CountAllocNodes()
		assert.is_true(passive > 0 and passive <= 89)
		assert.is_true(ascendancy > 0 and ascendancy <= 8)
		local out = build.calcsTab.mainOutput
		assert.is_true(out.CombinedDPS > 0)
		assert.is_truthy(build.notesTab.controls.edit.buf:find(string.format("DPS de la habilidad: %.0f.", out.CombinedDPS), 1, true))
		for _, stat in ipairs({"Str", "Dex", "Int"}) do
			assert.is_true(out[stat] >= (out["Req"..stat] or 0))
		end
		local boots = build.itemsTab.items[build.itemsTab.slots.Boots.selItemId]
		assert.is_true(#boots.explicitModLines > 0)
		assert.is_true(out.SpiritUnreserved >= 0)
	end)
end)
