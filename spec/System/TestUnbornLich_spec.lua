describe("The Unborn Lich", function()
	local function staff()
		while main.uniqueDB.loading do
			runCallback("OnFrame")
		end
		return new("Item"):Item(main.uniqueDB.list["The Unborn Lich, Ravenous Staff"].raw)
	end

	it("requires a skill, a paired prefix and a suffix, with a distinct fourth roll since 0.4.0", function()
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
		item.selectedVersion = 1
		item:BuildAndParseRaw()
		assert.equals("Pre 0.4.0", item.versionList[item.selectedVersion])
		assert.equals(7, #item:GetVariantGroupOptions(3, false))
		assert.same({ }, item:GetVariantGroupOptions(4, false))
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
		local rolls = { }
		for _, line in ipairs(item.explicitModLines) do
			if line.desecrated and item:CheckModLineVariant(line) then
				table.insert(rolls, itemLib.applyRange(line.line, line.range, line.valueScalar))
			end
		end
		assert.same({
			"+96 to Spirit",
			"15% increased Spirit Reservation Efficiency",
			"+3 to maximum number of Elemental Infusions",
			"50% of Spell Mana Cost Converted to Life Cost",
		}, rolls)
	end)
end)
