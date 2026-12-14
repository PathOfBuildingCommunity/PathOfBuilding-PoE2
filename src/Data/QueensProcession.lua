-- 1.0 Devotion to the King. Each row holds required level, attack
-- percentage and the two bounds of the separate physical self-hit.
local progression = {
	{ 0, 25, 6, 9 },
	{ 3, 27, 7, 11 },
	{ 6, 30, 8, 12 },
	{ 10, 33, 9, 14 },
	{ 14, 36, 11, 16 },
	{ 18, 38, 12, 18 },
	{ 22, 41, 13, 20 },
	{ 26, 43, 15, 23 },
	{ 31, 46, 17, 25 },
	{ 36, 48, 18, 27 },
	{ 41, 50, 20, 30 },
	{ 46, 53, 22, 33 },
	{ 52, 55, 24, 36 },
	{ 58, 58, 26, 39 },
	{ 64, 61, 28, 42 },
	{ 66, 64, 30, 45 },
	{ 72, 67, 32, 48 },
	{ 78, 71, 34, 52 },
	{ 84, 74, 37, 55 },
	{ 90, 78, 39, 59 },
	{ 90, 82, 42, 63 },
	{ 90, 86, 44, 67 },
	{ 90, 90, 47, 71 },
	{ 90, 95, 50, 75 },
	{ 90, 100, 53, 79 },
	{ 90, 104, 56, 83 },
	{ 90, 110, 59, 88 },
	{ 90, 115, 62, 92 },
	{ 90, 121, 65, 97 },
	{ 90, 127, 68, 102 },
	{ 90, 133, 71, 107 },
	{ 90, 140, 75, 112 },
	{ 90, 147, 78, 117 },
	{ 90, 154, 82, 122 },
	{ 90, 162, 85, 128 },
	{ 90, 170, 89, 133 },
	{ 90, 179, 93, 139 },
	{ 90, 188, 97, 145 },
	{ 90, 197, 100, 151 },
	{ 90, 207, 104, 157 },
}
local name = "Queen's Procession"
local skillTypes, levels, stats = {}, {}, {}
for _, kind in ipairs({ "OngoingSkill", "HasReservation", "Buff", "Persistent", "DodgeReplacement", "AttackInPlace", "Attack", "Hit", "Area", "Physical", "UseGlobalStats", "NonWeaponAttack", "NoAttackOrCastTime", "AffectedByCooldownRate" }) do
	skillTypes[assert(SkillType[kind], kind)] = true
end
for i, row in ipairs(progression) do
	levels[i] = { levelRequirement = row[1], baseMultiplier = row[2] / 100, selfMin = row[3], selfMax = row[4] }
	stats[i] = { actorLevel = math.max(row[1], 1) }
end
return {
	skill = {
		name = name, baseTypeName = name, color = 4, fromTree = true,
		description = "While sprinting the swarm hits nearby enemies every 0.3 seconds, modified by cooldown recovery. Each successful pulse hurts you and grants Swarm's Advance. Stacks expire 4 seconds after sprinting ends.",
		skillTypes = skillTypes, castTime = 0.3,
		qualityStats = { { "support_cooldown_reduction_cooldown_recovery_+%", 0.5, {} } },
		altQualityStats = {}, levels = levels,
		statSets = { {
			label = name, incrementalEffectiveness = 0.055, statDescriptionScope = "skill_stat_descriptions",
			baseFlags = { area = true, nonWeaponAttack = true },
			constantStats = { { "active_skill_base_area_of_effect_radius", 30 }, { "skill_desired_amount_override", 1 } },
			stats = { "is_area_damage", "attack_is_not_melee_override" }, levels = stats,
		} },
	},
	gem = {
		name = name, baseTypeName = name, gameId = "Metadata/Items/Gem/SkillGemAscendancyQueensProcession",
		variantId = "AscendancyQueensProcession", grantedEffectId = "QueensProcessionReservationPlayer",
		tags = { grants_active_skill = true, attack = true, area = true, physical = true, persistent = true },
		gemType = "Attack", tagString = "Persistent, AoE, Physical", reqStr = 0, reqDex = 0, reqInt = 0, Tier = 0, naturalMaxLevel = 20,
	},
}
