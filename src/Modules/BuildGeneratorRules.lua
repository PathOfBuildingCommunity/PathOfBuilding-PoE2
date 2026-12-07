-- Local evidence for the selector. The two engraving tables exclude item grants,
-- ascendancy grants and internal skill effects which also exist in the calculator.
local rules = {tiers=LoadModule("Data/BuildGeneratorGems"), supports=LoadModule("Data/BuildGeneratorSupports")}
-- This snapshot records whether PoB returned damage in its standalone probe.
-- A negative result still allows the gem to be explored as a utility or meta skill.
local standalone = LoadModule("Data/BuildGeneratorDamage")

-- Meta gems expose the game's real support (e.g. trigger, aura, or totem).
-- Its required/excluded skill types define which active gems may be socketed.
function rules.metaSupport(gem)
	if not gem.grantedEffect.skillTypes[SkillType.Meta] then return end
	for i=1, 4 do
		local id = gem["additionalGrantedEffectId"..i]
		local effect = id and data.skills[id]
		if effect and effect.support then return effect end
	end
end

rules.requirements = {
	["Detonate Dead"]="Necesita cadáveres. Sacrifice permite consumir tus esqueletos revivibles incluso sin esbirros del jefe.",
	["Profane Ritual"]="Consume cadáveres. Con Sacrifice puedes usar tus esqueletos revivibles.",
	["Raise Zombie"]="Necesita cadáveres o cargas. Usa Sacrifice y los esqueletos revivibles cuando falten cadáveres.",
	["Tempest Bell"]="Golpea con Tempest Flurry para conseguir combo. Coloca la campana y sigue golpeándola junto al jefe.",
	["Dark Effigy"]="Aplica el daño de caos degenerativo de tu otra gema al jefe antes de colocar el tótem.",
	["Cast on Dodge"]="Acumula energía con la voltereta normal para activar el hechizo engarzado. Blink impide esa interacción.",
	["Cast on Critical"]="Los golpes críticos generan energía. El tiempo entre activaciones depende de los impactos reales.",
	["Cast on Elemental Ailment"]="Debes congelar, electrocutar con Shock o incendiar para generar energía. El umbral del jefe influye.",
	["Mirage Archer"]="Usa una voltereta normal para crear el arquero que dispara la gema engarzada.",
	["Mortar Cannon"]="Coloca la balista para que dispare la granada engarzada mientras usas la ballesta.",
	["Blasphemy"]="Acércate lo suficiente para que el aura aplique la maldición engarzada.",
	["Hammer of the Gods"]="Genera gloria con aturdimientos fuertes antes de usar el martillo.",
	["Lightning Warp"]="Fuera del umbral de ejecución del jefe, usa las bolas de Ball Lightning como destino.",
	["Magnetic Salvo"]="Coloca primero los proyectiles persistentes de Lightning Rod.",
	["Stormblast Bolts"]="Haz explotar los proyectiles de la ballesta con Explosive Shot.",
	["Frozen Locus"]="Destruye el cristal con tu otro ataque de bastón antes de volver a colocarte.",
	["Elemental Sundering"]="Inflige un estado elemental con la otra habilidad de lanza antes de consumirlo.",
	["Charged Staff"]="Aplica Shock con tu ataque de bastón. Consúmelo con Siphoning Strike para generar cargas de poder y activa Charged Staff.",
	["Charge Regulation"]="Genera cargas de aguante aturdiendo con Boneshatter y Enduring Impact. El beneficio depende de reponer las cargas consumidas.",
	["Ancestral Warrior Totem"]="Consigue tres cargas de aguante con aturdimientos fuertes de Boneshatter y Enduring Impact antes de colocar el tótem.",
	["Spell Totem"]="Acumula tres cargas con Boneshatter y Enduring Impact. Coloca el tótem para que lance su hechizo engarzado.",
	["Feral Invocation"]="Gasta maná para acumular energía y activa la invocación para ejecutar el ataque de transformación engarzado.",
	["Hand of Chayula"]="Golpea al jefe con la palma para aplicarle la marca o maldición engarzada.",
	["Berserk"]="Mantén Eternal Rage para generar rabia. Vigila la pérdida de vida de Berserk cuando tu rabia deje de bajar.",
	["Soul Offering"]="Empala un esqueleto y lanza tú el hechizo de daño mientras viva la espina. La bonificación corresponde a tus hechizos.",
	["Briarpatch"]="Almacena daño físico con el ataque principal y lanza Unearth para crear terreno espinoso. El enemigo tiene que moverse sobre él.",
	["Trinity"]="La afinidad depende del elemento con mayor daño en cada golpe. Comprueba los tipos de golpe en Calcs antes de contar con varias afinidades simultáneas.",
	["Blink"]="Necesitas 60 de espíritu antes de aplicar modificadores de reserva y debes habilitarlo en ambos juegos de armas.",
}
-- These selected attacks/spells need a second action before their damage can be used.
rules.setups = {
	["Detonate Dead"]="Sacrifice", ["Profane Ritual"]="Sacrifice", ["Raise Zombie"]="Sacrifice",
	["Hammer of the Gods"]="Boneshatter", ["Tempest Bell"]="Tempest Flurry", ["Magnetic Salvo"]="Lightning Rod", ["Stormblast Bolts"]="Explosive Shot",
	["Snap"]="Arc", ["Lightning Conduit"]="Arc", ["Hexblast"]="Despair", ["Elemental Sundering"]="Storm Lance",
	["Spear of Solaris"]="Storm Lance", ["Lightning Warp"]="Ball Lightning", ["Shockchain Arrow"]="Lightning Arrow",
	["Walking Calamity"]="Eternal Rage", ["Mantra of Destruction"]="Tempest Flurry",
}
function rules.gemAvailable(gem)
	local effect = gem.grantedEffect
	return rules.tiers[gem.name] and gem.tags.grants_active_skill and not (effect.support or effect.legacy or effect.fromTree or effect.fromItem)
end

local unavailable = {
	-- Capturing a particular monster is an additional character input.
	["Tame Beast"]=true, ["Bind Spectre"]=true,
}

function rules.direct(gem)
	return standalone[gem.name] and gem.name ~= "Charged Staff" and not gem.tags.curse and gem.gemType ~= "Buff" and gem.gemType ~= "Mark"
		and gem.gemType ~= "Banner" and not rules.metaSupport(gem)
end

function rules.selectable(gem)
	if not rules.gemAvailable(gem) or unavailable[gem.name] then return false end
	if rules.direct(gem) or rules.metaSupport(gem) then return true end
	if gem.grantedEffect.skillTypes[SkillType.Meta] then return false end
	return rules.requirements[gem.name] ~= nil or gem.tags.curse or gem.tags.travel or gem.tags.persistent or gem.tags.buff or gem.tags.mark
		or gem.tags.warcry or gem.tags.offering or gem.gemType == "Totem" or gem.gemType == "Minion"
		or gem.gemType == "Buff" or gem.gemType == "Banner" or gem.name == "Dark Effigy"
end

-- Keep only partners which can supply the selected gem's mechanical condition.
-- Within a condition all independently damaging candidates compete.
rules.needsRoll = {["Cast on Dodge"]=true, ["Mirage Archer"]=true, ["Lingering Illusion"]=true, ["Trail of Caltrops"]=true}
rules.extraSkills = {
	["Berserk"]={name="Eternal Rage", role="Generar rabia"},
	["Lunar Blessing"]={name="Eternal Rage", role="Generar rabia"},
	["Soul Offering"]={name="Skeletal Sniper", role="Esqueleto para la ofrenda"},
	["Briarpatch"]={name="Unearth", role="Liberar daño acumulado"},
}
rules.endurance = { ["Ancestral Warrior Totem"]=true, ["Spell Totem"]=true, ["Charge Regulation"]=true }
function rules.driverFits(focus, candidate)
	if focus.name == candidate.name or not rules.direct(candidate) then return false end
	if focus.name == "Sacrifice" then return rules.setups[candidate.name] == "Sacrifice" end
	if rules.setups[candidate.name] then return false end
	local f, c = focus.tags, candidate.tags
	local weapon = focus.grantedEffect.weaponTypes
	if weapon then
		local types = candidate.grantedEffect.weaponTypes
		if not types then return false end
		local shared
		for key in pairs(types) do if weapon[key] then shared = true end end
		if not shared then return false end
	end
	local description = focus.grantedEffect.description or ""
	if focus.name == "Soul Offering" then return c.spell and not c.minion end
	if focus.name == "Briarpatch" then return c.attack and c.physical end
	if focus.name == "Mantra of Destruction" then return candidate.grantedEffect.skillTypes[SkillType.MeleeSingleTarget] and c.attack end
	if f.offering or focus.name == "Grim Feast" or focus.name == "Skeletal Cleric" then
		return candidate.name:match("^Skeletal ") and candidate.name ~= "Skeletal Cleric"
	end
	local weapons = candidate.grantedEffect.weaponTypes or {}
	if focus.name == "Trinity" then return not c.minion and (c.cold or c.fire or c.lightning) end
	if focus.name == "Charged Staff" then return weapons.Staff and c.lightning and candidate.name ~= "Siphoning Strike" end
	if focus.name == "Frozen Locus" or focus.name == "Hand of Chayula" then return weapons.Staff and c.attack end
	if rules.endurance[focus.name] then return candidate.name ~= "Boneshatter" and (weapons["Two Hand Mace"] or weapons["One Hand Mace"]) end
	if focus.name == "Feral Invocation" then return weapons.Talisman end
	if focus.name == "Elemental Sundering" then return weapons.Spear and (c.cold or c.fire or c.lightning) end
	if focus.name == "Cast on Minion Death" then return c.minion and c.persistent end
	if focus.name == "Reaper's Invocation" then return c.melee end
	if focus.name == "Barrier Invocation" then return candidate.reqInt >= candidate.reqStr and candidate.reqInt >= candidate.reqDex end
	if focus.name == "Despair" or focus.name == "Withering Presence" then return c.chaos end
	if focus.name == "Combat Frenzy" then return c.cold or (candidate.grantedEffect.description or ""):find("Pinning", 1, true) end
	if focus.name == "Scavenged Plating" then return (candidate.grantedEffect.description or ""):lower():find("break", 1, true) and c.physical end
	if focus.name == "Berserk" or focus.name == "Lunar Blessing" then return c.attack and c.melee end
	if focus.name == "Dark Effigy" then return c.chaos and c.duration and c.spell end
	if focus.name == "Raging Spirits" then return c.fire and c.spell and not c.minion end
	if focus.name == "Archmage" then return c.spell and not c.channelling and not c.minion end
	if focus.name == "Fortifying Cry" or focus.name == "Magma Barrier" then return candidate.grantedEffect.skillTypes[SkillType.RequiresShield] end
	if focus.name == "Rhoa Mount" or focus.name == "Ice-Tipped Arrows" or focus.name == "Barrage" then local w = candidate.grantedEffect.weaponTypes or {}; return w.Bow or w.Spear and c.projectile end
	if focus.name == "Ravenous Swarm" then return c.minion or c.chaos end
	if f.banner or description:find("Attacking enemies",1,true) then return c.attack end
	if f.curse or f.mark or focus.name:find("Herald of",1,true) then
		local specific, matches = false, false
		for _, element in ipairs({"fire","cold","lightning","chaos","physical"}) do
			if f[element] then specific = true; matches = matches or c[element] end
		end
		if specific then return matches end
	end
	return true
end
return rules
