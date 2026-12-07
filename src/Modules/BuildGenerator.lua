-- Build a fresh character against the installed tree, gem, item and modifier data.
-- CompareEntry gives the search its own editable spec and PoB calculation environment.
local generator = {}
local attributes = { "Str", "Dex", "Int" }
local milestones = {
	{ level=20, ascendancy=0 }, { level=30, ascendancy=2 }, { level=50, ascendancy=4 },
	{ level=70, ascendancy=6 }, { level=90, ascendancy=8 },
}

local rules = LoadModule("Modules/BuildGeneratorRules")
local addUtilitySkills = LoadModule("Modules/BuildGeneratorSkills")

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

local function equipArmour(build, gem, spirit)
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
		equip(build, slot, craft(base, {"MovementVelocity5",spirit and "IncreasedSpirit5" or "IncreasedLife7","IncreasedLife7",def,stat,resists[index],resists[index % #resists + 1]}))
	end
	equip(build, "Amulet", craft("Stellar Amulet", {"IncreasedLife7",spirit and "IncreasedSpirit5" or "IncreasedMana7","IncreasedMana7","AllAttributes5",stat,"FireResist5"}))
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

local function allocate(build, limit, ascendancy, maps, progress, blink)
	local spec = build.spec
	while true do
		local passive, asc = spec:CountAllocNodes()
		local remaining = limit - (ascendancy and asc or passive)
		if remaining <= 0 then break end
		local candidates, travel = {}, {}
		for _, node in pairs(spec.nodes) do
			local branch = ascendancy and node.ascendancyName == spec.curAscendClassBaseName or not ascendancy and not node.ascendancyName
			if branch and not node.alloc and node.path and #node.path > 0 and #node.path <= remaining
				and not node.isFreeAllocate
				and not node.isMultipleChoiceOption and not node.isOnlyImage then
				if node.type == "Notable" or ascendancy and node.type == "Keystone" or remaining < 5 and node.type == "Normal" then
					candidates[#candidates+1] = node
				elseif node.type == "Normal" then
					travel[#travel+1] = node
				end
			end
		end
		if #candidates == 0 then candidates = travel end
		table.sort(candidates, function(a,b)
			if #a.path == #b.path then return a.id < b.id end
			return #a.path < #b.path
		end)
		local calc, base = build.calcsTab.calcs.getMiscCalculator(build)
		local blinkCalc, blinkBase
		if blink then
			build:SetMainSocketGroup(2)
			blinkCalc, blinkBase = build.calcsTab.calcs.getMiscCalculator(build)
			build:SetMainSocketGroup(1)
		end
		local best, bestGain
		for i=1, math.min(12, #candidates) do
			local node = candidates[i]
			local path = {}
			for _, part in ipairs(node.path) do path[part] = true end
			local override = {addNodes=path}
			local gain = score(calc(override, false), maps) - score(base, maps)
			if blinkCalc and blinkBase.Cooldown then
				build:SetMainSocketGroup(2)
				local cooldown = blinkCalc(override, false).Cooldown
				build:SetMainSocketGroup(1)
				if cooldown and cooldown > 0 then gain = gain + 2 * math.log(blinkBase.Cooldown / cooldown) end
			end
			gain = gain / #node.path
			if not bestGain or gain > bestGain then best, bestGain = node, gain end
			progress(ascendancy and "Calculando ascendencia" or "Calculando rutas de pasivas")
		end
		if not best then return false end
		spec:AllocNode(best)
	end
	build:Rebuild()
	return true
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
			if effect.support and rules.supports[gem.name] and not effect.legacy and not gem.tags.lineage and not effect.fromItem and not effect.fromTree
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

local function buildMilestones(build, maps, progress, blink)
	local stages = {}
	for _, milestone in ipairs(milestones) do
		local points = milestone.level - 1
		for _, reward in ipairs(data.questRewards) do
			if reward.questPoints and reward.AreaLevel <= milestone.level then points = points + reward.questPoints end
		end
		if not allocate(build, milestone.ascendancy, true, maps, progress, blink) then return end
		local target
		repeat
			target = points + (build:GetOutput().ExtraPoints or 0)
			if not allocate(build, target, false, maps, progress, blink) then return end
		until target == points + (build:GetOutput().ExtraPoints or 0)
		local stage = {level=milestone.level, nodes={}, title=string.format("Nivel %d | %d pasivas | %d ascendencia", milestone.level, target, milestone.ascendancy)}
		for id in pairs(build.spec.allocNodes) do table.insert(stage.nodes, id) end
		table.insert(stages, stage)
	end
	return stages
end

-- Serialize each prefix of the route with the final choices on shared attribute nodes.
local function saveTrees(build, stages)
	local section = {elem="Tree", attrib={activeSpec=tostring(#stages)}}
	local final = build.spec
	local earlier = new("PassiveSpec"):PassiveSpec(build, final.treeVersion)
	for i, stage in ipairs(stages) do
		local spec = final
		if i < #stages then
			spec = earlier
			local overrides = {}
			for _, id in ipairs(stage.nodes) do overrides[id] = final.hashOverrides[id] end
			spec:ImportFromNodeList(nil, final.curClassId, final.curAscendClassId, 0, stage.nodes, {}, overrides, {})
		end
		local child = {elem="Spec"}
		spec:Save(child)
		child.attrib.title = stage.title
		table.insert(section, child)
	end
	return section
end

local function export(build, gem, maps, alternative, stages, extraNotes)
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
	table.insert(lines, "En Tree elige Nivel 20, 30, 50, 70 o 90. Cada árbol conserva los puntos anteriores. Las etapas suponen los libros de pasivas de las zonas alcanzadas y las pruebas de ascendencia correspondientes.")
	table.insert(lines, "Estos pasos guían el árbol. El equipo, las gemas y las cifras de daño corresponden al nivel 90.")
	for _, note in ipairs(extraNotes) do table.insert(lines, note) end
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
	table.insert(root, saveTrees(build, stages))
	for _, name in ipairs({"Skills","Items","Config"}) do
		local section = {elem=name}
		build.savers[name]:Save(section)
		table.insert(root, section)
	end
	return common.xml.ComposeXML(root)
end

local gemIndex
local function catalogue()
	if not gemIndex then
		gemIndex = {}
		for _, gem in pairsSortByKey(data.gems) do
			if rules.gemAvailable(gem) and not gemIndex[gem.name] then gemIndex[gem.name] = gem end
		end
	end
	return gemIndex
end

local function findGem(name)
	return catalogue()[name]
end

local selectable = {}
function generator.isActiveGem(gem)
	if not rules.selectable(gem) then return false end
	if rules.direct(gem) then return true end
	if selectable[gem.name] == nil then
		selectable[gem.name] = false
		for _, other in pairs(catalogue()) do
			if rules.driverFits(gem, other) then
				selectable[gem.name] = true
				break
			end
		end
	end
	return selectable[gem.name]
end

local function skillXML(gem, label, level)
	return {elem="Skill", attrib={enabled="true", label=label, set1="true", set2="true"},
		{elem="Gem", attrib={gemId=gem.id, nameSpec=gem.name, level=tostring(level), quality="0", enabled="true"}}}
end

-- A gem can expose several playable actions, for example loading vs firing ammunition.
local function selectDamageAction(build, group)
	local actions = group.displaySkillList or {}
	if #actions == 1 then
		local main = build.calcsTab.mainEnv.player.mainSkill
		if main.activeEffect.srcInstance == group.gemList[1] and not main.disableReason and damage(build:GetOutput()) > 0 then
			return main.activeEffect.grantedEffect
		end
		return
	end
	local selected, best = nil, 0
	for i, skill in ipairs(group.displaySkillList or {}) do
		if skill.activeEffect.srcInstance == group.gemList[1] then
			group.mainActiveSkill, group.mainActiveSkillCalcs = i, i
			build:Rebuild()
			local main = build.calcsTab.mainEnv.player.mainSkill
			local value = damage(build:GetOutput())
			if not main.disableReason and value > best then selected, best = i, value end
		end
	end
	if selected then
		group.mainActiveSkill, group.mainActiveSkillCalcs = selected, selected
		build:Rebuild()
		return build.calcsTab.mainEnv.player.mainSkill.activeEffect.grantedEffect
	end
end

local function generateCandidate(classId, ascId, gem, companion, utility, maps, progress, probe)
	local focus = utility and companion or gem
	local set = {elem="SkillSet",attrib={id="1"}, skillXML(gem, companion and "Daño - "..gem.name or nil, 16)}
	if companion then
		local role = utility and "Objetivo - " or "Preparación - "
		local required = skillXML(companion, role..companion.name, utility and 16 or rules.tiers[companion.name])
		table.insert(set, required)
		local extra = rules.extraSkills[companion.name]
		if extra then
			local requiredGem = findGem(extra.name)
			table.insert(set, skillXML(requiredGem, extra.role.." - "..extra.name, rules.tiers[extra.name]))
		elseif rules.endurance[companion.name] then
			local stun = skillXML(findGem("Boneshatter"), "Generar aguante - Boneshatter", rules.tiers.Boneshatter)
			for _, support in pairsSortByKey(data.gems) do
				if support.name == "Enduring Impact I" and rules.supports[support.name] then
					table.insert(stun, skillXML(support, nil, 1)[1])
					break
				end
			end
			if #stun ~= 2 then return nil, "Falta el soporte que genera cargas de aguante." end
			table.insert(set, stun)
		elseif companion.name == "Charged Staff" then
			local chargeGem = findGem("Siphoning Strike")
			table.insert(set, skillXML(chargeGem, "Generar poder - "..chargeGem.name, rules.tiers[chargeGem.name]))
		elseif companion.name == "Sacrifice" then
			local skeleton = findGem("Skeletal Sniper")
			table.insert(set, skillXML(skeleton, "Cadáveres - "..skeleton.name, rules.tiers[skeleton.name]))
		end
	end
	local seed = {elem="PathOfBuilding2", {elem="Build",attrib={level="90",characterLevelAutoMode="false"}},
		{elem="Skills", set}}
	local build = new("CompareEntry"):CompareEntry(assert(common.xml.ComposeXML(seed)), focus.name)
	local group = build.skillsTab.socketGroupList[1]
	build.spec:SelectClass(classId)
	build.spec:SelectAscendClass(ascId)
	build.configTab.input.enemyIsBoss = "Boss"
	build.configTab:BuildModList()
	equipArmour(build, gem, companion and (companion.tags.persistent or gem.tags.persistent))
	equipFlasks(build)
	chooseWeapon(build, gem, maps, progress)
	if probe then return build end
	local damageEffect = selectDamageAction(build, group)
	local function matches()
		local skill = build.calcsTab.mainEnv.player.mainSkill
		return damageEffect and skill.activeEffect.grantedEffect == damageEffect and not skill.disableReason and damage(build:GetOutput()) > 0
	end
	if not matches() then return nil, "PoB no obtiene daño con el equipo y las habilidades elegidos." end
	local blink = focus.name == "Blink"
	if blink then
		local blinkGroup = build.skillsTab.socketGroupList[2]
		for index, skill in ipairs(blinkGroup.displaySkillList or {}) do
			if skill.activeEffect.grantedEffect.id == "BlinkPlayer" then
				blinkGroup.mainActiveSkill, blinkGroup.mainActiveSkillCalcs = index, index
			end
		end
	end
	local stages = buildMilestones(build, maps, progress, blink)
	if not stages then return nil, "PoB no ha encontrado una ruta conectada que complete los puntos de esta ascendencia." end
	selectSupports(build, group, maps, progress)
	build:Rebuild()
	balanceAttributes(build, progress)
	local output = build:GetOutput()
	if companion and deficit(output,"Str") + deficit(output,"Dex") + deficit(output,"Int") > 0 then
		build.skillsTab.socketGroupList[2].gemList[1].level = rules.tiers[companion.name]
		build.skillsTab:ProcessSocketGroup(build.skillsTab.socketGroupList[2])
		build:Rebuild()
		balanceAttributes(build, progress)
		output = build:GetOutput()
	end
	for _, attr in ipairs(attributes) do
		if deficit(output, attr) > 0 then return nil, "El equipo calculado necesita "..deficit(output,attr).." puntos más de "..attr..". No se ha encontrado una combinación equipable." end
	end
	if not matches() or (output.SpiritUnreserved or 0) < 0 then return nil, "La configuración final no supera la comprobación de daño o espíritu de PoB." end
	local extraNotes, reason = addUtilitySkills(build, gem, progress, rules, companion, utility)
	if not extraNotes then return nil, reason end
	local focusValue = 0
	if companion then
		local focusGroup = build.skillsTab.socketGroupList[2]
		local valid = false
		local linked = not rules.metaSupport(companion)
		for _, skill in ipairs(build.calcsTab.mainEnv.player.activeSkillList) do
			if not skill.disableReason and not skill.activeEffect.statSet.skillFlags.disable then
				if skill.activeEffect.srcInstance == focusGroup.gemList[1] then valid = true end
				if focusGroup.gemList[2] and skill.activeEffect.srcInstance == focusGroup.gemList[2] then
					for _, effect in ipairs(skill.effectList) do
						if effect.grantedEffect == rules.metaSupport(companion) then linked = true end
					end
				end
			end
		end
		if not valid or not linked then return nil, "PoB no puede activar la gema objetivo y sus habilidades con este equipo." end
		if utility then
			table.insert(extraNotes, 1, "Gema objetivo: "..focus.name..". El DPS mostrado corresponde a "..gem.name..".")
		else
			table.insert(extraNotes, 1, "Usa "..companion.name.." para preparar "..gem.name..".")
		end
		if focus.name == "Blink" then
			build:SetMainSocketGroup(2)
			build:Rebuild()
			local cooldown = build:GetOutput().Cooldown
			if not cooldown or cooldown <= 0 then return nil, "PoB no ha podido calcular la recarga de Blink." end
			table.insert(extraNotes, string.format("Blink: %.2f s de recarga. Reserva espíritu en ambos juegos de armas. Teletranspórtate para recolocarte antes de volver a atacar. El teletransporte no activa Cast on Dodge.", cooldown))
			focusValue = -2 * math.log(cooldown)
			build:SetMainSocketGroup(1)
			build:Rebuild()
		end
	end
	if rules.requirements[focus.name] then table.insert(extraNotes, rules.requirements[focus.name]) end
	local tier = rules.tiers[focus.name]
	local level = focus.grantedEffect.levels[tier] and focus.grantedEffect.levels[tier].levelRequirement
	table.insert(extraNotes, "Grabado de "..focus.name..": gema sin cortar de nivel "..tier..(level and " o superior. Nivel de personaje mínimo "..level or " o superior")..".")
	table.insert(extraNotes, "Ficha de la gema: https://poe2db.tw/us/"..focus.name:gsub(" ", "_"))
	-- Recheck the exported weapon set after all optional skills and supports:
	-- an extra reservation or a disabled prerequisite can invalidate an otherwise
	-- high-scoring candidate.
	for _, group in ipairs(build.skillsTab.socketGroupList) do
		if not group.source and group.enabled then
			local available = false
			for _, action in ipairs(group.displaySkillList or {}) do
				if action.activeEffect.srcInstance == group.gemList[1] and not action.disableReason
					and not action.activeEffect.statSet.skillFlags.disable then available = true end
			end
			if not available then return nil, "PoB no puede usar "..group.gemList[1].nameSpec.." en el juego de armas seleccionado." end
		end
	end
	local result = build:GetOutput()
	if (result.SpiritUnreserved or 0) < 0 or (result.ManaCost or 0) > (result.ManaUnreserved or 0)
		or deficit(result,"Str") + deficit(result,"Dex") + deficit(result,"Int") > 0 or not matches() then
		return nil, "El resultado no cumple los requisitos finales de daño, atributos o recursos."
	end
	local alternative = compareUniques(build, result, maps, progress)
	return export(build, focus, maps, alternative, stages, extraNotes), nil, score(result, maps) + focusValue
end

-- Reuse an equipped test character for candidates with the same weapon and
-- attribute profile. Finalists each get their own full equipment and tree search.
local function rankDrivers(classId, ascId, focus, maps, progress)
	local candidates = {}
	for name, gem in pairs(catalogue()) do
		if rules.driverFits(focus, gem) then
			local profile = table.concat({gem.weaponRequirements or "", gem.gemType, gem.reqStr, gem.reqDex, gem.reqInt,
				tostring(gem.grantedEffect.skillTypes[SkillType.RequiresShield]), tostring(gem.tags.minion or false)}, "/")
			table.insert(candidates, {name=name, gem=gem, profile=profile})
		end
	end
	table.sort(candidates, function(a,b)
		if a.profile ~= b.profile then return a.profile < b.profile end
		return a.name < b.name
	end)
	local build, profile
	local ranked = {}
	for _, candidate in ipairs(candidates) do
		local gem = candidate.gem
		progress("Evaluando "..candidate.name.." con "..focus.name)
		if profile ~= candidate.profile then
			profile = candidate.profile
			build = generateCandidate(classId, ascId, gem, focus, true, maps, progress, true)
		elseif build then
			local group = build.skillsTab.socketGroupList[1]
			group.mainActiveSkill, group.mainActiveSkillCalcs = 1, 1
			group.gemList = {{gemId=gem.id, nameSpec=gem.name, level=16, quality=0, enabled=true, enableGlobal1=true, enableGlobal2=true, count=1}}
			build.skillsTab:ProcessSocketGroup(group)
			build:Rebuild()
		end
		if build and selectDamageAction(build, build.skillsTab.socketGroupList[1]) then
			local out = build:GetOutput()
			candidate.value = score(out, maps) - math.max(0, -(out.SpiritUnreserved or 0)) * 0.04
			table.insert(ranked, candidate)
		end
	end
	table.sort(ranked, function(a,b)
		if a.value ~= b.value then return a.value > b.value end
		return a.name < b.name
	end)
	return ranked
end

-- Used by the offline catalogue refresh. Probe all actions independently of
-- the previous snapshot, including skills which previously had no damage.
function generator.probeAction(name)
	local gem = findGem(name)
	if not gem then return false end
	local tree = main.tree[latestTreeVersion]
	local build = generateCandidate(tree.classNameMap.Ranger, 1, gem, nil, false, true, function() end, true)
	return selectDamageAction(build, build.skillsTab.socketGroupList[1]) ~= nil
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
	local chosen = findGem(skillName)
	if not chosen or not generator.isActiveGem(chosen) then return nil, "Esta gema carece de una configuración disponible." end
	if rules.direct(chosen) then
		return generateCandidate(classId, ascId, chosen, findGem(rules.setups[skillName]), false, maps, progress)
	end
	local ranked = rankDrivers(classId, ascId, chosen, maps, progress)
	local best, bestValue, reason
	local evaluated = 0
	for _, candidate in ipairs(ranked) do
		progress("Optimizando "..chosen.name.." con "..candidate.name)
		local xml, err, value = generateCandidate(classId, ascId, candidate.gem, chosen, true, maps, progress)
		if xml then
			evaluated = evaluated + 1
			if not bestValue or value > bestValue then best, bestValue = xml, value end
			if evaluated == 3 then break end
		end
		reason = err or reason
	end
	return best, not best and (reason or "Ninguna combinación cumple los requisitos.") or nil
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
