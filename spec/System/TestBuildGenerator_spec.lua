describe("Local build generator", function()
	local generator = LoadModule("Modules/BuildGenerator")

	it("rejects a mismatched ascendancy or a support as the main gem", function()
		assert.is_falsy(generator.generate("Ranger", "Titan", "Ice Shot", true))
		assert.is_falsy(generator.generate("Ranger", "Deadeye", "Fork", true))
	end)

	it("offers engraved utility gems and hides skills granted only by weapons", function()
		local visible = {}
		for _, gem in pairs(data.gems) do
			if generator.isActiveGem(gem) then visible[gem.name] = true end
		end
		assert.is_true(visible.Blink)
		assert.is_true(visible.Arc)
		assert.is_falsy(visible["Mace Strike"])
		assert.is_falsy(visible["Tame Beast"])
		assert.is_falsy(visible["Cooldown Recovery I"])
	end)

	it("evaluates the complete engraving snapshot, including charges, shapeshifting and meta skills", function()
		local tiers = LoadModule("Data/BuildGeneratorGems")
		local all, visible = {}, {}
		for _, gem in pairs(data.gems) do
			if generator.isActiveGem(gem) then
				assert.is_truthy(tiers[gem.name])
				visible[gem.name] = true
			end
		end
		for name in pairs(tiers) do
			if not visible[name] then all[name] = true end
		end
		assert.is_truthy(visible["Spell Totem"])
		assert.is_truthy(visible["Charged Staff"])
		assert.is_truthy(visible["Trinity"])
		assert.is_truthy(visible["Feral Invocation"])
		assert.is_truthy(all["Bind Spectre"])
		assert.is_truthy(all["Living Bomb"])
		assert.is_truthy(all["Tame Beast"])
	end)

	it("preserves Blink, its real cooldown and its separate damage skill after saving", function()
		local xml = assert(generator.generate("Sorceress", "Stormweaver", "Blink", true))
		loadBuildFromXML(xml, "Blink")
		loadBuildFromXML(assert(build:SaveDB("Blink")), "Blink")
		local groups = build.skillsTab.socketGroupList
		assert.are.equal("Blink", groups[2].gemList[1].nameSpec)
		assert.is_true(groups[1].gemList[1].nameSpec ~= "Blink")
		assert.is_true(build.calcsTab.mainOutput.CombinedDPS > 0)
		assert.is_true(build.calcsTab.mainOutput.SpiritUnreserved >= 0)
		assert.are.equal(5, build.treeTab.activeSpec)
		build.mainSocketGroup = 2
		build.buildFlag = true
		runCallback("OnFrame")
		assert.are.equal("BlinkPlayer", build.calcsTab.mainEnv.player.mainSkill.activeEffect.grantedEffect.id)
		local cooldown = build.calcsTab.mainOutput.Cooldown
		assert.is_true(cooldown > 0)
		assert.is_truthy(build.notesTab.controls.edit.buf:find(string.format("Blink: %.2f s", cooldown), 1, true))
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
		assert.are.equal(5, #build.treeTab.specList)
		assert.are.equal(5, build.treeTab.activeSpec)
		local previous
		for i, stage in ipairs({{20,23,0}, {30,37,2}, {50,61,4}, {70,93,6}, {90,113,8}}) do
			build.treeTab:SetActiveSpec(i)
			local spec = build.spec
			assert.is_truthy(spec.title:find("Nivel "..stage[1], 1, true))
			local passive, ascendancy = spec:CountAllocNodes()
			assert.are.equal(stage[2], passive)
			assert.are.equal(stage[3], ascendancy)
			if previous then
				for id in pairs(previous.allocNodes) do assert.is_truthy(spec.allocNodes[id]) end
				for id, node in pairs(previous.hashOverrides) do assert.are.equal(node.dn, spec.hashOverrides[id].dn) end
			end
			previous = spec
		end
		local roles = {}
		for _, g in ipairs(build.skillsTab.socketGroupList) do
			if g.label then roles[g.label:match("^(.-) %-") or g.label] = g end
		end
		assert.is_truthy(roles.Movimiento)
		assert.is_truthy(roles["Daño a jefes"])
		local auxiliary = roles["Daño a jefes"]
		assert.is_true(auxiliary.gemList[1].nameSpec ~= "Arc")
		assert.is_false(auxiliary.includeInFullDPS)
		runCallback("OnFrame")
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
