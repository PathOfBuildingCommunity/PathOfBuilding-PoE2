-- Build a fresh character against the installed tree, gem, item and modifier data.
-- CompareEntry gives the search its own editable spec and PoB calculation environment.
local generator = {}
local attributes = { "Str", "Dex", "Int" }
local budget = 89 -- level 90, before optional quest points

function generator.isActiveGem(gem)
	local effect = gem.grantedEffect
	return gem.tags.grants_active_skill and not (effect.support or effect.legacy or effect.fromTree or effect.fromItem)
end

local function damage(output)
	return math.max(output.CombinedDPS or 0, output.Minion and output.Minion.CombinedDPS or 0)
end

local function deficit(output, attr)
	return math.max(0, (output["Req"..attr] or 0) - (output[attr] or 0))
end

local function score(o, maps)
	local dps = damage(o)
	local value = math.log(1 + dps) + 0.6 * math.log(1 + (o.Life or 0) + (o.EnergyShield or 0))
	for _, attr in ipairs(attributes) do value = value - 0.035 * deficit(o, attr) end
	for _, element in ipairs({"Fire", "Cold", "Lightning"}) do
		value = value + math.min(75, o[element.."Resist"] or 0) * 0.006
	end
	if maps then
		-- Coverage is an estimate; avoid counting every projectile as a boss hit.
		local coverage = o.Minion or o
		local reach = math.max(1, coverage.ProjectileCount or 1) + (coverage.ChainMax or 0)
			+ (coverage.ForkCountMax or 0) + math.min(4, coverage.PierceCount or 0)
		value = value + 0.65 * math.log(math.max(1, reach)) + 0.5 * math.log(1 + (coverage.AreaOfEffectRadius or 0) / 10)
			+ math.log(math.max(0.1, o.EffectiveMovementSpeedMod or 1))
	end
	return value
end

local function craft(base, affixes)
	local item = new("Item"):Item("Equipo local\n"..base.."\nItem Level: 80\nCrafted: true", "RARE", true)
	if item.base.implicit then
		for line in item.base.implicit:gmatch("[^\n]+") do
			table.insert(item.implicitModLines, { line = line })
		end
	end
	local groups, counts = {}, {Prefix=0, Suffix=0}
	for _, id in ipairs(affixes) do
		local mod = item.affixes[id]
		if mod and mod.level <= 80 and not groups[mod.group] and item:GetModSpawnWeight(mod) > 0 then
			local list = mod.type == "Prefix" and item.prefixes or item.suffixes
			if counts[mod.type] < 3 then
				counts[mod.type] = counts[mod.type] + 1
				list[counts[mod.type]] = { modId = id, range = 0.5 }
				groups[mod.group] = true
			end
		end
	end
	item:Craft()
	item:BuildModList()
	return item
end

local function equip(build, slot, item)
	build.itemsTab:AddItem(item, true)
	build.itemsTab.slots[slot]:SetSelItemId(item.id)
end

local function baseFor(slot, subtype)
	local best, level = nil, -1
	for name, base in pairs(data.itemBases) do
		local req = base.req or {}
		local lvl = req.level or 0
		if base.type == slot and (not subtype or base.subType == subtype) and not base.hidden and not base.uniqueOnly
			and (slot ~= "Staff" or subtype or base.subType ~= "Warstaff")
			and lvl <= 60 and math.max(req.str or 0, req.dex or 0, req.int or 0) <= 95
			and (lvl > level or lvl == level and name < best) then
			best, level = name, lvl
		end
	end
	return best
end

local function equipArmour(build, gem)
	local primary = 1
	for i, attr in ipairs(attributes) do
		if gem["req"..attr] > gem["req"..attributes[primary]] then primary = i end
	end
	build.spec.attributeIndex = primary
	local kind = ({"Armour", "Evasion", "Energy Shield"})[primary]
	local stat = ({"Strength6", "Dexterity6", "Intelligence6"})[primary]
	local def = ({"LocalIncreasedPhysicalDamageReductionRatingPercent5","LocalIncreasedEvasionRatingPercent5","LocalIncreasedEnergyShieldPercent5"})[primary]
	local resists = {"ColdResist5", "FireResist5", "LightningResist5", "ChaosResist4"}
	for index, slot in ipairs({"Body Armour","Helmet","Boots","Gloves"}) do
		local base = assert(baseFor(slot, kind))
		equip(build, slot, craft(base, {"MovementVelocity5","IncreasedLife7",def,stat,resists[index],resists[index % #resists + 1]}))
	end
	equip(build, "Amulet", craft("Stellar Amulet", {"IncreasedLife7","IncreasedMana7","AllAttributes5",stat,"FireResist5"}))
	for i, base in ipairs({"Prismatic Ring","Amethyst Ring"}) do
		equip(build, "Ring "..i, craft(base, {"IncreasedLife7","IncreasedMana7","FireResist5","ColdResist5","LightningResist5"}))
	end
	equip(build, "Belt", craft("Heavy Belt", {"IncreasedLife7","Strength7","FireResist5","LightningResist5"}))
end

local function equipFlasks(build)
	for index, base in ipairs({"Ultimate Life Flask", "Ultimate Mana Flask"}) do
		equip(build, "Flask "..index, new("Item"):Item(base, "NORMAL"))
	end
end

local attackRecipes = {
	{"LocalAddedPhysicalDamageTwoHand6","LocalAddedPhysicalDamage6","LocalIncreasedPhysicalDamagePercent5","LocalIncreasedPhysicalDamagePercentAndAccuracyRating5","LocalIncreasedAttackSpeed2","LocalCriticalStrikeChance3"},
	{"LocalAddedFireDamageTwoHand8_","LocalAddedFireDamage8","LocalAddedColdDamageTwoHand8","LocalAddedColdDamage8","LocalAddedLightningDamageTwoHand8","LocalAddedLightningDamage8","LocalIncreasedAttackSpeed2","LocalCriticalStrikeChance3"},
}
local casterRecipes = {
	{"SpellDamageOnWeapon6","SpellDamageOnTwoHandWeapon6","SpellDamageGainedAsLightning5","SpellDamageGainedAsCold5","GlobalSpellGemsLevelWeapon4","GlobalSpellGemsLevelTwoHandWeapon3","IncreasedCastSpeed3"},
	{"LocalIncreasedSpiritPercent5","NearbyAlliesAllDamage5","GlobalMinionSpellSkillGemLevelWeapon4","SpellDamageOnWeapon6","SpellDamageGainedAsFire5","IncreasedCastSpeed3"},
}

local function chooseWeapon(build, gem, maps, progress)
	local types = gem.grantedEffect.weaponTypes
	local shieldSkill = gem.grantedEffect.skillTypes[SkillType.RequiresShield]
	if shieldSkill then
		types = types or { ["One Hand Mace"]=true }
		equip(build, "Weapon 2", craft(baseFor("Shield", "Armour"), {"LocalIncreasedPhysicalDamageReductionRatingPercent5",
			"IncreasedLife7", "FireResist5", "ColdResist5", "LightningResist5"}))
	end
	types = types or (gem.tags.minion and {Sceptre=true} or {Wand=true, Staff=true})
	local calc = build.calcsTab.calcs.getMiscCalculator(build)
	local best, bestScore
	for name, allowed in pairsSortByKey(types) do
		local base = allowed and baseFor(name, name == "Staff" and gem.tags.attack and "Warstaff" or nil)
		if base and (not shieldSkill or data.itemBases[base].tags.onehand) then
			for _, recipe in ipairs(gem.tags.attack and attackRecipes or casterRecipes) do
				local item = craft(base, recipe)
				local value = score(calc({repSlotName="Weapon 1", repItem=item}, false), maps)
				if not bestScore or value > bestScore then best, bestScore = item, value end
				progress("Comparando armas")
			end
		end
	end
	if best then
		equip(build, "Weapon 1", best)
		if best.type == "Bow" then
			equip(build, "Weapon 2", craft("Visceral Quiver", {"DamageWithBows4","IncreasedAttackSpeed3","AttackCriticalStrikeChance3"}))
		elseif best.base.tags.onehand and not shieldSkill then
			local base = gem.tags.attack and baseFor("Shield", "Armour") or baseFor("Focus")
			if base then equip(build, "Weapon 2", craft(base, {"IncreasedLife7","LocalIncreasedEnergyShieldPercent5","FireResist5","ColdResist5","LightningResist5"})) end
		end
	end
	build.itemsTab:PopulateSlots()
	build:Rebuild()
end

local function allocate(build, ascendancy, maps, progress)
	local spec = build.spec
	local limit = ascendancy and 8 or budget
	while true do
		local passive, asc = spec:CountAllocNodes()
		local remaining = limit - (ascendancy and asc or passive)
		if remaining <= 0 then break end
		local candidates = {}
		for _, node in pairs(spec.nodes) do
			local branch = ascendancy and node.ascendancyName == spec.curAscendClassBaseName or not ascendancy and not node.ascendancyName
			if branch and not node.alloc and node.path and #node.path > 0 and #node.path <= remaining
				and (node.type == "Notable" or remaining < 5 and node.type == "Normal")
				and not node.isMultipleChoiceOption and not node.isOnlyImage then
				candidates[#candidates+1] = node
			end
		end
		table.sort(candidates, function(a,b)
			if #a.path == #b.path then return a.id < b.id end
			return #a.path < #b.path
		end)
		local calc, base = build.calcsTab.calcs.getMiscCalculator(build)
		local best, bestGain
		for i=1, math.min(12, #candidates) do
			local node = candidates[i]
			local path = {}
			for _, part in ipairs(node.path) do path[part] = true end
			local gain = (score(calc({addNodes=path}, false), maps) - score(base, maps)) / #node.path
			if not bestGain or gain > bestGain then best, bestGain = node, gain end
			progress(ascendancy and "Calculando ascendencia" or "Calculando rutas de pasivas")
		end
		if not best or bestGain < -0.00001 then break end
		spec:AllocNode(best)
	end
	build:Rebuild()
end

-- Travel nodes already on the path can change attributes without spending another point.
local function balanceAttributes(build, progress)
	local spec = build.spec
	local attributeNames = { Strength="Str", Dexterity="Dex", Intelligence="Int" }
	for id, node in pairsSortByKey(spec.hashOverrides) do
		local out = build:GetOutput()
		local needed, largest = nil, 0
		for i, attr in ipairs(attributes) do
			local missing = deficit(out, attr)
			if missing > largest then needed, largest = i, missing end
		end
		if not needed then return end
		local donor = attributeNames[node.dn]
		if donor and spec.allocNodes[id] and out[donor] - (out["Req"..donor] or 0) >= 5 then
			spec:SwitchAttributeNode(id, needed)
			spec:BuildAllDependsAndPaths()
			build:Rebuild()
			progress("Ajustando atributos al equipo y las gemas")
		end
	end
end

local function selectSupports(build, group, maps, progress)
	local used = {}
	for index = 2, 5 do
		local skill = build.calcsTab.mainEnv.player.mainSkill
		local choices = {}
		for id, gem in pairs(data.gems) do
			local effect = gem.grantedEffect
			if effect.support and not effect.legacy and not gem.tags.lineage and not effect.fromItem and not effect.fromTree
				and not used[gem.gemFamily or gem.name] and calcLib.canGrantedEffectSupportActiveSkill(effect, skill) then
				choices[#choices+1] = id
			end
		end
		table.sort(choices)
		local calc, base = build.calcsTab.calcs.getMiscCalculator(build)
		local best, bestScore = nil, score(base, maps) + 0.00001
		for _, id in ipairs(choices) do
			local gem = data.gems[id]
			local instance = {gemId=id, gemData=gem, nameSpec=gem.name, skillId=gem.grantedEffectId, level=1, quality=0,
				enabled=true, enableGlobal1=true, enableGlobal2=true, count=1}
			group.gemList[index] = instance
			local output = calc(nil, false, {nodeAlloc=true, requirementsItems=true, skipEHP=true})
			local value = score(output, maps)
			if value > bestScore then best, bestScore = instance, value end
			progress("Probando soportes para el hueco "..(index-1))
		end
		group.gemList[index] = best
		if not best then break end
		used[best.gemData.gemFamily or best.nameSpec] = true
		build.skillsTab:ProcessSocketGroup(group)
		build:Rebuild()
	end
end

-- Compare obtainable swaps against the finished rare set, preserving its weapon layout.
local uniqueChoices = { Goldrim=true, Wanderlust=true, Blackgleam=true, Lifesprig=true,
	Oaksworn=true, Polcirkeln=true, ["Death Rush"]=true, ["Atziri's Disdain"]=true,
	["The Three Dragons"]=true, ["Meginord's Girdle"]=true }
local function compareUniques(build, output, maps, progress)
	local calc = build.calcsTab.calcs.getMiscCalculator(build)
	local bestScore, bestName, description
	for _, item in pairs(main.uniqueDB.list) do
		if uniqueChoices[item.title] and item.source ~= "No longer obtainable" and item.league ~= "Race Events" then
			local slot = build.itemsTab:GetComparisonSlotNameForItem(item)
			local equipped = slot and build.itemsTab.items[build.itemsTab.slots[slot].selItemId]
			if equipped and equipped.type == item.type and build.itemsTab:IsItemValidForSlot(item, slot) then
				local candidate = calc({repSlotName=slot, repItem=item}, false)
				local value = score(candidate, maps)
				if damage(candidate) > 0 and (candidate.SpiritUnreserved or 0) >= 0
					and deficit(candidate, "Str") + deficit(candidate, "Dex") + deficit(candidate, "Int") == 0
					and (not bestScore or value > bestScore or value == bestScore and item.title < bestName) then
					bestScore, bestName = value, item.title
					description = string.format("Alternativa única: %s (%s). Cambio: %+.1f%% DPS, %+.0f vida, %+.0f escudo de energía.",
						item.title, slot, 100*(damage(candidate)/damage(output)-1), (candidate.Life or 0)-(output.Life or 0),
						(candidate.EnergyShield or 0)-(output.EnergyShield or 0))
				end
				progress("Comparando únicos")
			end
		end
	end
	return description
end

local function export(build, gem, maps, alternative)
	local output = build:GetOutput()
	local damageLabel = output.Minion and "DPS de un esbirro" or "DPS de la habilidad"
	local lines = {
		"Generada localmente por PoB | "..build.spec.curAscendClassName.." | "..gem.name,
		"Nivel 90. Prioridad: "..(maps and "limpieza de mapas" or "jefes")..". Enemigo: jefe estándar.",
		string.format("%s: %.0f. Movimiento: %+.0f%%. Vida: %.0f. Escudo de energía: %.0f.",
			damageLabel, damage(output), ((output.EffectiveMovementSpeedMod or 1)-1)*100, output.Life or 0, output.EnergyShield or 0),
		"Mapas: la comparación estima cobertura a partir de proyectiles, cadenas, perforaciones, bifurcaciones, radio y movimiento.",
		"Equipo: consulta los prefijos y sufijos en Items. Cada pieza rara usa tiradas medias.",
		"Los tiempos de mapa, el coste en comercio y el tiempo esquivando al jefe dependen de la partida.",
	}
	if alternative then table.insert(lines, alternative) end
	for _, element in ipairs({"Fire","Cold","Lightning","Chaos"}) do
		if (output[element.."Resist"] or 0) < 75 then
			table.insert(lines, "Resistencia por reforzar: "..element.." ("..(output[element.."Resist"] or 0).."%).")
		end
	end
	if (output.ManaRegenRecovery or 0) < (output.ManaPerSecondCost or 0) then
		table.insert(lines, "El consumo sostenido de maná supera la regeneración. Revisa recuperación y frasco.")
	end
	if gem.grantedEffect.skillTypes[SkillType.RequiresCharges] then
		table.insert(lines, "La habilidad exige cargas. Comprueba cómo generarlas y mantenerlas frente a un jefe.")
	end
	table.insert(lines, "Comprueba los requisitos de la rotación (cargas, cadáveres o activaciones) en Skills.")
	local root = {elem="PathOfBuilding2", {elem="Build", attrib={level="90", characterLevelAutoMode="false",
		className=build.spec.curClassName, ascendClassName=build.spec.curAscendClassName,
		targetVersion=liveTargetVersion, viewMode="TREE", mainSocketGroup=tostring(build.mainSocketGroup)}}, {elem="Notes", table.concat(lines,"\n")}}
	for _, name in ipairs({"Skills","Tree","Items","Config"}) do
		local section = {elem=name}
		build.savers[name]:Save(section)
		table.insert(root, section)
	end
	return common.xml.ComposeXML(root)
end

function generator.generate(className, ascName, skillName, maps, progress)
	progress = progress or function() end
	local tree = main.tree[latestTreeVersion]
	local classId = tree.classNameMap[className]
	local ascId
	for id, asc in ipairs(tree.classes[classId] and tree.classes[classId].classes or {}) do
		if asc.name == ascName then ascId = id end
	end
	if not ascId then return nil, "Selecciona una ascendencia válida para la clase." end
	local gem
	for id, candidate in pairsSortByKey(data.gems) do
		if candidate.name == skillName and generator.isActiveGem(candidate) then
			gem = candidate
			break
		end
	end
	if not gem then return nil, "Selecciona una gema activa que pueda engarzarse." end
	local skillTypes = gem.grantedEffect.skillTypes
	if skillTypes[SkillType.Meta] or skillTypes[SkillType.Triggered] then
		return nil, "Esta habilidad necesita una activación u otra habilidad. Elige la gema principal que inflige el daño."
	end
	local seed = {elem="PathOfBuilding2", {elem="Build",attrib={level="90",characterLevelAutoMode="false"}},
		{elem="Skills",{elem="SkillSet",attrib={id="1"},{elem="Skill",attrib={enabled="true"},
			{elem="Gem",attrib={gemId=gem.id,nameSpec=gem.name,level=tostring(math.min(16,gem.naturalMaxLevel)),quality="0",enabled="true"}}}}}}
	local build = new("CompareEntry"):CompareEntry(assert(common.xml.ComposeXML(seed)), skillName)
	local group = build.skillsTab.socketGroupList[1]
	build.spec:SelectClass(classId)
	build.spec:SelectAscendClass(ascId)
	build.configTab.input.enemyIsBoss = "Boss"
	build.configTab:BuildModList()
	equipArmour(build, gem)
	equipFlasks(build)
	chooseWeapon(build, gem, maps, progress)
	local function matches()
		local mainSkill = build.calcsTab.mainEnv.player.mainSkill
		return mainSkill.activeEffect.grantedEffect == gem.grantedEffect and not mainSkill.disableReason and damage(build:GetOutput()) > 0
	end
	if not matches() then return nil, "PoB no obtiene daño directo o de esbirro con esta habilidad. Prueba otra gema principal." end
	allocate(build, true, maps, progress)
	allocate(build, false, maps, progress)
	selectSupports(build, group, maps, progress)
	build:Rebuild()
	balanceAttributes(build, progress)
	local output = build:GetOutput()
	for _, attr in ipairs(attributes) do
		if deficit(output, attr) > 0 then return nil, "El equipo calculado necesita "..deficit(output,attr).." puntos más de "..attr..". No se ha encontrado una combinación equipable." end
	end
	if not matches() or (output.SpiritUnreserved or 0) < 0 then return nil, "La configuración final no supera la comprobación de daño o espíritu de PoB." end
	local alternative = compareUniques(build, output, maps, progress)
	return export(build, gem, maps, alternative)
end

function generator.open(className, ascName, skillName, maps)
	local phase = "Preparando el personaje"
	local controls = {}
	controls.status = new("LabelControl"):LabelControl(nil, {0, 27, 0, 16}, function() return phase end)
	controls.cancel = new("ButtonControl"):ButtonControl(nil, {0, 62, 100, 21}, "Cancelar", function() main:ClosePopup() end)
	local popup = main:OpenPopup(420, 105, "Generar "..skillName, controls, nil, nil, "cancel")
	local start = GetTime()
	local calls = 0
	local worker = coroutine.create(function()
		return generator.generate(className, ascName, skillName, maps, function(message)
			phase = message
			calls = calls + 1
			if GetTime() - start >= 18 or calls >= 16 then
				coroutine.yield()
				start, calls = GetTime(), 0
			end
		end)
	end)
	main.onFrameFuncs.buildGenerator = function()
		if main.popups[1] ~= popup then
			main.onFrameFuncs.buildGenerator = nil
			return
		end
		local ok, xml, reason = coroutine.resume(worker)
		if coroutine.status(worker) ~= "dead" then return end
		main.onFrameFuncs.buildGenerator = nil
		main:ClosePopup()
		if not ok or not xml then
			main:OpenMessagePopup("Generador local", tostring(ok and reason or xml))
			return
		end
		main:ClosePopup()
		main:SetMode("BUILD", false, ascName.." - "..skillName.." (local)", xml)
	end
end

return generator
