-- Ascendancy notables handled by Modules/Ascendancy.lua and the related calc changes.
describe("Ascendancies", function()
	local function esc(s)
		return (tostring(s):gsub("&", "&amp;"):gsub("<", "&lt;"):gsub(">", "&gt;"):gsub('"', "&quot;"))
	end

	-- Nodes from the class start through the Ascendancy start to the target node.
	local function pathTo(tree, id)
		local target = assert(tree.nodes[id])
		local info = assert(tree.ascendNameMap[target.ascendancyName])
		local start = info.ascendClass.startNodeId
		local todo, prev = { start }, { [start] = true }
		local i = 1
		while todo[i] and not prev[id] do
			for _, nextId in ipairs(tree.nodes[todo[i]].linkedId or {}) do
				if tree.nodes[nextId].ascendancyName == target.ascendancyName and not prev[nextId] then
					prev[nextId] = todo[i]
					table.insert(todo, nextId)
				end
			end
			i = i + 1
		end
		assert(prev[id], "unreachable "..target.dn)
		local nodes = { info.class.startNodeId }
		local cur = id
		while cur ~= true do
			table.insert(nodes, 2, cur)
			cur = prev[cur]
		end
		return nodes, info
	end

	-- Loads a level 80 build with the node allocated, one main skill and optional items/second skill.
	-- opts: config, skill, statSet, items = { { slot, raw, active } }, extra (skill id, not in Full DPS),
	-- gemXml (extra main gem attributes and children), skillsXml (replaces every skill group),
	-- buildXml (children of <Build>)
	local function evaluate(id, opts)
		opts = opts or {}
		local tree = build.spec.tree
		local nodes, info = pathTo(tree, id)
		local classId, ascendId
		for cid, class in pairs(tree.classes) do
			for aid, asc in pairs(class.classes or {}) do
				if asc.name == info.ascendClass.name then classId, ascendId = cid, aid end
			end
		end
		local t = { '<?xml version="1.0" encoding="UTF-8"?>\n<PathOfBuilding2>\n' }
		local function w(s) t[#t + 1] = s end
		w(string.format('<Build level="80" targetVersion="0_1" className="%s" ascendClassName="%s" mainSocketGroup="1" characterLevelAutoMode="false" viewMode="CALCS">%s</Build>\n',
			esc(info.class.name), esc(info.ascendClass.name), opts.buildXml or ""))
		w(string.format('<Tree activeSpec="1"><Spec treeVersion="%s" classId="%d" ascendClassId="%d" secondaryAscendClassId="0" nodes="%s" masteryEffects=""/></Tree>\n',
			latestTreeVersion, classId, ascendId, table.concat(nodes, ",")))
		w('<Items activeItemSet="1">\n')
		for i, item in ipairs(opts.items or {}) do
			w(string.format('<Item id="%d">\n%s\n</Item>\n', i, esc(item.raw)))
		end
		w('<ItemSet id="1" useSecondWeaponSet="false">\n')
		for i, item in ipairs(opts.items or {}) do
			w(string.format('<Slot name="%s" itemId="%d"%s/>\n', esc(item.slot), i, item.active and ' active="true"' or ""))
		end
		w('</ItemSet>\n</Items>\n<Skills activeSkillSet="1" sortGemsByDPS="true"><SkillSet id="1">\n')
		local skill = opts.skill or "FireballPlayer"
		local statSet = opts.statSet and string.format('<StatSetIndex grantedEffect="%s" index="%d"/><StatSetCalcsIndex grantedEffect="%s" index="%d"/>',
			skill, opts.statSet, skill, opts.statSet) or ""
		local gemAttrs, gemChildren = (opts.gemXml or ""):match("^([^<]*)(.*)$")
		w(opts.skillsXml or string.format('<Skill enabled="true" includeInFullDPS="true" mainActiveSkill="1"><Gem skillId="%s" level="18" quality="0" enabled="true" count="1" %s>%s%s</Gem></Skill>\n',
			skill, gemAttrs, statSet, gemChildren))
		if opts.extra then
			w(string.format('<Skill enabled="true" includeInFullDPS="false" mainActiveSkill="1"><Gem skillId="%s" level="1" quality="0" enabled="true" count="1"/></Skill>\n', opts.extra))
		end
		w('</SkillSet></Skills>\n<Config activeConfigSet="1"><ConfigSet id="1">\n')
		for k, v in pairs(opts.config or {}) do
			local kind = type(v) == "boolean" and "boolean" or type(v) == "number" and "number" or "string"
			w(string.format('<Input name="%s" %s="%s"/>\n', esc(k), kind, esc(v)))
		end
		w('</ConfigSet></Config>\n</PathOfBuilding2>\n')
		loadBuildFromXML(table.concat(t), "Ascendancy test")
		assert.is_true(build.spec.allocNodes[id] ~= nil, "allocation failed "..id)
		return build.calcsTab.mainOutput, build.calcsTab.mainEnv
	end

	before_each(function()
		newBuild()
	end)

	it("allocates and evaluates every selectable Ascendancy notable", function()
		local count = 0
		for id, node in pairs(build.spec.tree.nodes) do
			-- Blank Warband slots only take an effect chosen on the parent node.
			local placeholder = node.variantRequirement and not node.variantRequirement.effectId
			if node.ascendancyName and node.sd and not node.isAscendancyStart and not placeholder then
				local out = evaluate(id)
				assert.is_true(out.Life > 0, node.dn)
				assert.is_true(out.AverageHit == out.AverageHit, node.dn.." has NaN damage")
				count = count + 1
			end
		end
		assert.are.equals(476, count, "Update the selectable node count for new tree versions")
	end)

	it("Covenants grant 10% more of their damage type at gem level 1", function()
		local cases = {
			{ "CovenantOfBeidatPlayer", "FireballPlayer", nil, "TotalDPS" },
			{ "CovenantOfGhorrPlayer", "EssenceDrainPlayer", 2, "TotalDot" },
			{ "CovenantOfKtashPlayer", "SummonInfernalHoundPlayer", nil, "FullDPS" },
		}
		for _, c in ipairs(cases) do
			local before = evaluate(17754, { skill = c[2], statSet = c[3] })[c[4]]
			local after = evaluate(17754, { skill = c[2], statSet = c[3], extra = c[1] })[c[4]]
			assert.is_true(before > 0, c[1])
			-- Hit damage is rounded per hit, which moves small hits by about 1%.
			assert.are.near(1.1, after / before, 0.015)
		end
		-- Ghorr only affects damage over time.
		local hit = evaluate(17754, { skill = "EssenceDrainPlayer", statSet = 1 }).TotalDPS
		assert.are.near(hit, evaluate(17754, { skill = "EssenceDrainPlayer", statSet = 1, extra = "CovenantOfGhorrPlayer" }).TotalDPS, 0.0001)
		local _, env = evaluate(17754, { skill = "SummonInfernalHoundPlayer", extra = "CovenantOfKtashPlayer" })
		assert.are.near(1.1, env.minion.modDB:More(nil, "Damage"), 0.0001)
	end)

	it("Enduring Elixirs reports recovery overwritten by early flask reuse", function()
		-- Ultimate Life Flask lasts 3 seconds.
		local items = { { slot = "Flask 1", active = true, raw = "Rarity: NORMAL\nUltimate Life Flask" } }
		local out = evaluate(41619, { items = items })
		assert.are.near(3, out.AscFlaskTime, 0.0001)
		assert.is_nil(out.AscFlaskLost)
		out = evaluate(41619, { items = items, config = { ascFlaskInterval = 2000 } })
		assert.are.near(2, out.AscFlaskTime, 0.0001)
		assert.are.near(1, out.AscFlaskLost, 0.0001)
		out = evaluate(41619, { items = items, config = { ascFlaskInterval = 5000 } })
		assert.are.near(3, out.AscFlaskTime, 0.0001)
		assert.is_true((out.AscFlaskLost or 0) == 0)
	end)

	it("Loyal Pack summons three Infernal Hounds", function()
		local single = evaluate(17754, { skill = "SummonInfernalHoundPlayer" })
		assert.are.equals(1, single.ActiveMinionLimit)
		local singleDPS = single.FullDPS
		local pack = evaluate(10694, { skill = "SummonInfernalHoundPlayer" })
		assert.are.equals(3, pack.ActiveMinionLimit)
		assert.are.near(3 * singleDPS, pack.FullDPS, 0.01)
	end)

	it("Queen's Procession scales with Swarm's Advance stacks", function()
		local ring = { { slot = "Ring 1", raw = "Rarity: RARE\nTest Ring\nIron Ring\n--------\nAdds 100 to 150 Physical Damage to Attacks" } }
		local base = evaluate(38813, { skill = "QueensProcessionReservationPlayer", items = ring, config = { ascSwarmAdvance = 0 } }).AverageHit
		local stacked = evaluate(38813, { skill = "QueensProcessionReservationPlayer", items = ring, config = { ascSwarmAdvance = 50 } }).AverageHit
		assert.is_true(base > 0)
		-- 50 stacks double the hit, give or take rounding.
		assert.are.near(2, stacked / base, 0.02)
	end)

	it("Pyromantic Pact costs more mana for more damage", function()
		local low = evaluate(34419, { config = { pactManaPercent = 0 } })
		local high = evaluate(34419, { config = { pactHighMana = true } })
		assert.is_true(high.ManaCost > low.ManaCost)
		assert.is_true(high.AverageHit > low.AverageHit)
	end)

	it("Price of Power adds damage per removable Power Charge", function()
		local without = evaluate(2516).AverageHit
		local with = evaluate(2516, { config = { usePowerCharges = true } })
		assert.are.equals(3, with.RemovablePowerCharges)
		assert.is_true(with.AverageHit > without)
	end)

	it("checks modifier lists and parser coverage for non-choice Ascendancy nodes", function()
		-- Parents of a choice: the effect comes from the chosen variant, which is checked as its own node.
		local choice = { [635] = true, [3781] = true, [16433] = true, [18158] = true, [30726] = true, [34566] = true,
			[36189] = true, [42151] = true, [42416] = true, [57008] = true, [57141] = true, [60287] = true }
		-- Nothing to calculate: The Unseen Path moves between paths, Colossal Capacity adds inventory space.
		local noCalcEffect = { [5571] = true, [60634] = true }
		-- Labels, flavour text and effects outside calculations. Way of the Stonefist is not supported.
		local unreadLines = { [1053] = true, [11312] = true, [15622] = true, [29322] = true, [38263] = true,
			[39595] = true, [52121] = true, [52395] = true }
		local count = 0
		for id, node in pairs(build.spec.tree.nodes) do
			local placeholder = node.variantRequirement and not node.variantRequirement.effectId
			if node.ascendancyName and node.sd and not node.isAscendancyStart and not placeholder then
				if not choice[id] and not noCalcEffect[id] then
					assert.is_true(node.modList ~= nil and #node.modList > 0, node.dn.." has no effect")
					count = count + 1
				end
				if not choice[id] and not unreadLines[id] then
					for i, line in ipairs(node.sd) do
						local m = node.mods and node.mods[i]
						assert.is_true(m ~= nil and (m.isVariantName or m.combined or (m.list ~= nil and not m.extra)), node.dn.." does not read: "..line)
					end
				end
			end
		end
		assert.is_true(count > 400)
	end)

	it("Djinn commands keep their saved position and need their passive", function()
		-- The Sand Djinn knows Knife Throw, Kelari's Deception (23265) and Kelari's Judgement (25653), in that order.
		local function djinn(node)
			local _, env = evaluate(node, { skill = "SummonSandDjinnPlayer", gemXml = 'skillMinionSkill="3" skillMinionSkillCalcs="3"' })
			local minion = env.player.mainSkill.minion
			assert.are.equals(3, #minion.activeSkillList)
			assert.are.equals("HandSlamSandDjinn", minion.mainSkill.activeEffect.grantedEffect.id)
			return minion
		end
		local minion = djinn(13289)
		assert.are.equals(0, build.calcsTab.mainOutput.FullDPS)
		assert.is_nil(minion.activeSkillList[1].activeEffect.statSet.skillFlags.disable)
		assert.is_true(minion.activeSkillList[2].activeEffect.statSet.skillFlags.disable)
		assert.is_true(minion.activeSkillList[3].activeEffect.statSet.skillFlags.disable)
		minion = djinn(25653)
		assert.is_true(build.calcsTab.mainOutput.FullDPS > 0)
		assert.is_nil(minion.activeSkillList[3].activeEffect.statSet.skillFlags.disable)
	end)

	it("Harmony Within raises the maximum Hit while Mana is above Life", function()
		local ring = { { slot = "Ring 1", raw = "Rarity: RARE\nTest Ring\nIron Ring\n--------\n+3000 to maximum Mana" } }
		local harmony = evaluate(30904, { items = ring })
		assert.is_true(harmony.ManaUnreserved > harmony.LifeRecoverable)
		assert.are.equals(0, harmony.sharedMindOverMatter)
		assert.are.equals(harmony.LifeHitPool + harmony.ManaUnreserved, harmony.ChaosMoMHitPool)
		assert.are.equals(harmony.LifeRecoverable, harmony.ChaosTotalPool)
		assert.are.near(harmony.LifeRecoverable / harmony.ChaosTakenDotMult, harmony.ChaosDotEHP, 0.01)
		-- The rest of the path to Harmony Within, without it: Hits are taken from Life only.
		local nodes = pathTo(build.spec.tree, 30904)
		local without = evaluate(nodes[#nodes - 1], { items = ring })
		assert.are.equals(0, without.sharedMindOverMatter)
		assert.is_true(harmony.ChaosMaximumHitTaken > without.ChaosMaximumHitTaken * 1.5)
		-- Without enough Mana, Life still takes the Hit.
		local low = evaluate(30904)
		assert.is_true(low.ManaUnreserved < low.LifeRecoverable)
		assert.are.equals(0, low.sharedMindOverMatter)
	end)

	it("Leave No Trace only raises damage of skills that are detonated", function()
		local function ratio(skill)
			local off = evaluate(52001, { skill = skill }).AverageHit
			local on = evaluate(52001, { skill = skill, config = { ascDetonatedByDetonator = true } }).AverageHit
			assert.is_true(off > 0, skill)
			return on / off
		end
		assert.are.near(1.2, ratio("FrostBombPlayer"), 0.015)
		assert.are.near(1, ratio("FireballPlayer"), 0.0001)
	end)

	it("Demon Magus uses the stat set chosen for its minion skill", function()
		local function magus(lookup)
			local skills = string.format('<Skill enabled="true" includeInFullDPS="true" mainActiveSkill="1">'
				..'<Gem skillId="DemonMagusPlayer" level="18" quality="0" enabled="true" count="1">%s</Gem>'
				..'<Gem skillId="EssenceDrainPlayer" level="18" quality="0" enabled="true" count="1"/></Skill>\n', lookup or "")
			local _, env = evaluate(13174, { skillsXml = skills })
			local minion = env.player.mainSkill.minion
			assert.are.equals("EssenceDrainPlayer", minion.mainSkill.activeEffect.grantedEffect.id)
			return minion.mainSkill.activeEffect.statSet.index, env.minion.output, env.player.output.FullDPS
		end
		local hitIndex, hit, hitDPS = magus()
		local dotIndex, dot, dotDPS = magus('<MinionSkillIndexLookup grantedEffect="DemonMagusPlayer"><MinionSkillIndexMap skillIndex="1" statSetIndex="2"/></MinionSkillIndexLookup>')
		assert.are.equals(1, hitIndex)
		assert.are.equals(2, dotIndex)
		assert.is_true(hit.AverageHit > 0 and hit.TotalDot == 0)
		assert.is_true(dot.TotalDot > 0 and dot.AverageHit == 0)
		assert.is_true(hitDPS > 0 and dotDPS > 0 and hitDPS ~= dotDPS)
		local staleIndex = magus('<MinionSkillIndexLookup grantedEffect="DemonMagusPlayer"><MinionSkillIndexMap skillIndex="1" statSetIndex="999"/></MinionSkillIndexLookup>')
		assert.are.equals(1, staleIndex)
	end)

	it("Covenants of Beidat and Ghorr also empower Minions", function()
		local _, env = evaluate(17754, { skill = "SummonInfernalHoundPlayer", extra = "CovenantOfBeidatPlayer" })
		assert.are.near(1.1, env.minion.modDB:More({ flags = ModFlag.Spell }, "Damage"), 0.0001)
		_, env = evaluate(17754, { skill = "SummonInfernalHoundPlayer", extra = "CovenantOfGhorrPlayer" })
		assert.are.near(1.1, env.minion.modDB:More({ flags = ModFlag.Dot }, "Damage"), 0.0001)
		assert.are.near(1, env.minion.modDB:More({ flags = ModFlag.Spell }, "Damage"), 0.0001)
	end)

	it("The Natural Order allows a single unique beast", function()
		local first, second = "Metadata/Monsters/Ultimatum/ChimeraUltimatumBossMinion1", "Metadata/Monsters/Ultimatum/ChimeraUltimatumBossMinion2"
		local library = string.format('<BeastCompanion id="%s"/><BeastCompanion id="%s"/>', first, second)
		local function group(id)
			return string.format('<Skill enabled="true" includeInFullDPS="true" mainActiveSkill="1"><Gem skillId="SummonBeastPlayer" level="18" quality="0" enabled="true" count="1" skillMinion="%s" skillMinionCalcs="%s"/></Skill>\n', id, id)
		end
		local one, oneEnv = evaluate(39887, { buildXml = library, skillsXml = group(first) })
		assert.is_nil(oneEnv.itemWarnings.uniqueBeast)
		assert.is_true(one.SpiritReserved > 0)
		local two, twoEnv = evaluate(39887, { buildXml = library, skillsXml = group(first)..group(second) })
		assert.is_true(twoEnv.itemWarnings.uniqueBeast)
		assert.are.equals(one.SpiritReserved, two.SpiritReserved)
		local beasts = { }
		for _, activeSkill in ipairs(twoEnv.player.activeSkillList) do
			if activeSkill.uniqueBeast then beasts[#beasts + 1] = activeSkill end
		end
		assert.are.equals(2, #beasts)
		assert.is_nil(beasts[1].uniqueBeastBlocked)
		assert.is_true(beasts[2].uniqueBeastBlocked)
		assert.is_true(twoEnv.itemWarnings.uniqueBeast)
		build:InsertItemWarnings()
		assert.is_true(table.concat(build.controls.warnings.lines, " "):find("Unique Tamed Beasts", 1, true) ~= nil)
	end)

	it("Loyal Pack counts its three Hounds whatever the gem count", function()
		-- The Hound is granted by a passive, so its count is the socket group's count.
		local function hounds(count, groups)
			return evaluate(10694, { skillsXml = string.format('<Skill enabled="true" includeInFullDPS="true" mainActiveSkill="1" groupCount="%d">'
				..'<Gem skillId="SummonInfernalHoundPlayer" level="18" quality="0" enabled="true" count="1"/></Skill>\n', count):rep(groups or 1) }).FullDPS
		end
		local base = hounds(1)
		assert.are.near(base, hounds(1, 2), 0.01)
		assert.is_true(base > 0)
		for _, count in ipairs({ 2, 5 }) do
			assert.are.near(base, hounds(count), 0.01)
		end
	end)

	it("Manifold Master shows the options of the mastery it selects", function()
		evaluate(50042)
		assert.is_false(build.configTab.varControls["ascBloodLoss"]:IsShown())
		evaluate(50042, { config = { ascMastery1 = 13437 } })
		assert.is_true(build.calcsTab.mainEnv.allocNodes[13437] ~= nil)
		assert.is_true(build.configTab.varControls["ascBloodLoss"]:IsShown())
		local out = evaluate(50042, { config = { ascMastery1 = 13437, ascBloodLoss = 500 } })
		assert.are.equals(100, out.AscBloodLeech)
	end)
end)
