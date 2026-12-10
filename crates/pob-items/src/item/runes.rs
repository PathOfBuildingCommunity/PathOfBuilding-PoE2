//! Socketed augments (runes, soul cores, idols): rebuilding their lines from the
//! socketed items, and inferring which items are socketed from pasted lines.

use std::collections::{BTreeMap, HashMap};

use pob_core::Value;
use pob_lua_pattern as lp;

use super::mod_list::get_ranged_mod_list;
use super::{Item, ModLine};
use crate::context::ItemContext;
use crate::lua::{coerce, gsub, match1, tostr};
use crate::tools::apply_range;

const EFFECT_MODIFIERS: &[&str] = &[
    "SocketedAugmentItemEffect",
    "SocketedRuneEffect",
    "SocketedSoulCoreEffect",
];

/// A socketable's contribution to one stat line, summed over its slot types.
#[derive(Clone, Debug)]
struct GroupedRune {
    name: String,
    augment_type: String,
    values: Vec<f64>,
    effect_applied: bool,
}

/// `getRuneLineParts`: the line with numbers replaced by `#`, and the numbers.
fn rune_line_parts(line: &str) -> (String, Vec<f64>) {
    let mut values = Vec::new();
    let stripped = crate::lua::gsub_fn(line, "(%d%.?%d*)", |c| {
        values.push(coerce(&c.str(0)));
        Some("#".into())
    });
    if values.is_empty() {
        values.push(1.0);
    }
    (stripped, values)
}

fn value_at(v: &[f64], i: usize) -> f64 {
    v.get(i).copied().unwrap_or(0.0)
}

/// Descending order of value sets.
fn compare_value_sets(a: &[f64], b: &[f64]) -> std::cmp::Ordering {
    for i in 0..a.len().max(b.len()) {
        let (x, y) = (value_at(a, i), value_at(b, i));
        if x != y {
            return y.partial_cmp(&x).unwrap_or(std::cmp::Ordering::Equal);
        }
    }
    std::cmp::Ordering::Equal
}

fn value_sets_equal(a: &[f64], b: &[f64]) -> bool {
    (0..a.len().max(b.len())).all(|i| (value_at(a, i) - value_at(b, i)).abs() <= 1e-9)
}

fn add_value_sets(a: &[f64], b: &[f64]) -> Vec<f64> {
    (0..a.len().max(b.len()))
        .map(|i| value_at(a, i) + value_at(b, i))
        .collect()
}

fn value_set_exceeds(set: &[f64], target: &[f64]) -> bool {
    (0..set.len().max(target.len())).any(|i| value_at(set, i) > value_at(target, i) + 1e-9)
}

/// The fewest socketables (counts per `grouped` index) whose values sum to `target`.
fn find_rune_combination(
    grouped: &[GroupedRune],
    target: &[f64],
    max_runes: usize,
    max_counts: Option<&HashMap<String, usize>>,
) -> Option<(Vec<usize>, usize)> {
    struct Search<'a> {
        grouped: &'a [GroupedRune],
        target: &'a [f64],
        max_runes: usize,
        max_counts: Option<&'a HashMap<String, usize>>,
        counts: Vec<usize>,
        best: Option<(Vec<usize>, usize)>,
    }
    impl Search<'_> {
        fn run(&mut self, start: usize, count: usize, sum: Vec<f64>) {
            if value_sets_equal(&sum, self.target) {
                if self.best.as_ref().is_none_or(|(_, n)| count < *n) {
                    self.best = Some((self.counts.clone(), count));
                }
                return;
            }
            if count >= self.max_runes || self.best.as_ref().is_some_and(|(_, n)| count >= *n) {
                return;
            }
            for index in start..self.grouped.len() {
                let rune = &self.grouped[index];
                if self
                    .max_counts
                    .is_some_and(|m| self.counts[index] >= m.get(&rune.name).copied().unwrap_or(0))
                {
                    continue;
                }
                let next = add_value_sets(&sum, &rune.values);
                if !value_set_exceeds(&next, self.target) {
                    self.counts[index] += 1;
                    self.run(index, count + 1, next);
                    self.counts[index] -= 1;
                }
            }
        }
    }
    let mut search = Search {
        grouped,
        target,
        max_runes,
        max_counts,
        counts: vec![0; grouped.len()],
        best: None,
    };
    search.run(0, 0, Vec::new());
    search.best
}

pub(super) fn runes_data() -> &'static pob_core::Table {
    pob_data::global()
        .item_mods
        .get("Runes")
        .and_then(Value::as_table)
        .expect("rune mods")
}

impl Item {
    /// Rune lines of weapons, armour and caster items: rebuilds them from the "Rune:"
    /// specs, or infers the socketed items from pasted lines.
    pub(crate) fn resolve_socketed_augments(&mut self, ctx: &ItemContext, game_mode: bool) {
        let Some(base) = self.base else { return };
        let caster = ["wand", "staff", "sceptre"]
            .iter()
            .any(|t| base.tags.contains(*t));
        if !(base.weapon.is_some() || base.armour.is_some() || caster || self.item_socket_count > 0)
        {
            self.sockets.clear();
            self.item_socket_count = 0;
            self.runes.clear();
            return;
        }
        let runes = runes_data();
        let should_fix_runes = self.runes.is_empty();
        let can_rebuild = !self.runes.is_empty()
            && self
                .runes
                .iter()
                .all(|r| r == "None" || runes.get(r).is_some());
        if can_rebuild {
            let mut disabled: HashMap<String, usize> = HashMap::new();
            for line in self.rune_mod_lines.iter().filter(|l| l.disabled) {
                *disabled.entry(rune_line_parts(&line.line).0).or_default() += 1;
            }
            self.update_runes(ctx);
            for line in self.rune_mod_lines.iter_mut() {
                let key = rune_line_parts(&line.line).0;
                if let Some(n) = disabled.get_mut(&key).filter(|n| **n > 0) {
                    line.disabled = true;
                    *n -= 1;
                }
            }
        }

        let mut effect_modifiers: BTreeMap<&str, f64> =
            EFFECT_MODIFIERS.iter().map(|n| (*n, 0.0)).collect();
        if game_mode && should_fix_runes {
            let lines: Vec<&ModLine> = self
                .enchant_mod_lines
                .iter()
                .chain(&self.implicit_mod_lines)
                .chain(&self.explicit_mod_lines)
                .collect();
            for line in lines {
                let is_effect = |m: &pob_core::Mod| {
                    m.ty == pob_core::ModType::Inc && EFFECT_MODIFIERS.contains(&m.name.as_str())
                };
                let ranged;
                let mods = if line.mod_list.iter().any(is_effect) {
                    ranged = get_ranged_mod_list(ctx, line);
                    ranged.as_ref().unwrap_or(&line.mod_list)
                } else {
                    &line.mod_list
                };
                for m in mods.iter().filter(|m| is_effect(m)) {
                    *effect_modifiers.get_mut(m.name.as_str()).unwrap() += m.num() / 100.0;
                }
            }
        }

        let grouped = self.group_runes_by_stat(ctx, &effect_modifiers);
        let mut remaining = self.item_socket_count;
        let mut inferred: HashMap<String, usize> = HashMap::new();
        for index in 0..self.rune_mod_lines.len() {
            let line = &self.rune_mod_lines[index];
            let (stripped, target) = rune_line_parts(&line.line);
            if line.bonded {
                continue;
            }
            let Some(group) = grouped.get(&stripped) else {
                continue;
            };
            let Some((result, num_runes)) =
                find_rune_combination(group, &target, self.item_socket_count, None)
            else {
                continue;
            };
            let added: usize = group
                .iter()
                .enumerate()
                .map(|(i, r)| result[i].saturating_sub(inferred.get(&r.name).copied().unwrap_or(0)))
                .sum();
            if added > remaining {
                continue;
            }
            remaining -= added;
            let mut effect_applied = false;
            let mut augment_type = None;
            for (i, rune) in group.iter().enumerate() {
                let count = result[i];
                if count == 0 {
                    continue;
                }
                augment_type = Some(rune.augment_type.clone());
                effect_applied |= rune.effect_applied;
                let already = inferred.get(&rune.name).copied().unwrap_or(0);
                if should_fix_runes {
                    for _ in already..count {
                        self.runes.push(rune.name.clone());
                    }
                }
                inferred.insert(rune.name.clone(), already.max(count));
            }
            let line = &mut self.rune_mod_lines[index];
            line.rune_count = Some(num_runes);
            if augment_type.is_some() {
                line.augment_type = augment_type;
            }
            line.socketed_rune_effect_already_applied = effect_applied;
        }
        for line in self.rune_mod_lines.iter_mut().filter(|l| l.bonded) {
            let (stripped, target) = rune_line_parts(&line.line);
            let Some(group) = grouped.get(&stripped) else {
                continue;
            };
            let Some((result, _)) =
                find_rune_combination(group, &target, self.item_socket_count, Some(&inferred))
            else {
                continue;
            };
            for (i, rune) in group.iter().enumerate() {
                if result[i] > 0 {
                    line.augment_type = Some(rune.augment_type.clone());
                    line.socketed_rune_effect_already_applied |= rune.effect_applied;
                }
            }
        }
        if should_fix_runes && !self.runes.is_empty() {
            // Pasted text omits the Rune fields; once the lines identify the socketed
            // augments, every line is rebuilt from their normal and bonded data.
            self.update_runes(ctx);
        }
    }

    /// Socketables that fit this item, grouped by the stat line they grant, each group
    /// in descending value order. Lines are scaled by the item's socket effect modifiers.
    fn group_runes_by_stat(
        &self,
        ctx: &ItemContext,
        effect: &BTreeMap<&str, f64>,
    ) -> HashMap<String, Vec<GroupedRune>> {
        let (broad, specific) = self.get_socketed_augment_types();
        let mut grouped: HashMap<String, Vec<GroupedRune>> = HashMap::new();
        for (rune_name, rune_mods) in &runes_data().map {
            let Some(slots) = rune_mods.as_table() else {
                continue;
            };
            for (slot_type, slot_mod) in &slots.map {
                let ty = slot_mod.get("type").to_lua_string();
                let fits = Some(slot_type) == broad.as_ref()
                    || *slot_type == specific
                    || (ty == "SoulCore" && self.socketed_soul_core_types.contains(slot_type));
                if !fits {
                    continue;
                }
                let modifier = effect["SocketedAugmentItemEffect"]
                    + effect
                        .get(format!("Socketed{ty}Effect").as_str())
                        .copied()
                        .unwrap_or(0.0);
                let mut add = |line: String| {
                    let line = if modifier != 0.0 {
                        let prefix = match1(&line, "^(Bonded: )").unwrap_or_default();
                        format!(
                            "{prefix}{}",
                            apply_range(
                                ctx,
                                &gsub(&line, "^Bonded: ", ""),
                                1.0,
                                Some(1.0 + modifier),
                                None
                            )
                        )
                    } else {
                        line
                    };
                    let (stripped, values) = rune_line_parts(&line);
                    let group = grouped.entry(stripped).or_default();
                    match group.iter_mut().find(|r| r.name == *rune_name) {
                        Some(rune) => rune.values = add_value_sets(&rune.values, &values),
                        None => group.push(GroupedRune {
                            name: rune_name.clone(),
                            augment_type: ty.clone(),
                            values,
                            effect_applied: modifier != 0.0,
                        }),
                    }
                };
                for line in slot_mod
                    .as_table()
                    .map(|t| t.seq.clone())
                    .unwrap_or_default()
                {
                    add(line.to_lua_string());
                }
                if let Some(bonded) = slot_mod.get("bonded").as_table() {
                    for line in &bonded.seq {
                        add(format!("Bonded: {}", line.to_lua_string()));
                    }
                }
            }
        }
        for group in grouped.values_mut() {
            group.sort_by(|a, b| compare_value_sets(&a.values, &b.values));
        }
        grouped
    }

    /// `UpdateRunes`: rebuilds the rune lines from the socketed items. Lines of the same
    /// type and stat order are combined. Bonded lines are only for display; their text
    /// is parsed without the "Bonded:" prefix.
    pub fn update_runes(&mut self, ctx: &ItemContext) {
        if let Some(natural) = self.requirements.natural_level {
            self.requirements.level = Some(natural);
        }
        self.rune_mod_lines.clear();
        let mut by_order: HashMap<String, usize> = HashMap::new();
        let (broad, specific) = self.get_socketed_augment_types();
        let runes = runes_data();
        for i in 0..self.item_socket_count {
            let Some(name) = self.runes.get(i).filter(|n| *n != "None").cloned() else {
                continue;
            };
            let mut gathered: Vec<&Value> = Vec::new();
            if let Some(rune) = runes.get(&name) {
                if let Some(m) = broad.as_ref().map(|b| rune.get(b)).filter(|m| !m.is_nil()) {
                    gathered.push(m);
                }
                let m = rune.get(&specific);
                if !m.is_nil() {
                    gathered.push(m);
                }
                for soul_core in &self.socketed_soul_core_types {
                    let m = rune.get(soul_core);
                    if m.get("type").as_str() == Some("SoulCore") {
                        gathered.push(m);
                    }
                }
            }
            for m in gathered {
                let ty = m.get("type").to_lua_string();
                let lines = m.as_table().map(|t| t.seq.clone()).unwrap_or_default();
                for (j, line) in lines.iter().enumerate() {
                    let order = m.get("statOrder").idx(j + 1).as_num();
                    self.add_rune_mod_line(
                        ctx,
                        &mut by_order,
                        &ty,
                        &line.to_lua_string(),
                        order,
                        false,
                    );
                }
                let bonded = m.get("bonded");
                if let Some(bonded_lines) = bonded.as_table() {
                    for (j, line) in bonded_lines.seq.iter().enumerate() {
                        let order = bonded.get("statOrder").idx(j + 1).as_num();
                        self.add_rune_mod_line(
                            ctx,
                            &mut by_order,
                            &ty,
                            &line.to_lua_string(),
                            order,
                            true,
                        );
                    }
                }
            }
        }
    }

    fn add_rune_mod_line(
        &mut self,
        ctx: &ItemContext,
        by_order: &mut HashMap<String, usize>,
        ty: &str,
        line: &str,
        order: Option<f64>,
        bonded: bool,
    ) {
        let order = order.unwrap_or(0.0);
        let display = if bonded {
            format!("Bonded: {line}")
        } else {
            line.to_string()
        };
        let key = format!(
            "{ty}:{}{}",
            if bonded { "Bonded:" } else { "" },
            tostr(order)
        );
        if let Some(&index) = by_order.get(&key) {
            let existing = &mut self.rune_mod_lines[index];
            let mut start = 1;
            existing.line = crate::lua::gsub_fn(&existing.line, "(%d%.?%d*)", |c| {
                let found = lp::find(&display, "(%d%.?%d*)", start, false)?;
                start = found.end as i64 + 1;
                let other = coerce(&String::from_utf8_lossy(found.captures[0].as_bytes()?));
                Some(tostr(coerce(&c.str(0)) + other))
            });
            let (mods, extra) = ctx.parse_mod(&gsub(&existing.line, "^Bonded:%s*", ""));
            existing.mod_list = mods.unwrap_or_default();
            existing.extra = extra;
            return;
        }
        let (mods, extra) = ctx.parse_mod(line);
        let mod_line = ModLine {
            line: display,
            order: Some(order),
            mod_list: mods.unwrap_or_default(),
            extra,
            rune: true,
            enchant: true,
            augment_type: Some(ty.to_string()),
            bonded,
            ..Default::default()
        };
        let pos = self
            .rune_mod_lines
            .iter()
            .position(|l| l.order.unwrap_or(0.0) > order)
            .unwrap_or(self.rune_mod_lines.len());
        self.rune_mod_lines.insert(pos, mod_line);
        for index in by_order.values_mut() {
            if *index >= pos {
                *index += 1;
            }
        }
        by_order.insert(key, pos);
    }

    /// Display scalars of rune lines from the item's socket effect modifiers.
    pub fn apply_socketed_rune_display_scalars(&mut self) {
        let item_effect = self.socketed_augment_item_effect_modifier;
        let (soul_core, rune) = (
            self.socketed_soul_core_effect_modifier,
            self.socketed_rune_effect_modifier,
        );
        for line in self.rune_mod_lines.iter_mut() {
            let mut effect = item_effect;
            match line.augment_type.as_deref() {
                Some("SoulCore") => effect += soul_core,
                Some("Rune") => effect += rune,
                _ => {}
            }
            line.display_value_scalar = (effect != 0.0
                && !line.socketed_rune_effect_already_applied)
                .then_some(1.0 + effect);
        }
    }
}
