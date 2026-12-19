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
end)
