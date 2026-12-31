-- Builds saved before 0.27 stored these rewards in Config.
-- In 1.0 trees the actual nodes are the only source of their modifiers.
local questImport = {}
local campaignKeys = {
	[34570] = "questAct 1ClearfellBeira",
	[46213] = "questAct 1FreythornKing In The Mists",
	[17386] = "questAct 1Ogham ManorCandlemass",
	[22820] = "questAct 2Valley of the TitansMedallion",
	[49308] = "questAct 2Spires of DesharSisters of Garukhan Shrine",
	[14354] = "questAct 3Azak BogIgnagduk",
	[52660] = "questAct 3Venom CryptsVenom Draught",
	[49123] = "questAct 3Jiquani's MachinariumBlackjaw",
	[9654] = "questAct 4Eye of HinekoraSilent Hall",
	[61963] = "questAct 4Eye of HinekoraTribal Medicine",
	[30762] = "questAct 4Halls Of The DeadTawhoa's Test",
	[61559] = "questAct 4Halls Of The DeadTasalio's Test",
	[7855] = "questAct 4Halls Of The DeadNgamahu's Test",
	[64768] = "questAct 4Abandoned PrisonGoddess of Justice",
	[48343] = "questInterlude 2Khari CrossingMolten Shrine",
	[55625] = "questInterlude 3Kriar VillageLythara",
}

local function effects(lines)
	local result = {}
	for _, line in ipairs(lines) do
		local text = escapeGGGString(line):lower():gsub(" global ", " "):gsub("%s+", " ")
		table.insert(result, text)
	end
	table.sort(result)
	return table.concat(result, " ")
end

-- Both Goddess of Justice variants have the same name. Match their stats.
function questImport.choice(node, info)
	if node.isQuestReward and info.stats and #info.stats > 0 then
		local key = effects(info.stats)
		for _, option in ipairs(node.options) do
			if effects(option.sd) == key then return option.effectId end
		end
	end
	local match
	for _, option in ipairs(node.options) do
		if option.dn == info.name then
			if not node.isQuestReward then return option.effectId end
			if match then return end
			match = option.effectId
		end
	end
	return match
end

-- Trees and config sets can be linked by title or a shared {tag}.
-- A single config applies to all trees. Never guess between multiple matches.
local function legacyConfig(spec)
	local tab = spec.build.configTab
	if not tab or not tab.configSets then return end
	local title = spec.title or "Default"
	local tag = title:match("%{(%w+)%}")
	if #tab.configSetOrderList == 1 then return tab.configSets[tab.configSetOrderList[1]] end
	local match
	for _, set in pairs(tab.configSets) do
		if set.title == title or (tag and tag == (set.title or ""):match("%{(%w+)%}")) then
			if match then return end
			match = set
		end
	end
	return match
end

local function legacyChoice(node, value)
	if type(value) ~= "string" then return end
	local effect = effects({ value })
	for _, option in ipairs(node.options) do
		-- The relic lines changed order between Config and Tree.
		local ordered = effects({ table.concat(option.sd, " ") })
		local reversed = #option.sd == 2 and effects({ option.sd[2] .. " " .. option.sd[1] })
		if effect == ordered or effect == reversed then return option.effectId end
	end
end

-- Leave Config intact for older trees and other loadouts. Mark the migration
-- on this spec so a later manual deallocation survives a save and reload.
function questImport.migrate(spec, hashes, overrides)
	if spec.questCharacterHash or spec.questRewardsMigrated then return end
	local set = legacyConfig(spec)
	if not set then return end

	-- Only infer default-true rewards with evidence of an old quest config
	-- and a tree version that supports quest nodes.
	for id, key in pairs(campaignKeys) do
		local node = spec.tree.nodes[id]
		if node and node.isQuestReward and (set.legacyQuestCharacterHash or set.input[key] ~= nil) then
			spec.questRewardsMigrated = true
			spec.questCharacterHash = set.legacyQuestCharacterHash
			break
		end
	end
	if not spec.questRewardsMigrated then return end

	local present = {}
	for _, id in ipairs(hashes) do present[id] = true end
	for id, key in pairs(campaignKeys) do
		local node = spec.tree.nodes[id]
		if node and node.isQuestReward and not overrides[id] then
			local value = set.input[key]
			local effectId = node.isMultipleChoiceVariant and legacyChoice(node, value)
			if effectId then overrides[id] = { variantEffectId = effectId } end
			if not present[id] and (effectId or (not node.isMultipleChoiceVariant and value ~= false)) then
				table.insert(hashes, id)
			end
		end
	end
end

function questImport.reimport(spec, char, hashes, overrides)
	-- The last character selected in Import can belong to an items-only download.
	local identity = (char.id or char.name) and common.sha1(char.id or char.name)
	local same = identity and spec.questCharacterHash == identity
	spec.questCharacterHash = identity
	if not same then return end

	-- Respect an explicit list of campaign allocations. Older responses may
	-- omit them all or include the nodes without their selected variants.
	local present = {}
	for _, id in ipairs(hashes) do
		if campaignKeys[id] then present[id] = true end
	end
	local missingAll = not next(present)
	local supplied = char.passives.skill_overrides or {}
	for id in pairs(campaignKeys) do
		local node = spec.allocNodes[id]
		if node and node.isQuestReward and (missingAll or present[id]) then
			if not present[id] then table.insert(hashes, id) end
			local prior = spec.hashOverrides[id]
			if prior and prior.variantEffectId and not supplied[id] and not supplied[tostring(id)] then
				overrides[id] = { variantEffectId = prior.variantEffectId }
			end
		end
	end
end

return questImport
