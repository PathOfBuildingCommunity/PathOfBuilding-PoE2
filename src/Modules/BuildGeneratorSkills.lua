-- Supplement the chosen main skill with groups that work on the same weapon set.
-- Measure damage against the configured boss with each group selected in turn.
local tactics = {
	["Snipe"]="Canaliza mientras el jefe esté quieto y suelta con el indicador de precisión.",
	["Stormcaller Arrow"]="Clava la flecha en el jefe para que el rayo retardado lo alcance.",
	["Armour Breaker"]="Golpea para romper la armadura y luego vuelve a tu habilidad principal.",
	["Shockwave Totem"]="Coloca el tótem cerca del jefe para que siga golpeando mientras atacas.",
	["Tempest Bell"]="Acumula combo con otros golpes, coloca la campana y golpéala junto al jefe.",
	["Wave of Frost"]="Úsala para golpear mientras retrocedes y vuelves a colocarte.",
	["Orb of Storms"]="Coloca el orbe cerca del jefe y vuelve a tu habilidad principal.",
	["Solar Orb"]="Coloca el orbe donde el jefe vaya a quedarse para aprovechar sus pulsos.",
	["Frost Bomb"]="Sitúa la bomba debajo del jefe para aplicarle exposición elemental.",
	["Essence Drain"]="Renueva el daño degenerativo cuando expire.",
	["Contagion"]="Mantén el efecto de caos sobre el jefe mientras usas la habilidad principal.",
	["Spearfield"]="Coloca las lanzas en la trayectoria del jefe.",
	["Storm Lance"]="Lanza la lanza cerca del jefe para aprovechar sus descargas.",
	["Explosive Grenade"]="Anticipa el movimiento del jefe durante la mecha de la granada.",
	["Gas Grenade"]="Mantén al jefe dentro de la nube. El fuego puede detonarla.",
	["Rampage"]="Carga cuando tengas espacio. Mantener la canalización consume rabia.",
	["Pounce"]="Salta sobre el jefe cuando sea seguro acercarse.",
}

local function makeGem(gem, level)
	return {gemId=gem.id, nameSpec=gem.name, level=level, quality=0, enabled=true,
		enableGlobal1=true, enableGlobal2=true, count=1}
end

local function usable(out)
	if (out.SpiritUnreserved or 0) < 0 or (out.ManaCost or 0) > (out.ManaUnreserved or 0) then return false end
	for _, attr in ipairs({"Str", "Dex", "Int"}) do
		if (out["Req"..attr] or 0) > (out[attr] or 0) then return false end
	end
	return true
end

local function dps(out)
	return math.max(out.CombinedDPS or 0, out.Minion and out.Minion.CombinedDPS or 0)
end

return function(build, mainGem, progress, rules, companion, utility)
	local tab = build.skillsTab
	local groups = tab.socketGroupList
	local gems, used, families, notes = {}, {[mainGem.name]=true}, {}, {}
	if companion then
		for _, group in ipairs(groups) do
			for _, instance in ipairs(group.gemList) do used[instance.nameSpec] = true end
		end
		if companion.name == "Cast on Dodge" or companion.name == "Mirage Archer" then used.Blink = true end
	end
	for _, gem in pairsSortByKey(data.gems) do
		local effect = gem.grantedEffect
		if (rules.gemAvailable(gem) or effect.support and rules.supports[gem.name]) and not effect.legacy and not effect.fromTree and not effect.fromItem and not gems[gem.name] then
			gems[gem.name] = gem
		end
	end
	for _, instance in ipairs(groups[1].gemList) do
		if instance.gemData.gemFamily then families[instance.gemData.gemFamily] = true end
	end
	local slot = build.itemsTab.slots["Weapon 1"]
	local weapon = build.itemsTab.items[slot.selItemId]
	local weaponType = weapon and weapon.type
	local movement, curses, bossSkills = {}, {}, {}
	for name, gem in pairsSortByKey(gems) do
		if rules.gemAvailable(gem) then
			if (gem.tags.travel or gem.grantedEffect.skillTypes[SkillType.Travel] or name == "Escape Shot")
				and (not rules.setups[name] or used[rules.setups[name]]) then table.insert(movement, name) end
			if gem.tags.curse and not gem.tags.meta then table.insert(curses, name) end
			if rules.direct(gem) and (not rules.setups[name] or used[rules.setups[name]]) then table.insert(bossSkills, name) end
		end
	end
	local function selectGroup(index)
		build:SetMainSocketGroup(index)
		build:Rebuild()
	end
	local function evaluate(group)
		local index = isValueInArray(groups, group)
		selectGroup(index)
		local skill = build.calcsTab.mainEnv.player.mainSkill
		local out = build:GetOutput()
		local valid = skill.activeEffect.srcInstance == group.gemList[1] and not skill.disableReason
			and not skill.activeEffect.statSet.skillFlags.disable and usable(out)
		if valid and group.gemList[2] then
			valid = false
			for _, effect in ipairs(skill.effectList) do
				if effect.srcInstance == group.gemList[2] then valid = true end
			end
		end
		local ownDPS = dps(out)
		selectGroup(1)
		local primary = build:GetOutput()
		return valid and usable(primary) and dps(primary) > 0, ownDPS, dps(primary), out.Cooldown
	end
	local function addRole(label, candidates, mode)
		local best, bestValue
		local baseline = dps(build:GetOutput())
		for _, name in ipairs(candidates) do
			local gem = gems[name]
			local types = gem and gem.grantedEffect.weaponTypes
			if gem and not used[name] and (not types or types[weaponType]) then
				local minLevel = rules.tiers[name]
				local level = math.max(minLevel, math.min(16, gem.naturalMaxLevel))
				while true do
					local group = {enabled=true, label=label.." - "..name, gemList={makeGem(gem, level)}}
					table.insert(groups, group)
					tab:ProcessSocketGroup(group)
					local valid, ownDPS, primaryDPS, cooldown = evaluate(group)
					table.remove(groups, isValueInArray(groups, group))
					local value = mode == "damage" and ownDPS or mode == "debuff" and primaryDPS - baseline or 1 / math.max(1, cooldown or 1)
					if mode == "movement" and gem.weaponRequirements then value = value + 1 end
					if valid and value > 0 and (not bestValue or value > bestValue) then best, bestValue = group, value end
					progress("Probando "..name.." para "..label)
					if valid or level == minLevel then break end
					level = minLevel
				end
			end
		end
		if best then
			used[best.gemList[1].nameSpec] = true
			table.insert(groups, best)
			tab:ProcessSocketGroup(best)
			selectGroup(isValueInArray(groups, best))
			local active = build.calcsTab.mainEnv.player.mainSkill
			-- Use PoB's accelerated gem comparison while the tree and items stay
			-- fixed. Fully recalculate the winning links before accepting them.
			if mode == "debuff" then selectGroup(1) end
			local calc, base = build.calcsTab.calcs.getMiscCalculator(build)
			local function benefit(out)
				if mode == "movement" and out.Cooldown then return 1 / math.max(0.01, out.Cooldown) end
				return dps(out)
			end
			local ranked = {}
			local baselineValue = benefit(base)
			for name, support in pairsSortByKey(gems) do
				if support.grantedEffect.support and not support.tags.lineage and not families[support.gemFamily or name]
					and calcLib.canGrantedEffectSupportActiveSkill(support.grantedEffect, active) then
					local instance = makeGem(support, 1)
					instance.gemData, instance.skillId = support, support.grantedEffectId
					best.gemList[2] = instance
					local out = calc(nil, false, {nodeAlloc=true, requirementsItems=true, skipEHP=true})
					local value = benefit(out)
					if usable(out) and value > baselineValue then table.insert(ranked, {instance=instance, value=value}) end
					progress("Evaluando soportes de "..best.gemList[1].nameSpec)
				end
			end
			table.sort(ranked, function(a,b)
				if a.value == b.value then return a.instance.nameSpec < b.instance.nameSpec end
				return a.value > b.value
			end)
			best.gemList[2] = nil
			for _, entry in ipairs(ranked) do
				best.gemList[2] = entry.instance
				tab:ProcessSocketGroup(best)
				if evaluate(best) then
					families[entry.instance.gemData.gemFamily or entry.instance.nameSpec] = true
					break
				end
				best.gemList[2] = nil
			end
			tab:ProcessSocketGroup(best)
		end
		selectGroup(1)
		return best and best.gemList[1].nameSpec
	end

	-- Test every socketable active effect against the meta gem's native support
	-- expression, then require an actual support link in the calculated skill.
	local meta = companion and rules.metaSupport(companion)
	if meta then
		local group = groups[2]
		local bestPayload, bestValue
		for name, payload in pairsSortByKey(gems) do
			local effect = payload.grantedEffect
			local types = effect.skillTypes
			if rules.gemAvailable(payload) and not used[name] and not types[SkillType.Meta]
				and not rules.setups[name] and not effect.cannotBeSupported
				and (#meta.requireSkillTypes == 0 or calcLib.doesTypeExpressionMatch(meta.requireSkillTypes, types))
				and not calcLib.doesTypeExpressionMatch(meta.excludeSkillTypes, types) then
				local level = math.max(rules.tiers[name], math.min(16, payload.naturalMaxLevel))
				for _, trial in ipairs({level, rules.tiers[name]}) do
					group.gemList[2] = makeGem(payload, trial)
					tab:ProcessSocketGroup(group)
					selectGroup(2)
					local linkedIndex
					for index, skill in ipairs(group.displaySkillList or {}) do
						if skill.activeEffect.srcInstance == group.gemList[2] and not skill.disableReason then
							for _, support in ipairs(skill.effectList) do
								if support.grantedEffect == meta then linkedIndex = index end
							end
						end
					end
					local valid
					if linkedIndex then
						group.mainActiveSkill, group.mainActiveSkillCalcs = linkedIndex, linkedIndex
						selectGroup(2)
						local out = build:GetOutput()
						valid = usable(out)
						local own = dps(out)
						selectGroup(1)
						local primary = build:GetOutput()
						valid = valid and usable(primary) and dps(primary)>0
						local value = dps(primary) + own
						if valid and (not bestValue or value > bestValue) then bestValue, bestPayload = value, group.gemList[2] end
					end
					progress("Probando "..name.." dentro de "..companion.name)
					if valid or trial == rules.tiers[name] then break end
				end
			end
		end
		if not bestPayload then return nil, "PoB no encuentra una gema engarzable que active "..companion.name.." con este equipo." end
		group.gemList[2] = bestPayload
		group.mainActiveSkill, group.mainActiveSkillCalcs = 1, 1
		tab:ProcessSocketGroup(group)
		used[bestPayload.nameSpec] = true
		selectGroup(1)
		table.insert(notes, companion.name.." activa "..bestPayload.nameSpec..". Su efecto depende de cumplir la condición de activación.")
	end
	local blinkFocus = utility and companion.name == "Blink"
	if blinkFocus then
		local group = groups[2]
		selectGroup(2)
		local shortest = build:GetOutput().Cooldown or math.huge
		local best
		for _, name in ipairs({"Cooldown Recovery I", "Cooldown Recovery II"}) do
			local support = gems[name]
			if support and not families[support.gemFamily] then
				group.gemList[2] = makeGem(support, 1)
				tab:ProcessSocketGroup(group)
				selectGroup(2)
				local cooldown = build:GetOutput().Cooldown
				if cooldown and cooldown < shortest and evaluate(group) then
					shortest, best = cooldown, group.gemList[2]
				end
			end
		end
		group.gemList[2] = best
		tab:ProcessSocketGroup(group)
		if best then families[best.gemData.gemFamily] = true end
		selectGroup(1)
	end
	local dodgeFocus = companion and (companion.name == "Cast on Dodge" or companion.name == "Mirage Archer")
	local travel = dodgeFocus and "voltereta normal para activar la gema objetivo" or blinkFocus and "Blink" or addRole("Movimiento", movement, "movement")
	table.insert(notes, travel and ("Movimiento: "..travel..".") or "Movimiento: usa la voltereta. Ninguna de las gemas de desplazamiento probadas encaja con este equipo y su reserva.")
	local curse = not (companion and (companion.tags.curse or companion.tags.mark or companion.name == "Blasphemy")) and addRole("Debilitar al jefe", curses, "debuff")
	if curse then table.insert(notes, "Jefes: aplica "..curse.." y renueva la maldición al expirar. El DPS principal presupone que está activa.") end
	if mainGem.tags.minion and mainGem.name:find("Skeletal", 1, true) then
		local offering = addRole("Ofrenda", {"Pain Offering"}, "debuff")
		if offering then table.insert(notes, "Jefes: usa Pain Offering sobre un esqueleto prescindible para potenciar a los esbirros cercanos mientras viva la espina.") end
	end
	local other = addRole("Daño a jefes", bossSkills, "damage")
	if other then
		table.insert(notes, "Jefes: "..other..". "..(tactics[other] or "Alterna con la habilidad principal cuando tengas una ventana para usarla.").." Consulta su daño por separado en Calcs.")
	elseif not curse then
		table.insert(notes, "Jefes: usa la habilidad principal. Las opciones secundarias probadas no cumplieron los requisitos de PoB.")
	end
	return notes
end
