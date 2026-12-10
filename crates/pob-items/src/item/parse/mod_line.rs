//! Item lines that are not specs or base type lines: modifier lines.

use pob_core::common::round_to;
use pob_lua_pattern as lp;

use super::advanced::affix_lines;
use super::spec::SpecOutcome;
use super::{ParseState, Stage, parse_id_spec, parse_item_spec, try_matches};
use crate::context::ItemContext;
use crate::item::{Affix, Item, ModLine, ModMagnitudeMod, Section};
use crate::lua::{coerce, gsub, gsub_fn, has, lower, match_all, match1, tonumber};
use crate::tools::{Range, apply_range};

/// Tags each catalyst (by `catalyst` index) improves; "prefix"/"suffix" stand for the
/// line flags of the same name.
const CATALYST_TAGS: &[&[&str]] = &[
    &["life"],
    &["mana"],
    &["defences", "armour", "evasion", "energyshield"],
    &["physical"],
    &["fire"],
    &["cold"],
    &["lightning"],
    &["chaos"],
    &["attack"],
    &["caster"],
    &["speed"],
    &["attribute"],
    &["minion"],
];

const MOD_MAGNITUDE_PATTERNS: &[&str] = &[
    // N% increased/reduced explicit/implicit/<tags> modifier magnitudes
    "(%d+)%% ([ir][ne][cd][ru][ec][ae][sd]e?d?) ?([%a%s]*) modifier magnitudes",
    // N% increased/reduced effect of suffixes/prefixes
    "(%d+)%% ([ir][ne][cd][ru][ec][ae][sd]e?d?) effect of ([sp][ur][fe]fix)es",
    "([%a%s]*) modifier magnitudes are doubled",
];

const VALUE_RANGE_PATTERN: &str = "(%-?%d+%.?%d*)%((%-?%d+%.?%d*%-%-?%d+%.?%d*)%)";

fn get_catalyst_scalar(catalyst: Option<usize>, mod_line: &ModLine, quality: Option<f64>) -> f64 {
    if mod_line.unscalable {
        return 1.0;
    }
    let Some(tags) = catalyst
        .and_then(|c| c.checked_sub(1))
        .and_then(|i| CATALYST_TAGS.get(i))
    else {
        return 1.0;
    };
    if mod_line.mod_tags.is_empty() {
        return 1.0;
    }
    let quality = quality.unwrap_or(20.0);
    let has_tag = |tag: &str| {
        mod_line.mod_tags.iter().any(|t| t == tag)
            || (tag == "prefix" && mod_line.prefix)
            || (tag == "suffix" && mod_line.suffix)
    };
    if tags.iter().any(|t| has_tag(t)) {
        (100.0 + quality) / 100.0
    } else {
        1.0
    }
}

/// The pattern `value .. "%(" .. range:gsub("%-", "%%-") .. "%)"` that matches one
/// "value(min-max)" pair. The value is used unescaped, as in Lua.
fn value_range_pattern(value: &str, range: &str) -> String {
    format!("{value}%({}%)", gsub(range, "%-", "%%-"))
}

impl Item {
    pub(super) fn parse_item_line(
        &mut self,
        ctx: &ItemContext,
        st: &mut ParseState,
        raw_line: String,
    ) {
        let line = format!("{}{raw_line}{}", st.line_prefix, st.line_postfix);
        let line_is_base_implicit =
            st.game_mode && !self.crafted && self.base_has_implicit_line(&line);
        if self.check_section {
            match st.stage {
                Stage::Implicit => {
                    if st.found_implicit && !line_is_base_implicit {
                        // There were implicits, so following non-base-implicit modifiers are explicits.
                        st.stage = Stage::Explicit;
                        st.found_explicit = true;
                    } else {
                        st.stage = Stage::FindExplicit;
                    }
                }
                Stage::Explicit => st.stage = Stage::Done,
                Stage::FindImplicit
                    if self.item_level.is_some()
                        && match1(&line, " %(implicit%)").is_none()
                        && match1(&line, " %(enchant%)").is_none()
                        && !line.contains("Talisman Tier") =>
                {
                    st.stage = Stage::Explicit;
                    st.found_explicit = true;
                }
                _ => {}
            }
            self.check_section = false;
        }
        if let Some(level) = match1(&line, "^Requires:? Level (%d+)") {
            self.requirements.level = tonumber(&level);
            // e.g. "115 (unmet) Dex"
            for c in lp::gmatch(&line, "(%d+) ?%(?%a*%)? (%a%a%a)") {
                st.reported_attribute_req
                    .insert(lower(&c.str(1)), coerce(&c.str(0)));
            }
            return;
        }
        let spec = parse_item_spec(&line);
        if let Some((name, val)) = &spec {
            let default_quality = ctx.settings.default_item_affix_quality;
            if let SpecOutcome::Done =
                self.parse_spec(st, name, val, line_is_base_implicit, default_quality)
            {
                return;
            }
        }
        if line == "Prefixes:" {
            st.found_explicit = true;
            st.stage = Stage::Explicit;
        }
        if spec.is_none() || st.found_explicit || st.found_implicit || line_is_base_implicit {
            self.parse_mod_line(ctx, st, line, line_is_base_implicit);
        }
    }

    /// `baseHasImplicitLine`: whether `line` is a "Grants Skill" implicit of the base
    /// (or of any same-named candidate base), with any level.
    fn base_has_implicit_line(&self, line: &str) -> bool {
        let bases: Vec<_> = match &self.base_candidates {
            Some(c) => c.clone(),
            None => self.base.into_iter().collect(),
        };
        bases
            .iter()
            .flat_map(|b| b.implicit.as_deref().unwrap_or("").split('\n'))
            .filter(|l| !l.is_empty())
            .any(|implicit| {
                match1(implicit, "^Grants Skill:").is_some()
                    && (implicit == line
                        || try_matches(
                            line,
                            &format!("^{}$", gsub(implicit, "%(%d+%-%d+%)", "%%d+")),
                        ))
            })
    }

    fn parse_mod_line(
        &mut self,
        ctx: &ItemContext,
        st: &mut ParseState,
        line: String,
        line_is_base_implicit: bool,
    ) {
        let mut mod_line = ModLine::default();
        let selection = st.selection_tags.get(&st.l).cloned();
        let mut advanced = false;
        let line = gsub_fn(&line, "{(%a*):?([^}]*)}", |c| {
            let (key, val) = (c.str(0), c.str(1));
            let pick = |f: fn(&super::SelectionTags) -> Option<crate::item::IdSet>,
                        positive: bool| {
                selection
                    .as_ref()
                    .and_then(f)
                    .unwrap_or_else(|| parse_id_spec(&val, positive))
            };
            match key.as_ref() {
                "variant" => mod_line.variant_list = Some(pick(|s| s.variant_list.clone(), false)),
                "version" => mod_line.version_list = Some(pick(|s| s.version_list.clone(), false)),
                "base" => mod_line.base_variant_list = Some(pick(|s| s.base_list.clone(), false)),
                "group" => {
                    mod_line.variant_group_list = Some(pick(|s| s.variant_group_list.clone(), true))
                }
                "tags" => mod_line
                    .mod_tags
                    .extend(lp::gmatch(&val, "[%a_]+").map(|t| t.str(0).into_owned())),
                "range" => {
                    advanced = true;
                    mod_line.range = tonumber(&val);
                }
                "corruptedRange" => mod_line.corrupted_range = tonumber(&val),
                other => {
                    mod_line.set_flag(other);
                }
            }
            Some(String::new())
        });
        if advanced {
            self.advanced_copy = true;
        }
        let mut line = gsub_fn(&line, " %((%l+)%)", |c| {
            mod_line.set_flag(&c.str(0));
            Some(String::new())
        });

        if mod_line.rune {
            mod_line.enchant = true;
        }
        if mod_line.enchant || line_is_base_implicit {
            mod_line.implicit = true;
        }
        self.desecrated |= mod_line.desecrated;
        self.mutated |= mod_line.mutated;
        self.fractured |= mod_line.fractured;

        if self.try_parse_base_line(ctx, st, &line, &mod_line) {
            return;
        }
        if mod_line.implicit {
            st.found_implicit = true;
            st.stage = Stage::Implicit;
        }
        // Bonded is display text, not modifier syntax; known rune lines are rebuilt later.
        if mod_line.rune && !mod_line.disabled && match1(&line, "^Bonded:%s+").is_some() {
            st.skipped_rune_lines += 1;
            return;
        }
        let mut catalyst_scalar = 1.0;
        if match1(&line, " %- Unscalable Value$").is_some()
            || match1(&line, " \u{2014} Unscalable Value$").is_some()
        {
            line = gsub(
                &gsub(&line, " %- Unscalable Value$", ""),
                " \u{2014} Unscalable Value$",
                "",
            );
            mod_line.unscalable = true;
        } else {
            catalyst_scalar = get_catalyst_scalar(self.catalyst, &mod_line, self.catalyst_quality);
        }
        // Advanced copy writes fixed values as current(base), besides current(min-max).
        line = gsub(&line, "(%-?%d+%.?%d*)%((%-?%d+%.?%d*)%)", "%1");
        if self.pending_affix_list.is_empty() {
            line = self.read_line_rolls(line, &mut mod_line);
        } else {
            line = self.read_pending_affix(line, &mut mod_line);
        }

        let mut ranged_line = apply_range(
            ctx,
            &line,
            1.0,
            Some(catalyst_scalar),
            mod_line.corrupted_range,
        );
        let (mut mod_list, mut extra) = ctx.parse_mod(&ranged_line);
        if (mod_list.is_none() || extra.is_some()) && st.l + 1 < self.raw_lines.len() {
            let next_line = gsub(
                &gsub(&self.raw_lines[st.l + 1], "%b{}", ""),
                " ?%(%l+%)",
                "",
            );
            let combined = format!("{line} {next_line}");
            ranged_line = apply_range(
                ctx,
                &combined,
                1.0,
                Some(catalyst_scalar),
                mod_line.corrupted_range,
            );
            (mod_list, extra) = ctx.parse_mod(&ranged_line);
            if mod_list.is_some() && extra.is_none() {
                line = format!("{line}\n{next_line}");
                st.l += 1;
            } else {
                // Lua re-parses the combined line here, not the original one.
                (mod_list, extra) = ctx.parse_mod(&ranged_line);
            }
        }

        self.read_line_effects(&line, &mut mod_line);
        self.read_mod_magnitude(ctx, &line, &ranged_line, &mod_line, catalyst_scalar);

        let section = if mod_line.rune {
            Section::Rune
        } else if mod_line.enchant {
            Section::Enchant
        } else if line.contains("Requires Class") {
            Section::ClassRequirement
        } else if mod_line.implicit
            || ((self.rune_mod_lines.len()
                + st.skipped_rune_lines
                + self.enchant_mod_lines.len()
                + self.implicit_mod_lines.len()) as f64)
                < st.implicit_lines
        {
            Section::Implicit
        } else {
            Section::Explicit
        };
        mod_line.line = line.clone();
        if self.check_mod_line_variant(&mod_line) {
            if let Some(over) = &mod_line.socketed_augment_type_override {
                self.socketed_augment_type_override = Some(over.clone());
            } else if let Some(soul_core) = &mod_line.socketed_soul_core_type {
                self.socketed_soul_core_types.insert(soul_core.clone());
            }
        }
        if let Some(mods) = mod_list {
            mod_line.mod_list = mods;
            mod_line.extra = extra;
            mod_line.value_scalar = Some(catalyst_scalar);
            mod_line.range = mod_line
                .range
                .or(Some(ctx.settings.default_item_affix_quality));
            self.section_mut(section).push(mod_line);
            if !st.game_mode {
                st.found_explicit = true;
                return;
            }
            match st.stage {
                Stage::FindImplicit => st.stage = Stage::Implicit,
                Stage::FindExplicit => {
                    st.found_explicit = true;
                    st.stage = Stage::Explicit;
                }
                Stage::Explicit => st.found_explicit = true,
                _ => {}
            }
            return;
        }
        let unsupported = if st.game_mode {
            match st.stage {
                Stage::Implicit | Stage::Explicit => true,
                Stage::FindImplicit => !self.is_base_or_name_line(&line),
                Stage::FindExplicit => {
                    st.stage = Stage::Done;
                    false
                }
                Stage::Done => false,
            }
        } else {
            // Outside of game mode every line after the base line is a modifier.
            st.found_explicit || st.stage == Stage::Explicit || self.base.is_some()
        };
        if unsupported {
            mod_line.mod_list = Vec::new();
            mod_line.extra = Some(line);
            self.section_mut(section).push(mod_line);
        }
    }

    /// Advanced copy "value(min-max)" rolls of a line that belongs to a pending affix:
    /// the roll is stored on the affix and the line keeps the plain value.
    fn read_pending_affix(&mut self, mut line: String, mod_line: &mut ModLine) -> String {
        if self.pending_affix_list.len() > 1 {
            // Probably an essence mod, where several mods share a name: match the line.
            let range_line = gsub(&line, "%-?%d+%.?%d*%(", "(");
            let stripped = gsub(&range_line, "%-?%d+%.?%d*", "#");
            let mut exact = None;
            let mut fallback = None;
            for pending in &self.pending_affix_list {
                let lines = self.affix(&pending.0).map(affix_lines).unwrap_or_default();
                for mod_data_line in &lines {
                    if line == *mod_data_line || range_line == *mod_data_line {
                        exact = Some(pending.clone());
                        break;
                    }
                    if fallback.is_none() && stripped == gsub(mod_data_line, "%-?%d+%.?%d*", "#") {
                        fallback = Some(pending.clone());
                    }
                }
                if exact.is_some() {
                    break;
                }
            }
            let first = self.pending_affix_list[0].clone();
            self.pending_affix_list = vec![exact.or(fallback).unwrap_or(first)];
        }
        let (mod_id, is_prefix) = self.pending_affix_list[0].clone();
        let mut best_delta = -1.0;
        let mut best_range = -1.0;
        let mut roll_ranges = Vec::new();
        mod_line.order = self
            .affix(&mod_id)
            .and_then(|m| m.get("statOrder").idx(1).as_num());
        for c in lp::gmatch(&line.clone(), VALUE_RANGE_PATTERN) {
            let (value, range) = (c.str(0).into_owned(), c.str(1).into_owned());
            let bounds = match_all(&range, "(%-?%d+%.?%d*)%-(%-?%d+%.?%d*)").expect("range bounds");
            let (v, min, max) = (coerce(&value), coerce(&bounds[0]), coerce(&bounds[1]));
            let delta = max - min;
            roll_ranges.push(if delta > 0.0 {
                round_to((v - min) / delta, 6)
            } else {
                0.5
            });
            line = gsub(&line, &value_range_pattern(&value, &range), &value);
            if delta > best_delta {
                best_range = round_to((v - min) / delta, 3);
                best_delta = delta;
            }
        }
        // Legacy modifiers can roll outside the current data range. Keep the
        // extrapolated range so crafting a different affix doesn't normalise it.
        let range = if roll_ranges.len() > 1 {
            Range::Multi(roll_ranges)
        } else if best_delta > 0.0 {
            Range::Single(best_range)
        } else {
            Range::Single(0.5)
        };
        let affix = Affix {
            mod_id,
            range: Some(range),
            fractured: mod_line.fractured,
        };
        if is_prefix {
            self.prefixes.list.push(affix)
        } else {
            self.suffixes.list.push(affix)
        }
        self.pending_affix_list.clear();
        line
    }

    /// Advanced copy "value(min-max)" rolls of a free-standing line: the line keeps the
    /// range and the roll becomes the line's range, unless the values rolled separately.
    fn read_line_rolls(&mut self, line: String, mod_line: &mut ModLine) -> String {
        // Advanced copy only provides the endpoints for enum ranges; keep the selected value.
        let mut line = gsub_fn(&line, "(%s*)(%b())", |c| {
            let range = c.str(1);
            if range.contains('-') && !has(&range, "%d") {
                return Some(String::new());
            }
            Some(format!("{}{range}", c.str(0)))
        });
        let advanced_copy_line = line.clone();
        let mut best_delta = -1.0;
        let mut best_range = -1.0;
        let mut first_roll = None;
        let mut independent = false;
        for c in lp::gmatch(&advanced_copy_line, VALUE_RANGE_PATTERN) {
            let (value, range) = (c.str(0).into_owned(), c.str(1).into_owned());
            let bounds = match_all(&range, "(%-?%d+%.?%d*)%-(%-?%d+%.?%d*)").expect("range bounds");
            let (v, min, max) = (coerce(&value), coerce(&bounds[0]), coerce(&bounds[1]));
            let delta = max - min;
            let roll = if delta > 0.0 {
                round_to((v - min) / delta, 6)
            } else {
                0.5
            };
            if first_roll.is_some_and(|f| f != roll) {
                independent = true;
            }
            first_roll.get_or_insert(roll);
            if delta > best_delta {
                best_range = roll;
                best_delta = delta;
            }
            let pattern = value_range_pattern(&value, &range);
            line = if !(0.0..=1.0).contains(&best_range) {
                gsub(&line, &pattern, &value)
            } else {
                let sign = if v < 0.0 { "+" } else { "" };
                gsub(
                    &line,
                    &pattern,
                    &format!("{sign}({}-{})", bounds[0], bounds[1]),
                )
            };
        }
        if independent {
            return gsub(
                &advanced_copy_line,
                "(%-?%d+%.?%d*)%(%-?%d+%.?%d*%-%-?%d+%.?%d*%)",
                "%1",
            );
        }
        if (0.0..=1.0).contains(&best_range) {
            mod_line.range = Some(best_range);
        }
        line
    }

    /// Item-wide effects some lines describe (affix limits, anointing, augment types).
    fn read_line_effects(&mut self, line: &str, mod_line: &mut ModLine) {
        let lower_line = if mod_line.disabled {
            String::new()
        } else {
            lower(line)
        };
        match lower_line.as_str() {
            "implicit modifiers cannot be changed" => self.implicits_cannot_be_changed = true,
            "this item can be anointed by cassia" | "raven-touched" => self.can_be_anointed = true,
            "catalysts can be applied to this item" => self.can_have_catalyst = true,
            "can have 1 additional instilled modifier"
            | "can have an additional instilled modifier" => {
                self.can_have_two_enchants = true;
            }
            "can have 2 additional instilled modifiers" => {
                self.can_have_two_enchants = true;
                self.can_have_three_enchants = true;
            }
            "can have 3 additional instilled modifiers" => {
                self.can_have_two_enchants = true;
                self.can_have_three_enchants = true;
                self.can_have_four_enchants = true;
            }
            _ => {}
        }
        if !mod_line.rune {
            self.add_affix_limit_change(&lower_line);
        }
        mod_line.socketed_augment_type_override = match1(
            &lower_line,
            "^this item gains bonuses from socketed items as though it was a? ?(.+)$",
        );
        mod_line.socketed_soul_core_type = match1(
            &lower_line,
            "^this item gains bonuses from socketed soul cores as though it was also a? ?(.+)$",
        );
    }

    /// Records "N% increased <tags> modifier magnitudes" effects.
    fn read_mod_magnitude(
        &mut self,
        ctx: &ItemContext,
        line: &str,
        ranged_line: &str,
        mod_line: &ModLine,
        catalyst_scalar: f64,
    ) {
        if mod_line.disabled {
            return;
        }
        let ranged_lower = lower(ranged_line);
        for pattern in MOD_MAGNITUDE_PATTERNS {
            if !has(&ranged_lower, pattern) {
                continue;
            }
            let range = mod_line
                .range
                .unwrap_or(ctx.settings.default_item_affix_quality);
            let rolled = lower(&apply_range(
                ctx,
                line,
                range,
                Some(catalyst_scalar),
                mod_line.corrupted_range,
            ));
            let Some(c) = match_all(&rolled, pattern) else {
                continue;
            };
            let (amount, direction, tags, multiplier) = match c.as_slice() {
                // "are doubled"
                [tags] => (
                    "100".to_string(),
                    "increased".to_string(),
                    tags.clone(),
                    Some(2.0),
                ),
                [amount, direction, tags] => {
                    (amount.clone(), direction.clone(), tags.clone(), None)
                }
                _ => continue,
            };
            if direction != "increased" && direction != "reduced" {
                continue;
            }
            let amount = coerce(&amount);
            let quality = if direction == "increased" {
                amount
            } else {
                -amount
            };
            let source_line = mod_line.clone();
            if tags == "explicit physical and chaos damage" {
                self.mod_magnitude_mods.push(ModMagnitudeMod {
                    tags: vec!["damage".into()],
                    any_tags: Some(["physical".into(), "chaos".into()]),
                    quality,
                    multiplier: None,
                    mod_type: Some("explicit".into()),
                    source_line,
                });
            } else {
                let mut mod_tags = Vec::new();
                let mut mod_type = None;
                for word in lp::gmatch(&format!("{tags} "), "%S+") {
                    // Some words don't match their tag names exactly.
                    let word = match lower(&word.str(0)).as_str() {
                        "defence" => "defences".to_string(),
                        "enchantment" => "enchant".to_string(),
                        other => other.to_string(),
                    };
                    if matches!(word.as_str(), "implicit" | "explicit" | "enchant") {
                        mod_type = Some(word);
                    } else {
                        mod_tags.push(word);
                    }
                }
                self.mod_magnitude_mods.push(ModMagnitudeMod {
                    tags: mod_tags,
                    any_tags: None,
                    quality,
                    multiplier,
                    mod_type,
                    source_line,
                });
            }
            break;
        }
    }
}
