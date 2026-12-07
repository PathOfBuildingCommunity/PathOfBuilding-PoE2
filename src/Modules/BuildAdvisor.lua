local advisor = {}
local generator = LoadModule("Modules/BuildGenerator")
local profiles = LoadModule("Data/BuildAdvisor")

function advisor.find(className, ascendancy, gem, bossFirst)
	local matches = {}
	for _, profile in ipairs(profiles) do
		if profile.class == className and profile.asc == ascendancy then
			for _, variant in ipairs(profile.variants) do
				if gem == nil or gem == variant.skill then
					table.insert(matches, { profile = profile, variant = variant, label = variant.title or variant.skill })
				end
			end
		end
	end
	table.sort(matches, function(a, b)
		if not bossFirst then
			if a.variant.coverage ~= b.variant.coverage then
				return a.variant.coverage > b.variant.coverage
			end
			if a.profile.movement ~= b.profile.movement then
				return a.profile.movement > b.profile.movement
			end
		end
		return a.variant.dps > b.variant.dps
	end)
	return matches
end

-- Redistribute two supports already present in the published setup. The
-- active skill set matters for characters with multiple progression stages.
local function swapSupports(skills, swap)
	local gems = {}
	for _, set in ipairs(skills) do
		if set.elem == "SkillSet" and set.attrib.id == skills.attrib.activeSkillSet then
			for _, group in ipairs(set) do
				for index, gem in ipairs(group) do
					if gem.elem == "Gem" and group[1].attrib.nameSpec then
						gems[group[1].attrib.nameSpec .. "/" .. gem.attrib.nameSpec] = { group, index }
					end
				end
			end
		end
	end
	local a, b = gems[swap[1]], gems[swap[2]]
	if not a or not b then return false end
	a[1][a[2]], b[1][b[2]] = b[1][b[2]], a[1][a[2]]
	return true
end

function advisor.buildXML(match)
	local profile, variant = match.profile, match.variant
	local file, err = io.open("Data/BuildAdvisor/" .. profile.file .. ".xml", "rb")
	if not file then return nil, err end
	local text = file:read("*a")
	file:close()
	local document, parseError = common.xml.ParseXML(text)
	if not document then return nil, parseError end
	local root = document[1]
	for _, node in ipairs(root) do
		if node.elem == "Build" then
			node.attrib.mainSocketGroup = tostring(variant.group)
		elseif node.elem == "Skills" and variant.swap and not swapSupports(node, variant.swap) then
			return nil, "Faltan las gemas de apoyo del perfil."
		end
	end
	local notes = table.concat({
		variant.skill .. " | " .. profile.asc .. " | Árbol 0.5",
		variant.adjustment or "", "", "Mapas", variant.clear or profile.clear, "", "Jefes", variant.boss or profile.boss,
		"El DPS de la habilidad seleccionada usa un jefe estándar sin condiciones de combate manuales.",
		"La rotación, los impactos solapados y el tiempo esquivando afectan al daño real.",
		"", "Puntos débiles", profile.risk, "", "Equipo", profile.unique, profile.rare,
		"", "Skills contiene las gemas de apoyo de cada habilidad. Tree muestra las pasivas y la ascendencia.",
		"", "Personaje y guía", profile.source, "https://poe2db.tw/us/" .. variant.skill:gsub(" ", "_"),
	}, "\n")
	table.insert(root, { elem = "Notes", notes })
	return common.xml.ComposeXML(root)
end

function advisor.open()
	local controls = {}
	local function dropdown(key, label, y, list, changed)
		controls[key .. "Label"] = new("LabelControl"):LabelControl({ "TOPLEFT", nil, "TOPLEFT" }, {18, y + 2, 0, 16}, label)
		controls[key] = new("DropDownControl"):DropDownControl({ "TOPLEFT", nil, "TOPLEFT" }, {156, y, 324, 21}, list, changed)
	end
	local function selection(key)
		local control = controls[key]
		return control.list[control.selIndex]
	end
	local function replace(key, list)
		controls[key]:SetList(list)
		controls[key].selIndex = 1
	end
	local function refresh()
		local gem = selection("gem")
		replace("result", advisor.find(selection("class").label, selection("asc"),
			gem ~= "Cualquiera" and gem or nil, controls.priority.selIndex == 2))
	end
	local allGems, seen = {}, {}
	local function changeAscendancy()
		local previous = selection("gem")
		local ordered, featured = {"Cualquiera"}, {}
		for _, match in ipairs(advisor.find(selection("class").label, selection("asc"))) do
			local skill = match.variant.skill
			if seen[skill] and not featured[skill] then
				table.insert(ordered, skill)
				featured[skill] = true
			end
		end
		for _, name in ipairs(allGems) do
			if not featured[name] then table.insert(ordered, name) end
		end
		replace("gem", ordered)
		controls.gem:SelByValue(previous)
		refresh()
	end
	local function changeClass()
		replace("asc", { unpack(selection("class").ascendancies) })
		changeAscendancy()
	end
	local classes = {}
	for _, class in pairs(main.tree[latestTreeVersion].classes) do
		local ascendancies = {}
		for _, asc in ipairs(class.classes) do table.insert(ascendancies, asc.name) end
		if #ascendancies > 0 then
			table.sort(ascendancies)
			table.insert(classes, { label = class.name, ascendancies = ascendancies })
		end
	end
	table.sort(classes, function(a, b) return a.label < b.label end)
	for _, gem in pairs(data.gems) do
		if generator.isActiveGem(gem) and not seen[gem.name] then
			seen[gem.name] = true
			table.insert(allGems, gem.name)
		end
	end
	table.sort(allGems)
	dropdown("class", "Clase", 22, classes, changeClass)
	dropdown("asc", "Ascendencia", 50, {}, changeAscendancy)
	dropdown("gem", "Gema objetivo", 78, {}, refresh)
	dropdown("priority", "Prioridad", 106, {"Limpieza de mapas", "Daño a jefes"}, refresh)
	controls.generate = new("ButtonControl"):ButtonControl({ "TOPLEFT", nil, "TOPLEFT" }, { 496, 78, 214, 21 }, "Generar build local", function()
		generator.open(selection("class").label, selection("asc"),
			selection("gem"), controls.priority.selIndex == 1)
	end)
	controls.generate.enabled = function() return controls.gem.selIndex > 1 end
	controls.generate.tooltipText = "Selecciona una gema. PoB calculará equipo, soportes y pasivas en este PC."
	dropdown("result", "Guía del catálogo", 145, {})
	controls.class:SelByValue("Ranger", "label")
	changeClass()

	controls.result.enabled = function() return #controls.result.list > 0 end
	local function line(y, value)
		table.insert(controls, new("LabelControl"):LabelControl({ "TOPLEFT", nil, "TOPLEFT" }, {18, y, 0, 16}, function()
			local match = selection("result")
			return match and value(match.profile, match.variant) or ""
		end))
	end
	line(183, function(p, v)
		return string.format("%s   |   %.0f DPS de habilidad vs. jefe estándar   |   %+.1f%% movimiento", v.skill, v.dps, p.movement)
	end)
	local titles = {"Mapas", "Jefes", "Vulnerabilidades", "Únicos", "Afijos"}
	for i, field in ipairs({"clear", "boss", "risk", "unique", "rare"}) do
		line(214 + (i-1)*39, function() return colorCodes.TIP .. titles[i] end)
		line(231 + (i-1)*39, function(p, v) return v[field] or p[field] end)
	end
	controls.empty = new("LabelControl"):LabelControl(nil, {0, 240, 0, 16}, "Sin guía de catálogo. Elige una gema y pulsa Generar build local.")
	controls.empty.shown = function() return not selection("result") end
	controls.database = new("ButtonControl"):ButtonControl(nil, {-74, 425, 92, 22}, "PoE2DB", function()
		local match = selection("result")
		local skill = match and match.variant.skill or selection("gem")
		OpenURL("https://poe2db.tw/us/" .. urlEncode(skill:gsub(" ", "_")))
	end)
	controls.database.enabled = function() return selection("result") ~= nil or controls.gem.selIndex > 1 end
	controls.guides = new("ButtonControl"):ButtonControl(nil, {-194, 425, 126, 22}, function()
		return selection("result") and "Ver guía" or "Buscar guías"
	end, function()
		local match = selection("result")
		local url = "https://pobarchives.com/builds/poe2?tree=0.5&ascendancy=" .. urlEncode(selection("asc"))
		if controls.gem.selIndex > 1 then url = url .. "&mainSkill=" .. urlEncode(selection("gem")) end
		OpenURL(match and match.profile.source or url)
	end)
	controls.open = new("ButtonControl"):ButtonControl(nil, {65, 425, 156, 22}, "Abrir build editable", function()
		local match = selection("result")
		local xml, err = advisor.buildXML(match)
		if not xml then return main:OpenMessagePopup("Error al cargar la build", tostring(err)) end
		main:ClosePopup()
		main:SetMode("BUILD", false, match.profile.asc .. " - " .. match.label, xml)
	end)
	controls.open.enabled = function() return selection("result") ~= nil end
	controls.close = new("ButtonControl"):ButtonControl(nil, {194, 425, 90, 22}, "Cerrar", function() main:ClosePopup() end)
	main:OpenPopup(740, 466, "Recomendador de builds (pasivas 0.5)", controls, nil, nil, "close")
end

return advisor
