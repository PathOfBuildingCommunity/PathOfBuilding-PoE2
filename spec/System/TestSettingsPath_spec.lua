describe("Settings path recovery", function()
	after_each(function()
		main:ClosePopup()
	end)

	it("opens the recovery dialog when no settings path or error message is available", function()
		main:OpenPathPopup(nil, nil, true)
		local controls = main.popups[1].controls

		assert.is_truthy(controls.label:GetProperty("label"):find("Current Path: Unavailable", 1, true))
		assert.are.equal("", controls.userPath.buf)
		assert.is_false(controls.save.enabled)

		controls.userPath:SetText("C:/PoB Settings/", true)
		assert.is_true(controls.save.enabled)

		controls.userPath:SetText("   ", true)
		assert.is_false(controls.save.enabled)
	end)

	it("shows the supplied error and rejects paths containing a question mark", function()
		main:OpenPathPopup("C:/Users/?", "Documents folder unavailable", true)
		local controls = main.popups[1].controls
		local label = controls.label:GetProperty("label")

		assert.is_truthy(label:find("Documents folder unavailable", 1, true))
		assert.is_truthy(label:find("C:/Users/^1?^7", 1, true))
		assert.are.equal("C:/Users/?", controls.userPath.buf)

		controls.userPath:SetText("C:/Users/??", true)
		assert.is_false(controls.save.enabled)
	end)
end)
