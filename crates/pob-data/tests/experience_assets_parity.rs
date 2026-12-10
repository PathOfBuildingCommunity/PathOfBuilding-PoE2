//! The experience multiplier lines of the character level tooltip (`Build.lua`) and the
//! image atlases (`data.assets`, `data.skillAssets`) must match the Lua.

use std::collections::BTreeMap;

use pob_data::{DdsCoord, GameData};
use pob_oracle::Oracle;

/// The character level tooltip's loop, returning its lines instead of drawing them.
const LUA_EXPERIENCE_LINES: &str = r#"
local lines = { }
for _, playerLevel in ipairs({ 1, 15, 40, 68, 90, 95, 97, 100 }) do
    local out = { }
    local safeZone = 3 + math.floor(playerLevel / 16)
    for level, expLevel in ipairs(data.monsterExperienceLevelMap) do
        local diff = math.abs(playerLevel - expLevel) - safeZone
        local mult
        if diff <= 0 then
            mult = 1
        else
            mult = ((playerLevel + 5) / (playerLevel + 5 + diff ^ 2.5)) ^ 1.5
        end
        if playerLevel >= 95 then
            local xpPenalty = ({0.935, 0.885, 0.813, 0.7175, 0.6})[playerLevel - 94] or 0
            mult = mult * (1 / (1 + 0.1 * (playerLevel - 94))) * xpPenalty
        end
        if mult > 0.01 then
            local line = level
            if level >= 68 then
                line = line .. string.format(" (Tier %d)", level - 67)
            end
            line = line .. string.format(": %.1f%%", mult * 100)
            table.insert(out, line)
        end
    end
    lines[tostring(playerLevel)] = out
end
return lines
"#;

#[test]
fn experience_multipliers_match_the_level_tooltip() {
    let data = GameData::load_default().unwrap();
    let oracle = Oracle::boot(&Oracle::repo_root()).unwrap();
    let lua: BTreeMap<String, serde_json::Value> = serde_json::from_value(oracle.eval_json(LUA_EXPERIENCE_LINES).unwrap()).unwrap();
    for (level, lua_lines) in lua {
        // An empty Lua table comes back as a JSON object.
        let lua_lines: Vec<String> = serde_json::from_value(lua_lines).unwrap_or_default();
        let rust_lines: Vec<String> = data.experience_multipliers(level.parse().unwrap()).iter().map(|m| m.line()).collect();
        assert_eq!(rust_lines, lua_lines, "player level {level}");
    }
}

#[test]
fn image_atlases_match_lua() {
    let data = GameData::load_default().unwrap();
    let oracle = Oracle::boot(&Oracle::repo_root()).unwrap();
    for (atlas, global) in [(&data.assets, "data.assets"), (&data.skill_assets, "data.skillAssets")] {
        let lua: BTreeMap<String, BTreeMap<String, serde_json::Value>> =
            serde_json::from_value(oracle.eval_json(&format!("return {global}.ddsCoords")).unwrap()).unwrap();
        let lua_count: usize = lua.values().map(BTreeMap::len).sum();
        assert_eq!(atlas.images().count(), lua_count, "{global} image count");
        for (file, images) in &lua {
            for (name, coord) in images {
                let found = atlas.find(name).unwrap_or_else(|| panic!("{global}: {name} missing"));
                assert_eq!(found.sheet_file, file, "{global}: {name} sheet");
                let expected: DdsCoord = serde_json::from_value(coord.clone()).unwrap();
                assert_eq!(found.coord, expected, "{global}: {name} coords");
            }
        }
    }
}
