describe("ImportTab", function()
	before_each(function()
		newBuild()
	end)

	for _, target in ipairs({ { "NOTES", "notesTab", "edit" }, { "PARTY", "partyTab", "editAuras" } }) do
		it("keeps " .. target[1] .. " edits unsaved after generating a share code", function()
			build:ResetModFlags()
			local tab = build[target[2]]
			tab.controls[target[3]]:SetText("Unsaved text")
			build.viewMode = target[1]
			runCallback("OnFrame")
			assert.is_true(build.unsaved)

			local xml = build:SaveDB("code")
			assert.truthy(xml:find("Unsaved text", 1, true))
			runCallback("OnFrame")
			assert.is_true(tab.modFlag)
			assert.is_true(build.unsaved)

			local written
			local open = stub(io, "open", function()
				return { write = function(_, text) written = text end, close = function() end }
			end)
			finally(function()
				open:revert()
				build.dbFileName = nil
			end)
			build.dbFileName = "test.xml"
			build:SaveDBFile()
			assert.truthy(written:find("Unsaved text", 1, true))
			runCallback("OnFrame")
			assert.is_false(tab.modFlag)
			assert.is_false(build.unsaved)
		end)
	end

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
		-- The socket's path must lead to the imported class start
		spec:SelectClass(spec.tree.classNameMap.Witch)
		spec:BuildAllDependsAndPaths()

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

	it("keeps the tribute of conquered attribute nodes and places desecrated notables on character import", function()
		local slotIndex
		for index, nodeId in ipairs(build.latestTree.jewelSlots) do
			if nodeId == 61834 then
				slotIndex = index - 1
			end
		end
		build.spec:AllocNode(build.spec.nodes[61834])
		local attributeId
		for nodeId, node in pairs(build.spec.tree.nodes[61834].nodesInRadius[4]) do
			if node.isAttribute and build.spec.nodes[nodeId].path then
				attributeId = nodeId
				break
			end
		end
		build.spec:AllocNode(build.spec.nodes[attributeId])
		local hashes = { }
		for nodeId in pairs(build.spec.allocNodes) do
			table.insert(hashes, nodeId)
		end

		build.importTab:ImportPassiveTreeAndJewels({
			class = "Witch2",
			level = 90,
			jewels = { {
				id = "timeless", name = "Undying Hate", typeLine = "Timeless Jewel", baseType = "Timeless Jewel",
				frameType = 3, ilvl = 0, identified = true, inventoryId = "PassiveJewels", x = slotIndex, y = 0,
				properties = { { name = "Radius", values = { { "Very Large", 0 } } } },
				explicitMods = {
					"Glorifying the defilement of 8205 souls in tribute to Amanamu",
					"Passives in radius are Conquered by the Abyssals",
					{ description = "One Conquered Notable Passive Skill becomes [AbyssJewelHistoricOverrideNotable_T_T_11|Grand Tribute]", flags = { desecrated = true } },
					{ description = "One Conquered Notable Passive Skill becomes [AbyssJewelHistoricOverrideNotable_T_T_1|Ephemeral Contact]", flags = { desecrated = true } },
				},
			} },
			passives = {
				hashes = hashes,
				specialisations = { },
				skill_overrides = { [tostring(attributeId)] = { name = "Intelligence" } },
				jewel_data = { },
				quest_stats = { },
			},
		})

		-- Desecrated lines replace the conquests of the notables that they land on
		assert.are.equal("Grand Tribute", build.spec.nodes[63659].dn)
		assert.are.equal("Ephemeral Contact", build.spec.nodes[37688].dn)

		local node = build.spec.nodes[attributeId]
		assert.are.equal("Intelligence", node.dn)
		assert.are.equal(3, node.modList:Sum("BASE", nil, "Tribute"))
		assert.is_true(node.modList:Sum("BASE", nil, "Int") > 0)

		-- The conquered passives' stats reach the calculations
		local tribute = 0
		for _, allocNode in pairs(build.spec.allocNodes) do
			tribute = tribute + allocNode.modList:Sum("BASE", nil, "Tribute")
		end
		build.buildFlag = true
		runCallback("OnFrame")
		assert.is_true(tribute > 3)
		assert.are.equal(tribute, build.calcsTab.mainOutput.Tribute)
	end)

	it("skips jewels in sockets missing from the passive tree", function()
		local spec = build.spec
		local socketNodeId = spec.tree.jewelSlots[1]
		assert.is_not_nil(socketNodeId)

		build.importTab:ImportPassiveTreeAndJewels({
			name = "Unknown Jewel Socket Import Test",
			class = "Witch2",
			league = "Test",
			level = 90,
			jewels = {
				{
					id = "unknown-jewel-socket-test",
					frameType = 1,
					name = "",
					typeLine = "Ruby",
					baseType = "Ruby",
					inventoryId = "PassiveJewels",
					x = #spec.tree.jewelSlots,
					ilvl = 84,
					properties = { },
					explicitMods = { "+10% to Fire Resistance" },
				},
				{
					id = "known-jewel-socket-test",
					frameType = 1,
					name = "",
					typeLine = "Ruby",
					baseType = "Ruby",
					inventoryId = "PassiveJewels",
					x = 0,
					ilvl = 84,
					properties = { },
					explicitMods = { "+10% to Fire Resistance" },
				},
			},
			passives = {
				hashes = { },
				specialisations = { },
				skill_overrides = { },
				jewel_data = { },
				quest_stats = { },
			},
		})

		local importedJewel = build.itemsTab.items[spec.jewels[socketNodeId]]
		assert.is_not_nil(importedJewel)
		assert.are.equals("known-jewel-socket-test", importedJewel.uniqueID)
		for _, item in pairs(build.itemsTab.items) do
			assert.are_not.equals("unknown-jewel-socket-test", item.uniqueID)
		end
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
			baseType = "Runeforged Sentinel Greathelm",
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

	it("keeps the radius prefix and separate lines of Time-Lost jewel mods", function()
		build.importTab:ImportItem({
			id = "time-lost-jewel-test",
			frameType = 2,
			name = "Loath Bliss",
			typeLine = "Time-Lost Emerald",
			inventoryId = "PassiveJewels",
			x = 0,
			ilvl = 80,
			properties = { { name = "Radius", values = { { "Small", 0 } } } },
			mods = {
				explicit = {
					{ id = "JewelRadiusPoisonDamage", stats = { ["base_poison_effect_+%"] = 6 } },
					{ id = "JewelRadiusHazardRearmChance", stats = { ["hazard_rearm_surpassing_%_chance"] = 3 } },
					{ id = "JewelRadiusNotableEffectNew", stats = { ["local_jewel_notable_passive_in_radius_effect_+%"] = 22 } },
				},
			},
		})
		local _, jewel = next(build.itemsTab.items)
		local lines = { }
		for _, modLine in ipairs(jewel.explicitModLines) do
			lines[itemLib.formatModLine(modLine):gsub("%^x%x%x%x%x%x%x", "")] = true
		end
		assert.are.same({
			["Notable Passive Skills in Radius also grant 6% increased Magnitude of Poison you inflict"] = true,
			["Notable Passive Skills in Radius also grant Hazards have 3% Surpassing Chance to Rearm"] = true,
			["22% increased Effect of Notable Passive Skills in Radius"] = true,
		}, lines)
		-- The mods are recognised as affixes that can be recrafted
		assert.are.equals("JewelRadiusPoisonDamage", jewel.prefixes[1].modId)
		assert.are.equals("JewelRadiusHazardRearmChance", jewel.suffixes[1].modId)

		-- An unsupported line must not be combined with the effect line below it
		assert.is_nil((modLib.parseMod("Unsupported line 22% increased Effect of Notable Passive Skills in Radius")))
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

	it("keeps the mod tags of Transcendent Limbs", function()
		build.importTab:ImportItem({
			id = "limb-test",
			frameType = 0,
			name = "",
			typeLine = "Decrepifying Arm",
			baseType = "Decrepifying Arm",
			inventoryId = "IncursionArmLeft",
			ilvl = 80,
			implicitMods = { "15% increased Curse Magnitudes" },
			mods = {
				implicit = {
					{ id = "IncursionLimb", stats = { has_incursion_limb = 1 } },
					{ id = "IncursionArm4", stats = { ["curse_effect_+%"] = 15 } },
				},
			},
		})
		local arm = build.itemsTab.items[build.itemsTab.slots["Arm 2"].selItemId]
		assert.are.same({ "caster", "curse" }, arm.implicitModLines[1].modTags)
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

	it("imports Boss's Faces Broken", function()
		build.importTab:ImportQuestRewardConfig({ "58 [BrokenFace|Broken Boss Faces]" })

		assert.is_nil(build.configTab.input.configBossFaceBroken)
		assert.are.equals(58, build.configTab.placeholder.configBossFaceBroken)
		runCallback("OnFrame")
		assert.is_false(build.configTab.varControls.configBossFaceBroken.shown())
	end)
end)

describe("HeadlessWrapper loadBuildFromJSON", function()
	local dkjson = require("dkjson")

	local function makeCharacterPayload()
		return {
			name = "HeadlessTestChar",
			class = "Witch",
			league = "Standard",
			level = 80,
			jewels = {},
			passives = {
				hashes = {},
				specialisations = {},
				skill_overrides = {},
				jewel_data = {},
				quest_stats = {},
			},
			equipment = {
				{
					id = "test-wand-1",
					frameType = 0,
					name = "",
					typeLine = "Attuned Wand",
					baseType = "Attuned Wand",
					inventoryId = "Weapon",
					ilvl = 80,
					properties = {},
				},
			},
			skills = {},
		}
	end

	before_each(function()
		newBuild()
	end)

	it("unwraps an official PoE API character envelope", function()
		local payload = dkjson.encode({ character = makeCharacterPayload() })

		loadBuildFromJSON(payload)
		runCallback("OnFrame")

		assert.are.equals(80, build.characterLevel)
		assert.are.equals("Witch", build.spec.curClassName)
		assert.is_not_equal(0, build.itemsTab.slots["Weapon 1"].selItemId)
	end)

	it("still accepts an unwrapped character payload", function()
		local payload = dkjson.encode(makeCharacterPayload())

		loadBuildFromJSON(payload)
		runCallback("OnFrame")

		assert.are.equals(80, build.characterLevel)
		assert.are.equals("Witch", build.spec.curClassName)
		assert.is_not_equal(0, build.itemsTab.slots["Weapon 1"].selItemId)
	end)

	it("imports passives and builds output before importing items and skills", function()
		local calls = {}
		local importProto = getmetatable(build.importTab).__index
		local calcsProto = getmetatable(build.calcsTab).__index
		local origPassives = importProto.ImportPassiveTreeAndJewels
		local origBuildOutput = calcsProto.BuildOutput
		local origItems = importProto.ImportItemsAndSkills

		finally(function()
			importProto.ImportPassiveTreeAndJewels = origPassives
			calcsProto.BuildOutput = origBuildOutput
			importProto.ImportItemsAndSkills = origItems
		end)

		importProto.ImportPassiveTreeAndJewels = function(self, ...)
			table.insert(calls, "passives")
			return origPassives(self, ...)
		end
		calcsProto.BuildOutput = function(self, ...)
			if #calls > 0 and calls[#calls] == "passives" then
				table.insert(calls, "buildOutput")
			end
			return origBuildOutput(self, ...)
		end
		importProto.ImportItemsAndSkills = function(self, ...)
			table.insert(calls, "items")
			return origItems(self, ...)
		end

		loadBuildFromJSON(dkjson.encode({ character = makeCharacterPayload() }))

		assert.are.same({ "passives", "buildOutput", "items" }, calls)
	end)
end)
