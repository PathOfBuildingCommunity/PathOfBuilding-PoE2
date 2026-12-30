describe("Historical unique rolls", function()
	local function dbItem(key)
		while main.uniqueDB.loading do
			runCallback("OnFrame")
		end
		return new("Item"):Item(assert(main.uniqueDB.list[key], key).raw)
	end

	local function active(item, lines, pattern)
		local result = { }
		for _, line in ipairs(lines) do
			if item:CheckModLineVariant(line) and line.line:match(pattern) then
				table.insert(result, line.line)
			end
		end
		return result
	end

	it("keeps Death's Harp on Current and separates the implicit arrow from the explicit arrows", function()
		local item = dbItem("Death's Harp, Dualstring Bow")
		assert.equals(5, item.selectedVersion)
		assert.equals("Current", item.versionList[5])
		assert.equals("Pre 0.4.0", item.versionList[6])
		for version = 1, 6 do
			item.selectedVersion = version
			item:BuildAndParseRaw()
			local oldImplicit = version <= 2 or version == 6
			local oldExplicit = version <= 3 or version == 6
			assert.same({ oldImplicit and "Bow Attacks fire an additional Arrow" or "Bow Attacks have +50% Surpassing chance to fire an additional Projectile" }, active(item, item.implicitModLines, "Bow Attacks"))
			assert.equals(oldExplicit and 1 or 0, #active(item, item.explicitModLines, "fire 3 additional Arrows"))
			local bow = { flags = bit.bor(ModFlag.Attack, ModFlag.Bow) }
			local expected = oldImplicit and 0 or oldExplicit and 50 or 340
			assert.equals(expected, item.baseModList:Sum("BASE", bow, "SurpassingProjectileChance"))
			for _, flags in ipairs({ ModFlag.Attack, bit.bor(ModFlag.Bow, ModFlag.Spell) }) do
				assert.equals(0, item.baseModList:Sum("BASE", { flags = flags }, "SurpassingProjectileChance"))
			end
		end
	end)

	it("appends the early Sierran Inheritance without changing the default", function()
		local item = dbItem("Sierran Inheritance, Marabout Garb")
		assert.equals(3, item.variant)
		assert.same({ "-15% to Cold Resistance" }, active(item, item.explicitModLines, "Cold Resistance"))
		item.variant = 4
		item:BuildAndParseRaw()
		assert.same({ "+(15-25)% to Lightning Resistance" }, active(item, item.explicitModLines, "Resistance"))
	end)

	it("keeps the same Silks of Veneration base when switching historical implicits", function()
		local item = dbItem("Silks of Veneration, Arcane Raiment")
		for version = 1, 3 do
			item.selectedVersion = version
			item:BuildAndParseRaw()
			assert.equals("Metadata/Items/Armours/BodyArmours/FourBodyInt14", item.base.id)
			assert.equals(version == 3 and 0 or 1, #active(item, item.implicitModLines, "Mana Regeneration"))
			assert.equals(version == 3 and 1 or 0, #active(item, item.implicitModLines, "Elemental Infusions"))
		end
	end)

	it("preserves the negative maximum resistance roll on the original Brass Dome", function()
		local item = dbItem("The Brass Dome, Champion Cuirass")
		item.selectedVersion = 1
		item:BuildAndParseRaw()
		assert.same({ "-5% to all Maximum Elemental Resistances" }, active(item, item.explicitModLines, "Maximum Elemental"))
	end)

	it("separates one charm slot from both later ranges", function()
		for _, name in ipairs({
			"Byrnabas, Wide Belt", "Molten Tenet, Plate Belt", "Ingenuity, Utility Belt",
			"Keelhaul, Linen Belt", "Zerphi's Genesis, Heavy Belt",
		}) do
			local item = dbItem(name)
			for _, version in ipairs({ 1, #item.versionList - 1, #item.versionList }) do
				item.selectedVersion = version
				item:BuildAndParseRaw()
				local slots = version == 1 and "1" or version == #item.versionList and "(1-2)" or "(1-3)"
				assert.same({ "Has " .. slots .. " Charm Slot" }, active(item, item.implicitModLines, "Charm Slot"), name)
			end
		end
	end)
end)
