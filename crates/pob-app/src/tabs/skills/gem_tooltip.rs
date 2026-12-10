//! `GemTooltip.AddGemTooltip`, the quality tooltip of the gem slots and
//! `buildMode:AddRequirementsToTooltip` for gems.

use std::collections::BTreeMap;

use pob_build::skills::gem_name;
use pob_calc::calc_tools::{SkillInstance, build_skill_instance_stats, gem_stat_requirement};
use pob_core::Value;
use pob_core::common::round_to;
use pob_core::lua_fmt::num_to_string;
use pob_core::lua_format::lua_format;
use pob_data::stat_describer::{StatRange, describe_stats};
use pob_data::{Gem, GrantedEffect, SkillLevel, StatSet};

use super::tooltip::Tip;
use crate::format::{ColorCode, planner_note_lines};
use crate::widgets::tooltip::{Font, GemArt, LineBackground};

const GEM_INFO: &str = "^x6F9A98";
const GEM_DESCRIPTION: &str = "^xBAAD85";
const ENCHANTED: &str = "^xB8DAF1";
const GREY: &str = "^x7F7F7F";
const NOT_SUPPORTED: &str = " ^8(Not supported in PoB yet)";

/// The gem a tooltip describes (`gemInstance`).
#[derive(Clone, Debug)]
pub struct TooltipGem {
    pub gem: &'static Gem,
    pub level: f64,
    pub quality: f64,
    pub corrupted: bool,
    pub corrupt_level: f64,
    pub note: Option<String>,
    /// `gemInstance.displayEffect`: the gem as the calculation applied it.
    pub display: Option<DisplayEffect>,
    /// `gemInstance.skillMinion` with the `nameSpec` it was picked under.
    pub minion: Option<GemMinion>,
}

#[derive(Clone, Debug, Default)]
pub struct GemMinion {
    pub id: String,
    pub name_spec: String,
}

/// The fields of `displayEffect` the tooltip reads.
#[derive(Clone, Debug, Default)]
pub struct DisplayEffect {
    pub level: f64,
    pub quality: f64,
    pub corrupted: bool,
    pub corrupt_level: Option<f64>,
    pub actor_level: Option<f64>,
    /// Sums of the `gemPropertyInfo` level and quality entries.
    pub global_levels: f64,
    pub global_quality: f64,
    pub gem_type: Option<String>,
}

/// `AddGemTooltip`'s options.
#[derive(Clone, Copy, Debug, Default)]
pub struct TipOptions {
    /// `includeBuildPlannerNote`.
    pub note: bool,
    /// `includeQualityRange`: the 0-20% quality effects, for gems that cannot be qualitied.
    pub quality_range: bool,
    /// `levelRange`: values as level 1-20 ranges, for skills passive tree nodes grant.
    pub level_range: bool,
}

/// The build values the tooltip reads.
#[derive(Clone, Debug, Default)]
pub struct TooltipContext {
    /// `modDB:Flag(nil, "GemlingQuality")`.
    pub gemling_quality: bool,
    pub character_level: f64,
    /// `mainOutput.Str/Dex/Int`.
    pub attributes: [f64; 3],
    /// `OmniscienceRequirements`: (`OmniAttributeRequirements` INC sum, `mainOutput.Omni`).
    pub omni: Option<(f64, f64)>,
    pub show_flavour_text: bool,
    pub not_supported_mod_tooltips: bool,
}

impl TooltipContext {
    fn big(&self) -> f32 {
        if self.show_flavour_text { 18.0 } else { 16.0 }
    }
    fn title(&self) -> f32 {
        if self.show_flavour_text { 24.0 } else { 20.0 }
    }
}

/// The instance the stat lines are computed from: the display effect when there is one.
struct Shown {
    level: f64,
    quality: f64,
    corrupted: bool,
    corrupt_level: f64,
    actor_level: Option<f64>,
    global_levels: f64,
    global_quality: f64,
    gem_type: String,
}

impl TooltipGem {
    fn shown(&self) -> Shown {
        match &self.display {
            Some(d) => Shown {
                level: d.level,
                quality: d.quality,
                corrupted: d.corrupted,
                corrupt_level: d.corrupt_level.unwrap_or(0.0),
                actor_level: d.actor_level,
                global_levels: d.global_levels,
                global_quality: d.global_quality,
                gem_type: d.gem_type.clone().unwrap_or_default(),
            },
            None => Shown {
                level: self.level,
                quality: self.quality,
                corrupted: self.corrupted,
                corrupt_level: self.corrupt_level,
                actor_level: None,
                global_levels: 0.0,
                global_quality: 0.0,
                gem_type: self.gem.gem_type.clone(),
            },
        }
    }
}

/// `GemTooltip.AddGemTooltip(tooltip, build, gemInstance, { includeBuildPlannerNote })`.
pub fn gem_tooltip(ctx: &TooltipContext, gem: &TooltipGem, options: TipOptions) -> Tip {
    let data = pob_data::global();
    let mut t = Tip::default();
    let Some(effect) = data.gem_effect(gem.gem) else { return t };
    t.gem = Some(GemArt { icon: effect.icon.clone(), background: effect.id.clone(), unique: effect.is_lineage });
    t.color = Some(ColorCode::Gem.color());
    t.min_width = Some(600.0);
    t.max_width = Some(600.0);
    t.font = Font::FontinSc;
    let (name_indent, tag_indent) = if effect.support { ("    ", "      ") } else { ("            ", "                  ") };
    t.line(ctx.title(), format!("{}{name_indent}{}", ColorCode::Gem.escape(), title(gem)));
    t.line(ctx.big(), format!("{GEM_INFO}{tag_indent}{}", gem.gem.gem_type));
    t.sep(8.0);
    if effect.legacy {
        t.line(ctx.big(), format!("{}   Legacy Gem", ColorCode::Warning.escape()));
        t.line(ctx.big(), format!("{}   Gem only exists in Standard League", ColorCode::Warning.escape()));
    }
    if !gem.gem.tag_string.is_empty() {
        t.line_font(ctx.big(), format!("   {GREY}{}", gem.gem.tag_string), Font::Fontin);
    }
    if let Some(family) = &gem.gem.gem_family {
        t.line(ctx.big(), format!("{GEM_INFO}   Category: ^7{family}"));
    }
    let range = options.level_range;
    granted_effect_info(&mut t, ctx, gem, effect, true, range);
    effect_stats(&mut t, ctx, gem, effect, false, range);
    for additional in gem.gem.additional_granted_effects.iter().filter_map(|id| data.skill(id)) {
        if additional.support {
            effect_stats(&mut t, ctx, gem, additional, true, range);
            continue;
        }
        if !additional.name.is_empty() {
            t.sep(10.0);
            t.line(ctx.title(), format!("{}{}", ColorCode::Gem.escape(), additional.name));
        }
        t.sep(10.0);
        granted_effect_info(&mut t, ctx, gem, additional, false, range);
        effect_stats(&mut t, ctx, gem, additional, false, range);
    }
    if options.quality_range {
        let mut header = false;
        for effect in std::iter::once(effect).chain(gem.gem.additional_granted_effects.iter().filter_map(|id| data.skill(id))) {
            quality_range_lines(&mut t, ctx, effect, &mut header);
        }
    }
    if ctx.show_flavour_text
        && let Some(flavour) = effect.flavour_text.as_table()
    {
        t.sep(10.0);
        for line in flavour.seq.iter().filter_map(Value::as_str) {
            t.line_font(ctx.big(), format!("{}{line}", ColorCode::Unique.escape()), Font::FontinScItalic);
        }
    }
    t.font = Font::Var;
    if options.note {
        t.sep(10.0);
        t.line(14.0, format!("{}Shift + Right-Click to add a build note (PoE2 .build export)", ColorCode::Tip.escape()));
        if let Some(note) = gem.note.as_deref().filter(|n| !n.is_empty()) {
            for line in planner_note_lines(14.0, note, "^7Note: ") {
                t.line_font(line.size, line.text, line.font);
            }
        }
    }
    t
}

fn granted_effect_info(t: &mut Tip, ctx: &TooltipContext, gem: &TooltipGem, effect: &GrantedEffect, add_req: bool, range: bool) {
    let big = ctx.big();
    let shown = gem.shown();
    let empty = SkillLevel::default();
    let stats = level_key(if range { 1.0 } else { shown.level }).and_then(|l| effect.levels.get(&l)).unwrap_or(&empty);
    let max = if range { effect.levels.get(&20).unwrap_or(stats) } else { stats };
    let ranged = |key: fn(&SkillLevel) -> Option<f64>, pattern: &str, add: f64, div: f64, mul: f64| value_or_range(key(stats), key(max), pattern, add, div, mul);
    let natural_max = gem.gem.natural_max_level;
    if !range && gem.gem.tier > 0.0 && !effect.is_lineage && !effect.hidden {
        t.line(big, format!("{GEM_INFO}{}", fmt("   Tier: ^7%d", gem.gem.tier)));
    }
    if !range && add_req && !effect.support {
        level_lines(t, big, gem, &shown, natural_max);
    }
    let is_support = shown.gem_type == "Support";
    if !range && add_req && shown.quality > 0.0 && !is_support {
        quality_source_lines(t, big, gem, &shown);
    }
    if !range && effect.support {
        support_multiplier_lines(t, big, stats);
    } else {
        let (flat, percent) = if range { (stats.spirit_reservation_flat, None) } else { spirit_reservation(gem, stats) };
        if let Some(spirit) = flat {
            let spirit = if range { ranged(|l| l.spirit_reservation_flat, "%d", 0.0, 1.0, 1.0).unwrap_or_default() } else { fmt("%d", spirit) };
            t.line(big, format!("{GEM_INFO}   Reservation: ^7{spirit} Spirit"));
        }
        if let Some(spirit) = percent {
            t.line(big, format!("{GEM_INFO}   Reservation: ^7{}% Spirit", fmt("%.1f", spirit)));
        }
        if let Some(cost) = cost_text(stats, max) {
            t.line(big, format!("{GEM_INFO}   Cost: ^7{cost}"));
        }
    }
    if stats.cooldown.is_some() {
        let mut line = format!("{GEM_INFO}   Cooldown Time: ^7{} sec", ranged(|l| l.cooldown, "%.2f", 0.0, 1.0, 1.0).unwrap_or_default());
        if stats.stored_uses.is_some_and(|u| u > 1.0) {
            line.push_str(&format!(" ({} uses)", ranged(|l| l.stored_uses, "%d", 0.0, 1.0, 1.0).unwrap_or_default()));
        }
        t.line(big, line);
    }
    if gem.gem.tags.contains("attack") {
        if let Some(v) = ranged(|l| l.attack_speed_multiplier, "%d", 100.0, 1.0, 1.0) {
            t.line(big, format!("{GEM_INFO}   Attack Speed: ^7{v}% of base"));
        }
        if let Some(v) = ranged(|l| l.attack_time, "%.2f", 0.0, 1000.0, 1.0) {
            t.line(big, format!("{GEM_INFO}   Attack Time: ^7{v} sec"));
        }
        if let Some(v) = ranged(|l| l.base_multiplier, "%g", 0.0, 1.0, 100.0) {
            t.line(big, format!("{GEM_INFO}   Attack Damage: ^7{v}% of base"));
        }
    } else if !effect.hidden {
        match effect.cast_time.filter(|c| *c > 0.0) {
            Some(cast) => t.line(big, format!("{GEM_INFO}{}", fmt("   Cast Time: ^7%.2f sec", cast))),
            None => t.line(big, format!("{GEM_INFO}   Cast Time: ^7Instant")),
        }
    }
    if let Some(crit) = ranged(|l| l.crit_chance, "%.2f", 0.0, 1.0, 1.0) {
        t.line(big, format!("{GEM_INFO}   Critical Hit Chance: ^7{crit}%"));
    }
    if !range && add_req {
        let req_level = level_key(gem.level).and_then(|l| effect.levels.get(&l)).map_or(1.0, |l| l.level_requirement);
        let req = |multi: f64| gem_stat_requirement(req_level, multi, effect.support);
        requirement_lines(t, ctx, req_level, [req(gem.gem.req_str), req(gem.gem.req_dex), req(gem.gem.req_int)]);
    }
    if let Some(weapons) = gem.gem.weapon_requirements.as_deref().filter(|_| !effect.hidden) {
        t.line(big, format!("   {GREY}Requires: ^7{weapons}"));
    }
    t.center = true;
    if let Some(description) = &effect.description {
        t.sep(10.0);
        t.line_font(big, format!("{GEM_DESCRIPTION}{description}"), Font::FontinItalic);
    }
    if shown.corrupted {
        t.sep(10.0);
        t.line(big, format!("{}Corrupted", ColorCode::Negative.escape()));
    }
}

/// `valueOrRange`: `mul * (value + add) / div` formatted with `pattern`, as `(first-last)`
/// when the level 1 and level 20 values differ.
fn value_or_range(first: Option<f64>, last: Option<f64>, pattern: &str, add: f64, div: f64, mul: f64) -> Option<String> {
    let first_value = first?;
    let scale = |v: f64| mul * (v + add) / div;
    let (first, last) = (scale(first_value), scale(last.unwrap_or(first_value)));
    if first == last {
        return Some(fmt(pattern, first));
    }
    lua_format(&format!("({pattern}-{pattern})"), &[Value::Num(first), Value::Num(last)]).ok()
}

/// The flat and percent spirit reservation: a spectre reserves its own flat amount and a
/// companion a percentage, both from `data.spectres`. Lua writes these into the shared
/// level table, so they linger on later tooltips of the gem; here they don't.
fn spirit_reservation(gem: &TooltipGem, stats: &SkillLevel) -> (Option<f64>, Option<f64>) {
    let flat = stats.spirit_reservation_flat;
    let Some(minion) = &gem.minion else { return (flat, None) };
    let spectre = pob_data::global().minions.get(&minion.id).filter(|m| m.limit.as_deref() == Some("ActiveSpectreLimit"));
    if minion.name_spec.starts_with("Spectre:") {
        return (spectre.and_then(|m| m.spectre_reservation), None);
    }
    if minion.name_spec.starts_with("Companion:") {
        return (flat, spectre.and_then(|m| m.companion_reservation));
    }
    (flat, None)
}

fn level_lines(t: &mut Tip, big: f32, gem: &TooltipGem, shown: &Shown, natural_max: f64) {
    let magic = ColorCode::Magic.escape();
    let corrupt = shown.corrupt_level;
    let global = shown.global_levels;
    let total = shown.level.max(gem.level + corrupt);
    let max = if gem.level >= natural_max { " (Max)" } else { "" };
    if corrupt != 0.0 || global > 0.0 || shown.level - gem.level - corrupt > 0.0 {
        t.line(big, format!("{GEM_INFO}   Level: ^7{magic}{}", num_to_string(total)));
        t.line(big, format!("   ^7{} Levels from Gem{max}", num_to_string(gem.level)));
    } else {
        t.line(big, format!("{GEM_INFO}   Level: ^7{}{max}", num_to_string(total)));
    }
    if corrupt > 0.0 {
        t.line(big, format!("{magic}   +{} Level from Corruption", num_to_string(corrupt)));
    } else if corrupt < 0.0 {
        t.line(big, format!("{magic}   {} Level from Corruption", num_to_string(corrupt)));
    }
    if global > 0.0 {
        t.line(big, format!("{magic}   +{} Levels from Global Modifiers", num_to_string(global)));
        let from_supports = total - gem.level - corrupt - global;
        if from_supports > 0.0 {
            t.line(big, format!("{magic}   +{} Levels from Supports", num_to_string(from_supports)));
        }
    } else if total - gem.level - corrupt > 0.0 {
        t.line(big, format!("{magic}   +{} Levels from Supports", num_to_string(total - gem.level - corrupt)));
    }
}

fn quality_source_lines(t: &mut Tip, big: f32, gem: &TooltipGem, shown: &Shown) {
    let magic = ColorCode::Magic.escape();
    let global = shown.global_quality.floor();
    if gem.quality > 0.0 {
        t.line(big, format!("{GEM_INFO}   Quality: ^7{magic}+{}%", num_to_string(gem.quality)));
    }
    if global > 0.0 {
        t.line(big, format!("{magic}   +{}% Quality from Global Modifiers", num_to_string(global)));
    }
    let from_supports = shown.quality.floor() - global - gem.quality;
    if from_supports > 0.0 {
        t.line(big, format!("{magic}   +{}% Quality from Supports", num_to_string(from_supports)));
    }
}

fn support_multiplier_lines(t: &mut Tip, big: f32, stats: &SkillLevel) {
    match (stats.mana_multiplier, stats.reservation_multiplier) {
        (Some(m), Some(r)) if m == r => {
            t.line(big, format!("{GEM_INFO}{}", fmt("   Cost & Reservation Multiplier: ^7%d%%", m + 100.0)));
        }
        (_, Some(r)) => t.line(big, format!("{GEM_INFO}{}", fmt("   Reservation Multiplier: ^7%d%%", r + 100.0))),
        (Some(m), None) => t.line(big, format!("{GEM_INFO}{}", fmt("   Cost Multiplier: ^7%d%%", m + 100.0))),
        (None, None) => {}
    }
    if let Some(spirit) = stats.spirit_reservation_flat {
        t.line(big, format!("{GEM_INFO}{}", fmt("   Additional Reservation: ^7%d Spirit", spirit)));
    }
}

/// The `data.costs` resources a level costs, in their order; a `(first-last)` range when
/// `max` (the level 20 stats of a level range) costs differently.
fn cost_text(stats: &SkillLevel, max: &SkillLevel) -> Option<String> {
    let costs = pob_data::global().costs.as_table()?;
    let mut parts = Vec::new();
    for res in &costs.seq {
        let Some(resource) = res.get("Resource").as_str() else { continue };
        let Some(cost) = stats.cost.get(resource) else { continue };
        let divisor = res.get("Divisor").as_num().unwrap_or(1.0);
        let first = round_to(cost / divisor, 2);
        let last = max.cost.get(resource).map_or(first, |c| round_to(c / divisor, 2));
        let value = if first == last { fmt("%g", first) } else { lua_format("(%g-%g)", &[Value::Num(first), Value::Num(last)]).unwrap_or_default() };
        parts.push(res.get("ResourceString").as_str().unwrap_or_default().replace("{0}", &value));
    }
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// `buildMode:AddRequirementsToTooltip` for a gem tooltip.
fn requirement_lines(t: &mut Tip, ctx: &TooltipContext, level: f64, attributes: [f64; 3]) {
    let mut req = Vec::new();
    if level > 0.0 {
        req.push(format!("^7Level {}{}", stat_color(level, None, Some(ctx.character_level)), fmt("%d", level)));
    }
    if let Some((satisfy, output_omni)) = ctx.omni {
        let highest = attributes.iter().copied().fold(0.0, f64::max);
        let omni = (highest * (100.0 / satisfy)).floor();
        if omni > 0.0 || omni > output_omni {
            req.push(format!("{}{} {GREY}Omni", stat_color(omni, Some(0.0), Some(output_omni)), fmt("%d", omni)));
        }
    } else {
        for ((value, limit), name) in attributes.iter().zip(ctx.attributes).zip(["Str", "Dex", "Int"]) {
            if *value > 7.0 || *value > limit {
                req.push(format!("{}{} ^7{name}", stat_color(*value, None, Some(limit)), fmt("%d", *value)));
            }
        }
    }
    if !req.is_empty() {
        t.line(ctx.big(), format!("   {GREY}Requires: {}", req.join("^7, ")));
    }
}

/// `main:StatColor`.
fn stat_color(stat: f64, base: Option<f64>, limit: Option<f64>) -> &'static str {
    if limit.is_some_and(|l| stat > l) {
        ColorCode::Negative.escape()
    } else if base.is_some_and(|b| stat != b) {
        ColorCode::Magic.escape()
    } else {
        "^7"
    }
}

fn effect_stats(t: &mut Tip, ctx: &TooltipContext, gem: &TooltipGem, effect: &GrantedEffect, no_label: bool, range: bool) {
    for (i, set) in effect.stat_sets.iter().enumerate() {
        stat_set_info(t, ctx, gem, effect, set, (no_label, range), i + 1);
    }
}

/// `addStatSetInfo`; `(no_label, range)`: the stat set label is left out, and the stats are
/// shown as level 1-20 ranges.
fn stat_set_info(t: &mut Tip, ctx: &TooltipContext, gem: &TooltipGem, effect: &GrantedEffect, set: &StatSet, (no_label, range): (bool, bool), index: usize) {
    let big = ctx.big();
    let shown = gem.shown();
    let label = set.label.as_deref().unwrap_or_default();
    if !(index == 1 && label == effect.name) && !label.is_empty() && !no_label {
        t.sep(10.0);
        t.line(ctx.title(), format!("{}{label}", ColorCode::Gem.escape()));
        t.sep(10.0);
    }
    let level = level_key(if range { gem.level } else { shown.level }).and_then(|l| set.levels.get(&l)).or_else(|| set.levels.get(&1));
    if let Some(crit) = level.and_then(|l| l.crit_chance) {
        t.line(big, format!("{GEM_INFO}{}", fmt("Critical Hit Chance: ^7%.2f%%", crit)));
    }
    if let Some(mult) = level.and_then(|l| l.base_multiplier) {
        t.line(big, format!("{GEM_INFO}{}", fmt("Attack Damage: ^7%d%%", mult * 100.0)));
    }
    if !no_label {
        t.sep(10.0);
    }
    let ranges = if range {
        let at = |level: f64| build_skill_instance_stats(SkillInstance { level, quality: 0.0, actor_level: None }, effect, set, ctx.gemling_quality);
        let max = at(20.0);
        at(1.0).into_iter().map(|(k, min)| (k.clone(), StatRange { min, max: max.get(&k).copied().unwrap_or(min) })).collect()
    } else {
        let instance = SkillInstance { level: shown.level, quality: shown.quality, actor_level: shown.actor_level };
        build_skill_instance_stats(instance, effect, set, ctx.gemling_quality).into_iter().map(|(k, v)| (k, StatRange::fixed(v))).collect::<BTreeMap<String, StatRange>>()
    };
    let scope = set.stat_description_scope.as_deref().unwrap_or_default();
    let Ok((descriptions, line_map)) = describe_stats(&ranges, scope, false) else { return };
    let alt_quality: Vec<String> = if ctx.gemling_quality { quality_stat_ids(&effect.alt_quality_stats) } else { Vec::new() };
    for (i, line) in descriptions.iter().enumerate() {
        let stat = line_map.get(line);
        let color = stat.filter(|s| alt_quality.contains(s)).map(|_| ENCHANTED);
        description_line(t, ctx, set, line, stat.map(String::as_str), color, i + 1);
    }
}

/// `addQualityRangeInfo`: each quality stat at 20%, its value shown as a 0-20% range.
fn quality_range_lines(t: &mut Tip, ctx: &TooltipContext, effect: &GrantedEffect, header: &mut bool) {
    let mut index = 0;
    for (stat, value, set_index, color) in quality_stats(ctx, effect) {
        let Some(set) = effect.stat_sets.get(set_index).or_else(|| effect.stat_sets.first()) else { continue };
        let one: BTreeMap<String, StatRange> = [(stat.clone(), StatRange::fixed(value * 20.0))].into();
        let scope = set.stat_description_scope.as_deref().unwrap_or_default();
        let Ok((lines, line_map)) = describe_stats(&one, scope, true) else { continue };
        for line in lines {
            if !*header {
                t.line(ctx.big(), "\n^7Additional Effects From Quality:");
                *header = true;
            }
            let name = line_map.get(&line).cloned().unwrap_or_else(|| stat.clone());
            let ranged = pob_lua_pattern::gsub(&line, "([%+%-]?%d+%.?%d*)", pob_lua_pattern::Repl::Func(&mut |c| Some(zero_to(&c.str(0)))), Some(1)).0;
            index += 1;
            description_line(t, ctx, set, &ranged, Some(&name), Some(color), index);
        }
    }
}

fn zero_to(value: &str) -> String {
    match value.strip_prefix(['+', '-']) {
        Some(rest) => format!("{}(0-{rest})", &value[..1]),
        None => format!("(0-{value})"),
    }
}

/// `addDescriptionLine`: supported stats in magic blue, the rest flagged as unsupported;
/// every second line of a list (`index` is 1-based) sits on the gem mod background.
fn description_line(t: &mut Tip, ctx: &TooltipContext, set: &StatSet, line: &str, stat: Option<&str>, color: Option<&str>, index: usize) {
    let background = index.is_multiple_of(2).then_some(LineBackground::GemMod);
    let supported = stat.is_some_and(|s| set.stat_map.contains_key(s) || pob_data::global().skill_stat_map.contains_key(s));
    if supported {
        t.line_with(ctx.big(), format!("{}{line}", color.unwrap_or(ColorCode::Magic.escape())), background);
        return;
    }
    let suffix = if ctx.not_supported_mod_tooltips { NOT_SUPPORTED } else { "" };
    t.line_with(ctx.big(), format!("{}{line}{suffix}", ColorCode::Unsupported.escape()), background);
}

/// The gem slot quality tooltip: each granted effect's stats at 20% quality.
pub fn quality_tooltip(ctx: &TooltipContext, gem: &'static Gem) -> Tip {
    let data = pob_data::global();
    let mut t = Tip::default();
    let mut shown = false;
    let effects = data.gem_effect(gem).into_iter().chain(gem.additional_granted_effects.iter().filter_map(|id| data.skill(id)));
    for effect in effects {
        let stats = quality_stats(ctx, effect);
        if stats.is_empty() {
            continue;
        }
        if shown {
            t.sep(10.0);
        }
        shown = true;
        let title = if effect.name.is_empty() {
            effect.stat_sets.first().and_then(|s| s.label.clone()).unwrap_or_default()
        } else {
            effect.name.clone()
        };
        t.line(18.0, format!("{}{title}", ColorCode::Gem.escape()));
        t.line(16.0, format!("{}At +20% Quality:", ColorCode::Normal.escape()));
        for (stat, value, set_index, color) in stats {
            let set = effect.stat_sets.get(set_index).or_else(|| effect.stat_sets.first());
            let Some(set) = set else { continue };
            let one: BTreeMap<String, StatRange> = [(stat.clone(), StatRange::fixed(value * 20.0))].into();
            let scope = set.stat_description_scope.as_deref().unwrap_or_default();
            let Ok((lines, line_map)) = describe_stats(&one, scope, true) else { continue };
            for line in lines {
                let name = line_map.get(&line).cloned().unwrap_or_else(|| stat.clone());
                if set.stat_map.contains_key(&name) || data.skill_stat_map.contains_key(&name) {
                    t.line(16.0, format!("{color}{line}"));
                } else {
                    let suffix = if ctx.not_supported_mod_tooltips { NOT_SUPPORTED } else { "" };
                    t.line(16.0, format!("{}{line}{suffix}", ColorCode::Unsupported.escape()));
                }
            }
        }
    }
    t
}

/// (stat, value per quality, stat set index, colour) of the quality and, with Gemling
/// quality, the alternate quality stats.
fn quality_stats(ctx: &TooltipContext, effect: &GrantedEffect) -> Vec<(String, f64, usize, &'static str)> {
    let mut out = Vec::new();
    let mut add = |list: &Value, color: &'static str| {
        for stat in list.as_table().map(|t| t.seq.as_slice()).unwrap_or_default() {
            let (Some(id), Some(value)) = (stat.idx(1).as_str(), stat.idx(2).as_num()) else { continue };
            let set_index = stat.idx(3).idx(1).as_num().unwrap_or(0.0) as usize;
            out.push((id.to_string(), value, set_index, color));
        }
    };
    add(&effect.quality_stats, ColorCode::Magic.escape());
    if ctx.gemling_quality {
        add(&effect.alt_quality_stats, ENCHANTED);
    }
    out
}

fn quality_stat_ids(list: &Value) -> Vec<String> {
    list.as_table().map(|t| t.seq.iter().filter_map(|s| s.idx(1).as_str().map(str::to_string)).collect()).unwrap_or_default()
}

fn level_key(level: f64) -> Option<u32> {
    (level >= 1.0 && level.fract() == 0.0).then_some(level as u32)
}

fn fmt(pattern: &str, value: f64) -> String {
    lua_format(pattern, &[Value::Num(value)]).unwrap_or_default()
}

/// The gem's name, or the minion it summons once the calculation renamed the gem's effect
/// after its spectre or companion.
fn title(gem: &TooltipGem) -> std::borrow::Cow<'_, str> {
    let renamed = gem.minion.as_ref().map(|m| &m.name_spec).filter(|n| n.starts_with("Spectre:") || n.starts_with("Companion:"));
    match (renamed, &gem.display) {
        (Some(name), Some(_)) => name.into(),
        _ => gem_name(gem.gem),
    }
}
