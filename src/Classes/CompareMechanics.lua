-- Compare the main skills' active effects, independent of the separate Calcs selection.
local compareConfig = LoadModule("Classes/CompareConfig")
local skills = LoadModule("Classes/CompareSkills")
local snapshot = LoadModule("Classes/CompareSnapshot")
local mechanics = { }

-- Keep this an allowlist. New character, item and skill options should never
-- silently become shared assumptions when a configuration section grows.
local shared = {
	ailmentMode = true, cooldownMode = true, physMode = true, armourCalculationMode = true,
	EHPUnluckyWorstOf = true, DisableEHPGainOnBlock = true,
	conditionStationary = true, conditionMoving = true, conditionSprinting = true,
	multiplierNearbyEnemies = true, multiplierNearbyRareOrUniqueEnemies = true,
	conditionSurrounded = true, conditionOpeningBlow = true,
	conditionHitRecently = true, conditionCritRecently = true, conditionNonCritRecently = true,
	conditionBeenHitRecently = true, multiplierBeenHitRecently = true, conditionBeenCritRecently = true,
	conditionKilledRecently = true, multiplierKilledRecently = true, conditionUsedSkillRecently = true,
	enemyDistance = true, conditionAtCloseRange = true, enemyMultiplierEnemyPresenceSeconds = true,
	conditionEnemyMoving = true, conditionEnemyFullLife = true, conditionEnemyLowLife = true,
	conditionEnemyIsolated = true, conditionEnemyHaveEnergyShield = true,
	conditionEnemyStunned = true, conditionEnemyHeavyStunned = true, conditionEnemyDazed = true,
	conditionEnemyBleeding = true, conditionEnemyPoisoned = true, conditionEnemyBurning = true,
	conditionEnemyIgnited = true, conditionEnemyChilled = true, conditionEnemyFrozen = true,
	conditionEnemyShocked = true, conditionEnemyElectrocuted = true, conditionEnemyBlinded = true,
}

function mechanics.isShared(option, section)
	return section == "Enemy Stats" or shared[option.var] == true
end

function mechanics.fairConfig(tab, entry)
	return compareConfig.open(tab, entry, mechanics.isShared)
end

local function words(id)
	return (id:gsub("(%l)(%u)", "%1 %2"))
end

local function sourceName(build, source)
	local kind, detail = (source or ""):match("^(%a+):(.+)")
	if kind == "Item" then
		local item = build.itemsTab.items[tonumber(detail:match("^%d+"))]
		return item and item.name or "Item"
	elseif kind == "Tree" then
		local node = build.spec.nodes[tonumber(detail)]
		return node and node.dn or "Passive tree"
	elseif kind == "Skill" then
		local skill = build.data.skills[detail]
		return skill and skill.name or "Skill"
	elseif kind == "Custom" then
		return "Custom modifiers / " .. detail
	elseif source == "Config" then
		return "Config assumption"
	end
	return kind or source or "Active effect"
end

-- A modifier can be present on an item without being in effect. Tabulate
-- evaluates conditions, multipliers and flags in the main skill's context.
local function addInteractions(env, add)
	local skill = env.player.mainSkill
	local candidates = { }
	for _, kind in ipairs({ "Condition", "ActorCondition", "Multiplier", "PerStat" }) do
		for _, mod in ipairs(env.tagTypesUsed[kind] or {}) do
			if type(mod.value) == "number" and (mod.source or ""):find(":", 1, true) then
				candidates[mod.name] = true
			end
		end
	end
	for stat in pairs(candidates) do
		for _, result in ipairs(skill.skillModList:Tabulate(nil, skill.skillCfg, stat)) do
			local mod = result.mod
			if type(result.value) == "number" and result.value ~= 0 and (mod.source or ""):find(":", 1, true) then
				for _, tag in ipairs(mod) do
					local dependency
					if tag.type == "Condition" and tag.var then
						dependency = "when " .. (tag.neg and "not " or "") .. words(tag.var)
					elseif tag.type == "ActorCondition" and tag.var and tag.actor == "enemy" then
						dependency = "vs " .. (tag.neg and "non-" or "") .. words(tag.var) .. " enemies"
					elseif tag.type == "Multiplier" and tag.var then
						dependency = "from " .. words(tag.var)
					elseif tag.type == "PerStat" and tag.stat then
						dependency = "from " .. words(tag.stat)
					end
					if dependency then
						local var
						if tag.type == "Condition" or tag.type == "ActorCondition" then
							var = (tag.actor == "enemy" and "conditionEnemy" or "condition") .. tag.var
						end
						add("Interaction", words(stat) .. " " .. dependency, mod.source, var)
					end
				end
			end
		end
	end
end

local function collect(build)
	local env = build.calcsTab.mainEnv
	local player, enemy = env.modDB, env.enemyDB
	local found = { }
	local function add(group, name, source, var)
		local key = group .. "\t" .. name
		local row = found[key] or { key = key, group = group, name = name, source = sourceName(build, source), vars = {}, effects = {} }
		found[key] = row
		if var then row.vars[var] = true end
		local id = source and source:match("^Skill:(.+)")
		if id then row.effects[id] = true end
	end

	local function addSkills(group, effects)
		for name, mods in pairs(effects) do
			add(group, name, mods[1] and mods[1].source or "Active skill")
		end
	end
	addSkills("Buff", env.buffs)
	addSkills("Minion buff", env.minionBuffs)
	addSkills("Debuff", env.debuffs)
	for _, curse in ipairs(env.curseSlots) do add("Curse", curse.name, "Active curse") end
	for _, row in ipairs(player:Tabulate("LIST", nil, "Keystone")) do
		if env.keystonesAdded[row.value] then
			add("Keystone", row.value, row.mod.source)
		end
	end

	local function addAmount(group, actor, key)
		local count = actor.output[key] or 0
		if count > 0 then
			local prefix = group == "Minion buff" and "minionsUse" or "use"
			add(group, words(key), "Active amount  " .. count, prefix .. key)
		end
	end
	for _, key in ipairs({ "PowerCharges", "FrenzyCharges", "EnduranceCharges", "AbsorptionCharges",
			"AfflictionCharges", "BrutalCharges", "SiphoningCharges", "ChallengerCharges", "BlitzCharges",
			"GhostShrouds", "CrabBarriers", "Rage" }) do
		addAmount("Combat", env.player, key)
	end
	for _, key in ipairs({ "BloodCharge", "InspirationCharge", "SpiritCharge" }) do
		if env.multipliersUsed[key] then addAmount("Combat", env.player, key .. "s") end
	end
	if env.minion then
		for _, key in ipairs({ "PowerCharges", "FrenzyCharges", "EnduranceCharges" }) do
			addAmount("Minion buff", env.minion, key)
		end
	end

	local function addCondition(db, group, key, fallback)
		local condition = db:Tabulate("FLAG", nil, "Condition:" .. key)[1]
		local source = condition and condition.mod.source
		local prefix = group == "Enemy state" and "conditionEnemy" or group == "Minion buff" and "minionbuff" or "buff"
		add(group, words(key:gsub("^Has", "")), source and source ~= "" and source ~= "Base" and source or fallback, prefix .. key)
	end
	if env.player.mainSkill.baseSkillModList:Flag(nil, "Cruelty") then
		add("Combat buff", "Cruelty", "Main skill")
	end
	for _, key in ipairs({ "Onslaught", "Fortify", "UnholyMight", "ChaoticMight", "Tailwind", "Adrenaline",
			"AlchemistsGenius", "HerEmbrace", "Elusive", "ArcaneSurge", "Phasing", "Lifetap",
			"LesserMassiveShrine", "LesserBrutalShrine", "DiamondShrine", "MassiveShrine" }) do
		if player:Flag(nil, key) or player:GetCondition(key) then
			addCondition(player, "Combat buff", key, "Combat")
		end
		if env.minion and env.minion.modDB:Flag(nil, key) then
			addCondition(env.minion.modDB, "Minion buff", key, "Minion combat")
		end
	end
	for _, key in ipairs({ "Bleeding", "Poisoned", "Ignited", "Burning", "Chilled", "Frozen", "Shocked",
			"Electrocuted", "Scorched", "Brittle", "Sapped", "Stunned", "HeavyStunned", "Dazed",
			"Blinded", "Hindered", "Maimed", "Pinned", "Taunted", "ArmourFullyBroken", "Decayed",
			"HasFireExposure", "HasColdExposure", "HasLightningExposure", "Intimidated", "Unnerved" }) do
		if enemy:GetCondition(key) then
			addCondition(enemy, "Enemy state", key, "Effective DPS")
		end
	end
	if player:GetCondition("CanWither") and enemy:GetMultiplier("WitheredStack") > 0 then
		add("Enemy state", "Withered", "Stacks  " .. enemy:GetMultiplier("WitheredStack"), "multiplierWitheredStackCount")
	end
	addInteractions(env, add)
	return found
end

function mechanics.differences(tab, entry)
	local current, target = collect(tab.primaryBuild), collect(entry)
	local rows = { }
	for key, row in pairsSortByKey(target) do
		if not current[key] then
			table.insert(rows, row)
		end
	end
	return rows
end

-- Link changes to the actual missing effects. A group can supply several
-- effects, and a single setting can activate several conditional modifiers.
local function candidates(tab, entry, missing)
	local changes, groups, options, bySkill = {}, {}, {}, {}
	for _, row in ipairs(missing) do
		for id in pairs(row.effects) do
			local effect = entry.data.skills[id]
			if effect then
				bySkill[effect.name] = bySkill[effect.name] or {}
				bySkill[effect.name][row.key] = row
			end
		end
		if not next(row.effects) and (row.group == "Curse" or row.group == "Buff" or row.group == "Debuff" or row.group == "Minion buff") then
			bySkill[row.name] = bySkill[row.name] or {}
			bySkill[row.name][row.key] = row
		end
		for var in pairs(row.vars) do
			options[var] = options[var] or {}
			options[var][row.key] = true
		end
	end
	for i, group in ipairs(entry.skillsTab.socketGroupList) do
		if group.enabled ~= false then
			for j, gem in ipairs(group.gemList) do
				local effect = tab:GetGemGrantedEffect(gem)
				local linked = effect and bySkill[effect.name]
				if linked and gem.enabled ~= false then
					local match = groups[i] or { gems = {}, keys = {} }
					groups[i], match.gems[j] = match, linked
					for key, row in pairs(linked) do
						match.keys[key] = true
						if group.sourceItem then
							row.source = group.sourceItem.name .. " (" .. (group.slot or "Item") .. ")"
						elseif group.sourceNode then
							row.source = "Passive tree / " .. group.sourceNode.dn
						end
					end
				end
			end
		end
	end
	-- Only add or enable the relevant skills. Never replace a main skill,
	-- remove links, or create an item/passive-granted group as a free gem.
	for _, change in ipairs(skills.differences(tab, entry)) do
		local match = groups[change.targetGroup]
		if match and (change.kind == "addGroup" or change.kind == "addGem" or change.kind == "enabled") then
			local keys = match.keys
			if change.targetGem then keys = match.gems[change.targetGem] end
			if keys then
				change.keys = keys
				table.insert(changes, change)
			end
		end
	end
	for _, change in ipairs(compareConfig.differences(tab, entry, function(option)
		local linked = bySkill[option.ifSkill]
		if linked and (option.type == "count" or option.type == "countAllowZero" or option.var == "inDemonForm") then
			options[option.var] = linked
		end
		return options[option.var] and (option.type == "check" or option.type == "count" or option.type == "countAllowZero")
	end)) do
		change.keys = options[change.var]
		table.insert(changes, change)
	end
	return changes
end

local function splitChanges(changes)
	local gems, config = {}, {}
	for _, change in ipairs(changes) do
		if not change.check or change.check.state then
			table.insert(change.var and config or gems, change)
		end
	end
	return gems, config
end

-- Test the whole set together so that a skill and its enabling condition
-- can work together. Drop proposals whose effect is still missing.
local function preview(tab, entry, changes)
	local copy = new("CompareEntry"):CompareEntry(assert(snapshot.xml(tab.primaryBuild)), "Auto-fix")
	local gems, config = splitChanges(changes)
	assert(skills.apply({ primaryBuild = copy }, entry, gems, true))
	for _, change in ipairs(config) do copy.configTab.input[change.var] = change.value end
	copy.configTab:UpdateControls()
	copy.configTab:BuildModList()
	copy:Rebuild()
	local active = collect(copy)
	local fixes = {}
	for _, change in ipairs(changes) do
		for key in pairs(change.keys) do
			if active[key] then
				table.insert(fixes, change)
				break
			end
		end
	end
	return fixes
end

local function autoFix(tab, entry, changes)
	local title = "Auto-fix missing mechanics"
	for _, change in ipairs(changes) do change.check = nil end
	local ok, fixes = snapshot.run(function() return preview(tab, entry, changes) end)
	if not ok then
		return main:OpenMessagePopup(title, "Could not test changes. Your build is unchanged.\n" .. tostring(fixes))
	end
	if #fixes == 0 then
		return main:OpenMessagePopup(title, "No skill or setting activated a missing effect. Check the listed sources.")
	end
	local destination = tab.simulation and "the simulation" or "your build"
	return compareConfig.review(fixes, title, "Apply checked changes to " .. destination .. ". Some effects need multiple changes. Config values are assumptions.", function(rows)
		local gems, config = splitChanges(rows)
		if #config > 0 and not compareConfig.apply(tab, config, title) then return end
		if #gems > 0 then skills.apply(tab, entry, gems) end
		main:ClosePopup()
		main:ClosePopup()
	end)
end

function mechanics.open(tab, entry)
	local rows = mechanics.differences(tab, entry)
	if #rows == 0 then
		return main:OpenMessagePopup("Missing mechanics", "No target-only effects found for the two main skills.")
	end
	local changes = candidates(tab, entry, rows)
	local width = math.min(940, main.screenW - 40)
	local height = math.min(main.screenH - 145, 22 + #rows * 20)
	local controls = { }
	controls.hint = new("LabelControl"):LabelControl(nil, { 0, 24, 0, 14 },
		"Auto-fix checks skills and config. Equipment and passive tree changes are manual.")
	local list = new("ListControl"):ListControl(nil, { 0, 50, width - 24, height }, 20, "VERTICAL", false, rows)
	controls.list = list
	list.colLabels = true
	list.showRowSeparators = true
	list.colList = {
		{ label = "Category", width = 120 },
		{ label = "Missing from your build", width = math.floor((width - 164) * .62) },
		{ label = "Target source or context", width = math.ceil((width - 164) * .38) },
	}
	function list:GetRowValue(column, index, row)
		if column == 1 then return "^8" .. row.group end
		if column == 2 then return colorCodes.WARNING .. row.name end
		return row.source
	end
	function list:AddValueTooltip(tooltip, index, row)
		tooltip:Clear()
		tooltip:AddLine(15, row.name)
		tooltip:AddLine(14, "^8" .. row.group .. "  /  ^7" .. row.source)
	end
	controls.autoFix = new("ButtonControl"):ButtonControl(nil, { -50, height + 62, 126, 22 }, "Auto-fix...", function()
		autoFix(tab, entry, changes)
	end)
	controls.autoFix.enabled = #changes > 0
	controls.autoFix.tooltipText = #changes > 0 and "Test changes on a copy, then review which to apply."
		or "No matching skill or config changes found. Check the listed sources."
	controls.close = new("ButtonControl"):ButtonControl(nil, { 66, height + 62, 90, 22 }, "Close", function()
		main:ClosePopup()
	end)
	return main:OpenPopup(width, height + 96, "Missing mechanics (" .. #rows .. ")", controls, "close", nil, "close")
end

return mechanics
