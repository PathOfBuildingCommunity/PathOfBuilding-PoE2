describe("TestImportReimport", function()
	local DEFAULT_CHARACTER_LEVEL = 12
	local DEFAULT_ITEM_LEVEL = 10
	local TEST_IMPORT_ITEM_ID = "test-import-item-1"

	before_each(function()
		newBuild()
	end)

	local function makeGemProperties(level)
		return {
			{ name = "Level", values = { { tostring(level), 0 } } },
			{ name = "Quality", values = { { "+0%", 0 } } },
		}
	end

	local function makeGemEntry(support, typeLine, level, socketedItems)
		return {
			support = support,
			typeLine = typeLine,
			properties = makeGemProperties(level),
			socketedItems = socketedItems,
		}
	end

	-- Build a minimal import item so the tests stay focused on state, not fixture noise.
	local function makeImportItem(itemTypeLine, inventoryId, itemId)
		return {
			id = itemId or TEST_IMPORT_ITEM_ID,
			frameType = 0,
			name = "",
			typeLine = itemTypeLine,
			baseType = itemTypeLine,
			inventoryId = inventoryId,
			ilvl = DEFAULT_ITEM_LEVEL,
			properties = {},
		}
	end

	-- Build a minimal import payload so the tests stay focused on state, not fixture noise.
	local function buildImportPayload(items, skills)
		return {
			level = DEFAULT_CHARACTER_LEVEL,
			equipment = items,
			skills = skills,
		}
	end

	local function reimportSkillsWithOptions(itemTypeLine, inventoryId, skills, clearItems)
		build.importTab.controls.charImportItemsClearSkills.state = true
		build.importTab.controls.charImportItemsClearItems.state = clearItems
		build.importTab:ImportItemsAndSkills(buildImportPayload({
			makeImportItem(itemTypeLine, inventoryId),
		}, skills))
		runCallback("OnFrame")
	end

	local function reimportSingleGemWithOptions(itemTypeLine, inventoryId, gemName, clearItems)
		reimportSkillsWithOptions(itemTypeLine, inventoryId, {
			makeGemEntry(false, gemName, 20),
		}, clearItems)
	end

	local function reimportSingleGem(itemTypeLine, inventoryId, gemName)
		reimportSingleGemWithOptions(itemTypeLine, inventoryId, gemName, false)
	end

	local function assertReimportPreservesSkillSubstate(itemTypeLine, inventoryId, gemName, fieldName, fieldValue)
		build.skillsTab:PasteSocketGroup(string.format([[
%s 20/0  1
]], gemName))
		runCallback("OnFrame")

		local socketGroup = build.skillsTab.socketGroupList[1]
		local srcInstance = socketGroup.displaySkillList[1].activeEffect.srcInstance
		srcInstance[fieldName] = fieldValue
		srcInstance[fieldName.."Calcs"] = fieldValue
		build.modFlag = true
		build.buildFlag = true
		runCallback("OnFrame")

		reimportSingleGem(itemTypeLine, inventoryId, gemName)

		socketGroup = build.skillsTab.socketGroupList[1]
		srcInstance = socketGroup.displaySkillList[1].activeEffect.srcInstance
		assert.are.equal(fieldValue, srcInstance[fieldName])
		assert.are.equal(fieldValue, srcInstance[fieldName.."Calcs"])
	end

	it("imports character runes into their Chakra slot", function()
		build.importTab:ImportItem({
			inventoryId = "Chakra",
			x = 2,
			baseType = "Desert Rune",
		})

		assert.are.equals("Desert Rune", build.itemsTab.runeSlots["Body Armour Rune #2"]:GetSelValue().name)
		assert.are.equals("Desert Rune", build.itemsTab.activeItemSet["Body Armour Rune #2"].runeName)
	end)

	it("clears character runes when replacing imported equipment", function()
		local slot = build.itemsTab.runeSlots["Helmet Rune #1"]
		slot:SelByValue("Desert Rune", "name")
		slot.selFunc(slot.selIndex, slot:GetSelValue())
		build.importTab.controls.charImportItemsClearItems.state = true
		build.importTab.controls.charImportItemsClearSkills.state = false

		build.importTab:ImportItemsAndSkills(buildImportPayload({}, {}))

		assert.are.equals("None", slot:GetSelValue().name)
		assert.are.equals("None", build.itemsTab.activeItemSet["Helmet Rune #1"].runeName)
	end)

	it("keeps items used by other item sets when replacing imported equipment", function()
		local itemsTab = build.itemsTab
		build.importTab.controls.charImportItemsClearItems.state = true
		local function import(...)
			build.importTab:ImportItemsAndSkills(buildImportPayload({ ... }, {}))
			runCallback("OnFrame")
		end
		local belt = makeImportItem("Rawhide Belt", "Belt", "test-import-belt")
		local gloves = makeImportItem("Linen Wraps", "Gloves", "test-import-gloves")
		import(belt, gloves)

		local beltId = itemsTab.activeItemSet["Belt"].selItemId
		local glovesId = itemsTab.activeItemSet["Gloves"].selItemId
		local plannedSet = itemsTab:CopyItemSet(itemsTab.activeItemSetId, "Planned")
		plannedSet["Gloves"].selItemId = 0

		-- The character still wears the belt, so both sets share it
		import(belt)
		assert.are.equal(beltId, itemsTab.activeItemSet["Belt"].selItemId)
		assert.are.equal(beltId, plannedSet["Belt"].selItemId)
		-- Only the active set used the gloves
		assert.is_nil(itemsTab.items[glovesId])

		-- The character no longer wears the belt
		import()
		assert.are.equal(0, itemsTab.activeItemSet["Belt"].selItemId)
		assert.are.equal(beltId, plannedSet["Belt"].selItemId)
		assert.is_not_nil(itemsTab.items[beltId])
	end)

	it("preserves full DPS state and manually disabled gems when reimporting items and skills", function()
		build.skillsTab:PasteSocketGroup([[
Slot: Gloves
Dark Effigy 1/0  1
Controlled Destruction 1/0 DISABLED 1
]])
		runCallback("OnFrame")

		local socketGroup = build.skillsTab.socketGroupList[1]
		socketGroup.includeInFullDPS = true
		socketGroup.mainActiveSkill = 2
		runCallback("OnFrame")

		build.importTab.controls.charImportItemsClearSkills.state = true
		build.importTab.controls.charImportItemsClearItems.state = false
		build.importTab:ImportItemsAndSkills(buildImportPayload({
			makeImportItem("Wrapped Cap", "Helm"),
		}, {
			makeGemEntry(false, "Dark Effigy", 2, {
				makeGemEntry(true, "Controlled Destruction", 1),
			}),
		}))
		runCallback("OnFrame")

		socketGroup = build.skillsTab.socketGroupList[1]
		assert.is_true(socketGroup.includeInFullDPS)
		assert.are.equal(2, socketGroup.mainActiveSkill)
		assert.are.equal(2, socketGroup.gemList[1].level)
		assert.is_false(socketGroup.gemList[2].enabled)
	end)

	it("preserves full DPS state and disabled gems when reimporting with deleted equipment", function()
		build.skillsTab:PasteSocketGroup([[
Dark Effigy 1/0  1
Controlled Destruction 1/0 DISABLED 1
]])
		runCallback("OnFrame")

		local socketGroup = build.skillsTab.socketGroupList[1]
		socketGroup.includeInFullDPS = true
		socketGroup.mainActiveSkill = 2
		runCallback("OnFrame")

		reimportSkillsWithOptions("Wrapped Cap", "Helm", {
			makeGemEntry(false, "Dark Effigy", 2, {
				makeGemEntry(true, "Controlled Destruction", 1),
			}),
		}, true)

		socketGroup = build.skillsTab.socketGroupList[1]
		assert.is_true(socketGroup.includeInFullDPS)
		assert.are.equal(2, socketGroup.mainActiveSkill)
		assert.are.equal(2, socketGroup.gemList[1].level)
		assert.is_false(socketGroup.gemList[2].enabled)
	end)

	it("preserves two socket groups when reimporting items and skills", function()
		build.skillsTab:PasteSocketGroup([[
Dark Effigy 1/0  1
Controlled Destruction 1/0 DISABLED 1
]])
		runCallback("OnFrame")

		build.skillsTab:PasteSocketGroup([[
Fireball 20/0  1
]])
		runCallback("OnFrame")

		local darkEffigyGroup = build.skillsTab.socketGroupList[1]
		darkEffigyGroup.includeInFullDPS = true
		darkEffigyGroup.mainActiveSkill = 2
		darkEffigyGroup.set1 = false
		darkEffigyGroup.set3 = false
		local fireballGroup = build.skillsTab.socketGroupList[2]
		fireballGroup.enabled = false
		runCallback("OnFrame")

		build.importTab.controls.charImportItemsClearSkills.state = true
		build.importTab.controls.charImportItemsClearItems.state = false
		build.importTab:ImportItemsAndSkills(buildImportPayload({
			makeImportItem("Wrapped Cap", "Helm", "test-import-item-helmet"),
			makeImportItem("Linen Wraps", "Gloves", "test-import-item-gloves"),
		}, {
			makeGemEntry(false, "Dark Effigy", 1, {
				makeGemEntry(true, "Controlled Destruction", 1),
			}),
			makeGemEntry(false, "Fireball", 20),
		}))
		runCallback("OnFrame")

		local groupsByGem = {}
		for _, socketGroup in ipairs(build.skillsTab.socketGroupList) do
			groupsByGem[socketGroup.gemList[1].nameSpec] = socketGroup
		end

		assert.are.equal(2, #build.skillsTab.socketGroupList)
		assert.is_not_nil(groupsByGem["Dark Effigy"])
		assert.is_not_nil(groupsByGem.Fireball)
		assert.is_true(groupsByGem["Dark Effigy"].includeInFullDPS)
		assert.are.equal(2, groupsByGem["Dark Effigy"].mainActiveSkill)
		assert.is_false(groupsByGem["Dark Effigy"].set1)
		assert.is_true(groupsByGem["Dark Effigy"].set2)
		assert.is_false(groupsByGem["Dark Effigy"].set3)
		assert.is_false(groupsByGem.Fireball.enabled)
	end)

	it("clears the stale socket group selection when reimporting skills", function()
		build.skillsTab:PasteSocketGroup([[
Fireball 20/0  1
]])
		runCallback("OnFrame")

		local oldSocketGroup = build.skillsTab.socketGroupList[1]
		assert.are.equal(oldSocketGroup, build.skillsTab.displayGroup)
		assert.are.equal(oldSocketGroup, build.skillsTab.controls.groupList.selValue)

		reimportSingleGem("Linen Wraps", "Gloves", "Dark Effigy")

		assert.is_nil(build.skillsTab.displayGroup)
		assert.is_nil(build.skillsTab.controls.groupList.selIndex)
		assert.is_nil(build.skillsTab.controls.groupList.selValue)
		assert.are_not.equal(oldSocketGroup, build.skillsTab.socketGroupList[1])
	end)

	it("reports unrecognised skills and supports instead of silently skipping them", function()
		local initialPopupCount = #main.popups
		reimportSkillsWithOptions("Linen Wraps", "Gloves", {
			makeGemEntry(false, "Unknown Test Skill", 20, {
				makeGemEntry(true, "Controlled Destruction", 20),
				makeGemEntry(true, "Brutality II", 20),
			}),
			makeGemEntry(false, "Fireball", 20, {
				makeGemEntry(true, "Unknown Test Support", 20),
			}),
		}, false)

		assert.are.equal(1, #build.skillsTab.socketGroupList)
		assert.are.equal(1, #build.skillsTab.socketGroupList[1].gemList)
		assert.are.equal("Fireball", build.skillsTab.socketGroupList[1].gemList[1].nameSpec)
		assert.is_truthy(build.importTab.charImportStatus:find("2 unrecognised gems were skipped", 1, true))

		assert.are.equal(initialPopupCount + 1, #main.popups)
		local popupLines = { }
		for _, control in ipairs(main.popups[1].controls) do
			table.insert(popupLines, control.label)
		end
		assert.is_truthy(table.concat(popupLines, "\n"):find("Unknown Test Skill (and 2 socketed supports)\nUnknown Test Support", 1, true))
		while #main.popups > initialPopupCount do
			main:ClosePopup()
		end
	end)

	it("keeps the success status when every imported gem is recognised", function()
		local initialPopupCount = #main.popups
		reimportSingleGem("Linen Wraps", "Gloves", "Fireball")

		assert.are.equal(1, #build.skillsTab.socketGroupList)
		assert.is_truthy(build.importTab.charImportStatus:find("successfully imported", 1, true))
		assert.are.equal(initialPopupCount, #main.popups)
	end)

	it("imports item socketed jewels using jewel socket order instead of raw socket index", function()
		build.importTab.controls.charImportItemsClearItems.state = true
		build.importTab.controls.charImportItemsClearSkills.state = true

		local gloves = makeImportItem("Linen Wraps", "Gloves", "test-import-gloves")
		gloves.sockets = {
			{ type = "rune" },
			{ type = "jewel" },
		}
		gloves.socketedItems = {
			{ baseType = "Greater Rune of Nobility" },
			{
				id = "test-import-jewel",
				frameType = 2,
				name = "Vivid Ornament",
				typeLine = "Sapphire",
				baseType = "Sapphire",
				inventoryId = "PassiveJewels",
				ilvl = DEFAULT_ITEM_LEVEL,
				properties = {},
				socket = 1,
			},
		}

		build.importTab:ImportItemsAndSkills(buildImportPayload({ gloves }, {}))
		runCallback("OnFrame")

		local socketedJewel = build.itemsTab.items[build.itemsTab.slots["Gloves Jewel Socket 1"].selItemId]
		assert.is_not_nil(socketedJewel)
		assert.are.equal("test-import-jewel", socketedJewel.uniqueID)
		assert.are.equal(0, build.itemsTab.slots["Gloves Jewel Socket 2"].selItemId)
	end)

	it("resolves imported default attack variants from equipment when weapon requirements are absent", function()
		for _, case in ipairs({
			{ false, false, "1HMace" }, -- Unarmed Facebreaker fallback
			{ "Wooden Club", false, "1HMace" },
			{ "Wooden Club", "Splintered Tower Shield", "1HMace" },
			{ "Wooden Club", "Wooden Club", "MaceMace" },
			{ "Ironwood Greathammer", false, "2HMace" },
			{ "Hardwood Spear", false, "Spear", "Spear Stab" },
			{ "Hardwood Spear", "Leather Buckler", "SpearOffHand", "Spear Stab" },
			{ "Hardwood Spear", "Splintered Tower Shield", "SpearOffHand", "Spear Stab" },
			{ "Hardwood Spear", "Leather Buckler", "SpearOffHand", "Spear Stab", true },
		}) do
			newBuild()
			local equipment = { }
			if case[5] then table.insert(equipment, makeImportItem("Crude Bow", "Weapon", "bow")) end
			if case[1] then table.insert(equipment, makeImportItem(case[1], case[5] and "Weapon2" or "Weapon", "main-hand")) end
			if case[2] then table.insert(equipment, makeImportItem(case[2], case[5] and "Offhand2" or "Offhand", "off-hand")) end
			local skill = makeGemEntry(false, case[4] or "Mace Strike", 1, { makeGemEntry(true, "Minion Pact I", 1) })
			build.importTab:ImportItemsAndSkills(buildImportPayload(equipment, { skill }))
			local group = build.skillsTab.socketGroupList[1]
			local shieldSkill = case[2] == "Leather Buckler" and "ParryPlayer" or case[2] == "Splintered Tower Shield" and "ShieldBlockPlayer"
			local expectedGroups = (case[5] and 3 or case[4] and 2 or 1) + (shieldSkill and 1 or 0)
			assert.are.equals(expectedGroups, #build.skillsTab.socketGroupList, case[1] or "Unarmed")
			if shieldSkill then
				local shieldGroup = build.skillsTab.socketGroupList[expectedGroups]
				assert.are.equals(shieldSkill, shieldGroup.gemList[1].skillId)
				assert.are.equals(case[5] and "Weapon 2 Swap" or "Weapon 2", shieldGroup.slot)
			end
			if case[5] then
				assert.are.equals("Default Attack", group.source)
				assert.are.equals("Weapon 1 Swap", group.slot)
			end
			assert.are.equals("Metadata/Items/Gems/SkillGemPlayerDefault" .. case[3], group.gemList[1].gemData.id)
			assert.are.equals(2, #group.gemList)
			assert.are.equals("Minion Pact I", group.gemList[2].nameSpec)
		end
	end)

	it("keeps imported Parry supports on the matching weapon set without duplicating the grant", function()
		local equipment = {
			makeImportItem("Glass Shank", "Weapon", "dagger"),
			makeImportItem("Parrying Dagger", "Offhand", "parrying-dagger"),
			makeImportItem("Balanced Longsword", "Weapon2", "sword"),
		}
		local skills = {
			makeGemEntry(false, "Parry", 1, { makeGemEntry(true, "Minion Pact I", 1) }),
			makeGemEntry(false, "Parry", 1),
		}
		build.importTab:ImportItemsAndSkills(buildImportPayload(equipment, skills))
		runCallback("OnFrame")
		local groups = build.skillsTab.socketGroupList
		assert.are.equals(4, #groups)
		assert.are.equals("ParryDaggerPlayer", groups[1].gemList[1].skillId)
		assert.are.equals("Weapon 2", groups[1].slot)
		assert.are.equals("Minion Pact I", groups[1].gemList[2].nameSpec)
		assert.are.equals("ParrySwordTwoHandPlayer", groups[2].gemList[1].skillId)
		assert.are.equals("Weapon 1 Swap", groups[2].slot)
	end)

	it("matches imported default attacks by weapon requirement before weapon set order", function()
		for _, case in ipairs({
			{ "Parry", "Glass Shank", "Parrying Dagger", "Balanced Longsword", "[Sword|Two Hand Sword]", "ParrySwordTwoHandPlayer", "ParryDaggerPlayer" },
			{ "Mace Strike", "Ironwood Greathammer", false, "Wooden Club", "[Mace|One Hand Mace]", "Melee1HMacePlayer", "Melee2HMacePlayer" },
		}) do
			newBuild()
			local equipment = {
				makeImportItem(case[2], "Weapon", "main"),
				makeImportItem(case[4], "Weapon2", "swap"),
			}
			if case[3] then table.insert(equipment, makeImportItem(case[3], "Offhand", "off")) end
			local swapSkill = makeGemEntry(false, case[1], 1, { makeGemEntry(true, "Minion Pact I", 1) })
			swapSkill.weaponRequirements = { { name = "", values = { { case[5], 0 } } } }
			build.importTab:ImportItemsAndSkills(buildImportPayload(equipment, { swapSkill, makeGemEntry(false, case[1], 1) }))
			runCallback("OnFrame")
			local groups = build.skillsTab.socketGroupList
			assert.are.equals(case[3] and 4 or 2, #groups)
			assert.are.equals(case[6], groups[1].gemList[1].skillId)
			assert.are.equals("Weapon 1 Swap", groups[1].slot)
			assert.are.equals("Minion Pact I", groups[1].gemList[2].nameSpec)
			assert.are.equals(case[7], groups[2].gemList[1].skillId)
		end
	end)

	it("keeps Parry supports on the required shield when both sets grant the same skill ID", function()
		local equipment = {
			makeImportItem("Shortsword", "Weapon", "main"),
			makeImportItem("Leather Buckler", "Offhand", "buckler"),
			makeImportItem("Shortsword", "Weapon2", "swap"),
			makeImportItem("Soaring Targe", "Offhand2", "targe"),
		}
		local targe = makeGemEntry(false, "Parry", 1, { makeGemEntry(true, "Minion Pact I", 1) })
		targe.weaponRequirements = { { name = "", values = { { "Targe", 0 } } } }
		local buckler = makeGemEntry(false, "Parry", 1)
		buckler.weaponRequirements = { { name = "", values = { { "Buckler", 0 } } } }
		build.importTab:ImportItemsAndSkills(buildImportPayload(equipment, { targe, buckler }))
		runCallback("OnFrame")
		local groups = build.skillsTab.socketGroupList
		assert.are.equals(4, #groups)
		assert.are.equals("Weapon 2 Swap", groups[1].slot)
		assert.are.equals("Minion Pact I", groups[1].gemList[2].nameSpec)
		assert.are.equals("Weapon 2", groups[2].slot)
		assert.are.equals(1, #groups[2].gemList)

		-- With identical supports, the weapon set distinguishes the saved settings.
		build.importTab.controls.charImportItemsClearSkills.state = true
		buckler.socketedItems = { makeGemEntry(true, "Minion Pact I", 1) }
		build.importTab:ImportItemsAndSkills(buildImportPayload(equipment, { targe, buckler }))
		runCallback("OnFrame")
		groups[1].gemList[2].enabled = false
		build.mainSocketGroup = 1
		build.importTab:ImportItemsAndSkills(buildImportPayload(equipment, { buckler, targe }))
		runCallback("OnFrame")
		assert.are.equals("Weapon 2 Swap", groups[build.mainSocketGroup].slot)
		assert.is_false(groups[build.mainSocketGroup].gemList[2].enabled)
		assert.is_true(groups[1].gemList[2].enabled)
	end)

	it("moves a disabled Parry with its weapon set on reimport without duplicating it", function()
		local dagger = makeImportItem("Glass Shank", "Weapon", "dagger")
		local offHand = makeImportItem("Parrying Dagger", "Offhand", "parry")
		local sword = makeImportItem("Balanced Longsword", "Weapon2", "sword")
		local parry = makeGemEntry(false, "Parry", 1, { makeGemEntry(true, "Minion Pact I", 1) })
		parry.weaponRequirements = { { name = "", values = { { "Dagger", 0 } } } }
		local payload = buildImportPayload({ dagger, offHand, sword }, { parry, makeGemEntry(false, "Parry", 1) })
		build.importTab.controls.charImportItemsClearSkills.state = true
		build.importTab.controls.charImportItemsClearItems.state = true
		build.importTab:ImportItemsAndSkills(payload)
		runCallback("OnFrame")
		build.skillsTab.socketGroupList[1].enabled = false
		build.mainSocketGroup = 1

		dagger.inventoryId, offHand.inventoryId, sword.inventoryId = "Weapon2", "Offhand2", "Weapon"
		build.importTab:ImportItemsAndSkills(payload)
		runCallback("OnFrame")
		local groups = build.skillsTab.socketGroupList
		assert.are.equals(4, #groups)
		local group = groups[build.mainSocketGroup]
		assert.are.equals("ParryDaggerPlayer", group.gemList[1].skillId)
		assert.are.equals("Weapon 2 Swap", group.slot)
		assert.is_false(group.enabled)
		assert.are.equals("Minion Pact I", group.gemList[2].nameSpec)
	end)

	it("keeps settings on the same Parry variant when reimport reverses the skill order", function()
		local equipment = {
			makeImportItem("Glass Shank", "Weapon", "dagger"),
			makeImportItem("Parrying Dagger", "Offhand", "parry"),
			makeImportItem("Balanced Longsword", "Weapon2", "sword"),
		}
		local dagger = makeGemEntry(false, "Parry", 1)
		dagger.weaponRequirements = { { name = "", values = { { "Dagger", 0 } } } }
		local sword = makeGemEntry(false, "Parry", 1)
		sword.weaponRequirements = { { name = "", values = { { "[Sword|Two Hand Sword]", 0 } } } }
		build.importTab.controls.charImportItemsClearSkills.state = true
		build.importTab:ImportItemsAndSkills(buildImportPayload(equipment, { dagger, sword }))
		runCallback("OnFrame")
		local group = build.skillsTab.socketGroupList[1]
		assert.are.equals("ParryDaggerPlayer", group.gemList[1].skillId)
		group.label = "Dagger"
		group.includeInFullDPS = true
		build.mainSocketGroup = 1

		build.importTab:ImportItemsAndSkills(buildImportPayload(equipment, { sword, dagger }))
		runCallback("OnFrame")
		local groups = build.skillsTab.socketGroupList
		assert.are.equals("ParryDaggerPlayer", groups[build.mainSocketGroup].gemList[1].skillId)
		assert.are.equals("Dagger", groups[build.mainSocketGroup].label)
		assert.is_true(groups[build.mainSocketGroup].includeInFullDPS)
		for _, other in ipairs(groups) do
			if other.gemList[1].skillId == "ParrySwordTwoHandPlayer" then
				assert.are.equals("", other.label)
				assert.is_falsy(other.includeInFullDPS)
			end
		end
	end)

	it("keeps an imported shield equipped with Bringer of Rain and a two-handed mace", function()
		build.importTab.controls.charImportItemsClearItems.state = true
		build.importTab.controls.charImportItemsClearSkills.state = true

		local shield = makeImportItem("Glacial Fortress", "Offhand2", "test-import-shield")
		local weapon = makeImportItem("Ironwood Greathammer", "Weapon2", "test-import-two-handed-mace")
		local helmet = makeImportItem("Decorated Helm", "Helm", "test-import-bringer-of-rain")
		helmet.frameType = 3
		helmet.name = "The Bringer of Rain"
		helmet.mods = {
			explicit = { { id = "UniqueUseTwoHandedWeaponOneHand1", stats = { can_wield_2h_axe_sword_mace_in_one_hand = 1 } } },
		}
		local maceStrike = makeGemEntry(false, "Mace Strike", 20)
		maceStrike.weaponRequirements = {
			{ name = "", values = { { "[Mace|Two Hand Mace]", 0 } } },
		}

		build.importTab:ImportItemsAndSkills(buildImportPayload({ shield, weapon, helmet }, { maceStrike }))

		assert.are_not.equal(0, build.itemsTab.slots["Weapon 1 Swap"].selItemId)
		assert.are_not.equal(0, build.itemsTab.slots["Weapon 2 Swap"].selItemId)
		assert.are.equal("Metadata/Items/Gems/SkillGemPlayerDefault2HMace", build.skillsTab.socketGroupList[1].gemList[1].gemData.id)
	end)

	it("imports level-one Spear Throw entries into auto-levelled default attack groups", function()
		local spear1 = makeImportItem("Soaring Spear", "Weapon", "spear-1")
		local spear2 = makeImportItem("Grand Spear", "Weapon2", "spear-2")
		for _, spear in ipairs({ spear1, spear2 }) do
			spear.grantedSkills = { { name = "Grants Skill", values = { { "Spear Throw", 25 } } } }
		end
		local payload = buildImportPayload({ spear1, spear2 }, {
			makeGemEntry(false, "Spear Throw", 1, { makeGemEntry(true, "Minion Pact I", 1) }),
			makeGemEntry(false, "Spear Throw", 1),
		})
		payload.level = 90
		build.importTab.controls.charImportItemsClearSkills.state = true
		for _ = 1, 2 do
			build.importTab:ImportItemsAndSkills(payload)
			runCallback("OnFrame")
			local groups, supports = 0, 0
			local slots = { }
			for _, group in ipairs(build.skillsTab.socketGroupList) do
				if group.gemList[1].skillId == "SpearThrowPlayer" then
					groups = groups + 1
					supports = supports + #group.gemList - 1
					assert.are.equals("Default Attack", group.source)
					assert.are.equals(20, group.gemList[1].level)
					slots[group.slot] = true
				end
			end
			assert.are.equals(2, groups)
			assert.are.equals(1, supports)
			assert.is_true(slots["Weapon 1"])
			assert.is_true(slots["Weapon 1 Swap"])
		end
	end)

	it("assigns imported skills to their only valid weapon set immediately", function()
		build.importTab.controls.charImportItemsClearItems.state = true
		build.importTab.controls.charImportItemsClearSkills.state = true

		build.importTab:ImportItemsAndSkills(buildImportPayload({
			makeImportItem("Crude Bow", "Weapon", "test-import-bow"),
		}, {
			makeGemEntry(false, "Projected Mirage", 20, {
				makeGemEntry(false, "Ice Shot", 20),
			}),
		}))

		local projectedMirage = build.skillsTab.socketGroupList[1]
		assert.is_true(projectedMirage.set1)
		assert.is_false(projectedMirage.set2)
	end)

	it("attaches imported item-granted skills to their generated source group", function()
		build.importTab.controls.charImportItemsClearItems.state = true
		build.importTab.controls.charImportItemsClearSkills.state = true

		local sceptre = makeImportItem("Stoic Sceptre", "Offhand")
		sceptre.grantedSkills = { { name = "Grants Skill", values = { { "Level 20 Azmerian Wolf", 0 } } } }
		build.importTab:ImportItemsAndSkills(buildImportPayload({ sceptre }, {
			makeGemEntry(false, "Azmerian Wolf", 20, {
				makeGemEntry(true, "Feeding Frenzy II", 1),
			}),
		}))
		runCallback("OnFrame")

		local wolfGroups = { }
		for _, socketGroup in ipairs(build.skillsTab.socketGroupList) do
			if socketGroup.gemList[1] and socketGroup.gemList[1].nameSpec == "Azmerian Wolf" then
				table.insert(wolfGroups, socketGroup)
			end
		end
		assert.are.equal(1, #wolfGroups)
		assert.are.equal("Weapon 2", wolfGroups[1].slot)
		assert.is_not_nil(wolfGroups[1].sourceItem)
		assert.is_true(wolfGroups[1].gemList[1].fromItem)
		assert.are.equal("Feeding Frenzy II", wolfGroups[1].gemList[2].nameSpec)
	end)

	it("imports item-triggered skills with their socketed supports", function()
		build.importTab.controls.charImportItemsClearItems.state = true
		build.importTab.controls.charImportItemsClearSkills.state = true
		local belt = makeImportItem("Plate Belt", "Belt")
		belt.name = "Solerai's Radiance"
		belt.frameType = 3
		belt.grantedSkills = { { name = "Grants Skill", values = { { "Level 19 Blazing Glare", 25 } } } }
		build.importTab:ImportItemsAndSkills(buildImportPayload({ belt }, {
			makeGemEntry(false, "Blazing Glare", 19, {
				makeGemEntry(true, "Cooldown Recovery II", 1),
				makeGemEntry(true, "Elemental Discharge", 1),
				makeGemEntry(true, "Execute III", 1),
				makeGemEntry(true, "Elemental Penetration", 1),
			}),
			makeGemEntry(false, "Spark", 20),
		}))
		runCallback("OnFrame")
		local matches = { }
		for _, group in ipairs(build.skillsTab.socketGroupList) do
			if group.gemList[1] and group.gemList[1].skillId == "BlazingGlarePlayer" then
				table.insert(matches, group)
			end
		end
		assert.are.equal(1, #matches)
		assert.are.equal("Belt", matches[1].slot)
		assert.is_not_nil(matches[1].sourceItem)
		assert.is_true(matches[1].gemList[1].fromItem)
		assert.are.equal(5, #matches[1].gemList)
		assert.are.equal("Cooldown Recovery II", matches[1].gemList[2].nameSpec)
		assert.are.equal("Elemental Discharge", matches[1].gemList[3].nameSpec)
		assert.are.equal("Execute III", matches[1].gemList[4].nameSpec)
		assert.are.equal("Elemental Penetration", matches[1].gemList[5].nameSpec)
		assert.is_falsy(build.importTab.charImportStatus:find("unrecognised", 1, true))
		local spark
		for _, group in ipairs(build.skillsTab.socketGroupList) do
			if group.gemList[1] and group.gemList[1].nameSpec == "Spark" then spark = group end
		end
		assert.is_not_nil(spark)
		assert.is_falsy(spark.gemList[1].fromItem)
	end)

	it("keeps supports on an item-granted Crater separate from Crater support", function()
		local hammer = makeImportItem("Fortified Hammer", "Weapon2")
		hammer.grantedSkills = { { name = "Grants Skill", values = { { "Level 18 Crater", 25 } } } }
		build.importTab:ImportItemsAndSkills(buildImportPayload({ hammer }, {
			makeGemEntry(false, "Crater", 18, { makeGemEntry(true, "Execute III", 1), makeGemEntry(true, "Cooldown Recovery II", 1) }),
			makeGemEntry(false, "Leap Slam", 12, { makeGemEntry(true, "Crater", 1) }),
		}))
		runCallback("OnFrame")

		local crater, slam = unpack(build.skillsTab.socketGroupList)
		assert.are.equal("Weapon 1 Swap", crater.slot)
		assert.are.equal("TriggeredCraterFromEnduranceChargePlayer", crater.gemList[1].skillId)
		assert.are.equal("Execute III", crater.gemList[2].nameSpec)
		assert.are.equal("Cooldown Recovery II", crater.gemList[3].nameSpec)
		assert.are.equal("SupportCraterPlayer", slam.gemList[2].skillId)
	end)

	it("does not import an item-triggered skill without its source item", function()
		build.importTab.controls.charImportItemsClearItems.state = true
		build.importTab.controls.charImportItemsClearSkills.state = true
		build.importTab:ImportItemsAndSkills(buildImportPayload({}, {
			makeGemEntry(false, "Blazing Glare", 19),
		}))
		assert.is_truthy(build.importTab.charImportStatus:find("unrecognised", 1, true))
		main:ClosePopup()
	end)

	it("attaches imported item-granted skills that also exist as skill gems to their source group", function()
		build.importTab.controls.charImportItemsClearItems.state = true
		build.importTab.controls.charImportItemsClearSkills.state = true

		-- Cast on Critical is a normal skill gem, so its granted effect has no fromItem flag.
		local amulet = makeImportItem("Stellar Amulet", "Amulet")
		amulet.explicitMods = { "Grants Skill: Level 18 Cast on Critical" }
		build.importTab:ImportItemsAndSkills(buildImportPayload({ amulet }, {
			makeGemEntry(false, "Cast on Critical", 18, {
				makeGemEntry(false, "Frost Wall", 20),
			}),
			makeGemEntry(false, "Cast on Critical", 20, {
				makeGemEntry(false, "Frost Wall", 20),
			}),
		}))
		runCallback("OnFrame")

		local itemGroups, gemGroups = { }, { }
		for _, socketGroup in ipairs(build.skillsTab.socketGroupList) do
			if socketGroup.gemList[1] and socketGroup.gemList[1].nameSpec == "Cast on Critical" then
				table.insert(socketGroup.slot and itemGroups or gemGroups, socketGroup)
			end
		end
		assert.are.equal(1, #itemGroups)
		assert.are.equal("Amulet", itemGroups[1].slot)
		assert.is_not_nil(itemGroups[1].sourceItem)
		assert.is_true(itemGroups[1].gemList[1].fromItem)
		assert.are.equal(18, itemGroups[1].gemList[1].sourceLevel)
		assert.are.equal("Frost Wall", itemGroups[1].gemList[2].nameSpec)
		assert.are.equal(1, #gemGroups)
		assert.are.equal(20, gemGroups[1].gemList[1].level)
		build.skillsTab:UpdateGlobalGemCountAssignments()
		assert.are.equal(1, GlobalGemAssignments["GemGroupCount"])
	end)

	it("downlevels item-granted skills to meet attribute requirements", function()
		build.importTab.controls.charImportItemsClearItems.state = true
		build.importTab.controls.charImportItemsClearSkills.state = true
		build.configTab.modList:NewMod("Str", "BASE", 98 - build.calcsTab.mainOutput.Str, "Test")
		build.configTab.modList:NewMod("Int", "BASE", 107 - build.calcsTab.mainOutput.Int, "Test")
		local sceptre = makeImportItem("Stoic Sceptre", "Offhand")
		sceptre.grantedSkills = { { name = "Grants Skill", values = { { "Level 19 Discipline", 0 } } } }
		local payload = buildImportPayload({ sceptre }, {
			makeGemEntry(false, "Discipline", 19),
		})
		payload.level = 94
		build.importTab:ImportItemsAndSkills(payload)
		runCallback("OnFrame")

		local discipline = build.skillsTab.socketGroupList[1].gemList[1]
		assert.are.equal(19, discipline.sourceLevel)
		assert.are.equal(18, discipline.level)
	end)

	it("attaches imported auto-levelled tree skills to their generated source group", function()
		build.importTab.controls.charImportItemsClearItems.state = true
		build.importTab.controls.charImportItemsClearSkills.state = true
		build.characterLevel = 94
		local wildProtectorNode = build.spec.nodes[62743]
		wildProtectorNode.alloc = true
		wildProtectorNode.allocMode = 0
		build.spec.allocNodes[wildProtectorNode.id] = wildProtectorNode

		local payload = buildImportPayload({}, {
			makeGemEntry(false, "Wild Protector", 20, {
				makeGemEntry(true, "Feeding Frenzy II", 1),
			}),
		})
		payload.level = 94
		build.importTab:ImportItemsAndSkills(payload)
		runCallback("OnFrame")

		local protectorGroups = { }
		for _, socketGroup in ipairs(build.skillsTab.socketGroupList) do
			if socketGroup.gemList[1] and socketGroup.gemList[1].nameSpec == "Wild Protector" then
				table.insert(protectorGroups, socketGroup)
			end
		end
		assert.are.equal(1, #protectorGroups)
		assert.are.equal(wildProtectorNode, protectorGroups[1].sourceNode)
		assert.is_true(protectorGroups[1].gemList[1].fromTree)
		assert.are.equal(20, protectorGroups[1].gemList[1].level)
		assert.are.equal("Feeding Frenzy II", protectorGroups[1].gemList[2].nameSpec)
	end)

	it("uses unique database and rune levels when importing unique items from account data", function()
		while main.uniqueDB.loading do
			runCallback("OnFrame")
		end

		build.importTab.controls.charImportItemsClearItems.state = true
		build.importTab.controls.charImportItemsClearSkills.state = true

		local body = makeImportItem("Rusted Cuirass", "BodyArmour", "test-import-bramblejack")
		body.frameType = 3
		body.name = "Bramblejack"
		body.requirements = {
			{ name = "Level", values = { { "22", 0 } } },
		}
		build.importTab:ImportItemsAndSkills(buildImportPayload({ body }, {}))
		runCallback("OnFrame")

		local importedItem = build.itemsTab.items[build.itemsTab.slots["Body Armour"].selItemId]
		assert.are.equal("Bramblejack, Rusted Cuirass", importedItem.name)
		assert.are.equal(0, importedItem.requirements.level)

		body.sockets = {
			{ type = "rune" },
		}
		body.socketedItems = {
			{ baseType = "Legacy of Blackbraid" },
		}

		build.importTab:ImportItemsAndSkills(buildImportPayload({ body }, {}))
		runCallback("OnFrame")

		importedItem = build.itemsTab.items[build.itemsTab.slots["Body Armour"].selItemId]
		assert.are.equal(65, importedItem.requirements.level)

		importedItem.runes[1] = "None"
		importedItem:UpdateRunes()
		importedItem:BuildAndParseRaw()
		assert.are.equal(0, importedItem.requirements.level)

		local weapon = makeImportItem("Runemastered Ironhead Spear", "Weapon", "test-import-tyranny's-grip")
		weapon.frameType = 3
		weapon.name = "Tyranny's Grip"
		weapon.sockets = {
			{ type = "rune" },
		}
		weapon.socketedItems = {
			{ baseType = "Legacy of Tyranny's Grip" },
		}

		build.importTab:ImportItemsAndSkills(buildImportPayload({ weapon }, {}))
		runCallback("OnFrame")

		importedItem = build.itemsTab.items[build.itemsTab.slots["Weapon 1"].selItemId]
		assert.are.equal(65, importedItem.requirements.level)

		importedItem.runes[1] = "None"
		importedItem:UpdateRunes()
		importedItem:BuildAndParseRaw()
		assert.are.equal(55, importedItem.requirements.level)
	end)

	it("imports scaled Darkness Enthroned augments from account data without rescaling them", function()
		build.importTab.controls.charImportItemsClearItems.state = true
		build.importTab.controls.charImportItemsClearSkills.state = true

		local belt = makeImportItem("Fine Belt", "Belt", "test-import-darkness-enthroned")
		belt.frameType = 3
		belt.name = "Darkness Enthroned"
		belt.sockets = {
			{ type = "rune" },
			{ type = "rune" },
		}
		belt.socketedItems = {
			{ baseType = "Rune of the Blossom" },
			{ baseType = "Fox Idol" },
		}
		belt.runeMods = {
			"+83 to Spirit",
			"Other Idols socketed in this item gain the benefits of their Bonded modifiers",
			"-1 to Spirit per 2 Levels",
			"Bonded: +8% to Quality of all Skills",
		}
		belt.mods = {
			explicit = {
				{ id = "LocalItemBenefitSocketableAsIfBodyArmourUnique__1", stats = { local_item_benefit_socketable_as_if_body_armour = 1 } },
				{ id = "LocalSocketItemsEffectUnique__1", stats = { ["local_socketed_items_effect_+%"] = 66 } },
			},
		}

		build.importTab:ImportItemsAndSkills(buildImportPayload({ belt }, {}))
		runCallback("OnFrame")

		local importedItem = build.itemsTab.items[build.itemsTab.slots.Belt.selItemId]
		assert.are.same({ "Rune of the Blossom", "Fox Idol" }, importedItem.runes)
		local rawItem = importedItem:BuildRaw()
		assert.is_not_nil(rawItem:match("%+83 to Spirit"))
		assert.is_not_nil(rawItem:match("%-1 to Spirit per 2 Levels"))
		assert.is_not_nil(rawItem:match("Bonded: %+8%% to Quality of all Skills"))

		importedItem:BuildAndParseRaw()
		assert.are.same({ "Rune of the Blossom", "Fox Idol" }, importedItem.runes)
		rawItem = importedItem:BuildRaw()
		assert.is_not_nil(rawItem:match("%+83 to Spirit"))
		assert.is_not_nil(rawItem:match("Bonded: %+8%% to Quality of all Skills"))
	end)

	it("preserves skill part selection when reimporting items and skills", function()
		assertReimportPreservesSkillSubstate("Twig Focus", "Offhand", "Dark Effigy", "skillPart", 2)
	end)

	it("preserves stage count when reimporting items and skills", function()
		assertReimportPreservesSkillSubstate("Withered Wand", "Weapon", "Flameblast", "skillStageCount", 8)
	end)

	it("preserves minion skill when reimporting items and skills", function()
		assertReimportPreservesSkillSubstate("Linen Wraps", "Gloves", "Skeletal Sniper", "skillMinionSkill", 2)
	end)

	it("preserves minion skill stat set when reimporting items and skills", function()
		build.skillsTab:PasteSocketGroup([[
Skeletal Sniper 20/0  1
]])
		runCallback("OnFrame")

		local socketGroup = build.skillsTab.socketGroupList[1]
		local activeEffect = socketGroup.displaySkillList[1].activeEffect
		local grantedEffectId = activeEffect.grantedEffect.id
		local srcInstance = activeEffect.srcInstance
		srcInstance.skillMinionSkill = 2
		srcInstance.skillMinionSkillCalcs = 2
		srcInstance.skillMinionSkillStatSetIndexLookup = { [grantedEffectId] = { [2] = 3 } }
		srcInstance.skillMinionSkillStatSetIndexLookupCalcs = { [grantedEffectId] = { [2] = 2 } }

		reimportSingleGem("Linen Wraps", "Gloves", "Skeletal Sniper")

		socketGroup = build.skillsTab.socketGroupList[1]
		activeEffect = socketGroup.displaySkillList[1].activeEffect
		grantedEffectId = activeEffect.grantedEffect.id
		srcInstance = activeEffect.srcInstance
		assert.are.equal(2, srcInstance.skillMinionSkill)
		assert.are.equal(2, srcInstance.skillMinionSkillCalcs)
		assert.are.equal(3, srcInstance.skillMinionSkillStatSetIndexLookup[grantedEffectId][2])
		assert.are.equal(2, srcInstance.skillMinionSkillStatSetIndexLookupCalcs[grantedEffectId][2])
	end)

	it("preserves active skill stat set when reimporting items and skills", function()
		build.skillsTab:PasteSocketGroup([[
Fireball 20/0  1
]])
		runCallback("OnFrame")

		local socketGroup = build.skillsTab.socketGroupList[1]
		local activeEffect = socketGroup.displaySkillList[1].activeEffect
		local grantedEffectId = activeEffect.grantedEffect.id
		local srcInstance = activeEffect.srcInstance
		srcInstance.statSet = { [grantedEffectId] = 3 }
		srcInstance.statSetCalcs = { [grantedEffectId] = 2 }

		reimportSingleGem("Linen Wraps", "Gloves", "Fireball")

		socketGroup = build.skillsTab.socketGroupList[1]
		activeEffect = socketGroup.displaySkillList[1].activeEffect
		grantedEffectId = activeEffect.grantedEffect.id
		srcInstance = activeEffect.srcInstance
		assert.are.equal(3, srcInstance.statSet[grantedEffectId])
		assert.are.equal(2, srcInstance.statSetCalcs[grantedEffectId])
	end)
end)
