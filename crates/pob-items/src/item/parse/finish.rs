//! Everything `ParseRaw` does after reading the lines: variant clamping, base
//! resolution, socketed augments, mod magnitude effects, requirements and affixes.

use std::collections::HashMap;
use std::sync::OnceLock;

use pob_core::Value;

use super::ParseState;
use crate::context::ItemContext;
use crate::item::base::normalise_mod_line;
use crate::item::{Affix, Item, ModLine, Section};
use crate::lua::{gsub, lower, match1};
use crate::tools::{apply_range, get_runeforged_prefix};

/// Lowest stat order of every unique mod line, exact and normalised.
struct UniqueStatOrder {
    exact: HashMap<String, f64>,
    normalised: HashMap<String, f64>,
}

fn unique_stat_order() -> &'static UniqueStatOrder {
    static ORDER: OnceLock<UniqueStatOrder> = OnceLock::new();
    ORDER.get_or_init(|| {
        let mut order = UniqueStatOrder {
            exact: HashMap::new(),
            normalised: HashMap::new(),
        };
        let mods = pob_data::global()
            .item_mods
            .get("Exclusive")
            .and_then(Value::as_table);
        for m in mods.iter().flat_map(|t| t.map.values()) {
            let Some(lines) = m.as_table() else { continue };
            for (i, line) in lines.seq.iter().enumerate() {
                let Some(stat_order) = m.get("statOrder").idx(i + 1).as_num() else {
                    continue;
                };
                let line = line.to_lua_string();
                for (map, key) in [
                    (&mut order.exact, gsub(&lower(&line), "\n", " ")),
                    (&mut order.normalised, normalise_mod_line(&line)),
                ] {
                    let entry = map.entry(key).or_insert(f64::INFINITY);
                    *entry = entry.min(stat_order);
                }
            }
        }
        order
    })
}

/// `sortCraftedModLines`: fractured lines first, crafted and custom lines last, the
/// rest by stat order; ties keep their current order.
pub(crate) fn sort_crafted_mod_lines(lines: &mut [ModLine]) {
    let group = |l: &ModLine| {
        if l.crafted || l.custom {
            3
        } else if l.fractured {
            1
        } else {
            2
        }
    };
    lines.sort_by(|a, b| {
        let (ga, gb) = (group(a), group(b));
        if ga != gb {
            return ga.cmp(&gb);
        }
        if ga < 3 && a.order != b.order {
            let (oa, ob) = (
                a.order.unwrap_or(f64::INFINITY),
                b.order.unwrap_or(f64::INFINITY),
            );
            return oa.partial_cmp(&ob).unwrap_or(std::cmp::Ordering::Equal);
        }
        std::cmp::Ordering::Equal
    });
}

impl Item {
    pub(super) fn finish_parse(&mut self, ctx: &ItemContext, st: ParseState, high_quality: bool) {
        if !self.uses_versioned_or_grouped_variants()
            && let Some(n) = self.variant_list.as_ref().map(|l| l.len() as i64)
        {
            self.variant = Some(self.variant.unwrap_or(n).min(n));
            for i in 0..5 {
                if self.has_alt_variant[i] {
                    self.variant_alt[i] = Some(self.variant_alt[i].unwrap_or(n).min(n));
                }
            }
        }
        if self.base_candidates.is_some() {
            let saved = st.saved_base_id.clone().or_else(|| {
                let ids = self.base_type_ids.as_ref()?;
                ids.get(&self.selected_base?).cloned()
            });
            let level = self.requirements.level.or(st.imported_level_req);
            let base = self.resolve_base_candidate(
                ctx,
                saved.as_deref(),
                level,
                &st.reported_attribute_req,
                &st.reported_weapon_stats,
            );
            if self.base.is_none_or(|b| !std::ptr::eq(b, base)) {
                self.set_base(base);
            }
        }
        if self
            .base_name
            .as_deref()
            .and_then(get_runeforged_prefix)
            .is_some()
        {
            self.runic_item = true;
        }
        if let (Some(base_name), Some(title)) = (&self.base_name, &self.title) {
            self.name = format!("{title}, {}", gsub(base_name, " %(.+%)", ""));
        }
        self.resolve_socketed_augments(ctx, st.game_mode);
        if self.advanced_copy
            && self.is_unique_or_relic()
            && !self.uses_versioned_or_grouped_variants()
        {
            let order = unique_stat_order();
            for line in self.explicit_mod_lines.iter_mut() {
                let exact = gsub(&lower(&line.line), "\n", " ");
                line.order = order
                    .exact
                    .get(&exact)
                    .or_else(|| order.normalised.get(&normalise_mod_line(&line.line)))
                    .copied();
            }
        }
        if self.advanced_copy && self.explicit_mod_lines.len() > 1 {
            sort_crafted_mod_lines(&mut self.explicit_mod_lines);
        }
        if self.advanced_copy || self.crafted {
            self.apply_mod_magnitudes(ctx);
        }
        self.apply_requirements(ctx, &st);
        // Count rune capacity after named and inferred runes have been resolved.
        let rune_lines: Vec<String> = self
            .rune_mod_lines
            .iter()
            .filter(|l| !l.disabled && !l.bonded && self.check_mod_line_variant(l))
            .map(|l| lower(&l.line))
            .collect();
        for line in &rune_lines {
            self.add_affix_limit_change(line);
        }
        let trim = self.apply_affix_limits();
        if self.quality.is_none() {
            self.normalise_quality(ctx);
            if high_quality {
                // Calling this twice differs from calling it once; kept as Lua does.
                self.normalise_quality(ctx);
            }
        }
        // Advanced copies can infer more affixes than the controls support. Keep their imported lines.
        if st.has_serialized_crafted_affixes && trim.needs_recraft {
            // Craft reparses the rebuilt item. Each retry has fewer selected affixes.
            self.craft(ctx);
            return;
        }
        self.build_mod_list(ctx);
        let jewel_value = |key: &str| {
            self.jewel_data
                .as_ref()
                .and_then(|j| j.get(key))
                .cloned()
                .filter(|v| !v.is_nil())
        };
        if st.defer_jewel_radius_index {
            self.jewel_radius_index = jewel_value("radiusIndex");
        }
        if let Some(over) = jewel_value("timeLostJewelRadiusOverride").filter(Value::truthy) {
            self.jewel_radius_index = Some(over);
        }
        if st.has_serialized_crafted_affixes && trim.trimmed_affixes {
            self.raw = self.build_raw(ctx);
        }
    }

    /// Applies "N% increased <tags> modifier magnitudes" to the lines they affect.
    fn apply_mod_magnitudes(&mut self, ctx: &ItemContext) {
        let magnitudes = std::mem::take(&mut self.mod_magnitude_mods);
        for magnitude in &magnitudes {
            if self.uses_versioned_or_grouped_variants()
                && !self.check_mod_line_variant(&magnitude.source_line)
            {
                continue;
            }
            let sections = match &magnitude.mod_type {
                Some(t) => Item::section_by_mod_type(t).into_iter().collect::<Vec<_>>(),
                None => vec![Section::Implicit, Section::Explicit, Section::Enchant],
            };
            for section in sections {
                for index in 0..self.section(section).len() {
                    let line = &self.section(section)[index];
                    // Lines of inactive variants are not scaled.
                    if self.get_mod_line_variant_count(line) == 0 || line.unscalable {
                        continue;
                    }
                    // Modifiers that grant skills are not affected by modifier magnitude.
                    let mut grants_skill = line.mod_list.iter().any(|m| m.name == "ExtraSkill");
                    if line.extra.is_some() && !grants_skill {
                        grants_skill = match1(&lower(&line.line), "^grants skill:").is_some();
                    }
                    let has_tag = |tag: &str| {
                        line.mod_tags.iter().any(|t| t == tag)
                            || (tag == "desecrated" && line.desecrated)
                            || (tag == "prefix" && line.prefix)
                            || (tag == "suffix" && line.suffix)
                    };
                    let mut matched = magnitude.tags.iter().all(|t| has_tag(t));
                    if let Some([a, b]) = &magnitude.any_tags {
                        matched &= has_tag(a) || has_tag(b);
                    }
                    let line = &mut self.section_mut(section)[index];
                    if matched && !grants_skill {
                        let scalar = line.value_scalar.unwrap_or(1.0);
                        line.value_scalar = Some(match magnitude.multiplier {
                            Some(m) => scalar * m,
                            None => scalar + magnitude.quality / 100.0,
                        });
                    }
                    let Some(scalar) = line.value_scalar.filter(|s| *s != 1.0) else {
                        continue;
                    };
                    let ranged = apply_range(
                        ctx,
                        &line.line,
                        line.range.unwrap_or(1.0),
                        Some(scalar),
                        Some(1.0),
                    );
                    if let (Some(mods), extra) = ctx.parse_mod(&ranged) {
                        line.display_value_scalar = Some(1.0);
                        line.mod_list = mods;
                        line.extra = extra;
                    }
                }
            }
        }
        self.mod_magnitude_mods = magnitudes;
    }

    fn apply_requirements(&mut self, ctx: &ItemContext, st: &ParseState) {
        let runes = pob_data::global().item_mods.get("Runes");
        for name in &self.runes {
            let Some(slots) = runes.map(|r| r.get(name)).and_then(Value::as_table) else {
                continue;
            };
            for slot in slots.map.values() {
                if let Some(level) = slot.get("levelReq").as_num() {
                    self.requirements.rune_level = self.requirements.rune_level.max(level);
                }
            }
        }
        let Some(base) = self.base else { return };
        let db_level = self.get_unique_db_item(ctx).map(|db_item| {
            db_item
                .requirements
                .natural_level
                .or(db_item.requirements.level)
                .unwrap_or(0.0)
        });
        let req = &mut self.requirements;
        match db_level {
            Some(db_level) => {
                req.natural_level = Some(db_level.max(base.req.level.unwrap_or(0.0)));
            }
            None => {
                if req.level.is_none() {
                    // Requirements on imported items can only be trusted without sockets.
                    req.level = match st.imported_level_req {
                        Some(level) if self.sockets.is_empty() => Some(level),
                        _ => base.req.level,
                    };
                }
                req.natural_level = req.level;
            }
        }
        let natural = *req.natural_level.get_or_insert(0.0);
        let level = req.level.unwrap_or(natural);
        req.level = Some(level.max(natural).max(req.rune_level));
    }

    /// Clamps the prefix and suffix limits of a crafted item and fits its affix lists to them.
    fn apply_affix_limits(&mut self) -> AffixTrim {
        let mut trim = AffixTrim::default();
        self.affix_limit = 0.0;
        if !self.crafted {
            return trim;
        }
        let Some(affixes) = self.affixes else {
            self.crafted = false;
            return trim;
        };
        match self.rarity.as_str() {
            "MAGIC" => {
                if self.prefixes.limit.is_some() || self.suffixes.limit.is_some() {
                    for list in [&mut self.prefixes, &mut self.suffixes] {
                        list.limit = Some((list.limit.unwrap_or(0.0) + 1.0).clamp(0.0, 2.0));
                    }
                    self.affix_limit =
                        self.prefixes.limit.unwrap_or(0.0) + self.suffixes.limit.unwrap_or(0.0);
                } else {
                    self.affix_limit = 2.0;
                }
            }
            "RARE" => {
                let abyss_corrupted = self
                    .base
                    .is_some_and(|b| b.sub_type.as_deref() == Some("Abyss"))
                    && self.corrupted;
                let limit = if self.item_type.as_deref() == Some("Jewel") && !abyss_corrupted {
                    4.0
                } else {
                    6.0
                };
                self.affix_limit = limit;
                if self.prefixes.limit.is_some() || self.suffixes.limit.is_some() {
                    for list in [&mut self.prefixes, &mut self.suffixes] {
                        list.limit =
                            Some((list.limit.unwrap_or(0.0) + limit / 2.0).clamp(0.0, limit));
                    }
                    self.affix_limit =
                        self.prefixes.limit.unwrap_or(0.0) + self.suffixes.limit.unwrap_or(0.0);
                }
            }
            _ => {
                self.crafted = false;
                return trim;
            }
        }
        let half = self.affix_limit / 2.0;
        for list in [&mut self.prefixes, &mut self.suffixes] {
            let limit = list.limit.unwrap_or(half);
            while list.list.len() as f64 >= limit + 1.0 {
                let removed = list.list.pop().expect("non-empty affix list");
                trim.needs_recraft |= removed.mod_id != "None";
                trim.trimmed_affixes = true;
            }
            let mut i = 0;
            while ((i + 1) as f64) <= limit {
                match list.list.get_mut(i) {
                    None => list.list.push(Affix::none()),
                    Some(affix)
                        if affix.mod_id != "None" && affixes.get(&affix.mod_id).is_none() =>
                    {
                        // An affix saved by name rather than id.
                        let by_name = affixes
                            .map
                            .iter()
                            .find(|(_, m)| m.get("affix").as_str() == Some(affix.mod_id.as_str()));
                        affix.mod_id =
                            by_name.map_or_else(|| "None".to_string(), |(id, _)| id.clone());
                    }
                    Some(_) => {}
                }
                i += 1;
            }
        }
        trim
    }
}

/// What fitting the affix lists to their limits removed.
#[derive(Default)]
struct AffixTrim {
    trimmed_affixes: bool,
    /// A removed affix was selected, so the explicit lines need rebuilding.
    needs_recraft: bool,
}
