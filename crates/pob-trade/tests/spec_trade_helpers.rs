//! `spec/System/TestTradeHelpers_spec.lua` `findTradeHash` cases the sampled parity test
//! does not reach: the spec's fixed assertions, then every spec line against the Lua.

use pob_oracle::Oracle;
use pob_trade::trade_hash::{TradeHash, find_trade_hash, hash_stats};
use serde_json::Value as Json;

const KITAVA_TRIGGER: &str = "25% chance to Trigger Socketed Spells when you Spend at least 100 Mana on an\nUpfront Cost to Use or Trigger a Skill, with a 0.1 second Cooldown";

const SPEC_LINES: [&str; 11] = [
    "+50 to maximum Life",
    "Each ArroW fIred is a Crescendo, Splinter, Reversing, Diamond, Covetous, or Blunt Arrow",
    "100% more damage taken while on low life",
    "67% reduced maximum life",
    "Socketed Gems have +3.5% Critical Hit Chance",
    "10% reduced effect of Non-Curse Auras from your Skills on your Minions",
    KITAVA_TRIGGER,
    "15% increased Movement Speed for 9 seconds on Throwing a Trap",
    "Flasks gain 2 Charges when you take a Critical Hit",
    "Regenerate 5% of maximum Life per second",
    "You can only Socket 1 Emerald Jewel in this item",
];

const LUA_RUN: &str = r#"
local dkjson = require "dkjson"
local tradeHelpers = LoadModule("Classes/TradeHelpers")
local out = { }
for i, line in ipairs(dkjson.decode(__spec_lines)) do
    local hashes, value, negate = tradeHelpers.findTradeHash(line)
    out[i] = { hashes = hashes, value = value or dkjson.null, negate = not not negate }
end
return dkjson.encode(out)
"#;

#[test]
fn works_thrice_in_a_row() {
    let [a, b, c] = [(); 3].map(|_| find_trade_hash("+50 to maximum Life"));
    assert!(!a.hashes.is_empty(), "{a:?}");
    assert_eq!(a, b);
    assert_eq!(b, c);
}

#[test]
fn is_case_insensitive() {
    let found = find_trade_hash(SPEC_LINES[1]);
    assert!(found.hashes.contains(&hash(&["each_arrow_fired_gains_random_perdandus_prefix"])), "{found:?}");
}

#[test]
fn detects_inverted_mods_correctly() {
    for (line, value) in [("100% more damage taken while on low life", 100.0), ("67% reduced maximum life", 67.0)] {
        let found = find_trade_hash(line);
        assert_eq!(found.value, Some(value), "{line}");
        assert!(found.negate, "{line}");
        assert_eq!(found.hashes.len(), 1, "{line}: {found:?}");
    }
}

#[test]
fn detects_mods_with_lua_pattern_characters_correctly() {
    let found = find_trade_hash("Socketed Gems have +3.5% Critical Hit Chance");
    assert!(found.hashes.contains(&hash(&["local_display_socketed_gems_additional_critical_strike_chance_%"])), "{found:?}");
    assert_eq!(found.value, Some(3.0), "the descriptor's range is 3-3");

    let found = find_trade_hash("10% reduced effect of Non-Curse Auras from your Skills on your Minions");
    assert!(found.hashes.contains(&hash(&["minions_have_non_curse_aura_effect_+%_from_parent_skills"])), "{found:?}");
    assert_eq!(found.value, Some(10.0));
    assert!(found.negate);
}

#[test]
fn picks_the_canonical_stat_when_the_descriptor_orders_values_right_to_left() {
    let found = find_trade_hash(KITAVA_TRIGGER);
    assert!(found.hashes.contains(&hash(&["cast_socketed_spells_on_X_mana_spent", "cast_socketed_spells_on_mana_spent_%_chance"])), "{found:?}");
    assert_eq!(found.value, Some(25.0));
}

#[test]
fn picks_the_canonical_stat_on_a_single_line_right_to_left_descriptor() {
    let found = find_trade_hash("15% increased Movement Speed for 9 seconds on Throwing a Trap");
    assert!(found.hashes.contains(&hash(&["movement_speed_bonus_when_throwing_trap_ms", "movement_speed_+%_on_throwing_trap"])), "{found:?}");
    assert_eq!(found.value, Some(15.0));
}

#[test]
fn uses_the_value_implied_by_the_limits_when_the_canonical_stat_has_no_value_group() {
    let found = find_trade_hash("Flasks gain 2 Charges when you take a Critical Hit");
    assert!(found.hashes.contains(&hash(&["gain_flask_charge_when_crit_%", "gain_flask_charge_when_crit_amount"])), "{found:?}");
    assert_eq!(found.value, Some(100.0));
}

#[test]
fn does_not_repeat_a_hash_when_several_forms_of_one_stat_match() {
    let found = find_trade_hash("Regenerate 5% of maximum Life per second");
    assert_eq!(found.hashes.len(), 1, "{found:?}");
}

#[test]
fn matches_a_descriptor_with_an_indexed_group_and_no_canonical_stat_flag() {
    let found = find_trade_hash("You can only Socket 1 Emerald Jewel in this item");
    let stats = [
        "local_can_socket_x_ruby_jewels_exclude_disallowed_types",
        "local_can_socket_x_emerald_jewels_exclude_disallowed_types",
        "local_can_socket_x_sapphire_jewels_exclude_disallowed_types",
    ];
    assert!(found.hashes.contains(&hash(&stats)), "{found:?}");
    assert_eq!(found.value, Some(1.0));
}

#[test]
fn spec_lines_match_lua() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    oracle.lua().globals().set("__spec_lines", serde_json::to_string(&SPEC_LINES).unwrap()).unwrap();
    let encoded: String = oracle.lua().load(LUA_RUN).eval().expect("lua findTradeHash");
    let lua: Vec<Json> = serde_json::from_str(&encoded).unwrap();
    for (line, expected) in SPEC_LINES.iter().zip(&lua) {
        assert_eq!(find_trade_hash(line), lua_trade_hash(expected), "{line:?}");
    }
}

fn hash(stats: &[&str]) -> u32 {
    hash_stats(&stats.iter().map(|s| s.to_string()).collect::<Vec<_>>(), None)
}

fn lua_trade_hash(json: &Json) -> TradeHash {
    let hashes = json["hashes"].as_array().into_iter().flatten().filter_map(Json::as_f64).map(|h| h as u32).collect();
    TradeHash { hashes, value: json["value"].as_f64(), negate: json["negate"].as_bool().unwrap_or(false) }
}
