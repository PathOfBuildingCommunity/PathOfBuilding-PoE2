describe("ImportTab", function()
	before_each(function()
		newBuild()
	end)

	it("downloads a pob.codes build link with a query and fragment", function()
		local controls = build.importTab.controls
		controls.importCodeIn:SetText("https://pob.codes/b/Build-ID_01?compareShare=example#skills", true)
		assert.is_not_nil(build.importTab.importCodeSite)

		local downloadedURL
		local originalDownloadPage = launch.DownloadPage
		launch.DownloadPage = function(_, url)
			downloadedURL = url
		end
		controls.importCodeGo.onClick()
		launch.DownloadPage = originalDownloadPage
		assert.are.equal("https://api.pob.codes/Build-ID_01/raw", downloadedURL)
	end)

	it("builds character lists for private Ruthless league names without a Ruthless tree", function()
		local importTab = build.importTab
		importTab.lastCharList = {
			{
				name = "PrivateLeagueCharacter",
				class = "Amazon",
				level = 90,
				league = "My Private Ruthless League",
			},
		}

		local ok, err = pcall(function()
			importTab:BuildCharacterList(nil)
		end)

		assert.True(ok, err)
		assert.are.equals(1, #importTab.controls.charSelect.list)
		assert.are.equals("PrivateLeagueCharacter", importTab.controls.charSelect.list[1].label)
		assert.True(importTab.controls.charSelect.list[1].detail:match("Amazon") ~= nil)
	end)

	it("falls back to the default class color for unknown character classes", function()
		local importTab = build.importTab
		importTab.lastCharList = {
			{
				name = "UnknownClassCharacter",
				class = "Future Ascendancy",
				level = 1,
				league = "My Private Ruthless League",
			},
		}

		local ok, err = pcall(function()
			importTab:BuildCharacterList(nil)
		end)

		assert.True(ok, err)
		assert.are.equals(1, #importTab.controls.charSelect.list)
		assert.True(importTab.controls.charSelect.list[1].detail:match("Future Ascendancy") ~= nil)
	end)

	it("imports Split Personality alternate class start from character JSON", function()
		local spec = build.spec
		local socketNode = spec.nodes[60735]
		local templarStartPassive = spec.nodes[13855]
		assert.is_not_nil(socketNode)
		assert.is_not_nil(templarStartPassive)
		assert.is_nil(spec.tree.classNameMap.Templar)
		assert.are.equals(61525, spec.tree.classStartNodeNameMap.Templar)

		local hashes = { socketNode.id, templarStartPassive.id }
		for _, pathNode in ipairs(socketNode.path or { }) do
			table.insert(hashes, pathNode.id)
		end

		build.importTab:ImportPassiveTreeAndJewels({
			name = "Split Import Test",
			class = "Witch2",
			league = "Test",
			level = 90,
			jewels = {
				{
					id = "split-personality-test",
					frameType = 3,
					name = "Split Personality",
					typeLine = "Ruby",
					inventoryId = "PassiveJewels",
					x = 4,
					ilvl = 84,
					properties = { },
					mods = {
						explicit = { { id = "UniqueJewelSplitPersonalityClassStart5", stats = { local_jewel_can_allocate_passives_from_strint_start = 1 } } },
					},
				},
			},
			passives = {
				hashes = hashes,
				specialisations = { },
				skill_overrides = { },
				jewel_data = { },
				quest_stats = { },
			},
		})

		local importedSpec = build.spec
		local importedJewel = build.itemsTab.items[importedSpec.jewels[socketNode.id]]
		assert.are.equals("Templar", importedJewel.jewelData.alternateClassStart)
		assert.are.equals(0, importedSpec.nodes[spec.tree.classStartNodeNameMap.Templar].pathDist)
		assert.True(importedSpec.nodes[templarStartPassive.id].alloc)
		assert.True(importedSpec.nodes[templarStartPassive.id].connectedToStart)
	end)

	it("imports multiple-choice variants and preserves them across save and reimport", function()
		local spec = build.spec
		local ascendancy = spec.tree.internalAscendNameMap.Monk3
		spec:SelectClass(ascendancy.classId)
		spec:SelectAscendClass(ascendancy.ascendClassId)
		local hashes = { 52395, 2582 }
		for _, node in ipairs(spec.nodes[52395].path or { }) do
			table.insert(hashes, node.id)
		end
		local function importChoice(name)
			build.importTab:ImportPassiveTreeAndJewels({
				name = "Variant Import Test",
				class = "Monk3",
				league = "Test",
				level = 90,
				jewels = { },
				passives = {
					hashes = hashes,
					specialisations = { },
					skill_overrides = {
						["52395"] = { name = name },
						["2582"] = { name = "Dexterity" },
					},
					jewel_data = { },
					quest_stats = { },
				},
			})
		end

		importChoice("Choice of Power")
		assert.is_true(spec.nodes[52395].alloc)
		assert.are.equals(664, spec.hashOverrides[52395].variantEffectId)
		assert.are.equals("Choice of Power", spec.nodes[52395].dn)
		assert.are.equals("Dexterity", spec.nodes[2582].dn)
		assert.is_true(spec.nodes[52395].modList:Flag(nil, "BreachFlameOnlyPurple"))
		assert.is_false(not not spec.nodes[52395].modList:Flag(nil, "BreachFlameOnlyBlue"))
		assert.is_false(not not spec.nodes[52395].modList:Flag(nil, "BreachFlameOnlyRed"))

		local xml = { }
		spec:Save(xml)
		local restored = new("PassiveSpec"):PassiveSpec(build, latestTreeVersion)
		restored:Load(xml, "variant-import-test.xml")
		assert.are.equals(664, restored.hashOverrides[52395].variantEffectId)

		importChoice("Choice of Life")
		assert.are.equals(56331, spec.hashOverrides[52395].variantEffectId)
		assert.is_true(spec.nodes[52395].modList:Flag(nil, "BreachFlameOnlyRed"))
		assert.is_false(not not spec.nodes[52395].modList:Flag(nil, "BreachFlameOnlyPurple"))
	end)

	it("applies imported variants before pruning variant-dependent allocations", function()
		local spec = build.spec
		local ascendancy = spec.tree.internalAscendNameMap.Duelist1
		spec:SelectClass(ascendancy.classId)
		spec:SelectAscendClass(ascendancy.ascendClassId)
		local hashes = { 635, 52449 }
		for _, node in ipairs(spec.nodes[635].path or { }) do
			table.insert(hashes, node.id)
		end
		build.importTab:ImportPassiveTreeAndJewels({
			name = "Variant Dependency Test",
			class = "Duelist1",
			league = "Test",
			level = 90,
			jewels = { },
			passives = {
				hashes = hashes,
				specialisations = { },
				skill_overrides = { ["635"] = { name = build.spec.tree.nodes[635].options[1].name } },
				jewel_data = { },
				quest_stats = { },
			},
		})
		assert.are.equals(19007, build.spec.hashOverrides[635].variantEffectId)
		assert.is_true(build.spec.nodes[52449].alloc)
	end)

	it("imports the Runic Ward item property and same-named bases", function()
		build.importTab:ImportItem({
			id = "runic-ward-test",
			frameType = 0,
			name = "",
			typeLine = "Runeforged Sentinel Greathelm",
			inventoryId = "Helm",
			ilvl = 52,
			properties = { { name = "[Ward|Runic Ward]", values = { { "180", 0 } } } },
		})

		local item = build.itemsTab.items[build.itemsTab.slots["Helmet"].selItemId]
		assert.is_truthy(item.raw:match("Runic Ward: 180"))

		build.importTab:ImportItem({
			id = "two-stone-ring-test",
			frameType = 2,
			name = "Doom Loop",
			typeLine = "Two-Stone Ring",
			inventoryId = "Ring",
			ilvl = 60,
			mods = {
				implicit = { { id = "RingImplicitColdLightningResistance", stats = { ["cold_and_lightning_damage_resistance_%"] = 14 } } },
			},
		})
		local ring = build.itemsTab.items[build.itemsTab.slots["Ring 1"].selItemId]
		assert.are.equals("Metadata/Items/Rings/FourRing13c", ring.base.id)
	end)

	it("keeps the affixes of rare items so that they can be recrafted", function()
		local hash, node
		for nodeHash, treeNode in pairs(build.spec.tree.nodes) do
			if treeNode.isNotable then
				hash, node = nodeHash, treeNode
				break
			end
		end
		build.importTab:ImportItem({
			id = "rare-ring-test",
			frameType = 2,
			name = "Beast Spiral",
			typeLine = "Gold Ring",
			inventoryId = "Ring",
			ilvl = 80,
			mods = {
				explicit = {
					{ id = "AddedLightningDamage6", stats = { attack_minimum_added_lightning_damage = 2, attack_maximum_added_lightning_damage = 35 } },
				},
				crafted = {
					{ id = "ColdResist7", stats = { ["base_cold_damage_resistance_%"] = 39 } },
					-- Granted passives aren't item mods, but have no values that need their tags
					{ id = "EssenceGrantedPassive", stats = { mod_granted_passive_hash_essence = hash } },
				},
				desecrated = {
					{ id = "AbyssModArmourJewelleryKurgalSuffixColdChaosResistance", stats = { ["cold_and_chaos_damage_resistance_%"] = 17 } },
				},
			},
		})
		local ring = build.itemsTab.items[build.itemsTab.slots["Ring 1"].selItemId]
		assert.True(ring.crafted)
		assert.are.equals("AddedLightningDamage6", ring.prefixes[1].modId)
		assert.are.equals("ColdResist7", ring.suffixes[1].modId)
		-- The minimum and maximum damage roll separately
		assert.are.equals(2, #ring.prefixes[1].range)
		assert.are_not.equals(ring.prefixes[1].range[1], ring.prefixes[1].range[2])

		ring:Craft()
		local lines = { }
		for _, modLine in ipairs(ring.explicitModLines) do
			lines[itemLib.formatModLine(modLine):gsub("%^x%x%x%x%x%x%x", "")] = modLine
		end
		assert.truthy(lines["Adds 2 to 35 Lightning damage to Attacks"])
		assert.truthy(lines["+17% to Cold and Chaos Resistances"])
		-- Crafted affixes stay crafted when recrafting
		assert.True(lines["+39% to Cold Resistance"].crafted)
		assert.truthy(lines["Allocates " .. node.dn])

		-- Each value has its own slider in the crafting controls
		build.itemsTab:SetDisplayItem(ring)
		local displayItem = build.itemsTab.displayItem
		local drop = build.itemsTab.controls.displayItemAffix1
		assert.are.equals(2, drop.rollCount)
		drop.rollSliders[2]:SetVal(1)
		assert.are.equals("Adds 2 to 40 Lightning damage to Attacks", displayItem.explicitModLines[1].line)
		drop.slider.changeFunc(drop.slider.val)
		assert.are.equals(1, displayItem.prefixes[1].range[2])
		-- Affixes chosen from the dropdown start with one range for all values
		displayItem.prefixes[1].range = 0.5
		drop.slider.changeFunc(drop.slider.val)
		assert.are.equals(0.5, displayItem.prefixes[1].range[2])
		assert.are.equals(0.5, drop.rollSliders[2].val)

		-- Choosing another affix keeps the flags of the slot
		local suffixDrop
		for i = 1, displayItem.affixLimit do
			local control = build.itemsTab.controls["displayItemAffix" .. i]
			if control.outputTable == "suffixes" and control.outputIndex == 1 then
				suffixDrop = control
			end
		end
		suffixDrop:SetSel(suffixDrop.selIndex == 2 and 3 or 2)
		assert.True(displayItem.suffixes[1].crafted)
	end)

	it("names stats that are indexes or hashes into game data", function()
		local hash, node
		for nodeHash, treeNode in pairs(build.spec.tree.nodes) do
			if treeNode.isNotable then
				hash, node = nodeHash, treeNode
				break
			end
		end
		build.importTab:ImportItem({
			id = "mageblood-test",
			frameType = 3,
			name = "Mageblood",
			typeLine = "Utility Belt",
			inventoryId = "Belt",
			ilvl = 80,
			mods = {
				enchant = { { id = "GrantedPassive", stats = { mod_granted_passive_hash = hash } } },
				explicit = {
					{ id = "UniqueMagesLegacy01", stats = { local_unique_mages_legacy_1 = 1 } },
					-- Hidden stats have no lines, but don't need the descriptions to be used instead
					{ id = "UniquePurpleShockEffect1", stats = { use_unique_purple_shock_effect = 1 } },
				},
			},
		})
		local belt = build.itemsTab.items[build.itemsTab.slots["Belt"].selItemId]
		assert.are.equals("Allocates " .. node.dn, belt.enchantModLines[1].line)
		assert.are.equals("Legacy of Amethyst", belt.explicitModLines[1].line)
		assert.falsy(belt.explicitModLines[1].extra)
	end)

	it("uses only the mod descriptions for items with stats that PoB doesn't know yet", function()
		build.importTab:ImportItem({
			id = "new-stat-ring-test",
			frameType = 2,
			name = "Patch Loop",
			typeLine = "Gold Ring",
			inventoryId = "Ring",
			ilvl = 80,
			implicitMods = { "15% increased Rarity of Items found" },
			explicitMods = { "+39% to Cold Resistance", "12% increased Stat From The Next Patch" },
			mods = {
				implicit = {
					{ id = "RingImplicitItemFoundRarityIncrease1", stats = { ["base_item_found_rarity_+%"] = 15 } },
				},
				explicit = {
					{ id = "ColdResist7", stats = { ["base_cold_damage_resistance_%"] = 39 } },
					{ id = "NextPatchMod", stats = { stat_from_the_next_patch = 12 } },
				},
			},
		})
		local ring = build.itemsTab.items[build.itemsTab.slots["Ring 1"].selItemId]
		assert.falsy(ring.crafted)
		assert.are.equals("12% increased Stat From The Next Patch", ring.explicitModLines[2].line)
		-- Descriptions are already scaled, so other lines can't come from the unscaled mod ids
		assert.are.equals(0, #ring.implicitModLines[1].modTags)
	end)
end)

describe("ImportTab BuildPlanner export option", function()
	before_each(function()
		newBuild()
	end)

	it("defaults to true and persists false and true XML values", function()
		local importTab = build.importTab
		local option = importTab.controls.buildPlannerUseGeneratedItemText

		assert.are.equal("Tree", StripEscapes(importTab.controls.buildPlannerTreeLabel.label))
		assert.are.equal("Skill", StripEscapes(importTab.controls.buildPlannerSkillLabel.label))
		assert.are.equal("Item", StripEscapes(importTab.controls.buildPlannerItemLabel.label))
		assert.are.equal("TOPLEFT", option.anchor.point)
		assert.are.equal(importTab.controls.buildPlannerSpec, option.anchor.other)
		assert.is_true(option.labelRight)
		assert.is_true(option.state)
		local xml = {}
		importTab:Save(xml)
		assert.are.equal("true", xml.attrib.useGeneratedItemText)

		importTab:Load({ attrib = { useGeneratedItemText = "false" } })
		assert.is_false(option.state)
		importTab:Load({ attrib = { useGeneratedItemText = "true" } })
		assert.is_true(option.state)
		importTab:Load({ attrib = {} })
		assert.is_true(option.state)

		option.state = false
		importTab:Save(xml)
		assert.are.equal("false", xml.attrib.useGeneratedItemText)
	end)

	it("marks the build modified when toggled", function()
		local option = build.importTab.controls.buildPlannerUseGeneratedItemText
		build.modFlag = false
		option.IsShown = function() return true end
		option.IsMouseOver = function() return true end
		option:OnKeyDown("LEFTBUTTON")
		option:OnKeyUp("LEFTBUTTON")

		assert.is_false(option.state)
		assert.is_true(build.modFlag)
	end)
end)

describe("ImportTab quest reward import", function()
	before_each(function()
		newBuild()
	end)

	local function findQuest(info)
		for _, quest in ipairs(data.questRewards) do
			if quest.Info == info then
				return "quest" .. quest.Description .. quest.Area .. quest.Info, quest
			end
		end
		error("quest reward not found for Info: " .. info)
	end

	local function importStats(questStats)
		build.importTab:ImportQuestRewardConfig(questStats)
		return build.configTab.input
	end

	it("decomposes 0.5 rolled-up totals across the contributing quests", function()
		local input = importStats({
			"+20 to maximum Life",
			"+60 to [Spirit|Spirit]",
			"+15% to [Resistances|Cold Resistance]",
			"+15% to [Resistances|Fire Resistance]",
			"+15% to [Resistances|Lightning Resistance]",
		})

		assert.is_true(input[(findQuest("Candlemass"))])
		assert.is_true(input[(findQuest("King In The Mists"))])
		assert.is_true(input[(findQuest("Ignagduk"))])
		assert.is_true(input[(findQuest("Beira"))])
		assert.is_true(input[(findQuest("Blackjaw"))])
		assert.is_true(input[(findQuest("Sisters of Garukhan Shrine"))])

		local tasalioVar, tasalio = findQuest("Tasalio's Test")
		assert.are.equals(tasalio.Options[2], input[tasalioVar])
		local ngamahuVar, ngamahu = findQuest("Ngamahu's Test")
		assert.are.equals(ngamahu.Options[2], input[ngamahuVar])
		local tawhoaVar, tawhoa = findQuest("Tawhoa's Test")
		assert.are.equals(tawhoa.Options[2], input[tawhoaVar])

		assert.is_false(input[(findQuest("Lythara"))])
	end)

	it("sums duplicate 0.4 per-line Spirit rewards the same as the 0.5 summed total", function()
		local input = importStats({
			"+30 to [Spirit|Spirit]",
			"+30 to [Spirit|Spirit]",
			"+40 to [Spirit|Spirit]",
		})
		assert.is_true(input[(findQuest("King In The Mists"))])
		assert.is_true(input[(findQuest("Ignagduk"))])
		assert.is_true(input[(findQuest("Lythara"))])
	end)

	it("ticks exactly one of the interchangeable +30 Spirit quests when only one is claimed", function()
		local input = importStats({ "+30 to [Spirit|Spirit]" })
		local king = input[(findQuest("King In The Mists"))]
		local ignagduk = input[(findQuest("Ignagduk"))]
		assert.is_false(input[(findQuest("Lythara"))])
		assert.are.equals(1, (king and 1 or 0) + (ignagduk and 1 or 0))
	end)

	it("disambiguates Spirit total 70 to one +30 plus Lythara, not 30+30", function()
		local input = importStats({ "+70 to [Spirit|Spirit]" })
		assert.is_true(input[(findQuest("Lythara"))])
		local king = input[(findQuest("King In The Mists"))]
		local ignagduk = input[(findQuest("Ignagduk"))]
		assert.are.equals(1, (king and 1 or 0) + (ignagduk and 1 or 0))
	end)

	it("disambiguates Spirit total 40 to Lythara alone, not a +30", function()
		local input = importStats({ "+40 to [Spirit|Spirit]" })
		assert.is_true(input[(findQuest("Lythara"))])
		assert.is_false(input[(findQuest("King In The Mists"))])
		assert.is_false(input[(findQuest("Ignagduk"))])
	end)

	it("selects the correct multi-line option and leaves unclaimed option quests at None", function()
		local medallionVar, medallion = findQuest("Medallion")
		local input = importStats({
			"30% increased [Charm] Effect Duration",
			"+1 [Charm] Slot",
		})
		assert.are.equals(medallion.Options[2], input[medallionVar])
		assert.are.equals("None", input[(findQuest("Seven Pillars"))])
		assert.is_false(input[(findQuest("Beira"))])
	end)

	it("credits Tribal Medicine's Kaom option, not Seven Pillars which shares the stat at 15%", function()
		local tribalVar, tribal = findQuest("Tribal Medicine")
		local input = importStats({ "30% increased Global [Armour], [Evasion] and [EnergyShield|Energy Shield]" })
		assert.are.equals(tribal.Options[1], input[tribalVar])
		assert.are.equals("None", input[(findQuest("Seven Pillars"))])
	end)

	it("selects Tribal Medicine's Rakiata multi-stat option", function()
		local tribalVar, tribal = findQuest("Tribal Medicine")
		local input = importStats({
			"+15% of [Armour|Armour] also applies to [ElementalDamage|Elemental Damage]",
			"Gain [Deflect|Deflection Rating] equal to 12% of [Evasion|Evasion Rating]",
			"12% [FasterESRechargeStart|faster start of Energy Shield Recharge]",
		})
		assert.are.equals(tribal.Options[2], input[tribalVar])
	end)

	it("decomposes Global Armour, Evasion and Energy Shield shared by Tribal Medicine (30%) and Seven Pillars (15%)", function()
		local tribalVar, tribal = findQuest("Tribal Medicine")
		local sevenVar, seven = findQuest("Seven Pillars")
		local input = importStats({ "45% increased Global [Armour], [Evasion] and [EnergyShield|Energy Shield]" })
		assert.are.equals(tribal.Options[1], input[tribalVar])
		assert.are.equals(seven.Options[3], input[sevenVar])
	end)

	it("imports Boss's Faces Broken without affecting quest reward matching", function()
		local sevenVar, seven = findQuest("Seven Pillars")
		local input = importStats({
			"+20 to maximum Life",
			"5% increased maximum Life",
			"5% increased maximum Mana",
			"+100 to [Spirit|Spirit]",
			"30% increased [Charm] Effect Duration",
			"+5% to [Resistances|Fire Resistance]",
			"+15% to [Resistances|Cold Resistance]",
			"+15% to [Resistances|Lightning Resistance]",
			"30% increased Life Recovery from [Flask|Flasks]",
			"45% increased Global [Armour], [Evasion] and [EnergyShield|Energy Shield]",
			"25% increased [StunThreshold|Stun Threshold]",
			"+1 [Charm] Slot",
			"58 [BrokenFace|Broken Boss Faces]",
		})

		assert.is_nil(input.configBossFaceBroken)
		assert.are.equals(58, build.configTab.placeholder.configBossFaceBroken)
		assert.are.equals(seven.Options[3], input[sevenVar])
		runCallback("OnFrame")
		assert.is_false(build.configTab.varControls.configBossFaceBroken.shown())
	end)
end)
