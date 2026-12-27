describe("CompareTab items", function()
	before_each(function()
		newBuild()
	end)

	it("keeps the items content height when scrolled", function()
		local compareTab = build.compareTab
		assert.is_true(compareTab:ImportBuild(build:SaveDB("test"), "Copy"))
		compareTab.compareViewMode = "ITEMS"
		local viewPort = { x = 0, y = 0, width = 1600, height = 400 }

		compareTab:Draw(viewPort, { })
		local contentHeight = compareTab.itemsTotalContentHeight
		compareTab.scrollY = 100
		compareTab:Draw(viewPort, { })

		assert.are.equal(100, compareTab.scrollY)
		assert.are.equal(contentHeight, compareTab.itemsTotalContentHeight)
	end)
end)
