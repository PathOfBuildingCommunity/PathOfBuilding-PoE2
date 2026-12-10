//! `Item:ParseRaw`: reads item text (game copy, advanced copy or PoB's own format).

mod advanced;
mod base_line;
pub(crate) mod finish;
mod mod_line;
pub(crate) mod spec;

use std::collections::{BTreeMap, BTreeSet};

use pob_lua_pattern as lp;

use super::{AffixList, IdSet, Item, ItemRequirements};
use crate::color::color_code;
use crate::context::ItemContext;
use crate::lua::{gsub, match_all, match1, tonumber};

/// Spec names that select variants; they are read before the item lines so tagged
/// base lines and modifiers see the final selection.
const VARIANT_SELECTION_SPECS: &[&str] = &[
    "Version",
    "Variant",
    "Base Variant",
    "Selected Version",
    "Selected Variant Group",
    "Selected Variant",
    "Selected Base Variant",
];

/// Where the game-mode parser is: searching for implicits, reading them, searching for
/// explicits, reading them, or finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    FindImplicit,
    Implicit,
    FindExplicit,
    Explicit,
    Done,
}

/// Selection tags of one raw line, parsed up front.
#[derive(Clone, Debug, Default)]
struct SelectionTags {
    variant_list: Option<IdSet>,
    version_list: Option<IdSet>,
    variant_group_list: Option<IdSet>,
    base_list: Option<IdSet>,
}

/// The locals of `ParseRaw`'s main loop.
struct ParseState {
    game_mode: bool,
    /// Index into `raw_lines` (0-based).
    l: usize,
    item_class: Option<String>,
    implicit_lines: f64,
    skipped_rune_lines: usize,
    selection_tags: BTreeMap<usize, SelectionTags>,
    imported_level_req: Option<f64>,
    saved_base_id: Option<String>,
    reported_attribute_req: BTreeMap<String, f64>,
    reported_weapon_stats: BTreeMap<&'static str, f64>,
    flask_buff_lines: Option<BTreeSet<String>>,
    charm_buff_lines: Option<BTreeSet<String>>,
    defer_jewel_radius_index: bool,
    stage: Stage,
    found_explicit: bool,
    found_implicit: bool,
    line_prefix: String,
    line_postfix: String,
    /// Saved "Prefix:" / "Suffix:" spec lines were read.
    has_serialized_crafted_affixes: bool,
}

/// `getAffixLimitChange(line)`: whether a "+N prefix/suffix modifiers allowed" line changes
/// the prefix (`true`) or suffix limit, and by how much.
pub(crate) fn affix_limit_change(line: &str) -> Option<(bool, f64)> {
    let caps = match_all(line, "([+-]%d+) (%a+) modifiers? allowed")?;
    let is_prefix = match caps[1].as_str() {
        "prefix" => true,
        "suffix" => false,
        _ => return None,
    };
    Some((is_prefix, tonumber(&caps[0])?))
}

/// `specToNumber`: the leading number of a spec value.
pub(crate) fn spec_to_number(s: &str) -> Option<f64> {
    match1(s, "^([%+%-]?[%d%.]+)").and_then(|n| tonumber(&n))
}

/// `parseItemSpec`: "Name: value" (or "Requires X value") lines.
fn parse_item_spec(line: &str) -> Option<(String, String)> {
    if let Some(c) = match_all(line, "^([%a %(%)]+:?): (.+)$") {
        let name = if c[0] == "Class:" {
            "Requires Class".to_string()
        } else {
            c[0].clone()
        };
        return Some((name, c[1].clone()));
    }
    match_all(line, "^(Requires %a+) (.+)$").map(|c| (c[0].clone(), c[1].clone()))
}

/// `parseIdSpec`: the set of numbers in a selection tag value.
pub(crate) fn parse_id_spec(spec: &str, positive_only: bool) -> IdSet {
    lp::gmatch(spec, "%d+")
        .filter_map(|c| tonumber(&c.str(0)))
        .filter(|id| !positive_only || *id > 0.0)
        .map(|id| id as i64)
        .collect()
}

/// `escapeGGGString`: strips the game's markup from a line.
fn escape_ggg_string(text: &str) -> String {
    let s = gsub(text, "<[^>]+>{([^}]+)}", "%1");
    let s = gsub(&s, "%[([^|%]]+)%]", "%1");
    gsub(&s, "%[[^|]+|([^|]+)%]", "%1")
}

/// `s:match(pat)` for patterns built from item text, which may be malformed; Lua
/// would raise an error there, which is treated as no match.
pub(crate) fn try_matches(s: &str, pat: &str) -> bool {
    lp::try_match(s.as_bytes(), pat.as_bytes(), 1)
        .ok()
        .flatten()
        .is_some()
}

impl Item {
    /// Parses raw item data: name, base type, quality, modifiers. `rarity` (as passed
    /// by importers) also selects the game text format.
    pub fn parse_raw(
        &mut self,
        ctx: &ItemContext,
        raw: &str,
        rarity: Option<&str>,
        high_quality: bool,
        forced_base_id: Option<&str>,
    ) {
        self.raw = raw.to_string();
        self.name = "?".into();
        self.name_prefix.clear();
        self.name_suffix.clear();
        self.base = None;
        self.rarity = rarity.unwrap_or("UNIQUE").to_string();
        self.charm_limit = None;
        self.spirit_value = None;
        self.runic_item = false;
        self.quality = None;
        self.can_be_anointed = false;
        self.fractured = false;
        self.can_have_catalyst = false;
        self.raw_lines = lp::gmatch(raw, "%s*([^\n]*%S)")
            .map(|c| escape_ggg_string(&c.str(0)))
            .collect();

        let mut st = ParseState {
            game_mode: rarity.is_some(),
            l: 0,
            item_class: None,
            implicit_lines: 0.0,
            skipped_rune_lines: 0,
            selection_tags: BTreeMap::new(),
            imported_level_req: None,
            saved_base_id: forced_base_id.map(str::to_string),
            reported_attribute_req: BTreeMap::new(),
            reported_weapon_stats: BTreeMap::new(),
            flask_buff_lines: None,
            charm_buff_lines: None,
            defer_jewel_radius_index: false,
            stage: Stage::FindImplicit,
            found_explicit: false,
            found_implicit: false,
            line_prefix: String::new(),
            line_postfix: String::new(),
            has_serialized_crafted_affixes: false,
        };
        self.parse_header(&mut st);
        self.reset_parsed_lines();
        self.read_selection_specs(&mut st);
        if self.uses_versioned_or_grouped_variants() {
            self.normalise_variant_selections();
        }
        self.prefixes = AffixList::default();
        self.suffixes = AffixList::default();
        self.requirements = ItemRequirements::default();
        self.base_lines.clear();
        self.base_candidates = None;

        while st.l < self.raw_lines.len() {
            self.parse_line(ctx, &mut st);
            st.l += 1;
        }
        self.finish_parse(ctx, st, high_quality);
    }

    /// Rarity, name and (for rare/unique items) the line after the name.
    fn parse_header(&mut self, st: &mut ParseState) {
        let data = pob_data::global();
        if let Some(first) = self.raw_lines.first().cloned() {
            if match1(&first, "^Item Class:").is_some() {
                st.item_class = Some(gsub(&first, "^Item Class: %s+", "%1"));
                st.l += 1;
            }
            let rarity = self
                .raw_lines
                .get(st.l)
                .and_then(|l| match1(l, "^Rarity: (%a+)"));
            if let Some(rarity) = rarity {
                st.game_mode = true;
                let upper = rarity.to_ascii_uppercase();
                if color_code(&upper).is_some() {
                    self.rarity = upper;
                }
                // Relics are uniques with a foil.
                if self.rarity == "UNIQUE"
                    && self.raw_lines.iter().any(|l| l.contains("Foil Unique"))
                {
                    self.rarity = "RELIC".into();
                }
                st.l += 1;
            }
        }
        if st.l >= self.raw_lines.len() {
            return;
        }
        if self.raw_lines[st.l] == "--------" {
            st.l += 1;
        }
        let mut unidentified = false;
        let current = self.raw_lines.get(st.l).cloned();
        if self.rarity == "UNIQUE" {
            let unidentified_base = current.as_deref().and_then(|n| data.get_item_base(n));
            let identified_base = self
                .raw_lines
                .get(st.l + 1)
                .and_then(|n| data.get_item_base(n));
            if let (Some(base), None) = (unidentified_base, identified_base) {
                unidentified = true;
                self.name = "Unidentified item".into();
                self.base_name = current;
                self.base = Some(base);
            } else if let Some(name) = current {
                self.name = name;
            }
        } else if let Some(name) = current {
            self.name = name;
        }
        if self.raw_lines.iter().any(|l| l == "Unidentified") {
            unidentified = true;
        }
        // Rare and unique names are followed by the base; normal and magic names contain it.
        if !(self.is_normal_or_magic() || unidentified) {
            st.l += 1;
        }
    }

    fn reset_parsed_lines(&mut self) {
        self.check_section = false;
        self.sockets.clear();
        self.runes.clear();
        self.item_socket_count = 0;
        self.jewel_socket_count = 0;
        self.class_requirement_mod_lines.clear();
        self.buff_mod_lines.clear();
        self.enchant_mod_lines.clear();
        self.rune_mod_lines.clear();
        self.socketed_augment_type_override = None;
        self.socketed_soul_core_types.clear();
        self.implicit_mod_lines.clear();
        self.explicit_mod_lines.clear();
        // Old or trade-sourced items have mod magnitude effects baked into their text, so
        // those effects are only applied to text with roll information.
        self.advanced_copy = false;
        self.mod_magnitude_mods.clear();
        self.variant_list = None;
        self.base_list = None;
        self.base_type_ids = None;
        self.version_list = None;
        self.variant_groups.clear();
    }

    /// Reads variant/version/base selection specs and every line's selection tags.
    fn read_selection_specs(&mut self, st: &mut ParseState) {
        for (index, raw_line) in self.raw_lines.clone().iter().enumerate() {
            if let Some((name, val)) = parse_item_spec(raw_line) {
                match name.as_str() {
                    "Version" => self.version_list.get_or_insert_with(Vec::new).push(val),
                    "Base Variant" => {
                        self.selected_base.get_or_insert(1);
                        self.base_list.get_or_insert_with(Vec::new).push(val);
                    }
                    "Variant" => {
                        // "{id}Name" is kept for backwards compatibility.
                        let name = match_all(&val, "{([%w_]+)}(.+)").map(|c| c[1].clone());
                        self.variant_list
                            .get_or_insert_with(Vec::new)
                            .push(name.unwrap_or(val));
                    }
                    "Selected Version" => {
                        self.selected_version = spec_to_number(&val).map(|n| n as i64)
                    }
                    "Selected Variant Group" => {
                        if let Some(c) = match_all(&val, "^(%d+)%s*=%s*(%d+)$")
                            && let (Some(g), Some(v)) = (tonumber(&c[0]), tonumber(&c[1]))
                        {
                            self.variant_group_selections.insert(g as i64, v as i64);
                        }
                    }
                    "Selected Variant" => self.variant = spec_to_number(&val).map(|n| n as i64),
                    "Selected Base Variant" => {
                        self.selected_base = spec_to_number(&val).map(|n| n as i64)
                    }
                    _ => {}
                }
            }
            let tag = |key: &str| match1(raw_line, &format!("{{{key}:([^}}]*)}}"));
            let (variant, version, group, base) =
                (tag("variant"), tag("version"), tag("group"), tag("base"));
            if variant.is_some() || version.is_some() || group.is_some() || base.is_some() {
                st.selection_tags.insert(
                    index,
                    SelectionTags {
                        variant_list: variant.map(|s| parse_id_spec(&s, false)),
                        version_list: version.map(|s| parse_id_spec(&s, false)),
                        variant_group_list: group.map(|s| parse_id_spec(&s, true)),
                        base_list: base.map(|s| parse_id_spec(&s, false)),
                    },
                );
            }
        }
        let variant_count = self.variant_list.as_ref().map_or(0, Vec::len) as i64;
        let version_count = self.version_list.as_ref().map_or(0, Vec::len) as i64;
        for tags in st.selection_tags.values() {
            let Some(groups) = &tags.variant_group_list else {
                continue;
            };
            // A grouped line without a variant is malformed and ignored.
            let Some(variants) = tags.variant_list.as_ref().filter(|v| !v.is_empty()) else {
                continue;
            };
            for &group_id in groups {
                let group = self.variant_groups.entry(group_id).or_default();
                for &variant_id in variants.iter().filter(|v| (1..=variant_count).contains(*v)) {
                    let versions = group.entry(variant_id).or_default();
                    match &tags.version_list {
                        Some(list) => versions
                            .extend(list.iter().filter(|v| (1..=version_count).contains(*v))),
                        None => {
                            versions.insert(0);
                        }
                    }
                }
            }
        }
    }

    fn parse_line(&mut self, ctx: &ItemContext, st: &mut ParseState) {
        let line = self.raw_lines[st.l].clone();
        if st
            .flask_buff_lines
            .as_mut()
            .is_some_and(|s| s.remove(&line))
        {
            return;
        }
        if st
            .charm_buff_lines
            .as_mut()
            .is_some_and(|s| s.remove(&line))
        {
            return;
        }
        match line.as_str() {
            "--------" => {
                st.line_prefix.clear();
                st.line_postfix.clear();
                self.check_section = true;
            }
            "Sanctified" => {
                self.sanctified = true;
                self.corruptible = false;
            }
            "Mirrored" => self.mirrored = true,
            "Corrupted" => self.corrupted = true,
            "Twice Corrupted" => {
                self.corrupted = true;
                self.double_corrupted = true;
            }
            "Desecrated Prefix" | "Desecrated Suffix" => self.desecrated = true,
            "Requirements:" => {}
            _ if match1(&line, "^%(%a+").is_some() => {
                // Reminder text, possibly over several lines.
                while st.l < self.raw_lines.len() && match1(&self.raw_lines[st.l], "%)$").is_none()
                {
                    st.l += 1;
                }
            }
            // In-game flask state and base properties aren't modifier lines.
            _ if self.base.is_some_and(|b| b.flask.is_some()) && is_flask_property(&line) => {}
            _ if match1(&line, "^{ ").is_some() => self.parse_advanced_header(&line, st),
            _ => self.parse_item_line(ctx, st, line),
        }
    }
}

impl Item {
    /// `addAffixLimitChange(self, line)`.
    pub(crate) fn add_affix_limit_change(&mut self, line: &str) {
        let Some((is_prefix, change)) = affix_limit_change(line) else { return };
        let list = if is_prefix { &mut self.prefixes } else { &mut self.suffixes };
        list.limit = Some(list.limit.unwrap_or(0.0) + change);
    }
}

fn is_flask_property(line: &str) -> bool {
    match1(line, "^Recovers .+ over .+ Seconds?$").is_some()
        || match1(line, "^Consumes %d+.- of %d+.- Charges on use$").is_some()
        || match1(line, "^Currently has %d+ Charges$").is_some()
}
