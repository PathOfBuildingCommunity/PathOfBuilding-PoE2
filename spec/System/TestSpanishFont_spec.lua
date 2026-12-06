describe("Spanish UI font", function()
	local draw, width, cursor = LoadModule("Modules/SpanishFont",
		function(_, _, _, _, _, text) return text end,
		function(_, _, text) return #text end,
		function(_, _, _, x) return x end)

	it("draws and measures accented labels with the same atlas slots", function()
		for _, font in ipairs({ "VAR", "FIXED" }) do
			local text = "^7Ver guía\nDaño"
			local expected = "^7Ver gu" .. string.char(16) .. "a\nDa" .. string.char(20) .. "o"
			assert.are.equal(expected, draw(0, 0, "LEFT", 16, font, text))
			assert.are.equal(#expected, width(16, font, text))
		end
		assert.are.equal("Guía", draw(0, 0, "LEFT", 16, "FONTIN", "Guía"))
	end)

	it("converts native hit tests back to the original UTF-8 byte offsets", function()
		local text = "ñ€Á!"
		-- The euro sign passes through to SimpleGraphic as three UTF-8 bytes.
		for index, rendered in ipairs({ 1, 2, 5, 6, 7 }) do
			local expected = ({ 1, 3, 6, 8, 9 })[index]
			assert.are.equal(expected, cursor(16, "VAR", text, rendered, 0))
		end
	end)
end)
