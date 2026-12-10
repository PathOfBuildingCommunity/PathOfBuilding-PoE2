//! `Craft`: rebuilds the explicit lines of a crafted item from its affixes.

use std::collections::{HashMap, HashSet};

use pob_core::Value;
use pob_lua_pattern as lp;

use super::parse::affix_limit_change;
use super::parse::finish::sort_crafted_mod_lines;
use super::{Affix, Item, ModLine};
use crate::context::ItemContext;
use crate::lua::{coerce, gsub_fn, lower, tostr};
use crate::tools::{Range, apply_range};

impl Item {
    pub fn craft(&mut self, ctx: &ItemContext) {
        // Custom lines survive crafting, and disabled affix capacity lines stay disabled.
        let saved: Vec<ModLine> = self
            .explicit_mod_lines
            .iter()
            .filter(|l| l.custom)
            .cloned()
            .collect();
        let disabled_capacity_lines: HashSet<String> = self
            .explicit_mod_lines
            .iter()
            .filter(|l| !l.custom && l.disabled && affix_limit_change(&lower(&l.line)).is_some())
            .map(|l| l.line.clone())
            .collect();
        self.explicit_mod_lines.clear();
        self.name_prefix.clear();
        self.name_suffix.clear();
        let base_level = self.base.and_then(|b| b.req.level).unwrap_or(0.0);
        let mut level = base_level.max(self.requirements.rune_level);
        let mut by_order: HashMap<String, usize> = HashMap::new();
        let half = self.affix_limit / 2.0;
        for prefixes in [true, false] {
            let list = if prefixes {
                &mut self.prefixes
            } else {
                &mut self.suffixes
            };
            let limit = list.limit.unwrap_or(half);
            let mut affixes = Vec::new();
            let mut i = 0;
            while ((i + 1) as f64) <= limit {
                if list.list.len() <= i {
                    list.list.push(Affix::none());
                }
                affixes.push(list.list[i].clone());
                i += 1;
            }
            for affix in affixes {
                let Some(m) = self.affix(&affix.mod_id) else {
                    continue;
                };
                let ty = m.get("type").to_lua_string();
                let name = m.get("affix").to_lua_string();
                match ty.as_str() {
                    "Prefix" => self.name_prefix = format!("{name} {}", self.name_prefix),
                    "Suffix" => self.name_suffix = format!("{} {name}", self.name_suffix),
                    _ => {}
                }
                level = level.max((m.get("level").num_or(0.0) * 0.8).floor());
                let lines = m.as_table().map(|t| t.seq.clone()).unwrap_or_default();
                for (index, text) in lines.iter().enumerate() {
                    let range = affix.range.clone().unwrap_or(Range::Single(0.5));
                    let line = apply_range(ctx, &text.to_lua_string(), range, None, None);
                    let order = m.get("statOrder").idx(index + 1).num_or(0.0);
                    let key = tostr(order);
                    if let Some(&existing) = by_order.get(&key) {
                        let mut start = 1;
                        let target = &mut self.explicit_mod_lines[existing];
                        target.line = gsub_fn(&target.line, "%d+", |c| {
                            let found = lp::find(&line, "(%d+)", start, false)?;
                            start = found.end as i64 + 1;
                            let other =
                                coerce(&String::from_utf8_lossy(found.captures[0].as_bytes()?));
                            Some(tostr(coerce(&c.str(0)) + other))
                        });
                        continue;
                    }
                    let mut mod_line = ModLine {
                        line,
                        order: Some(order),
                        affix_type: Some(ty.clone()),
                        mod_tags: m
                            .get("modTags")
                            .as_table()
                            .map(|t| t.seq.iter().map(Value::to_lua_string).collect())
                            .unwrap_or_default(),
                        unscalable: m.get("unscalable").truthy(),
                        fractured: affix.fractured,
                        ..Default::default()
                    };
                    mod_line.set_flag(&ty.to_ascii_lowercase());
                    let pos = self
                        .explicit_mod_lines
                        .iter()
                        .position(|l| l.order.unwrap_or(0.0) > order)
                        .unwrap_or(self.explicit_mod_lines.len());
                    self.explicit_mod_lines.insert(pos, mod_line);
                    for index in by_order.values_mut() {
                        if *index >= pos {
                            *index += 1;
                        }
                    }
                    by_order.insert(key, pos);
                }
            }
        }
        self.requirements.level = Some(level);
        for line in &mut self.explicit_mod_lines {
            line.disabled = disabled_capacity_lines.contains(&line.line);
        }
        self.explicit_mod_lines.extend(saved);
        if self.explicit_mod_lines.len() > 1 {
            sort_crafted_mod_lines(&mut self.explicit_mod_lines);
        }
        self.build_and_parse_raw(ctx);
    }
}
