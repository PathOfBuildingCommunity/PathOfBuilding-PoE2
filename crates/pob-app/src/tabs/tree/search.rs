//! The tree search (`PassiveTreeViewClass:DoesNodeMatchSearchParams`): every search word must
//! match the node's name, stat lines, modifier names, type or unlocking ascendancy. Words are
//! Lua patterns, with `(a|b)` alternatives (`string:matchOrPattern`).

use std::collections::BTreeSet;

use pob_lua_pattern::{find, gmatch, try_match};
use pob_tree::{NodeType, PassiveSpec, SpecNode};

/// `prepSearch`: quoted phrases, then whitespace-separated words, lower-cased.
pub fn prep_search(search: &str) -> Vec<String> {
    let mut search = search.to_lowercase();
    let mut words = Vec::new();
    let quoted: Vec<String> = gmatch(&search, "\"([^\"]*)\"").map(|c| c.str(0).into_owned()).collect();
    for phrase in quoted {
        search = search.replacen(&format!("\"{phrase}\""), "", 1);
        words.push(phrase);
    }
    words.extend(search.split_whitespace().map(str::to_string));
    words
}

/// Whether the node matches all of `words`; `None` for nodes the search never considers.
pub fn node_matches(spec: &PassiveSpec, node: &SpecNode, words: &[String]) -> bool {
    if words.is_empty() || matches!(node.node_type(), NodeType::ClassStart | NodeType::OnlyImage) {
        return false;
    }
    if let Some(constraint) = &node.base.unlock_constraint
        && !constraint.nodes.iter().all(|id| spec.is_allocated(*id))
    {
        return false;
    }
    let mut need: Vec<String> = words.to_vec();
    if need.first().map(String::as_str) == Some("oil:") {
        for recipe in &node.base.recipe {
            if search(&recipe.replace("Oil", "").to_lowercase(), &mut need).is_err() {
                return false;
            }
            if need.len() == 1 && need[0] == "oil:" {
                return true;
            }
        }
        return false;
    }
    let mut check = |haystack: &str| -> Option<bool> {
        if search(haystack, &mut need).is_err() {
            return Some(false);
        }
        need.is_empty().then_some(true)
    };
    if let Some(result) = check(&node.dn().to_lowercase()) {
        return result;
    }
    for (i, line) in node.sd().iter().enumerate() {
        if let Some(result) = check(&line.to_lowercase()) {
            return result;
        }
        let mods = node.content.mods.get(i).and_then(|m| m.as_ref());
        for m in mods.and_then(|m| m.list.as_ref()).into_iter().flatten() {
            if let Some(result) = check(&m.name) {
                return result;
            }
        }
    }
    if let Some(result) = check(&node.node_type().as_str().to_lowercase()) {
        return result;
    }
    if let Some(ascendancy) = node.base.unlock_constraint.as_ref().and_then(|c| c.ascendancy.as_ref())
        && let Some(result) = check(&ascendancy.to_lowercase())
    {
        return result;
    }
    false
}

/// Removes every word that matches `haystack`; an invalid pattern is an error.
fn search(haystack: &str, need: &mut Vec<String>) -> Result<(), ()> {
    let mut i = need.len();
    while i > 0 {
        i -= 1;
        if match_or_pattern(haystack, &need[i])? {
            need.remove(i);
        }
    }
    Ok(())
}

/// `gsub("[%-%.%+%[%]%$%^%%%?%*]", "%%%0")`: a search typed as literal text.
pub fn escape_literal(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if "-.+[]$^%?*".contains(c) {
            out.push('%');
        }
        out.push(c);
    }
    out
}

/// `string:matchOrPattern`.
pub fn match_or_pattern(s: &str, pattern: &str) -> Result<bool, ()> {
    for p in or_patterns(pattern) {
        if try_match(s.as_bytes(), p.as_bytes(), 1).map_err(|_| ())?.is_some() {
            return Ok(true);
        }
    }
    Ok(false)
}

fn or_patterns(pattern: &str) -> BTreeSet<String> {
    struct Group {
        open: usize,
        close: usize,
        patterns: BTreeSet<String>,
    }
    let mut groups: Vec<Group> = Vec::new();
    for caps in gmatch(pattern, "%b()") {
        let sub = caps.str(0).into_owned();
        let init = groups.last().map_or(1, |g| g.close) as i64;
        let Some(found) = find(pattern, &sub, init, true) else { continue };
        groups.push(Group { open: found.start, close: found.end, patterns: or_patterns(&sub[1..sub.len() - 1]) });
    }
    let sub = |from: usize, to: usize| pattern.get(from.saturating_sub(1)..to.min(pattern.len())).unwrap_or("").to_string();
    let first_end = groups.first().map_or(pattern.len(), |g| g.open - 1);
    let mut generated = vec![sub(1, first_end)];
    for (i, group) in groups.iter().enumerate() {
        let next_end = groups.get(i + 1).map_or(pattern.len(), |g| g.open - 1);
        let rest = sub(group.close + 1, next_end);
        generated = generated.iter().flat_map(|prefix| group.patterns.iter().map(|p| format!("{prefix}{p}{rest}")).collect::<Vec<_>>()).collect();
    }
    generated.iter().flat_map(|g| g.split('|').filter(|s| !s.is_empty()).map(str::to_string).collect::<Vec<_>>()).collect()
}

#[cfg(test)]
mod tests {
    use pob_oracle::Oracle;

    use super::*;

    #[test]
    fn match_or_pattern_matches_lua() {
        let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
        let subjects = ["10% increased fire damage", "+5% to cold resistance", "life regeneration rate", "minion damage", "spell critical hit chance"];
        let patterns = ["fire", "(fire|cold)", "(fire|cold) (damage|resistance)", "increased (fire|life)", "life|mana", "^%+%d", "(minion|spell) (damage|critical)", "x(a|b)y(c|d)z", "(crit(ical)?)"];
        let globals = oracle.lua().globals();
        for subject in subjects {
            for pattern in patterns {
                globals.set("__s", subject).unwrap();
                globals.set("__p", pattern).unwrap();
                let lua = oracle.eval_json("return __s:matchOrPattern(__p) and true or false").expect("matchOrPattern");
                assert_eq!(match_or_pattern(subject, pattern), Ok(lua.as_bool().unwrap()), "{subject:?} against {pattern:?}");
            }
        }
    }

    #[test]
    fn prep_search_splits_phrases_and_words() {
        assert_eq!(prep_search("Fire \"Cold Damage\"  life"), ["cold damage", "fire", "life"]);
        assert!(prep_search("   ").is_empty());
    }
}
