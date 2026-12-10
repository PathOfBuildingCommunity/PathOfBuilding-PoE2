use pob_oracle::Oracle;
use serde_json::{Value as Json, json};

use super::*;

const ENTRIES: [&str; 14] = [
    "Fireball",
    "Fire Wall",
    "Flame Wall",
    "Ice Nova",
    "Frost Bomb",
    "Herald of Ash",
    "Herald of Thunder",
    "Lightning Arrow",
    "Rain of Arrows",
    "+1 to Level of all Fire Spell Skills",
    "100% increased Fire Damage (Crafted)",
    "Arc [Lightning]",
    "a.b*c%d",
    "",
];

const TERMS: [&str; 16] = [
    "fire",
    "FIRE",
    "wall fire",
    "fire wall",
    "of",
    "of of",
    "arrow rain",
    "rain arrow",
    "+1",
    "100%",
    "(crafted)",
    "[light",
    "a.b*",
    "%d",
    "  spaced   words ",
    "zzz",
];

/// The search infos Lua's `SearchHost:UpdateSearch` computes, as `[matches, [[from, to]...]]`
/// per entry (1-based, inclusive), and the match count.
fn lua_search(oracle: &Oracle, term: &str, ignore_order: bool) -> (Vec<Json>, usize) {
    let globals = oracle.lua().globals();
    globals.set("__entries", oracle.lua().create_sequence_from(ENTRIES).unwrap()).unwrap();
    globals.set("__term", term).unwrap();
    globals.set("__ignore", ignore_order).unwrap();
    let result = oracle
        .eval_json(
            r#"
            local host = new("SearchHost"):SearchHost(function() return __entries end, nil, __ignore)
            host.searchTerm = __term
            host:UpdateSearch()
            local infos = { }
            for i = 1, #__entries do
                local info = host.searchInfos[i]
                local ranges = { }
                for _, r in ipairs(info.ranges) do table.insert(ranges, { r.from, r.to }) end
                infos[i] = { info.matches, ranges }
            end
            return { infos = infos, count = host:GetMatchCount() }
            "#,
        )
        .expect("SearchHost");
    let infos = result["infos"].as_array().cloned().unwrap_or_default();
    (infos, result["count"].as_u64().unwrap() as usize)
}

fn rust_json(info: &MatchInfo) -> Json {
    let ranges: Vec<Json> = info.ranges.iter().map(|r| json!([r.start + 1, r.end])).collect();
    json!([info.matches, ranges])
}

#[test]
fn search_matches_lua_search_host() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    for ignore_order in [false, true] {
        for term in TERMS {
            let (lua, lua_count) = lua_search(&oracle, term, ignore_order);
            let mut state = SearchState { term: term.to_string(), ..SearchState::default() };
            state.update(&ENTRIES, ignore_order);
            assert_eq!(state.match_count, lua_count, "match count for {term:?} (ignore order {ignore_order})");
            for (index, entry) in ENTRIES.iter().enumerate() {
                let empty_ranges = json!([]);
                let lua_info = &lua[index];
                // Lua's empty range list serialises as an object.
                let lua_info = json!([lua_info[0], if lua_info[1].as_array().is_some() { lua_info[1].clone() } else { empty_ranges }]);
                assert_eq!(rust_json(&state.infos[index]), lua_info, "{entry:?} with {term:?} (ignore order {ignore_order})");
            }
        }
    }
}

#[test]
fn typing_follows_on_search_char() {
    let mut state = SearchState::default();
    assert!(!state.on_char(' '));
    assert!(state.on_char('a'));
    assert!(state.on_char(' '));
    assert!(!state.on_char(' '));
    assert!(!state.on_char('\u{8}'));
    assert!(state.on_char('b'));
    assert_eq!(state.term, "a b");
    assert!(state.backspace());
    assert_eq!(state.term, "a ");
}

#[test]
fn rows_map_to_entries_through_the_filter() {
    let mut state = SearchState { term: "wall".into(), ..SearchState::default() };
    state.update(&ENTRIES, false);
    assert_eq!(state.row_count(ENTRIES.len()), 2);
    assert_eq!(state.row_to_index(0, ENTRIES.len()), Some(1));
    assert_eq!(state.row_to_index(1, ENTRIES.len()), Some(2));
    assert_eq!(state.row_to_index(2, ENTRIES.len()), None);
    assert_eq!(state.index_to_row(2, ENTRIES.len()), Some(1));
    assert_eq!(state.index_to_row(0, ENTRIES.len()), None);
    state.reset();
    assert_eq!(state.row_to_index(3, ENTRIES.len()), Some(3));
    assert_eq!(state.index_to_row(3, ENTRIES.len()), Some(3));
}

/// `TestSearchHost_spec`: "merges all overlapping ranges when word order is ignored".
#[test]
fn unordered_words_merge_overlapping_ranges() {
    let mut state = SearchState::default();
    for c in "caster ast ste".chars() {
        state.on_char(c);
    }
    state.update(&["caster"], true);
    assert_eq!(state.infos[0].ranges, vec![0..6]);
}
