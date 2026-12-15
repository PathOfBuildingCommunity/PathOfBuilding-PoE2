-- Guard the minion template directives as well as the generated records.
describe("Ascendancy minion exports", function()
	before_each(function()
		newBuild()
	end)

	it("emits the Hound limit and the Demon Magus monster from the minion template", function()
		local file = assert(io.open("Export/Minions/Minions.txt", "r"))
		local template = file:read("*a"):gsub("\r", "")
		file:close()
		local hound = template:match("#monster [^%s]+ SummonedHellhound%s+#limit (%w+)%s+#emit")
		assert.are.equals("ActiveInfernalHoundLimit", hound)
		assert.are.equals(hound, build.data.minions.SummonedHellhound.limit)
		assert.is_true(template:find("#monster Metadata/Monsters/Companions/DemonMagusPlayerSummoned DemonMagus\n#emit", 1, true) ~= nil)
		local magus = build.data.minions.DemonMagus
		assert.is_true(magus.baseDamageIgnoresAttackSpeed)
		assert.are.equals(1, magus.accuracy)
		assert.are.equals(37, magus.baseMovementSpeed)
	end)

	it("keeps the unique boss IDs in sync with the spectre template", function()
		local id, expected = nil, {}
		for line in io.lines("Export/Minions/Spectres.txt") do
			if line:match("^#spectre ") then
				id = line:match("^#spectre (%S+)")
			elseif line:match("^#flags ") and line:match("%f[%w]uniqueBoss%f[%W]") then
				expected[id] = true
			end
		end
		local count = 0
		for key, minion in pairs(build.data.spectres) do
			if minion.extraFlags and minion.extraFlags.uniqueBoss then
				assert.is_true(expected[key], key)
				expected[key] = nil
				count = count + 1
			end
		end
		assert.is_nil(next(expected))
		assert.are.equals(49, count)
	end)
end)
