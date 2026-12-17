describe("The Unborn Lich", function()
	local function staff()
		while main.uniqueDB.loading do
			runCallback("OnFrame")
		end
		return new("Item"):Item(main.uniqueDB.list["The Unborn Lich, Ravenous Staff"].raw)
	end

	local function activeRolls(item)
		local rolls = { }
		for _, line in ipairs(item.explicitModLines) do
			if line.desecrated and item:CheckModLineVariant(line) then
				table.insert(rolls, itemLib.applyRange(line.line, line.range, line.valueScalar))
			end
		end
		return rolls
	end

	it("requires a skill, a paired prefix, a suffix and a distinct fourth roll on Current", function()
		local item = staff()
		assert.equals("Current", item.versionList[item.selectedVersion])
		assert.same({ 2, 3, 4, 5, 6 }, item:GetVariantGroupOptions(1, false))
		assert.same({ 7, 8, 9, 10, 11, 12 }, item:GetVariantGroupOptions(2, false))
		assert.same({ 13, 14, 15, 16, 17, 18, 19 }, item:GetVariantGroupOptions(3, false))
		assert.same({ 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26 }, item:GetVariantGroupOptions(4, false))
		assert.equals(13, #item:GetVariantGroupOptions(4, true))
		item.variantGroupSelections = { 2, 9, 13, 13 }
		item:BuildAndParseRaw()
		assert.same({ 2, 9, 13, 14 }, item.variantGroupSelections)
	end)

	it("chooses a skill or a paired prefix before 0.4.0 and keeps the flexible roll", function()
		local item = staff()
		item.selectedVersion = 1
		item.variantGroupSelections = { [1] = 9, [3] = 13, [4] = 20 }
		item:BuildAndParseRaw()
		item = new("Item"):Item(item.raw)
		assert.equals("Pre 0.4.0", item.versionList[item.selectedVersion])
		assert.same({ 2, 4, 5, 6, 7, 8, 9, 11, 12, 27 }, item:GetVariantGroupOptions(1, false))
		assert.same({ }, item:GetVariantGroupOptions(2, false))
		assert.same({ 13, 14, 15, 16, 17, 18 }, item:GetVariantGroupOptions(3, false))
		assert.same({ 14, 15, 16, 17, 18, 20, 23, 24, 25, 26, 28 }, item:GetVariantGroupOptions(4, true))
		assert.equals(1, #item.grantedSkills)
		assert.same({
			"170% increased Chaos Damage",
			"+73 to Spirit",
			"+23% to Block chance",
			"Enemies you Curse have -11% to Chaos Resistance",
		}, activeRolls(item))
		item.variantGroupSelections[1] = 2
		item:BuildAndParseRaw()
		assert.equals(2, #item.grantedSkills)
		assert.same({ "+73 to Spirit", "+23% to Block chance" }, activeRolls(item))
	end)

	it("distinguishes the 0.5.3 staff changes from the 1.0 damage changes", function()
		local item = staff()
		item.selectedVersion = 2
		item.variantGroupSelections = { 2, 27, 13, 28 }
		item:BuildAndParseRaw()
		assert.equals("Pre 0.5.3", item.versionList[item.selectedVersion])
		assert.equals(2, #item.grantedSkills)
		assert.is_true(item:IsVariantGroupOptionEligible(1, 3))
		assert.is_false(item:IsVariantGroupOptionEligible(3, 19))
		assert.is_false(item:IsVariantGroupOptionEligible(4, 21))
		assert.same({
			"+23% to Block chance",
			"277% increased Spell Damage with Spells that cost Life",
			"221% increased Spell Physical Damage",
			"42% chance to inflict Bleeding",
		}, activeRolls(item))
		assert.equals(42, item.baseModList:Sum("BASE", nil, "BleedChance"))
		item.selectedVersion = 3
		item:BuildAndParseRaw()
		assert.equals("Pre 1.0.0", item.versionList[item.selectedVersion])
		assert.is_true(item:IsVariantGroupOptionEligible(3, 19))
		assert.is_true(item:IsVariantGroupOptionEligible(4, 21))
		assert.equals("+39% to Block chance", activeRolls(item)[1])
		assert.same({ 2, 27, 13, 28 }, item.variantGroupSelections)
		item.selectedVersion = 4
		item:BuildAndParseRaw()
		assert.is_false(item:IsVariantGroupOptionEligible(2, 27))
		assert.is_false(item:IsVariantGroupOptionEligible(4, 28))
		assert.is_true(item:IsVariantGroupOptionEligible(2, 10))
		assert.is_true(item:IsVariantGroupOptionEligible(4, 22))
	end)

	it("keeps both skill grants and scales each selected desecrated line once", function()
		local item = staff()
		item.variantGroupSelections = { 3, 8, 15, 26 }
		for _, line in ipairs(item.explicitModLines) do
			if line.line:find("Elemental Infusions", 1, true) then
				line.range = 1
			elseif line.line:find("Spell Mana Cost", 1, true) then
				line.range = 0.4
			else
				line.range = 0.75
			end
		end
		item:BuildAndParseRaw()
		local grants = { }
		for _, line in ipairs(item.implicitModLines) do
			if item:CheckModLineVariant(line) then
				table.insert(grants, line.line)
			end
		end
		assert.same({ "Grants Skill: Level (1-20) Feast of Flesh", "Grants Skill: Level (1-20) His Grave Command" }, grants)
		assert.same({
			"+96 to Spirit",
			"15% increased Spirit Reservation Efficiency",
			"+3 to maximum number of Elemental Infusions",
			"50% of Spell Mana Cost Converted to Life Cost",
		}, activeRolls(item))
	end)
end)
