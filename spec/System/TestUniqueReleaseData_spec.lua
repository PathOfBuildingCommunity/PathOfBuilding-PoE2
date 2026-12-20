describe("Unique item grants and rolls", function()
	local function dbItem(key)
		while main.uniqueDB.loading do
			runCallback("OnFrame")
		end
		return new("Item"):Item(assert(main.uniqueDB.list[key], key).raw)
	end

	local function activeLines(item, pattern)
		local lines = { }
		for _, line in ipairs(item.explicitModLines) do
			if item:CheckModLineVariant(line) and line.line:match(pattern) then
				table.insert(lines, line.line)
			end
		end
		return lines
	end

	it("uses the unique wand skills instead of the generic base skills", function()
		for _, case in ipairs({
			{ "Grasp of Undeath, Galvanic Wand", "ManaDrainPlayer", "RaiseHuskPlayer" },
			{ "Shattered Moon, Frigid Wand", "ArohonguiBloodMoonPlayer", "TriggeredBloodMoonCrystalPlayer" },
		}) do
			local item = dbItem(case[1])
			assert.equals(2, #item.implicitModLines)
			assert.equals(2, #item.grantedSkills)
			assert.equals(case[2], item.grantedSkills[1].skillId)
			assert.equals(case[3], item.grantedSkills[2].skillId)
		end
	end)

	it("resolves Penance's Load Graven Stakes to the ammunition skill", function()
		local item = dbItem("Penance, Conscripted Instrument")
		assert.equals(65, item.requirements.level)
		assert.equals("Grants Skill: Level (1-20) Load Graven Stakes", item.implicitModLines[1].line)
		assert.equals(1, #item.grantedSkills)
		assert.equals("GravenStakesAmmoPlayer", item.grantedSkills[1].skillId)
		assert.equals(6, #item.explicitModLines)
		local other = new("Item"):Item((item.raw:gsub("Load Graven Stakes", "Load Mana Drain")))
		assert.equals(0, #other.grantedSkills)
	end)

	it("keeps maximum Lightning Resistance on old Thundersteps and a levelled grant on Current", function()
		local item = dbItem("Thunderstep, Studded Boots")
		assert.equals(0, #activeLines(item, "Maximum Lightning Resistance"))
		assert.equals(1, #activeLines(item, "to Lightning Resistance"))
		assert.equals(1, #item.grantedSkills)
		assert.equals("TriggeredThunderousImpactPlayer", item.grantedSkills[1].skillId)
		assert.equals("Grants Skill: Level (1-20) Thunderous Impact", item.implicitModLines[1].line)
		for version = 1, 2 do
			item.selectedVersion = version
			item:BuildAndParseRaw()
			assert.equals(1, #activeLines(item, "Maximum Lightning Resistance"))
			assert.equals(0, #item.grantedSkills)
		end
	end)

	it("resolves same-named bases before and after a base change", function()
		for _, case in ipairs({
			{ "Sorrowshroud, Ascetic Garb", "Metadata/Items/Armours/BodyArmours/FourBodyDexInt8" },
			{ "Calgyra's Arc, Ornate Buckler", "Metadata/Items/Armours/Shields/FourShieldDex11" },
		}) do
			local item = dbItem(case[1])
			assert.equals(case[2], item.base.id)
			item.selectedBase = #item.baseList
			item:BuildAndParseRaw()
			assert.is_not_equal(case[2], item.base.id)
			item.selectedBase = 1
			item:BuildAndParseRaw()
			assert.equals(case[2], new("Item"):Item(item.raw).base.id)
		end
	end)

	it("keeps the two required affinities without a blank third modifier", function()
		local item = dbItem("Pale Sovereign's Demand, Diamond")
		local lesser = assert(isValueInArray(item.variantList, "Lesser Molten Affinity"))
		local moderate = assert(isValueInArray(item.variantList, "Moderate Molten Affinity"))
		local greater = assert(isValueInArray(item.variantList, "Greater Molten Affinity"))
		local none = assert(isValueInArray(item.variantList, "No Greater Affinity"))
		item.variantGroupSelections = { lesser, moderate, greater }
		item:BuildAndParseRaw()
		assert.equals(3, #activeLines(item, ".*"))
		item.variantGroupSelections[3] = none
		item:BuildAndParseRaw()
		item = new("Item"):Item(item.raw)
		assert.same({ lesser, moderate, none }, item.variantGroupSelections)
		assert.same({ "Grants Lesser Molten Affinity", "Grants Moderate Molten Affinity" }, activeLines(item, ".*"))
	end)

	it("preserves the original Watcher choices and adds three desecrated suffixes", function()
		local item = dbItem("The Watcher in the Dark, Rotwood Oar")
		assert.equals("Unrevealed", item.variantList[item.variant])
		assert.equals("Spirit Reservation Efficiency", item.variantList[9])
		assert.equals(12, #item.variantList)
		for index = 1, 12 do
			item.variant = index
			item:BuildAndParseRaw()
			local count = 0
			for _, line in ipairs(item.explicitModLines) do
				if line.desecrated and item:CheckModLineVariant(line) then
					count = count + 1
				end
			end
			assert.equals(index == 1 and 0 or 1, count)
		end
	end)
end)
