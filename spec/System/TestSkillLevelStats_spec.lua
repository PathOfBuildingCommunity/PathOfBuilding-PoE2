describe("TestSkillLevelStats", function()
	before_each(function()
		newBuild()
	end)

	-- Stats of a skill gem's first stat set at a gem level, as Path of Building builds them.
	local function statsAt(skillId, level)
		local grantedEffect = data.skills[skillId]
		return calcLib.buildSkillInstanceStats({ level = level, quality = 0 }, grantedEffect, grantedEffect.statSets[1])
	end

	-- In the game data, Shock and Awe's levels 1 and 2 have added attack Lightning damage, and from level 3 the stats
	-- of the Buff it grants instead (1 to 28 at level 13, 2 to 47 at level 20).
	it("gives Shock and Awe the buff values of each gem level", function()
		local stats = statsAt("ShockAndAwePlayer", 1)
		assert.are.equals(1, stats["attack_minimum_added_lightning_damage"])
		assert.are.equals(7, stats["attack_maximum_added_lightning_damage"])
		assert.are.equals(0, stats["skill_buff_minimum_added_attack_lightning_damage_to_grant"])
		assert.are.equals(0, stats["skill_buff_maximum_added_attack_lightning_damage_to_grant"])

		stats = statsAt("ShockAndAwePlayer", 13)
		assert.are.equals(0, stats["attack_minimum_added_lightning_damage"])
		assert.are.equals(0, stats["attack_maximum_added_lightning_damage"])
		assert.are.equals(1, stats["skill_buff_minimum_added_attack_lightning_damage_to_grant"])
		assert.are.equals(28, stats["skill_buff_maximum_added_attack_lightning_damage_to_grant"])

		stats = statsAt("ShockAndAwePlayer", 20)
		assert.are.equals(2, stats["skill_buff_minimum_added_attack_lightning_damage_to_grant"])
		assert.are.equals(47, stats["skill_buff_maximum_added_attack_lightning_damage_to_grant"])
	end)

	-- Scrap Collector's Buff grants additional maximum Ordnance only from gem level 11.
	it("gives Scrap Collector no maximum Ordnance before the level that adds it", function()
		assert.are.equals(0, statsAt("ScrapCollectorPlayer", 10)["skill_buff_grants_maximum_ordnance_+"])
		assert.are.equals(1, statsAt("ScrapCollectorPlayer", 11)["skill_buff_grants_maximum_ordnance_+"])
	end)

	it("interpolates static monster skill rows by actorLevel", function()
		local grantedEffect = data.skills["HealSkeletonClericMinion"]
		local statName = "skeletal_cleric_grants_base_life_regeneration_rate_per_minute"
		local function healAt(actorLevel)
			return calcLib.buildSkillInstanceStats({ level = 1, quality = 0, actorLevel = actorLevel }, grantedEffect, grantedEffect.statSets[1])[statName]
		end

		-- Exact table rows (actorLevel 1 -> 776, actorLevel 3 -> 1410, actorLevel 79 -> 136534)
		assert.are.equals(776, healAt(1))
		assert.are.equals(1410, healAt(3))
		assert.are.equals(136534, healAt(79))

		-- Midpoint linear interpolation between rows (1..3 -> 1093, 77..79 -> 131729)
		assert.are.equals(1093, healAt(2))
		assert.are.equals(131729, healAt(78))

		-- Clamps at the highest defined row above actorLevel 79
		assert.are.equals(136534, healAt(80))
	end)
end)
