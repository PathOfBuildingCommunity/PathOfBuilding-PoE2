describe("Unique item choices", function()
	local function dbItem(key)
		while main.uniqueDB.loading do
			runCallback("OnFrame")
		end
		return new("Item"):Item(assert(main.uniqueDB.list[key], key).raw)
	end

	local function variant(item, name)
		for id, label in ipairs(item.variantList) do
			if label == name then
				return id
			end
		end
	end

	local function activeLines(item, text)
		local lines = { }
		for _, line in ipairs(item.explicitModLines) do
			if item:CheckModLineVariant(line) and (not text or line.line:find(text, 1, true)) then
				table.insert(lines, line.line)
			end
		end
		return lines
	end

	it("offers the same current keystones on both jewels and requires one Flesh Crucible penalty", function()
		local from = dbItem("From Nothing, Diamond")
		local flesh = dbItem("Flesh Crucible, Diamond")
		assert.equals(1, #activeLines(from))
		assert.equals(39, #from.variantList)
		assert.equals(38, #flesh:GetVariantGroupOptions(1, false))
		assert.equals(6, #flesh:GetVariantGroupOptions(2, false))
		assert.equals(1, #activeLines(flesh, "less "))
		assert.is_nil(variant(from, "Dance with Death"))
		assert.is_nil(variant(flesh, "Dance with Death"))
		for _, id in ipairs(flesh:GetVariantGroupOptions(1, false)) do
			assert.is_not_nil(variant(from, flesh.variantList[id]))
		end
		for _, name in ipairs({ "Arcane Archery", "Embrace the Night", "Emergency Aid", "Indomitable Will", "Withering Disintegration" }) do
			flesh.variantGroupSelections[1] = variant(flesh, name)
			flesh:BuildAndParseRaw()
			assert.same({ name }, activeLines(flesh, name))
			assert.equals(1, #activeLines(flesh, "less "))
		end
		from.variant = variant(from, "Everything (QoL Test Variant)")
		from:BuildAndParseRaw()
		assert.equals(38, #activeLines(from))
	end)

	it("offers Rhoa Mount on Prism of Belief", function()
		local item = dbItem("Prism of Belief, Diamond")
		item.variant = variant(item, "Rhoa Mount")
		item:BuildAndParseRaw()
		assert.same({ "+(1-3) to Level of all Rhoa Mount Skills" }, activeLines(item))
	end)

	it("allows zero through four current Grip of Kulemak modifiers", function()
		local item = dbItem("Grip of Kulemak, Abyssal Signet")
		assert.is_nil(variant(item, "Amanamu Reduced Movement Penalty"))
		assert.is_nil(variant(item, "Kurgal Abyssal Wasting Volatility"))
		assert.equals(2, #activeLines(item))
		for index, field in ipairs({ "variant", "variantAlt", "variantAlt2", "variantAlt3" }) do
			item[field] = index
			item:BuildAndParseRaw()
			item = new("Item"):Item(item.raw)
			assert.equals(2 + index, #activeLines(item))
		end
	end)

	it("scopes Against the Darkness rolls and radius to their versions", function()
		local item = dbItem("Against the Darkness, Time-Lost Diamond")
		assert.equals(3, item.selectedVersion)
		item.variantGroupSelections = { variant(item, "Percent Strength"), variant(item, "Spirit") }
		for version, spirit in ipairs({ "(8-12)", "(8-12)", "(6-8)" }) do
			item.selectedVersion = version
			item:BuildAndParseRaw()
			assert.equals(version == 1 and 3 or 1, item.jewelRadiusIndex)
			assert.equals(1, #activeLines(item, spirit .. " to Spirit"))
			assert.equals(1, #activeLines(item, (version == 1 and "(2-4)" or "(2-3)") .. "% increased Strength"))
			for _, stat in ipairs({ "Life", "Mana" }) do
				assert.equals(version == 1, item:IsVariantGroupOptionEligible(1, variant(item, stat)))
				assert.equals(version ~= 1, item:IsVariantGroupOptionEligible(1, variant(item, "Increased " .. stat)))
			end
		end
	end)

	it("keeps the chosen Undying Hate conqueror and seed after saving", function()
		local item = dbItem("Undying Hate, Timeless Jewel")
		assert.equals(1, #activeLines(item, "Desecration makes this item unstable"))
		for id = 1, 5 do
			item.variant = id
			for _, seed in ipairs({ 79, 12345, 30977 }) do
				for _, line in ipairs(item.explicitModLines) do
					if line.variantList and line.variantList[id] then
						line.range = (seed - 79) / (30977 - 79)
					end
				end
				item:BuildAndParseRaw()
				item = new("Item"):Item(item.raw)
				assert.equals(id, item.jewelData.conqueredBy.conqueror.id)
				assert.equals(seed, tonumber(item.jewelData.conqueredBy.id))
			end
		end
	end)
end)
