//! Advanced copy header lines: `{ Prefix Modifier "Name" (Tier: 1) - Tags }`.

use pob_core::Value;
use pob_lua_pattern as lp;

use super::ParseState;
use crate::item::Item;
use crate::lua::{gsub, lower, match_all, match1};

const LINE_FLAGS: &[&str] = &[
    "crafted",
    "custom",
    "disabled",
    "enchant",
    "fractured",
    "implicit",
    "desecrated",
    "mutated",
    "rune",
    "unscalable",
    "prefix",
    "suffix",
];

impl Item {
    pub(super) fn parse_advanced_header(&mut self, line: &str, st: &mut ParseState) {
        self.advanced_copy = true;
        st.line_prefix.clear();
        st.line_postfix.clear();
        self.crafted = true;
        let (full_mod_name, mod_tags) =
            if let Some(c) = match_all(line, "^{ (.-) %- (.-)  %- (%d*).*}$") {
                (c[0].clone(), Some(c[1].clone()))
            } else if let Some(c) = match_all(line, "^{ (.-) %- (.-) }$") {
                (c[0].clone(), Some(c[1].clone()))
            } else if let Some(name) = match1(line, "^{ (.-) }$") {
                (name, None)
            } else {
                // Lua raises an error on a header without a closing brace.
                return;
            };

        let mod_name = match1(&full_mod_name, "^.*Modifier \"(.*)\"");
        match (mod_name.filter(|n| !n.is_empty()), self.affixes) {
            (Some(mod_name), Some(affixes)) => {
                let mut pending = Vec::new();
                let mut backup = Vec::new();
                for (mod_id, mod_data) in &affixes.map {
                    // These produce false positives and only exist on the monk glove base.
                    if match1(mod_id, "^HandWraps").is_some()
                        && match1(&self.name, "Fists of Stone").is_none()
                    {
                        continue;
                    }
                    if mod_data.get("affix").as_str() != Some(mod_name.as_str()) {
                        continue;
                    }
                    let is_prefix = match mod_data.get("type").as_str() {
                        Some("Prefix") => true,
                        Some("Suffix") => false,
                        _ => continue,
                    };
                    // Mods that can't spawn on the base are only used when nothing else matches.
                    if self.get_mod_spawn_weight(mod_data, None, None) > 0.0 {
                        pending.push((mod_id.clone(), is_prefix));
                    } else {
                        backup.push((mod_id.clone(), is_prefix));
                    }
                }
                if pending.is_empty() {
                    pending = backup;
                }
                if pending.is_empty() {
                    // A veiled, temple or other custom mod: keep it as a custom line.
                    st.line_prefix = "{custom}".into();
                }
                self.pending_affix_list = pending;
            }
            _ if match1(&full_mod_name, "(.*)Enhancement.*").is_some() => {
                st.line_postfix = " (enchant)".into()
            }
            _ => {}
        }
        if let Some(flags) = match1(
            &gsub(&full_mod_name, "Vaal Unique", "Mutated"),
            "(.*)Modifier.*",
        ) {
            for flag in lp::gmatch(&flags, "%a+") {
                let flag = lower(&flag.str(0));
                if LINE_FLAGS.contains(&flag.as_str()) {
                    st.line_prefix.push_str(&format!("{{{flag}}}"));
                }
            }
        }
        if let Some(tags) = mod_tags.filter(|t| !t.is_empty()) {
            st.line_prefix
                .push_str(&format!("{{tags:{}}}", gsub(&lower(&tags), "%s+", "")));
        }
    }
}

/// The lines of a `data.itemMods` entry.
pub(crate) fn affix_lines(mod_data: &Value) -> Vec<String> {
    mod_data
        .as_table()
        .map(|t| t.seq.iter().map(Value::to_lua_string).collect())
        .unwrap_or_default()
}
