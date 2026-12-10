//! The character list of an account (`DownloadCharacterList` after the download and
//! `BuildCharacterList`): leagues, the characters shown for one and the remembered selection.

use pob_engine::import::json::JsonExt;
use pob_tree::PassiveTree;
use serde_json::Value as Json;
use sha1::{Digest, Sha1};

use crate::format::color_code;

/// A row of the character dropdown.
#[derive(Clone, Debug)]
pub struct CharacterEntry {
    pub label: String,
    /// The class (coloured) and level, plus the league when all leagues are shown.
    pub detail: String,
    pub character: Json,
}

/// The characters of the API's character list response, with internal ascendancy names
/// ("Witch2") replaced by their display names.
pub fn characters(body: &str, tree: &PassiveTree) -> Result<Vec<Json>, &'static str> {
    let list: Json = serde_json::from_str(body).map_err(|_| "Error processing character list, try again later")?;
    let mut characters = list.get("characters").and_then(Json::as_array).cloned().unwrap_or_default();
    if characters.is_empty() {
        return Err("The account has no characters to import.");
    }
    for character in &mut characters {
        let display = character.str("class").and_then(|c| ascendancy_display_name(tree, c));
        if let Some(name) = display {
            character["class"] = Json::String(name);
        }
    }
    Ok(characters)
}

fn ascendancy_display_name(tree: &PassiveTree, internal: &str) -> Option<String> {
    let found = tree.internal_ascend_name_map.get(internal)?;
    let class = tree.classes.get(&found.class_id)?;
    class.ascendancy(found.ascend_class_id).map(|a| a.name.clone())
}

/// The characters' leagues, sorted.
pub fn leagues(characters: &[Json]) -> Vec<String> {
    let mut leagues: Vec<String> = characters.iter().filter_map(|c| c.str("league")).map(str::to_string).collect();
    leagues.sort();
    leagues.dedup();
    leagues
}

/// The league to select: the last used one, else its Standard equivalent (the league may
/// have ended), else the first. Returns the index and the league to remember.
pub fn select_league(leagues: &[String], last_league: Option<&str>) -> (usize, Option<String>) {
    let Some(last) = last_league else { return (0, None) };
    if let Some(i) = leagues.iter().position(|l| l == last) {
        return (i, Some(last.to_string()));
    }
    let standard = matching_standard_league(last);
    match leagues.iter().position(|l| l == standard) {
        Some(i) => (i, Some(standard.to_string())),
        None => (0, Some(last.to_string())),
    }
}

/// `FindMatchingStandardLeague`: the permanent league a challenge league's characters move to.
pub fn matching_standard_league(league: &str) -> &'static str {
    if league.contains("Hardcore") {
        "Hardcore"
    } else if league.contains("HC SSF") {
        "SSF Hardcore"
    } else if league.contains("SSF") {
        "SSF Standard"
    } else {
        "Standard"
    }
}

/// `BuildCharacterList`: the characters of a league (all when `None`) sorted by name, and the
/// index of the last imported character, if listed.
pub fn character_list(characters: &[Json], league: Option<&str>, tree: &PassiveTree, last_character_hash: Option<&str>) -> (Vec<CharacterEntry>, usize) {
    let mut list: Vec<CharacterEntry> = characters
        .iter()
        .filter(|c| league.is_none_or(|l| c.str("league") == Some(l)))
        .map(|c| entry(c, league.is_none(), tree))
        .collect();
    list.sort_by_key(|e| e.label.to_lowercase());
    let selected = last_character_hash.and_then(|hash| list.iter().position(|e| sha1_hex(&e.label) == hash)).unwrap_or(0);
    (list, selected)
}

fn entry(character: &Json, with_league: bool, tree: &PassiveTree) -> CharacterEntry {
    let name = character.str("name").unwrap_or("?");
    let class = character.str("class").unwrap_or("?");
    let level = character.num("level").unwrap_or(0.0);
    let color = class_color(class, tree);
    let detail = match character.str("league") {
        Some(league) if with_league => format!("{color}{class} ^x808080lvl {level} in {league}"),
        None if with_league => format!("{color}{class} ^x808080lvl {level} in ?"),
        _ => format!("{color}{class} ^x808080lvl {level}"),
    };
    CharacterEntry { label: name.to_string(), detail, character: character.clone() }
}

/// The class's colour, else its base class's for an ascendancy, else the default.
fn class_color(class: &str, tree: &PassiveTree) -> &'static str {
    if class == "?" {
        return "^7";
    }
    let base_class = tree.ascend_name_map.get(class).and_then(|a| tree.classes.get(&a.class_id)).map(|c| c.name.to_uppercase());
    color_code(&class.to_uppercase()).or_else(|| base_class.and_then(|b| color_code(&b))).unwrap_or("^7")
}

/// `common.sha1`, as lower-case hex.
pub fn sha1_hex(text: &str) -> String {
    Sha1::digest(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn tree() -> std::sync::Arc<PassiveTree> {
        let calc = pob_engine::load_build(&pob_build::BuildDocument::new().save()).expect("empty build");
        calc.spec.borrow().tree.clone()
    }

    /// TestImportTab: "builds character lists for private Ruthless league names without a
    /// Ruthless tree" and "falls back to the default class color for unknown character
    /// classes".
    #[test]
    fn builds_lists_for_private_leagues_and_unknown_classes() {
        let tree = tree();
        let characters = [
            json!({ "name": "PrivateLeagueCharacter", "class": "Amazon", "level": 90, "league": "My Private Ruthless League" }),
            json!({ "name": "UnknownClassCharacter", "class": "Future Ascendancy", "level": 1, "league": "My Private Ruthless League" }),
        ];
        let (list, selected) = character_list(&characters, None, &tree, None);
        assert_eq!(selected, 0);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].label, "PrivateLeagueCharacter");
        assert!(list[0].detail.contains("Amazon"));
        assert!(list[0].detail.starts_with("^x70FF70"), "{}", list[0].detail);
        assert!(list[1].detail.starts_with("^7Future Ascendancy"), "{}", list[1].detail);
        assert!(list[1].detail.ends_with("in My Private Ruthless League"));
    }

    #[test]
    fn filters_by_league_sorts_and_reselects_last_character() {
        let tree = tree();
        let characters = [
            json!({ "name": "zed", "class": "Witch", "level": 3, "league": "Standard" }),
            json!({ "name": "Amy", "class": "Monk", "level": 5, "league": "Standard" }),
            json!({ "name": "Other", "class": "Monk", "level": 5, "league": "Hardcore" }),
        ];
        let (list, selected) = character_list(&characters, Some("Standard"), &tree, Some(&sha1_hex("zed")));
        assert_eq!(list.iter().map(|e| e.label.as_str()).collect::<Vec<_>>(), ["Amy", "zed"]);
        assert_eq!(selected, 1);
        assert_eq!(list[0].detail, "^x30C0D0Monk ^x808080lvl 5");
    }

    #[test]
    fn maps_internal_ascendancy_names() {
        let tree = tree();
        let body = r#"{"characters":[{"name":"a","class":"Witch2","level":1,"league":"Standard"}]}"#;
        let list = characters(body, &tree).unwrap();
        assert_ne!(list[0].str("class"), Some("Witch2"));
        assert_eq!(characters(r#"{"characters":[]}"#, &tree).unwrap_err(), "The account has no characters to import.");
    }

    #[test]
    fn selects_standard_league_when_league_ended() {
        let leagues = leagues(&[json!({ "league": "Standard" }), json!({ "league": "SSF Standard" }), json!({ "league": "Standard" })]);
        assert_eq!(leagues, ["SSF Standard", "Standard"]);
        assert_eq!(select_league(&leagues, Some("Dawn SSF")), (0, Some("SSF Standard".into())));
        assert_eq!(select_league(&leagues, Some("Dawn")), (1, Some("Standard".into())));
        assert_eq!(select_league(&leagues, Some("Ruthless Thing HC SSF")), (0, Some("Ruthless Thing HC SSF".into())));
        assert_eq!(select_league(&leagues, None), (0, None));
        assert_eq!(matching_standard_league("HC SSF R Dawn"), "SSF Hardcore");
    }

    #[test]
    fn sha1_matches_common_sha1() {
        assert_eq!(sha1_hex("abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
    }
}
