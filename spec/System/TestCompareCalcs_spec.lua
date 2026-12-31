describe("CompareTab calcs", function()
	local originalGetCursorPos
	-- OnFrame reads the cursor before this test moves it over the Calcs tab.
	local cursorX, cursorY = -100, -100

	before_each(function()
		newBuild()
		originalGetCursorPos = GetCursorPos
		_G.GetCursorPos = function()
			return cursorX, cursorY
		end
	end)

	after_each(function()
		_G.GetCursorPos = originalGetCursorPos
	end)

	it("pins a calcs breakdown on click like the Calcs tab", function()
		build.skillsTab:PasteSocketGroup("Fireball 20/0  1")
		runCallback("OnFrame")
		local compareTab = build.compareTab
		assert.is_true(compareTab:ImportBuild(build:SaveDB("test"), "Copy"))
		compareTab.compareViewMode = "CALCS"
		compareTab.calcsShowOnlyDifferences = false
		local viewPort = { x = 0, y = 0, width = 1600, height = 1000 }
		local tooltipRows = { }
		compareTab.DrawCalcsTooltip = function(self, colData)
			table.insert(tooltipRows, colData)
		end
		local function draw(x, y, click)
			cursorX, cursorY = x, y
			tooltipRows = { }
			compareTab:Draw(viewPort, click and { { type = "KeyUp", key = "LEFTBUTTON" } } or { })
			return tooltipRows[1]
		end

		local rowX, rowY, row
		for y = 0, viewPort.height, 6 do
			row = draw(40, y)
			if row then
				rowX, rowY = 40, y
				break
			end
		end
		assert.is_not_nil(row)
		local emptyY
		for y = rowY, viewPort.height do
			if not draw(rowX, y) then
				emptyY = y
				break
			end
		end
		assert.is_not_nil(emptyY)

		draw(rowX, rowY, true)
		assert.are.equal(row, draw(-100, -100))

		local otherRow
		for y = rowY + 18, viewPort.height, 6 do
			otherRow = draw(rowX, y)
			if otherRow ~= row then
				break
			end
		end
		assert.are.equal(row, otherRow)

		draw(rowX, rowY, true)
		assert.is_nil(draw(-100, -100))

		draw(rowX, rowY, true)
		draw(rowX, emptyY, true)
		assert.is_nil(draw(-100, -100))
	end)
end)
