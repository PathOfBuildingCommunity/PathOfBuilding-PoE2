describe("PoE2 Impale", function()
	local input, groups

	local function calculate(uptime)
		input.impaleUptime = uptime or input.impaleUptime
		build.configTab:BuildModList()
		build.buildFlag = true
		runCallback("OnFrame")
		return build.calcsTab.mainOutput
	end

	local function selectSource(group)
		input.impaleSource = getImpaleSourceId(groups[group].displaySkillList[1], build.calcsTab.mainEnv)
	end

	local function equip(slot, itemText)
		local item = new("Item"):Item(itemText)
		build.itemsTab:AddItem(item, true)
		build.itemsTab.slots[slot]:SetSelItemId(item.id)
	end

	before_each(function()
		newBuild()
		build.itemsTab:AddItem(new("Item"):Item("New Item\nSlim Mace"))
		build.skillsTab:PasteSocketGroup("Bonestorm 20/0  1")
		build.skillsTab:PasteSocketGroup("Leap Slam 1/0  1")
		build.mainSocketGroup = 2
		build.calcsTab.input.skill_number = 2
		input, groups = build.configTab.input, build.skillsTab.socketGroupList
		calculate()
		selectSource(1)
	end)

	it("stores Bonestorm's physical hit before armour with its own magnitude", function()
		input.customMods = "Never deal Critical Hits"
		build.mainSocketGroup = 1
		local hit = calculate().PhysicalStoredHitAvg
		build.mainSocketGroup = 2
		input.enemyArmour = 1000
		assert.near(hit * 0.3 * 3, calculate().ImpaleSourceMagnitude, 0.001)
		input.customMods = input.customMods .. "\n100% increased Impale Magnitude\n40% increased Magnitude of Impales inflicted with Spells"
		assert.near(hit * 0.3 * 3 * 2.4, calculate().ImpaleSourceMagnitude, 0.001)
	end)

	it("weights whole hits after armour and includes the gain once in Full DPS", function()
		groups[2].includeInFullDPS = true
		input.enemyArmour = 1000
		local function slam(chance, uptime)
			input.customMods = "Never deal Critical Hits\n" .. chance .. "% Surpassing chance to extract an additional Impale"
			return calculate(uptime)
		end
		local base = slam(0, 0)
		local one, two, three = slam(0, 100).TotalDPS, slam(100, 100).TotalDPS, slam(200, 100).TotalDPS
		assert.is_true(base.TotalDPS < one and one < two and two < three)
		local function check(chance, uptime, count, dps)
			local out = slam(chance, uptime)
			assert.are.equal(count, out.ImpalesPerHit)
			assert.near(dps, out.TotalDPS, 0.001)
			assert.near(dps, out.FullDPS, 0.001)
			assert.near(dps - base.TotalDPS, out.ImpaleExtractDPS, 0.001)
			assert.near(base.MainHand.PhysicalStoredHitAvg + out.ImpaleSourceMagnitude * count, out.MainHand.PhysicalStoredHitAvg, 0.001)
		end
		check(50, 50, 0.75, base.TotalDPS / 2 + (one + two) / 4)
		check(150, 100, 2.5, (two + three) / 2)
		input.impaleExtractionCount = 1
		check(150, 50, 0.5, (base.TotalDPS + one) / 2)
		check(150, 100, 1, one)
		input.impaleExtractionCount = 0
		check(150, 100, 0, base.TotalDPS)
	end)

	it("extracts Maligaro's Workshop Impales as chaos and counts the separate explosion once", function()
		local spec = build.spec
		local infiltrator = spec.tree.ascendNameMap.Infiltrator
		spec:SelectClass(infiltrator.classId)
		spec:SelectAscendClass(infiltrator.ascendClassId)
		spec:AllocNode(spec.nodes[29322])
		assert.is_true(spec.nodes[29322].alloc)
		groups[2].includeInFullDPS = true
		input.enemyArmour = 10000
		input.enemyChaosResist = 25
		input.customMods = "Never deal Critical Hits\n100% increased Chaos Damage\n50% Surpassing chance to extract an additional Impale"
		local base = calculate(0)
		local out = calculate(50)
		assert.are.equal(0.75, out.ImpalesPerHit)
		local stored = out.ImpaleSourceMagnitude * out.ImpalesPerHit
		assert.is_true(stored > 0)
		assert.near(stored, out.MainHand.ChaosStoredHitAvg, 0.001)
		assert.are.equal(base.MainHand.PhysicalHitAverage, out.MainHand.PhysicalHitAverage)
		assert.near(stored * 0.75, out.MainHand.ChaosHitAverage, 0.001)
		assert.near(stored * 0.75 * 0.6, out.ImpaleExplosionDamage, 0.001)
		assert.near(stored * 0.75 * 1.6 * out.HitChance / 100, out.AverageDamage - base.AverageDamage, 0.001)
		assert.near(out.TotalDPS - base.TotalDPS, out.ImpaleExtractDPS, 0.001)
		assert.near(out.TotalDPS, out.FullDPS, 0.001)
		assert.matches("Spectral Impale explosion", build.calcsTab.calcsEnv.player.breakdown.ImpaleAddedDamage[2])
		input.customMods = input.customMods .. "\nDeal no Chaos Damage"
		assert.are.equal(0, calculate().ImpaleExtractDPS)
	end)

	it("only the Stealth part of Ethereal Knives stores Spectral Impales without dealing a hit", function()
		equip("Weapon 1", "New Item\nGlass Shank")
		calculate()
		build.skillsTab:PasteSocketGroup("Ethereal Knives 20/0  1")
		local knives = #groups
		build.skillsTab:PasteSocketGroup("Dart Traps 20/0  1")
		local traps = #groups
		build.mainSocketGroup = knives
		groups[knives].gemList[1].statSet = { EtherealKnivesPlayer = 2 }
		input.customMods = "Never deal Critical Hits"
		local source = calculate()
		assert.are.equal(0, source.TotalDPS)
		assert.is_true(source.MainHand.PhysicalStoredHitAvg > 0)
		assert.near(source.MainHand.PhysicalStoredHitAvg * 0.3, source.ImpaleStoredDamage, 0.001)
		build.mainSocketGroup = traps
		local skill = groups[knives].displaySkillList[1]
		input.impaleSource = getImpaleSourceId(skill, build.calcsTab.mainEnv, 2)
		local darts = calculate()
		assert.are.equal("Dart Traps", build.calcsTab.mainEnv.player.mainSkill.activeEffect.grantedEffect.name)
		assert.near(source.ImpaleStoredDamage, darts.ImpaleSourceMagnitude, 0.001)
		assert.near(source.ImpaleStoredDamage * 1.6, darts.ImpaleAddedDamage, 0.001)
		selectSource(knives)
		input.enemyArmour = 0
		local normal = calculate()
		assert.is_true(normal.ImpaleSourceMagnitude > 0)
		assert.near(normal.ImpaleSourceMagnitude, normal.ImpaleAddedDamage, 0.001)
		assert.are.equal(0, normal.MainHand.ChaosStoredHitAvg)
	end)

	it("applies negative physical reduction and damage taken once", function()
		input.enemyArmour = 0
		input.conditionEnemyCrushed = true
		input.customMods = "Nearby Enemies take 20% increased Physical Damage"
		local out = calculate()
		assert.near(out.ImpaleSourceMagnitude * 1.2 * 1.15, out.ImpaleAddedDamage, 0.001)
	end)

	it("shows extraction potential in Config and actual extractions in Calcs", function()
		build.skillsTab:PasteSocketGroup("Leap Slam 1/0  1\nExcision 1/0  1")
		build.mainSocketGroup = #groups
		build.calcsTab.input.skill_number = #groups
		build.itemsTab:AddItem(new("Item"):Item("New Item\nGold Ring\n+50% Surpassing chance to extract an additional Impale"))
		assert.are.equal(2.5, calculate().ImpalesPerHit)
		local control = build.configTab.varControls.impaleExtractionCount
		control:SetText("0", true)
		assert.are.equal(0, calculate().ImpalesPerHit)
		assert.matches("up to 0 per hit", build.calcsTab.calcsEnv.player.breakdown.ImpalesPerHit[1])
		control:SetText("1", true)
		assert.are.equal(0, calculate(0).ImpalesPerHit)
		local tooltip = StripEscapes(control.tooltipText())
		assert.matches("up to 3 Impales", tooltip)
		assert.matches("2.50 per landed hit", tooltip, nil, true)
		assert.are.equal(0.5, calculate(50).ImpalesPerHit)
		local player = build.calcsTab.calcsEnv.player
		assert.are.equal(0.5, player.output.ImpalesPerHit)
		for _, key in ipairs({ "ImpaleSourceMagnitude", "ImpalesPerHit", "ImpaleAddedDamage", "ImpaleExtractAverageDamage" }) do
			assert.matches(string.format("%.2f", player.output[key]), table.concat(player.breakdown[key], "\n"), nil, true)
		end
	end)

	it("shows each hand's contribution to Impale chance, application and extraction", function()
		equip("Weapon 1", "New Item\nSlim Mace")
		equip("Weapon 2", "New Item\nSlim Mace\nHits with this Weapon Impale 5 times")
		build.skillsTab:PasteSocketGroup("Leap Slam 1/0  1\nExcision 1/0  1")
		build.mainSocketGroup = #groups
		build.calcsTab.input.skill_number = #groups
		input.customMods = "70% Surpassing chance to extract an additional Impale"
		calculate()
		local player = build.calcsTab.calcsEnv.player
		assert.near(1.35, player.output.ImpalesPerHit, 0.001)
		for stat, values in pairs({
			ImpaleChance = { "0.00%", "50.00%", "0.00%", "100.00%", "50.00%", "50.00%", "50.00%" },
			ImpalesInflictedPerHit = { "0.00", "50.00%", "0.00", "5.00", "50.00%", "2.50", "2.50" },
		}) do
			local actual = { }
			for _, line in ipairs(player.breakdown[stat]) do
				if line ~= "" then
					table.insert(actual, StripEscapes(line):match("^[=x+ ]*([%d.%%]+) %("))
				end
			end
			assert.are.same(values, actual)
		end
		local lines = StripEscapes(table.concat(player.breakdown.ImpalesPerHit, "\n"))
		for _, step in ipairs({ "1.00 (base", "+ 1.00 (Excision)", "+ 0.70 (Surpassing", "= 2.70 (Main Hand", "x 50.00% (Main Hand", "= 1.35 (average" }) do
			assert.matches(step, lines, nil, true)
		end
	end)

	it("caps extractions at the source maximum without granting additional hits", function()
		input.impaleExtractionCount = 99
		assert.are.equal(1, calculate().ImpalesPerHit)
		for _, chance in ipairs({ 1850, 1900, 1950, 2500 }) do
			input.customMods = chance .. "% Surpassing chance to extract an additional Impale"
			assert.near(math.min(1 + chance / 100, 20), calculate().ImpalesPerHit, 0.0001)
		end
		local node = build.spec.nodes[18286]
		node.alloc = true
		build.spec.allocNodes[node.id] = node
		assert.are.equal(22, calculate().ImpalesPerHit)
	end)

	it("identifies support-granted Impale sources by their parent skill", function()
		newBuild()
		input = build.configTab.input
		input.customMods = "Gain 10% of Damage as Extra Physical Damage"
		equip("Weapon 1", "New Item\nSlim Mace\nAdds 100 to 200 Physical Damage\nHits with this Weapon Impale 5 times")
		build.skillsTab:PasteSocketGroup("Leap Slam 10/0  1\nLiving Lightning II 20/0  1")
		build.skillsTab:PasteSocketGroup("Living Lightning II 20/0  1\nEarthquake 10/0  1")
		calculate()
		build.configTab:UpdateImpaleSourceList(true)
		local sources = { }
		for _, entry in ipairs(build.configTab.varControls.impaleSource.list) do
			sources[entry.label] = entry.val
		end
		local slam = sources["Leap Slam - Living Bolt (Attack)"]
		local quake = sources["Earthquake"]
		assert.is_truthy(sources["Leap Slam"])
		assert.is_truthy(slam)
		assert.is_truthy(quake)
		assert.are_not.equal(slam, quake)
		input.impaleSource = slam
		calculate()
		build.configTab:UpdateImpaleSourceList(false)
		assert.are.equal("Leap Slam - Living Bolt (Attack)", build.configTab.varControls.impaleSource:GetSelValueByKey("label"))
		assert.are.equal("Leap Slam - Living Bolt (Attack)", build.calcsTab.calcsEnv.impaleSource.name)
	end)

	it("keeps the same source when unlabeled duplicates move or the active weapon set changes", function()
		local damage = calculate().ImpaleSourceMagnitude
		build.skillsTab:PasteSocketGroup("Bonestorm 1/0  1")
		table.insert(groups, 1, table.remove(groups))
		build.skillsTab.controls.groupList:OnOrderChange(#groups, 1)
		assert.are.equal(damage, calculate().ImpaleSourceMagnitude)
		build.itemsTab.controls.weaponSwap2.onClick()
		assert.are.equal(damage, calculate().ImpaleSourceMagnitude)
		loadBuildFromXML(assert(build:SaveDB("Impale")))
		assert.are.equal(damage, build.calcsTab.mainOutput.ImpaleSourceMagnitude)
	end)

	it("keeps a selected source when re-equipping a weapon moves its default attack", function()
		local slot = build.itemsTab.slots["Weapon 1"]
		local weapon = slot.selItemId
		table.insert(groups, 1, table.remove(groups))
		build.skillsTab.controls.groupList:OnOrderChange(#groups, 1)
		selectSource(2)
		local damage = calculate().ImpaleSourceMagnitude
		slot:SetSelItemId(0)
		calculate()
		slot:SetSelItemId(weapon)
		assert.are.equal(damage, calculate().ImpaleSourceMagnitude)
		assert.are.equal("Bonestorm", groups[1].gemList[1].nameSpec)
	end)

	it("upgrades a saved positional source before its group moves", function()
		local skill = groups[1].displaySkillList[1]
		input.impaleSource = cacheSkillUUID(skill, build.calcsTab.mainEnv).."||"..groups[1].gemList[1].gemId.."|part=2"
		local xml = assert(build:SaveDB("Impale"))
		xml = xml:gsub(' lastSocketGroupId="%d+"', ''):gsub('(<Skill [^>]-)id="%d+"', '%1')
		loadBuildFromXML(xml)
		local damage = build.calcsTab.mainOutput.ImpaleSourceMagnitude
		assert.is_true(damage > 0)
		local list = build.skillsTab.socketGroupList
		table.insert(list, 2, table.remove(list, 1))
		build.skillsTab.controls.groupList:OnOrderChange(1, 2)
		runCallback("OnFrame")
		assert.are.equal(damage, build.calcsTab.mainOutput.ImpaleSourceMagnitude)
	end)

	it("does not attach a missing legacy source to a new group", function()
		input.impaleSource = "Bonestorm_NO_SLOT_1_1_WS1|BonestormPlayer||Metadata/Items/Gems/SkillGemBonestorm"
		groups[1].label = "Different"
		assert.are.equal(0, calculate().ImpaleSourceMagnitude)
		groups[1].label = ""
		assert.are.equal(0, calculate().ImpaleSourceMagnitude)
	end)

	it("keeps a renamed source and saves uptime, zero extractions and enemy stacks", function()
		local damage = calculate().ImpaleSourceMagnitude
		groups[1].label = "Renamed"
		assert.are.equal(damage, calculate().ImpaleSourceMagnitude)
		input.multiplierImpalesOnEnemy = 2
		build.configTab.varControls.impaleExtractionCount:SetText("0", true)
		assert.are.equal(0, calculate(37).ImpalesPerHit)
		loadBuildFromXML(assert(build:SaveDB("Impale")))
		assert.are.equal(0, build.calcsTab.mainOutput.ImpalesPerHit)
		assert.are.equal(2, build.calcsTab.mainEnv.enemyDB:GetMultiplier("ImpaleStacks"))
		build.configTab.varControls.impaleExtractionCount:SetText("", true)
		runCallback("OnFrame")
		assert.near(0.37, build.calcsTab.mainOutput.ImpalesPerHit, 0.0001)
	end)

	it("rejects unavailable sources and hits with no physical damage", function()
		for _, invalid in ipairs({ "", "unknown", 42 }) do
			input.impaleSource = invalid
			assert.are.equal(0, calculate().ImpaleExtractDPS)
		end
		selectSource(1)
		groups[1].enabled = false
		assert.are.equal(0, calculate().ImpaleExtractDPS)
		groups[1].enabled = true
		input.customMods = "100% of Physical Damage Converted to Fire Damage"
		assert.are.equal(0, calculate().ImpaleSourceMagnitude)
	end)

	it("reduces extraction DPS for blocked hits without changing stored damage", function()
		local full = calculate()
		assert.is_true(full.ImpaleExtractDPS > 0)
		input.enemyBlockChance = 50
		local partial = calculate()
		assert.near(full.ImpaleSourceMagnitude, partial.ImpaleSourceMagnitude, 0.001)
		assert.near(full.ImpaleExtractDPS / 2, partial.ImpaleExtractDPS, 0.001)
		input.enemyBlockChance = 100
		assert.are.equal(0, calculate().ImpaleSourceMagnitude)
	end)

	it("stops extracting when the hit would Impale a Frozen enemy", function()
		input.customMods = "Hits Impale Frozen Enemies 5 times"
		assert.are.equal(1, calculate().ImpalesPerHit)
		input.conditionEnemyFrozen = true
		assert.are.equal(0, calculate().ImpalesPerHit)
	end)

	it("allows only non-crits to extract from the same skill's crits", function()
		selectSource(2)
		input.customMods = "Critical Hits Impale\n+10% to critical hit chance"
		local base = calculate(0).MainHand
		local out = calculate(100)
		assert.near(base.PhysicalStoredCritAvg * 0.3, out.ImpaleSourceMagnitude, 0.001)
		assert.near(1 - base.CritChance / 100, out.ImpalesPerHit, 0.0001)
		assert.are.equal(base.PhysicalCritAverage, out.MainHand.PhysicalCritAverage)
		assert.is_true(out.MainHand.PhysicalHitAverage > base.PhysicalHitAverage)
		input.customMods = "Critical Hits Impale\nYour Hits are always Critical Hits"
		assert.are.equal(0, calculate().ImpaleExtractDPS)
		assert.is_falsy((build.calcsTab:CheckFlag({ flag = "impaleExtract" })))
	end)

	it("weights each weapon's extraction by its own accuracy", function()
		equip("Weapon 1", "New Item\nSlim Mace\nHits with this Weapon Impale 5 times\nHits can't be Evaded")
		equip("Weapon 2", "New Item\nSlim Mace\nExtracts an additional Impale on Hit")
		input.enemyEvasion = 1000
		input.customMods = "Never deal Critical Hits"
		selectSource(2)
		local base = calculate(0)
		local out = calculate(100)
		local mh, oh = out.MainHand, out.OffHand
		assert.is_true(mh.HitChance > oh.HitChance and oh.HitChance > 0)
		assert.near(mh.PhysicalStoredHitAvg * 0.3, out.ImpaleSourceMagnitude, 0.001)
		assert.are.equal(0, mh.ImpalesPerHit)
		assert.are.equal(2, oh.ImpalesPerHit)
		assert.near(2 * oh.HitChance / (mh.HitChance + oh.HitChance), out.ImpalesPerHit, 0.0001)
		assert.near(out.TotalDPS - base.TotalDPS, out.ImpaleExtractDPS, 0.001)

		input.customMods = input.customMods .. "\nImpales inflicted are Spectral"
		input.enemyChaosResist = 25
		local spectral = calculate(100)
		local chaos = out.ImpaleSourceMagnitude * out.ImpalesPerHit * 0.75
		assert.near(chaos * 0.6, spectral.ImpaleExplosionDamage, 0.001)
		assert.near(chaos * 1.6, spectral.ImpaleAddedDamage, 0.001)
		assert.near(spectral.TotalDPS - base.TotalDPS, spectral.ImpaleExtractDPS, 0.001)
	end)

	it("only permits spells with explicit extraction permission", function()
		build.skillsTab:PasteSocketGroup("Bone Cage 20/0  1")
		build.mainSocketGroup = #groups
		local spell = calculate()
		assert.is_true(spell.TotalDPS > 0)
		assert.are.equal(0, spell.ImpaleExtractDPS)
		build.skillsTab:PasteSocketGroup("Eternal Screams 20/0  1")
		build.mainSocketGroup = #groups
		local base = calculate(0)
		local out = calculate(50)
		assert.are.equal(1.5, out.ImpalesPerHit)
		assert.near(out.AverageDamage - base.AverageDamage, out.ImpaleExtractAverageDamage, 0.001)
	end)

	it("distinguishes Shrapnel Trap sources and only adds an extraction to Freezing Trap's primary hit", function()
		newBuild()
		input, groups = build.configTab.input, build.skillsTab.socketGroupList
		input.customMods = "+100 to Dexterity\n+100 to Intelligence"
		local function trap(slot, base, level)
			equip(slot, "Rarity: Rare\nCustom\n"..base.."\nImplicits: 0\nGrants Skill: Level "..level.." Shrapnel Trap")
		end
		trap("Weapon 1", "Basket Trap", 8)
		trap("Weapon 1 Swap", "Clay Trap", 10)
		build.skillsTab:PasteSocketGroup("Weapon Set: Set 1\nFreezing Trap 10/0  1")
		build.mainSocketGroup = 1
		calculate()
		build.configTab:UpdateImpaleSourceList(true)
		local list = build.configTab.varControls.impaleSource.list
		assert.are_not.equal(list[2].label, list[3].label)
		input.impaleSource = list[2].val
		local first = calculate()
		input.impaleSource = list[3].val
		local second = calculate()
		assert.is_true(second.ImpaleSourceMagnitude > first.ImpaleSourceMagnitude and first.ImpaleSourceMagnitude > 0)
		assert.are.equal(2, second.ImpalesPerHit)
		local slot = build.itemsTab.slots["Weapon 1 Swap"]
		local weapon = slot.selItemId
		slot:SetSelItemId(0)
		assert.are.equal(0, calculate().ImpaleSourceMagnitude)
		slot:SetSelItemId(weapon)
		assert.are.equal(second.ImpaleSourceMagnitude, calculate().ImpaleSourceMagnitude)
		groups[1].gemList[1].statSet = { FreezingTrapPlayer = 2 }
		assert.are.equal(1, calculate().ImpalesPerHit)
		groups[1].mainActiveSkill = 3 -- Throw
		assert.are.equal(0, calculate().ImpalesPerHit)
	end)

	it("refreshes duplicate Impale sources after switching loadouts", function()
		build.skillsTab:PasteSocketGroup("Bonestorm 1/0  1")
		build.viewMode = "CONFIG"
		calculate()
		local source = build.configTab.varControls.impaleSource
		local label = source:GetSelValueByKey("label")
		assert.is_truthy(label:find("#1 - Bonestorm", 1, true))

		build:CopyLoadout("Default", "Copy")
		runCallback("OnFrame")
		assert.are_not.equal(input.impaleSource, build.configTab.input.impaleSource)
		assert.are.equal(label, source:GetSelValueByKey("label"))
		assert.is_true(build.calcsTab.mainOutput.ImpaleSourceMagnitude > 0)
		source:SetSel(1)
		runCallback("OnFrame")
		assert.are.equal("None", source:GetSelValueByKey("label"))

		build:SetActiveLoadout(build:GetLoadoutByName("Default"))
		runCallback("OnFrame")
		assert.are.equal(label, source:GetSelValueByKey("label"))
		assert.are.equal(input.impaleSource, source:GetSelValueByKey("val"))
	end)

	it("defers other Impale parts until the source list opens and keeps the closed selection current", function()
		local tab = build.configTab
		local control = tab.varControls.impaleSource
		input.impaleSource = ""
		calculate()
		local source = spy.on(build.calcsTab.calcs, "buildImpaleSource")
		tab:UpdateControls()
		tab:UpdateImpaleSourceList()
		assert.spy(source).was_not_called()
		tab:UpdateImpaleSourceList(true)
		local list = control.list
		tab:UpdateImpaleSourceList(true)
		source:revert()
		assert.spy(source).was.called()
		assert.is_true(list == control.list)
		control:SetSel(3)
		calculate()
		tab:UpdateImpaleSourceList()
		assert.are.equal("Bonestorm (Explosion)", control:GetSelValueByKey("label"))
		groups[1].enabled = false
		calculate()
		tab:UpdateImpaleSourceList()
		assert.are.equal(colorCodes.NEGATIVE.."Unavailable (reselect)", control:GetSelValueByKey("label"))
	end)

	it("keeps the selected Bonestorm source independent of the sidebar and Calcs", function()
		build.configTab:UpdateImpaleSourceList(true)
		local control = build.configTab.varControls.impaleSource
		assert.are.equal("Bonestorm (Projectile)", control.list[2].label)
		assert.are.equal("Bonestorm (Explosion)", control.list[3].label)
		local projectile = calculate().ImpaleSourceMagnitude
		control:SetSel(3)
		local explosion = calculate().ImpaleSourceMagnitude
		assert.is_true(projectile > explosion and explosion > 0)
		assert.are.equal(explosion, build.calcsTab.calcsOutput.ImpaleSourceMagnitude)

		local gem = groups[1].gemList[1]
		gem.statSet = { BonestormPlayer = 2 }
		gem.statSetCalcs = { BonestormPlayer = 2 }
		control:SetSel(2)
		assert.are.equal(projectile, calculate().ImpaleSourceMagnitude)
		assert.are.equal(projectile, build.calcsTab.calcsOutput.ImpaleSourceMagnitude)
	end)

	it("distinguishes Molten Forge hits and ignores its non-damaging Anvil", function()
		build.skillsTab:PasteSocketGroup("Molten Forge 20/0  1\nImpale 1/0  1")
		calculate()
		build.configTab:UpdateImpaleSourceList(true)
		local list = { }
		for _, source in ipairs(build.configTab.varControls.impaleSource.list) do
			if source.label:match("^Molten Forge") then
				table.insert(list, source)
			end
		end
		assert.are.equal(2, #list)
		assert.are.equal("Molten Forge (Forge Slam)", list[1].label)
		assert.are.equal("Molten Forge (Shockwave)", list[2].label)
		input.impaleSource = list[1].val
		local slam = calculate().ImpaleSourceMagnitude
		input.impaleSource = list[2].val
		local wave = calculate().ImpaleSourceMagnitude
		assert.is_true(slam > wave and wave > 0)
	end)

	it("refreshes Full DPS when the source changes", function()
		groups[2].includeInFullDPS = true
		local base = calculate()
		table.insert(groups[1].gemList, { nameSpec = "Controlled Destruction", level = 1, quality = 0, enabled = true, count = 1, enableGlobal1 = true, enableGlobal2 = true })
		build.skillsTab:ProcessSocketGroup(groups[1])
		assert.is_true(calculate().FullDPS > base.FullDPS)
		groups[1].gemList[1].enabled = false
		assert.near(base.TotalDPS - base.ImpaleExtractDPS, calculate().FullDPS, 0.001)
	end)

	it("calculates the Impale source once for all Full DPS skills and refreshes it for each node", function()
		build.skillsTab:PasteSocketGroup("Leap Slam 1/0  1")
		groups[2].includeInFullDPS = true
		groups[#groups].includeInFullDPS = true
		local base = calculate()
		local calc = build.calcsTab:GetMiscCalculator()
		local source = spy.on(build.calcsTab.calcs, "buildImpaleSource")
		local boosted = calc({ addNodes = { [build.spec.nodes[6008]] = true } }, true, { fullDPSOnly = true })
		local restored = calc({}, true, { fullDPSOnly = true })
		source:revert()
		assert.spy(source).was.called(2)
		assert.near(2 * base.TotalDPS, restored.FullDPS, 0.001)
		assert.is_true(boosted.FullDPS > restored.FullDPS)
	end)

	it("includes source damage and extractions in the hit DPS power report", function()
		calculate(50)
		local calc, base = build.calcsTab:GetMiscCalculator()
		for _, id in ipairs({ 6008, 8246 }) do -- Spell damage and Surpassing chance
			local out = calc({ addNodes = { [build.spec.nodes[id]] = true } }, false, nil, true)
			assert.is_true(out.WithImpaleDPS > base.WithImpaleDPS)
			assert.near(out.TotalDPS - base.TotalDPS, out.WithImpaleDPS - base.WithImpaleDPS, 0.001)
		end
	end)

	it("calculates a triggered source without recursion", function()
		build.skillsTab:PasteSocketGroup("Cast on Critical 20/0  1\nBone Cage 20/0  1")
		input.customMods = "+1000 to Spirit\n+10% to critical hit chance\n100% chance to impale on spell hit"
		groups[#groups].mainActiveSkill = 2
		build.mainSocketGroup = #groups
		assert.is_true(calculate().SkillTriggerRate > 0)
		input.impaleSource = getImpaleSourceId(build.calcsTab.mainEnv.player.mainSkill, build.calcsTab.mainEnv)
		build.mainSocketGroup = 2
		local dps = calculate().ImpaleExtractDPS
		assert.is_true(dps > 0)
		assert.near(dps, calculate().ImpaleExtractDPS, 0.001)
	end)
end)
