describe("TestShadowCoinsPassives", function()
	before_each(function()
		newBuild()
	end)

	local function recalculate()
		build.buildFlag = true
		runCallback("OnFrame")
	end

	local function equipItem(rawText, slotName)
		local item = new("Item"):Item(rawText)
		build.itemsTab:AddItem(item, true)
		build.itemsTab.slots[slotName]:SetSelItemId(item.id)
		recalculate()
		return item
	end

	it("joins multiline csd tooltip wraps cleanly while preserving separate modifier lines", function()
		assert.is_nil(data.itemBases["Metadata/Items/Weapons/OneHandWeapons/Daggers/FourDagger8"].implicit:find("\n", 1, true))
		assert.are.equals("Allies in your Presence gain added Attack Damage equal to (10-12)% of your main hand Weapon's damage", data.itemMods["Prospero's Coin"]["AssassinCoinWatchHowIDoIt1"][1])
		assert.are.equals("Prevent +5% of Damage from Deflected Hits if you've Deflected no Hits Recently", data.itemMods.Runes["Carved Cunning"]["body armour"][1])

		-- Exercise Export/statdesc.lua joinWrappedStatLines directly on both wraps and intentionally separate lines
		local env = setmetatable({
			sanitiseText = function(s) return s end,
		}, { __index = _G })
		local chunk = assert(loadfile("Export/statdesc.lua"))
		setfenv(chunk, env)
		chunk()

		local wrapped1 = env.joinWrappedStatLines("Ambushing Hits with this Weapon inflict Corrupted Blood on\\nHit equal to (21-37)% of Damage dealt")
		assert.are.equals(1, #wrapped1)
		assert.are.equals("Ambushing Hits with this Weapon inflict Corrupted Blood on Hit equal to (21-37)% of Damage dealt", wrapped1[1])

		local wrapped2 = env.joinWrappedStatLines("Prevent +5% of Damage from Deflected Hits if you've\\nDeflected no Hits Recently")
		assert.are.equals(1, #wrapped2)
		assert.are.equals("Prevent +5% of Damage from Deflected Hits if you've Deflected no Hits Recently", wrapped2[1])

		local separate1 = env.joinWrappedStatLines("+10 to Strength\\n+20 to Dexterity\\n15% increased Attack Speed")
		assert.are.equals(3, #separate1)
		assert.are.equals("+10 to Strength", separate1[1])
		assert.are.equals("+20 to Dexterity", separate1[2])
		assert.are.equals("15% increased Attack Speed", separate1[3])

		local separate2 = env.joinWrappedStatLines("Copy a random Modifier from each enemy in your Presence when\\nyou Shapeshift to an Animal form\\nModifiers gained this way are lost after 20 seconds")
		assert.are.equals(2, #separate2)
		assert.are.equals("Copy a random Modifier from each enemy in your Presence when you Shapeshift to an Animal form", separate2[1])
		assert.are.equals("Modifiers gained this way are lost after 20 seconds", separate2[2])

		local separate3 = env.joinWrappedStatLines("Grants Skill: Shrapnel Trap\\nGrants Skill: Level 20 Conduit\\nPassives in radius also grant 5% increased Damage")
		assert.are.equals(3, #separate3)
	end)

	it("exports the 4 missing Shadow Dagger secondary statSets in act_int.lua", function()
		assert.True(#data.skills["ViperStrikePlayer"].statSets >= 2)
		assert.True(#data.skills["ShadowAssaultPlayer"].statSets >= 2)
		assert.True(#data.skills["BladeOfNightPlayer"].statSets >= 2)
		assert.True(#data.skills["PestilentVolleyPlayer"].statSets >= 2)
	end)

	it("parses Weak Points (36479) and Prospero's Coin modifiers cleanly without broken mappings", function()
		local weakPoints = build.spec.tree.nodes[36479]
		assert.is_not_nil(weakPoints)
		for _, line in ipairs(weakPoints.sd or {}) do
			local _, extra = modLib.parseMod(line)
			assert.is_nil(extra, "Unparsed remainder on Weak Points line: " .. line .. " -> " .. tostring(extra))
		end

		local sampleLines = {
			"Prevent +5% of Damage from Deflected Hits if you've Deflected no Hits Recently",
			"10% increased Attack Speed if you've inflicted a Damaging Ailment in the past 8 seconds",
			"10% increased Attack Speed if your Hits have Extracted Impale in the past 8 seconds",
			"Dagger Skills have 25% chance to double number of Projectiles fired",
			"Prevent +15% of Damage from Deflected Critical Hits",
		}
		for _, line in ipairs(sampleLines) do
			local mods, extra = modLib.parseMod(line)
			assert.is_nil(extra, "Unexpected extra on: " .. line .. " -> " .. tostring(extra))
			assert.True(mods and #mods > 0, "Expected parsed mod for: " .. line)
		end

		-- Missing Unreserved Life must NOT be misparsed as absolute LifeUnreserved (would grant +2000% at full life)
		build.configTab.input.customMods = ""
		build.configTab:BuildModList()
		recalculate()
		local baseLifeRec = build.calcsTab.mainOutput.LifeRecoveryRateMod or 1
		build.configTab.input.customMods = "10% increased Life Recovery rate per 5% missing Unreserved Life"
		build.configTab:BuildModList()
		recalculate()
		assert.are.near(baseLifeRec, build.calcsTab.mainOutput.LifeRecoveryRateMod or 1, 1e-4)

		-- Elemental Skill Limit must NOT grant AdditionalCooldownUses to Fire cooldown skills
		newBuild()
		equipItem("Rarity: NORMAL\nBasket Trap", "Weapon 1")
		build.skillsTab:PasteSocketGroup("Fire Trap 20/0  1")
		local sgIdx = #build.skillsTab.socketGroupList
		build.mainSocketGroup = sgIdx
		recalculate()
		local sg = build.skillsTab.socketGroupList[sgIdx]
		for idx, disp in ipairs(sg.displaySkillList or {}) do
			if disp.activeEffect.grantedEffect.id == "FireTrapThrowPlayer" then
				sg.mainActiveSkill = idx
				break
			end
		end
		recalculate()
		local baseUses = build.calcsTab.mainOutput.StoredUses
		build.configTab.input.customMods = "+1 to Limit for Fire Skills"
		build.configTab:BuildModList()
		recalculate()
		assert.are.equals(baseUses, build.calcsTab.mainOutput.StoredUses)
	end)

	it("scales Sharpened Storm actual calculated ProjectileCount on Dagger skills only", function()
		equipItem("Rarity: NORMAL\nCinquedea", "Weapon 1")
		build.skillsTab:PasteSocketGroup("Pestilent Volley 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		recalculate()
		local baseProj = build.calcsTab.mainOutput.ProjectileCount
		assert.are.equals(6, baseProj)

		build.configTab.input.customMods = "Dagger Skills have 50% chance to double number of Projectiles fired"
		build.configTab:BuildModList()
		recalculate()
		assert.are.near(9, build.calcsTab.mainOutput.ProjectileCount, 1e-4)

		build.configTab.input.customMods = "Dagger Skills have 100% chance to double number of Projectiles fired"
		build.configTab:BuildModList()
		recalculate()
		assert.are.near(12, build.calcsTab.mainOutput.ProjectileCount, 1e-4)

		-- Skills that explicitly prevent additional projectiles must remain pinned to 1
		build.configTab.input.customMods = "Dagger Skills have 100% chance to double number of Projectiles fired\nCannot Fire additional Projectiles"
		build.configTab:BuildModList()
		recalculate()
		if build.calcsTab.mainEnv.player.mainSkill.skillModList:Flag(build.calcsTab.mainEnv.player.mainSkill.skillCfg, "NoAdditionalProjectiles") then
			assert.are.equals(1, build.calcsTab.mainOutput.ProjectileCount)
		end

		-- Non-Dagger projectile skill must be unaffected
		build.configTab.input.customMods = "Dagger Skills have 100% chance to double number of Projectiles fired"
		build.configTab:BuildModList()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		recalculate()
		local fbWithMod = build.calcsTab.mainOutput.ProjectileCount
		build.configTab.input.customMods = ""
		build.configTab:BuildModList()
		recalculate()
		assert.are.near(build.calcsTab.mainOutput.ProjectileCount, fbWithMod, 1e-4)
	end)

	it("scales Brush Off actual calculated EHP only when enemy can critically hit and player can deflect", function()
		local function calcEhp(enemyCrit, deflectRating, brushOff)
			newBuild()
			build.configTab.input.enemyCritChance = enemyCrit
			build.configTab.input.enemyCritDamage = 100
			local lines = {}
			if deflectRating > 0 then
				table.insert(lines, "+" .. deflectRating .. " to Deflection Rating")
			end
			if brushOff then
				table.insert(lines, "Prevent +25% of Damage from Deflected Critical Hits")
			end
			build.configTab.input.customMods = table.concat(lines, "\n")
			build.configTab:BuildModList()
			recalculate()
			return build.calcsTab.mainOutput.TotalEHP, build.calcsTab.mainOutput.DeflectChance
		end

		-- 0% enemy crit chance: Brush Off must provide zero EHP benefit
		local ehp0Base, dc0 = calcEhp(0, 2000, false)
		local ehp0Brush = calcEhp(0, 2000, true)
		assert.True(dc0 > 0)
		assert.are.near(ehp0Base, ehp0Brush, 1e-2)

		-- 100% enemy crit chance: Brush Off must strictly increase EHP
		local ehp100Base = calcEhp(100, 2000, false)
		local ehp100Brush = calcEhp(100, 2000, true)
		assert.True(ehp100Brush > ehp100Base, "Expected Brush Off to increase EHP at 100% enemy crit")

		-- Partial (50%) enemy crit chance: Brush Off gain must be strictly between 0 and full 100% crit gain
		local ehp50Base = calcEhp(50, 2000, false)
		local ehp50Brush = calcEhp(50, 2000, true)
		assert.True(ehp50Brush > ehp50Base, "Expected Brush Off to increase EHP at 50% enemy crit")
		local gain50 = ehp50Brush / ehp50Base
		local gain100 = ehp100Brush / ehp100Base
		assert.True(gain50 > 1 and gain50 < gain100)

		-- 0% deflect chance: Brush Off must have zero effect even at 100% enemy crit
		local ehpNoDeflBase = calcEhp(100, 0, false)
		local ehpNoDeflBrush = calcEhp(100, 0, true)
		assert.are.near(ehpNoDeflBase, ehpNoDeflBrush, 1e-2)
	end)

	it("accumulates and caps per-second Critical Hit Chance using SecondsSinceLastCrit", function()
		equipItem("Rarity: NORMAL\nCinquedea", "Weapon 1")
		build.skillsTab:PasteSocketGroup("Cobra Lash 20/0  1")
		build.mainSocketGroup = #build.skillsTab.socketGroupList
		build.configTab.input.customMods = "Gain 10% increased Critical Hit Chance each second, up to 40%. This Critical Hit Chance is lost whenever you Critically Hit"

		local function critIncAt(secs)
			build.configTab.input.multiplierSecondsSinceLastCrit = secs
			build.configTab:BuildModList()
			recalculate()
			local ms = build.calcsTab.mainEnv.player.mainSkill
			return ms.skillModList:Sum("INC", ms.skillCfg, "CritChance")
		end

		local base0 = critIncAt(0)
		assert.are.equals(base0 + 20, critIncAt(2))
		assert.are.equals(base0 + 40, critIncAt(4))
		assert.are.equals(base0 + 40, critIncAt(10))
	end)

	it("caps armed Hazard Critical Damage Bonus by total bonus rather than seconds", function()
		equipItem("Rarity: NORMAL\nWinged Spear", "Weapon 1")
		build.skillsTab:PasteSocketGroup("Spearfield 20/0  1")
		local sgIdx = #build.skillsTab.socketGroupList
		build.mainSocketGroup = sgIdx
		recalculate()
		local sg = build.skillsTab.socketGroupList[sgIdx]
		local spearSkill = sg.displaySkillList[1]
		local spearGe = spearSkill.activeEffect.grantedEffect
		spearSkill.activeEffect.srcInstance.statSet = { [spearGe.id] = 2 }
		build.configTab.input.customMods = "Hazards gain 25% Critical Damage Bonus per second while armed, up to 100%"

		local function critMultIncAt(secs)
			build.configTab.input.multiplierHazardArmedSeconds = secs
			build.configTab:BuildModList()
			recalculate()
			local ms = build.calcsTab.mainEnv.player.mainSkill
			return ms.skillModList:Sum("INC", ms.skillCfg, "CritMultiplier")
		end

		local base0 = critMultIncAt(0)
		assert.are.equals(base0 + 25, critMultIncAt(1))
		assert.are.equals(base0 + 50, critMultIncAt(2))
		assert.are.equals(base0 + 100, critMultIncAt(4))
		assert.are.equals(base0 + 100, critMultIncAt(5))
		assert.are.equals(base0 + 100, critMultIncAt(10))
	end)

	it("applies Trap Stealth Trigger Order rearm to Traps without leaking to non-Trap Hazards", function()
		-- 1. Fire Trap detonation receives 20 / 40 / 60 across 1st / 2nd / 3rd Trap
		equipItem("Rarity: NORMAL\nBasket Trap", "Weapon 1")
		build.skillsTab:PasteSocketGroup("Fire Trap 20/0  1")
		local sgIdx = #build.skillsTab.socketGroupList
		build.mainSocketGroup = sgIdx
		recalculate()
		local sg = build.skillsTab.socketGroupList[sgIdx]
		local detIdx
		for idx, disp in ipairs(sg.displaySkillList or {}) do
			if disp.activeEffect.grantedEffect.id == "FireTrapPlayer" then detIdx = idx end
		end
		assert.is_not_nil(detIdx)
		sg.mainActiveSkill = detIdx

		build.configTab.input.customMods = "First Trap: +20% Surpassing Chance to Rearm\nSecond Trap: +40% Surpassing Chance to Rearm\nThird Trap: +60% Surpassing Chance to Rearm"
		for order, expected in pairs({ ["1"] = 20, ["2"] = 40, ["3"] = 60 }) do
			build.configTab.input.trapStealthTriggerOrder = order
			build.configTab:BuildModList()
			recalculate()
			local ms = build.calcsTab.mainEnv.player.mainSkill
			assert.are.equals(expected, ms.skillModList:Sum("BASE", ms.skillCfg, "HazardRearmChance"))
		end

		-- 2. Spearfield (non-Trap Hazard) must receive 0 from Trap trigger order bonuses
		newBuild()
		equipItem("Rarity: NORMAL\nWinged Spear", "Weapon 1")
		build.skillsTab:PasteSocketGroup("Spearfield 20/0  1")
		sgIdx = #build.skillsTab.socketGroupList
		build.mainSocketGroup = sgIdx
		recalculate()
		sg = build.skillsTab.socketGroupList[sgIdx]
		local spearSkill = sg.displaySkillList[1]
		spearSkill.activeEffect.srcInstance.statSet = { [spearSkill.activeEffect.grantedEffect.id] = 2 }
		build.configTab.input.customMods = "First Trap: +20% Surpassing Chance to Rearm\nSecond Trap: +40% Surpassing Chance to Rearm\nThird Trap: +60% Surpassing Chance to Rearm"
		build.configTab.input.trapStealthTriggerOrder = "3"
		build.configTab:BuildModList()
		recalculate()
		local spearMs = build.calcsTab.mainEnv.player.mainSkill
		assert.are.equals(0, spearMs.skillModList:Sum("BASE", spearMs.skillCfg, "HazardRearmChance"))
	end)

	it("ensures no Prospero's Coin mod contains a raw mid-sentence newline wrap", function()
		local coinMods = data.itemMods["Prospero's Coin"]
		assert.is_not_nil(coinMods)
		local total = 0
		for id, entry in pairs(coinMods) do
			total = total + 1
			for _, line in ipairs(entry) do
				assert.is_nil(line:find("\n", 1, true), "Unexpected newline in Coin mod " .. id .. ": " .. line)
			end
		end
		assert.True(total >= 300)
	end)
end)
