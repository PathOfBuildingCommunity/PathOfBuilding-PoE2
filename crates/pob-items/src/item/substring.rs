//! `FindModifierSubstring` (used by `ItemCondition` tags) and the `ItemView` impl.

use pob_calc::ItemView;
use pob_core::Value;
use pob_lua_pattern as lp;

use super::Item;
use crate::lua::{gsub_count, lower};

/// `s:find(pat)` for patterns from data or callers; malformed ones never match.
fn finds(s: &str, pat: &str) -> bool {
    lp::try_find(s.as_bytes(), pat.as_bytes(), 1, false)
        .ok()
        .flatten()
        .is_some()
}

fn special_patterns(table: &str, substring: &str, slot: &str) -> Vec<String> {
    let v = pob_data::global().constant(table).get(substring).get(slot);
    v.as_table()
        .map(|t| t.seq.iter().map(Value::to_lua_string).collect())
        .unwrap_or_default()
}

impl Item {
    /// Whether an active, enabled mod line contains `substring` (a Lua pattern) for an
    /// item in `slot_name`. A leading "explicit " restricts the search to explicit lines.
    pub fn find_modifier_substring(&self, substring: &str, slot_name: &str) -> bool {
        let (substring, explicit) = gsub_count(substring, "explicit ", "");
        let mut lines: Vec<_> = self.explicit_mod_lines.iter().collect();
        if explicit < 1 {
            lines.extend(self.enchant_mod_lines.iter());
            lines.extend(self.implicit_mod_lines.iter());
        }
        let exclusions = special_patterns("itemTagSpecialExclusionPattern", &substring, slot_name);
        let specials = special_patterns("itemTagSpecial", &substring, slot_name);
        for line in lines {
            if line.disabled || !self.check_mod_line_variant(line) {
                continue;
            }
            let text = lower(&line.line);
            if finds(&text, &substring) && !finds(&text, &format!("{substring} modifier")) {
                let excluded = exclusions.iter().any(|p| finds(&text, &lower(p)));
                if !excluded {
                    return true;
                }
            }
            if specials.iter().any(|p| finds(&text, &lower(p))) {
                return true;
            }
        }
        false
    }
}

impl ItemView for Item {
    fn name(&self) -> &str {
        &self.name
    }

    fn rarity(&self) -> &str {
        &self.rarity
    }

    fn corrupted(&self) -> bool {
        self.corrupted
    }

    fn item_type(&self) -> &str {
        self.item_type.as_deref().unwrap_or("")
    }

    fn find_modifier_substring(&self, substring: &str, slot_name: &str) -> bool {
        Item::find_modifier_substring(self, substring, slot_name)
    }
}
