local function tooltipText(tooltip)
	local lines = { }
	for _, line in ipairs(tooltip.lines) do
		table.insert(lines, line.text)
	end
	return table.concat(lines, "\n")
end

local function newListControl()
	return new("TradeStatWeightMultiplierListControl"):TradeStatWeightMultiplierListControl(
		{ "TOPLEFT", nil, "TOPRIGHT" },
		{ 0, 0, 400, 300 },
		{ },
		{ index = 1 })
end

describe("TradeStatWeightMultiplierListControl tooltip", function()
	it("keeps a wrapping width on its tooltip after populating it", function()
		local control = newListControl()
		assert.are.equal(460, control.tooltip.maxWidth)

		control:AddValueTooltip(control.tooltip, 1, {
			stat = {
				label = "Life",
				stat = "Life",
				description = "Maximum Life pool available to absorb damage.",
				weightMult = 1,
			},
		})
		assert.are.equal(460, control.tooltip.maxWidth)
		assert.is_true(#control.tooltip.lines > 0)
	end)

	it("includes label, description, weight footer, and click instruction", function()
		local control = newListControl()
		local tooltip = new("Tooltip"):Tooltip()
		control:AddValueTooltip(tooltip, 1, {
			stat = {
				label = "Life",
				stat = "Life",
				description = "Maximum Life pool available to absorb damage.",
				weightMult = 1,
			},
		})
		local text = tooltipText(tooltip)
		assert.truthy(text:find("^7Life", 1, true))
		assert.truthy(text:find("Maximum Life pool available to absorb damage.", 1, true))
		assert.truthy(text:find("Weight multiplier: scales how strongly this stat affects the generated trade filter weights and the trader's weighted-sum item score.", 1, true))
		assert.truthy(text:find("0 disables the stat; higher values prioritize it more. Changes apply after Save.", 1, true))
		assert.truthy(text:find("^7Click to modify this stats weight multiplier.", 1, true))
		assert.falsy(text:find("scored in the opposite direction", 1, true))
		assert.falsy(text:find("minion's stats", 1, true))
		assert.falsy(text:find("Uses Effective Hit Pool", 1, true))
	end)

	it("adds a lower-is-better note for transformed stats", function()
		local control = newListControl()
		local tooltip = new("Tooltip"):Tooltip()
		control:AddValueTooltip(tooltip, 1, {
			stat = {
				label = "Taken Phys dmg",
				stat = "PhysicalTakenHit",
				description = "Estimated physical damage taken from a representative hit.",
				transform = function(value) return -value end,
				requiresEHP = true,
				weightMult = 1,
			},
		})
		local text = tooltipText(tooltip)
		assert.truthy(text:find("scored in the opposite direction", 1, true))
		assert.truthy(text:find("inverted before scoring", 1, true))
		assert.truthy(text:find("Uses Effective Hit Pool / maximum hit calculations.", 1, true))
	end)

	it("adds a minion note for minion stats", function()
		local control = newListControl()
		local tooltip = new("Tooltip"):Tooltip()
		control:AddValueTooltip(tooltip, 1, {
			stat = {
				label = "Minion Life",
				stat = "MinionLife",
				description = "Maximum Life pool available to absorb damage.",
				isMinion = true,
				weightMult = 1,
			},
		})
		local text = tooltipText(tooltip)
		assert.truthy(text:find("Evaluated using your minion's stats instead of your character's.", 1, true))

		-- The stat id prefix alone is also enough to add the note.
		local legacyTooltip = new("Tooltip"):Tooltip()
		control:AddValueTooltip(legacyTooltip, 1, {
			stat = {
				label = "Minion Life",
				stat = "MinionLife",
				description = "Maximum Life pool available to absorb damage.",
				weightMult = 1,
			},
		})
		assert.truthy(tooltipText(legacyTooltip):find("Evaluated using your minion's stats instead of your character's.", 1, true))
	end)

	it("shows fallback descriptions when metadata is missing", function()
		local control = newListControl()
		local tooltip = new("Tooltip"):Tooltip()
		control:AddValueTooltip(tooltip, 1, {
			stat = {
				label = "Custom Stat",
				stat = "CustomStat",
				weightMult = 1,
			},
		})
		assert.truthy(tooltipText(tooltip):find("Represents the 'Custom Stat' stat in your build.", 1, true))

		local unlabeledTooltip = new("Tooltip"):Tooltip()
		control:AddValueTooltip(unlabeledTooltip, 1, {
			stat = {
				stat = "MysteryStat",
				weightMult = 1,
			},
		})
		assert.truthy(tooltipText(unlabeledTooltip):find("No description available for this stat.", 1, true))
	end)

	it("renders wrapped tooltip lines without errors and respects noTooltip", function()
		local control = newListControl()
		assert.has_no.errors(function()
			control:AddValueTooltip(control.tooltip, 1, {
				stat = {
					label = "Effective Hit Pool",
					stat = "TotalEHP",
					description = "Effective Hit Pool: an estimate of total damage your defences can absorb across hit types, based on mitigated damage and maximum hit calculations.",
					requiresEHP = true,
					weightMult = 1,
				},
			})
		end)
		assert.is_true(#control.tooltip.lines > 0)

		control.noTooltip = true
		local tooltip = new("Tooltip"):Tooltip()
		control:AddValueTooltip(tooltip, 1, {
			stat = { label = "Life", stat = "Life" },
		})
		assert.are.equal(0, #tooltip.lines)
	end)
end)

describe("Trade Query stat weight metadata", function()
	before_each(function()
		newBuild()
	end)

	after_each(function()
		if main.popups[1] then
			main:ClosePopup()
		end
	end)

	it("clones description and flags into the stat weight popup rows", function()
		local tradeQuery = build.itemsTab.tradeQuery
		tradeQuery.statSortSelectionList = { }
		tradeQuery:SetStatWeights()
		local listControl = main.popups[1].controls.ListControl
		local byStat = { }
		for _, row in ipairs(listControl.list) do
			byStat[row.stat.stat] = row.stat
		end
		assert.is_not_nil(byStat.FullDPS)
		assert.truthy(byStat.FullDPS.description:find("Total damage per second", 1, true))
		assert.falsy(byStat.FullDPS.isMinion)
		assert.is_not_nil(byStat.MinionLife)
		assert.is_true(byStat.MinionLife.isMinion)
		assert.truthy(byStat.MinionLife.description:find("Maximum Life pool", 1, true))
		assert.is_true(byStat.TotalEHP.requiresEHP)
		assert.is_not_nil(byStat.PhysicalTakenHit.transform)
		assert.is_not_nil(byStat.PhysicalTakenHit.description)

		local tooltip = new("Tooltip"):Tooltip()
		listControl:AddValueTooltip(tooltip, 1, listControl.list[1])
		local text = tooltipText(tooltip)
		assert.truthy(text:find(listControl.list[1].stat.label, 1, true))
		assert.truthy(text:find(listControl.list[1].stat.description, 1, true))
	end)

	it("provides descriptions for every stat and marks generated minion variants", function()
		local baseStats = 0
		local minionStats = 0
		for _, stat in ipairs(data.powerStatList) do
			if stat.stat then
				assert.are.equal("string", type(stat.description))
				assert.is_true(#stat.description > 0)
				assert.is_nil(stat.description:match("%^"))
				if stat.isMinion then
					minionStats = minionStats + 1
					assert.truthy(stat.stat:match("^Minion"))
				else
					baseStats = baseStats + 1
					assert.falsy(stat.stat:match("^Minion"))
				end
			end
		end
		assert.are.equal(55, baseStats)
		assert.is_true(minionStats > 0)
	end)
end)
