describe("WeaponSetPoints", function()
	before_each(function()
		newBuild()
	end)

	-- The warning only reads the per-set counts from CountAllocNodes, so the
	-- nodes are placed straight into allocNodes: allocating through the tree
	-- would drag pathing into a test about which set gets named.
	local function warningFor(...)
		local id = 0
		for set, used in ipairs({ ... }) do
			for _ = 1, used do
				id = id + 1
				build.spec.allocNodes["fake" .. id] = {
					type = "Normal",
					allocMode = set,
				}
			end
		end
		build.controls.warnings.lines = { }
		build:EstimatePlayerProgress()
		for _, line in ipairs(build.controls.warnings.lines) do
			if line:match("passives available") then
				return line
			end
		end
	end

	it("names weapon set 1 when set 1 has fewer points allocated", function()
		assert.are.equals("You have 2 Weapon set 1 passives available", warningFor(1, 3))
	end)

	it("names weapon set 2 when set 2 has fewer points allocated", function()
		assert.are.equals("You have 2 Weapon set 2 passives available", warningFor(3, 1))
	end)

	it("names weapon set 3 when set 3 has fewer points allocated", function()
		assert.are.equals("You have 2 Weapon set 3 passives available", warningFor(3, 3, 1))
	end)

	it("says nothing when both sets have the same number allocated", function()
		assert.is_nil(warningFor(2, 2))
	end)
end)
