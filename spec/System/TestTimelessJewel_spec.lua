describe("TimelessJewel", function()
	local timelessJewel = LoadModule("Modules/TimelessJewel")

	before_each(function()
		newBuild()
	end)

	it("rolls the hidden per-socket value like the game", function()
		-- Heroic Tragedy 5998 moved through several sockets in game: { socket, value }
		for _, record in ipairs({ { 26725, 12545 }, { 60735, 32675 }, { 61834, -21986 }, { 7960, -7487 }, { 55190, -32132 }, { 26196, 3179 } }) do
			assert.are.equal(record[2], timelessJewel.BreakValue(5998, 6, build.spec.tree.jewelSlotIndex[record[1]]))
		end
	end)

	it("places desecrated overrides like the game", function()
		-- Undying Hates: socket, the hidden value the game gave them, seed, conqueror, then { override, replaced notable }.
		-- The hidden values are in-game records, the placements depend on the tree and passive data of 1.0.1
		local cases = {
			{ 60735, 29315, 20173, "Ulaman", { "Certain Hand", "Catapult" }, { "Unburdened Shadow", "Wasting" } },
			{ 60735, 9986, 15242, "Kulemak", { "Kingslayer", "Strike Fast" } },
			{ 60735, -11101, 27832, "Kurgal", { "Terse Curses", "Prolonged Assault" }, { "Heightened Shadows", "Non Lethal" } },
			{ 61834, 29476, 7717, "Kulemak", { "Unsavored Feast", "Explosives Expert" } },
			{ 46882, -6661, 15340, "Amanamu", { "Twisted Steel", "Dread Engineer's Concoction" }, { "Unburdened Shadow", "Bond of the Ape" } },
			{ 32763, 2660, 15340, "Amanamu", { "Twisted Steel", "Inescapable Cold" }, { "Unburdened Shadow", "Archon of the Blizzard" } },
			{ 21984, 20852, 15340, "Amanamu", { "Twisted Steel", "Bone Armour" }, { "Unburdened Shadow", "Forthcoming" } },
		}
		for _, case in ipairs(cases) do
			newBuild()
			local socketId, breakValue, seed, conqueror = unpack(case, 1, 4)
			assert.are.equal(breakValue, timelessJewel.BreakValue(seed, 7, build.spec.tree.jewelSlotIndex[socketId]))
			local lines = { "Glorifying the defilement of " .. seed .. " souls in tribute to " .. conqueror }
			for i = 5, #case do
				table.insert(lines, "One Conquered Notable Passive Skill becomes " .. case[i][1])
			end
			local item = new("Item"):Item("Rarity: UNIQUE\nUndying Hate\nTimeless Jewel\nLimited to: 1 Historic\nRadius: Very Large\nImplicits: 0\n" .. table.concat(lines, "\n"))
			build.spec:AllocNode(build.spec.nodes[socketId])
			build.itemsTab:AddItem(item, true)
			build.spec.jewels[socketId] = item.id
			build.itemsTab.sockets[socketId]:SetSelItemId(item.id)
			-- Bonded modifiers becoming usable rebuilds the mod list, which must not add more overrides
			item:GetActiveModListForSlotNum(nil, true)
			build.spec:BuildAllDependsAndPaths()

			local replaced = { }
			for nodeId, node in pairs(build.spec.desecratedNodes) do
				replaced[build.spec.tree.nodes[nodeId].dn] = node.dn
			end
			local expected = { }
			for i = 5, #case do
				expected[case[i][2]] = case[i][1]
			end
			assert.are.same(expected, replaced)
		end
	end)
end)
