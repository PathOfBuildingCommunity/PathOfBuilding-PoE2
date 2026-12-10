//! The gem select list (`GemSelectControl:PopulateGemList`, `FilterSupport`, `BuildList`
//! and `SortGemList`): which gems a search shows and in what order.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use pob_build::skills::{SkillsTab, gem_name};
use pob_data::Gem;
use pob_lua_pattern::{replace, try_match};

/// The gem options the list depends on.
pub struct GemFilter<'a> {
    pub show_support_gem_types: &'a str,
    pub show_legacy_gems: bool,
    pub match_character_level: bool,
    pub character_level: f64,
    /// The "A"/"S" shortcut: only gems with this tag.
    pub only_tag: Option<&'a str>,
}

impl<'a> GemFilter<'a> {
    pub fn new(tab: &'a SkillsTab, character_level: f64, only_tag: Option<&'a str>) -> Self {
        Self {
            show_support_gem_types: &tab.show_support_gem_types,
            show_legacy_gems: tab.show_legacy_gems,
            match_character_level: tab.default_gem_level == "characterLevel",
            character_level,
            only_tag,
        }
    }
}

/// What the sort compares: whether a support applies to the group's active skills, and
/// the DPS with the gem in the slot.
#[derive(Default)]
pub struct SortKeys {
    pub can_support: HashSet<String>,
    pub dps: HashMap<String, f64>,
    pub sort_by_dps: bool,
}

/// `PopulateGemList`: the gems the select offers, by gem id.
pub fn populate(filter: &GemFilter) -> Vec<&'static Gem> {
    let data = pob_data::global();
    data.gems
        .values()
        .filter(|gem| {
            let Some(effect) = data.gem_effect(gem) else { return false };
            if effect.from_item || effect.from_tree || filter.only_tag.is_some_and(|t| !gem.tags.contains(t)) {
                return false;
            }
            let level_requirement = effect.levels.get(&1).map_or(1.0, |l| l.level_requirement);
            filter.character_level >= level_requirement || !filter.match_character_level
        })
        .collect()
}

/// `FilterSupport`.
pub fn filter_support(filter: &GemFilter, gem: &Gem) -> bool {
    let Some(effect) = pob_data::global().gem_effect(gem) else { return false };
    if effect.legacy && !filter.show_legacy_gems {
        return false;
    }
    !effect.support
        || filter.show_support_gem_types == "ALL"
        || (filter.show_support_gem_types == "NORMAL" && !effect.is_lineage)
        || (filter.show_support_gem_types == "LINEAGE" && effect.is_lineage)
}

/// `BuildList(buf)`: the matching gem ids in display order. An empty result is the
/// "<No matches>" list.
pub fn build_list(gems: &[&'static Gem], filter: &GemFilter, search: &str, keys: &SortKeys) -> Vec<String> {
    if search.is_empty() {
        let mut list: Vec<String> = gems.iter().filter(|g| filter_support(filter, g)).map(|g| g.id.clone()).collect();
        sort_gem_list(&mut list, keys);
        return list;
    }
    let mut tags = split_tags(search);
    let mut search_term = tags.remove(0);
    let lower = search_term.to_lowercase();
    let patterns = [
        format!("^ {lower}$"),
        format!("^{}$", replace(&lower, "%a", " %0%%l+")),
        format!("^ {lower}"),
        lower.clone(),
    ];
    let mut added: HashSet<String> = HashSet::new();
    let mut list = Vec::new();
    for pattern in &patterns {
        let mut matched = Vec::new();
        for gem in gems {
            let subject = format!(" {}", gem_name(gem).to_lowercase());
            let name_matches = matches!(try_match(subject.as_bytes(), pattern.as_bytes(), 1), Ok(Some(_)));
            if filter_support(filter, gem) && !added.contains(&gem.id) && name_matches {
                if tags.iter().all(|tag| tag_matches(gem, tag)) {
                    matched.push(gem.id.clone());
                    added.insert(gem.id.clone());
                }
                continue;
            }
            // The original tag search: a bare tag name in place of a gem name.
            search_term = tag_alias(&search_term).to_string();
            if filter_support(filter, gem) && !added.contains(&gem.id) && gem.tags.contains(&search_term.to_lowercase()) {
                matched.push(gem.id.clone());
                added.insert(gem.id.clone());
            }
        }
        sort_gem_list(&mut matched, keys);
        list.extend(matched);
    }
    list
}

/// `string:split(":")`, with the leading blank entry for a search starting with a colon.
fn split_tags(search: &str) -> Vec<String> {
    let mut fields = Vec::new();
    if search.starts_with(':') {
        fields.push(String::new());
    }
    fields.extend(search.split(':').filter(|f| !f.is_empty()).map(str::to_string));
    if fields.is_empty() {
        fields.push(String::new());
    }
    fields
}

/// `:tag` keeps gems with the tag, `:-tag` drops them.
fn tag_matches(gem: &Gem, tag: &str) -> bool {
    let name: String = tag.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_lowercase();
    let (negate, name) = match name.strip_prefix('-') {
        Some(rest) => (true, rest.to_string()),
        None => (false, name),
    };
    let has = gem.tags.contains(tag_alias(&name));
    has != negate
}

fn tag_alias(tag: &str) -> &str {
    match tag {
        "active" => "grants_active_skill",
        "int" => "intelligence",
        "str" => "strength",
        "dex" => "dexterity",
        "aoe" => "area",
        other => other,
    }
}

/// `SortGemList`: supports that apply to the active skills first, then by DPS (when
/// sorting by DPS), then by name.
pub fn sort_gem_list(list: &mut [String], keys: &SortKeys) {
    let data = pob_data::global();
    let names: HashMap<&str, String> =
        list.iter().map(|id| (id.as_str(), data.gem(id).map_or_else(|| id.clone(), |g| gem_name(g).into_owned()))).collect();
    let mut order: Vec<(String, bool, f64, String)> = list
        .iter()
        .map(|id| (id.clone(), keys.can_support.contains(id), keys.dps.get(id).copied().unwrap_or(0.0), names[id.as_str()].clone()))
        .collect();
    order.sort_by(|a, b| compare(a, b, keys.sort_by_dps));
    for (slot, (id, ..)) in list.iter_mut().zip(order) {
        *slot = id;
    }
}

fn compare(a: &(String, bool, f64, String), b: &(String, bool, f64, String), sort_by_dps: bool) -> Ordering {
    if a.1 != b.1 {
        return if a.1 { Ordering::Less } else { Ordering::Greater };
    }
    if sort_by_dps && a.2 != b.2 {
        return b.2.partial_cmp(&a.2).unwrap_or(Ordering::Equal);
    }
    a.3.cmp(&b.3)
}
