//! Base type lines: the item name and base, including partial matches on magic item
//! names and the buff lines of flask and charm bases.

use std::collections::{BTreeMap, BTreeSet};

use pob_core::Value;

use super::ParseState;
use crate::context::ItemContext;
use crate::item::{IdSet, Item, ModLine};
use crate::lua::{gsub, has, match1};

impl Item {
    /// Lines in front of the implicits in game text that aren't modifiers.
    pub(super) fn is_base_or_name_line(&self, line: &str) -> bool {
        let data = pob_data::global();
        data.item_bases_by_name.contains_key(line)
            || self.name == line
            || has(line, "Two%-Toned")
            || self.base.is_some_and(|b| {
                line == b.item_type
                    || b.sub_type
                        .as_ref()
                        .is_some_and(|sub| line == format!("{sub} {}", b.item_type))
            })
    }

    /// Handles a base type line; returns false if `line` is not one.
    pub(super) fn try_parse_base_line(
        &mut self,
        ctx: &ItemContext,
        st: &mut ParseState,
        line: &str,
        mod_line: &ModLine,
    ) -> bool {
        let data = pob_data::global();
        let mut base_name = None;
        if self.base.is_none() && self.is_normal_or_magic() {
            if match1(&self.name, "Energy Blade").is_some()
                && let Some(class) = &st.item_class
            {
                let hands = if match1(class, "One Hand").is_some() {
                    "One"
                } else {
                    "Two"
                };
                self.name = format!("Energy Blade {hands} Handed");
            }
            if data.item_bases_by_name.contains_key(&self.name) {
                base_name = Some(self.name.clone());
            } else {
                // Partial match: magic items with affixes. The longest base name wins.
                let mut best: Option<(&String, usize)> = None;
                for name in data.item_bases_by_name.keys() {
                    if let Some(pos) = self.name.find(name.as_str())
                        && best.is_none_or(|(b, _)| name.len() > b.len())
                    {
                        best = Some((name, pos));
                    }
                }
                if let Some((name, pos)) = best {
                    self.name_prefix = self.name[..pos].to_string();
                    self.name_suffix = self.name[pos + name.len()..].to_string();
                    base_name = Some(name.clone());
                }
            }
            self.name = gsub(&self.name, " %(.+%)", "");
        }
        let mut base_name = base_name.unwrap_or_else(|| gsub(line, "^Superior ", ""));
        if !data.item_bases_by_name.contains_key(&base_name) {
            // Older builds saved some same-named bases with a suffix, e.g. "Shrine Sceptre (Purity of Fire)".
            base_name = gsub(&base_name, " %(.+%)$", "");
        }
        let Some(candidates) = data.item_bases_by_name.get(&base_name) else {
            return false;
        };
        // Items with variants can have several base lines.
        let base_line = ModLine {
            line: base_name.clone(),
            variant_list: mod_line.variant_list.clone(),
            base_variant_list: mod_line.base_variant_list.clone(),
            version_list: mod_line.version_list.clone(),
            variant_group_list: mod_line.variant_group_list.clone(),
            ..Default::default()
        };
        self.set_base_line(base_name.clone(), base_line);
        let base_matches = if self.uses_versioned_or_grouped_variants() {
            self.check_mod_line_variant(mod_line)
        } else {
            let in_set = |set: &Option<IdSet>, id: Option<i64>| match (set, id) {
                (Some(set), Some(id)) => set.contains(&id),
                (Some(_), None) | (None, _) => true,
            };
            (self.variant.is_none() || in_set(&mod_line.variant_list, self.variant))
                && (self.selected_base.is_none()
                    || in_set(&mod_line.base_variant_list, self.selected_base))
        };
        if !base_matches {
            return true;
        }
        self.base_name = Some(base_name);
        if !self.is_normal_or_magic() {
            self.title = Some(self.name.clone());
        }
        let bases: Vec<_> = candidates.iter().map(|id| &data.item_bases[id]).collect();
        // Same-named bases are resolved after all lines are parsed.
        self.base_candidates = (bases.len() > 1).then(|| bases.clone());
        self.set_base(bases[0]);
        let base = bases[0];
        let buff_lines = |table: &Option<BTreeMap<String, Value>>| -> Option<Vec<String>> {
            let buff = table.as_ref()?.get("buff")?.as_table()?;
            Some(buff.seq.iter().map(Value::to_lua_string).collect())
        };
        if st.flask_buff_lines.is_none()
            && let Some(lines) = buff_lines(&base.flask)
        {
            st.flask_buff_lines = Some(self.add_buff_lines(ctx, lines));
        }
        if st.charm_buff_lines.is_none()
            && let Some(lines) = buff_lines(&base.charm)
        {
            st.charm_buff_lines = Some(self.add_buff_lines(ctx, lines));
        }
        true
    }

    fn add_buff_lines(&mut self, ctx: &ItemContext, lines: Vec<String>) -> BTreeSet<String> {
        for line in &lines {
            let (mods, extra) = ctx.parse_mod(line);
            self.buff_mod_lines.push(ModLine {
                line: line.clone(),
                extra,
                mod_list: mods.unwrap_or_default(),
                ..Default::default()
            });
        }
        lines.into_iter().collect()
    }
}
