//! `ItemsTab:AddItemTooltip`: the item tooltip lines, including the stat differences from
//! equipping the item.

mod base_info;
pub(super) mod compare;
mod lines;

use std::rc::Rc;

use pob_calc::setup::nodes::node_mod_sum;
use pob_calc::{ModRef, ModStore};
use pob_core::lua_fmt::num_to_string;
use pob_core::lua_format::lua_format;
use pob_core::{ModType, Value};
use pob_items::{Item, ItemContext, ModLine, Section};
use pob_lua_pattern::Repl;
use pob_tree::spec::GrantedPassive;

pub use compare::stat_compare_lines;
pub use lines::Tooltip;

use super::model::{EnvFlags, Model, SlotView};
use crate::build::state::BuildState;
use crate::format::ColorCode;
use crate::settings::Settings;
use crate::widgets::tooltip::{Font, Influence};

/// Everything the tooltip reads besides the item.
pub struct TipContext<'a> {
    pub build: &'a BuildState,
    pub settings: &'a Settings,
    pub item_ctx: &'a ItemContext<'a>,
    pub model: &'a Model,
    pub views: &'a [SlotView],
    pub flags: EnvFlags,
    pub show_stat_differences: bool,
    /// `build.viewMode == "ITEMS"`.
    pub in_items_tab: bool,
    pub shift: bool,
}

impl TipContext<'_> {
    fn sizes(&self) -> (f32, f32) {
        if self.settings.show_flavour_text { (18.0, 22.0) } else { (16.0, 20.0) }
    }

    fn output_num(&self, key: &str) -> f64 {
        self.build.stats.player.output.get(key).and_then(Value::as_num).unwrap_or(0.0)
    }

    fn mod_flag(&self, name: &str) -> bool {
        self.build.env.as_ref().is_some_and(|env| env.mod_db.flag(None, &[name]))
    }

    fn mod_sum(&self, ty: ModType, name: &str) -> f64 {
        self.build.env.as_ref().map_or(0.0, |env| env.mod_db.sum(ty, None, &[name]))
    }
}

/// Which item the tooltip is for: one of the build's items (compared by identity with the
/// slot contents), or a copy such as the display item or a database entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemOrigin {
    Stored(i64),
    Other,
}

/// `AddItemTooltip(tooltip, item, slot, dbMode)`.
pub fn item_tooltip(cx: &TipContext, item: &Item, origin: ItemOrigin, slot: Option<&SlotView>, db_mode: bool) -> Tooltip {
    let mut tt = Tooltip::new();
    let (big, title) = cx.sizes();
    let rarity = super::rarity_code(&item.rarity);
    tt.header = Some(item.rarity.clone());
    tt.center = true;
    tt.font = Font::FontinSc;
    let (Some(base), Some(base_name)) = (item.base, item.base_name.as_deref()) else {
        tt.add_line(title, format!("{rarity}{}", item.title.as_deref().unwrap_or(&item.name)));
        tt.add_separator(30.0);
        tt.add_line(title, format!("{}Item base is not supported by the current version.", ColorCode::Negative.escape()));
        return tt;
    };
    let short_base = strip_parenthesised(base_name);
    match &item.title {
        Some(t) => {
            tt.add_line(title, format!("{rarity}{t}"));
            tt.add_line(title, format!("{rarity}{short_base}"));
        }
        None => tt.add_line(title, format!("{rarity}{}{short_base}{}", item.name_prefix, item.name_suffix)),
    }
    tt.runic = item.runic_item;
    tt.add_separator(10.0);
    if db_mode {
        db_lines(&mut tt, item, big);
    }
    let flavour = flavour(cx, item);
    let mut type_str = if base.weapon.is_some() { weapon_label(&base.item_type) } else { base.item_type.clone() };
    let mut mutated = item.mutated;
    if let Some(origin) = flavour.as_ref().and_then(|f| f.origin.as_deref()) {
        type_str = format!("{origin} {type_str}");
        mutated |= origin == "Vaal";
    }
    tt.influence = header_influence(item.desecrated, mutated);
    tt.add_line(big, format!("^x7F7F7F{type_str}"));
    if let Some(q) = item.quality.filter(|q| *q > 0.0) {
        tt.add_line(big, fmt(&format!("^x7F7F7FQuality: {}+%d%%", ColorCode::Magic.escape()), &[q.into()]));
    }
    if let Some(limit) = item.charm_limit {
        tt.add_line(big, fmt(&format!("^x7F7F7FCharm Slots: {}%d", stat_color(limit, base.charm_limit, None)), &[limit.into()]));
    }
    if let Some(spirit) = item.spirit_value {
        tt.add_line(big, fmt(&format!("^x7F7F7FSpirit: {}%d", stat_color(spirit, base.spirit, None)), &[spirit.into()]));
    }
    let slot_num = slot.and_then(|s| s.def.slot_num).unwrap_or(if cx.shift { 2 } else { 1 });
    base_info::add(&mut tt, cx, item, slot, slot_num, big);
    sockets_and_requirements(&mut tt, cx, item, big);
    let scale = jewel_effect_scale(&mut tt, cx, slot, big);
    mod_lines(&mut tt, cx, item, scale, db_mode, big);
    corrupted_lines(&mut tt, item, big);
    if let Some(text) = flavour.map(|f| f.text) {
        tt.font = Font::FontinScItalic;
        for line in text {
            tt.add_line(big, format!("{}{line}", ColorCode::Unique.escape()));
        }
        tt.add_separator(14.0);
    }
    tt.font = Font::Var;
    if !item.granted_skills.is_empty() {
        tt.add_separator(14.0);
        let plural = if item.granted_skills.len() > 1 { "s" } else { "" };
        tt.add_line(14.0, format!("{}Tip: Hold Shift to display a tooltip for the granted skill{plural}.", ColorCode::Tip.escape()));
        if cx.shift {
            tt.children = item.granted_skills.iter().filter_map(|s| crate::tabs::skills::item_skill_tooltip(cx.build, cx.settings, s.skill_id.as_str()?, s.level.as_num().unwrap_or(1.0))).collect();
        }
    }
    compare::add(&mut tt, cx, item, origin, slot);
    tt
}

/// `SetTooltipHeaderInfluence`: Desecrated then Mutated, a single one shown on both sides.
fn header_influence(desecrated: bool, mutated: bool) -> [Option<Influence>; 2] {
    let found: Vec<Influence> = [(desecrated, Influence::Desecrated), (mutated, Influence::Mutated)].into_iter().filter_map(|(on, i)| on.then_some(i)).collect();
    match found.as_slice() {
        [] => [None, None],
        [one] => [Some(*one), Some(*one)],
        [left, right, ..] => [Some(*left), Some(*right)],
    }
}

fn db_lines(tt: &mut Tooltip, item: &Item, big: f32) {
    let variant_name = |id: Option<i64>| -> String {
        let list = item.variant_list.as_deref().unwrap_or_default();
        id.and_then(|i| list.get((i - 1) as usize)).cloned().unwrap_or_default()
    };
    if item.uses_versioned_or_grouped_variants() {
        if let (Some(versions), Some(v)) = (&item.version_list, item.selected_version) {
            tt.add_line(big, format!("^xFFFF30Version: {}", versions.get((v - 1) as usize).cloned().unwrap_or_default()));
        }
        if item.has_independent_variants() {
            tt.add_line(big, format!("^xFFFF30Variant: {}", variant_name(item.variant)));
        } else {
            let selected: Vec<String> = item
                .variant_groups
                .keys()
                .filter_map(|group| item.variant_group_selections.get(group).filter(|v| item.is_variant_group_option_eligible(*group, **v)).map(|v| variant_name(Some(*v))))
                .collect();
            if !selected.is_empty() {
                tt.add_line(big, format!("^xFFFF30Variants: {}", selected.join(", ")));
            }
        }
    } else if let Some(list) = &item.variant_list {
        if list.len() == 1 {
            tt.add_line(big, format!("^xFFFF30Variant: {}", list[0]));
        } else {
            tt.add_line(big, format!("^xFFFF30Variant: {} ({} variants)", variant_name(item.variant), list.len()));
        }
    }
    if let Some(league) = &item.league {
        tt.add_line(big, format!("^xFF5555Exclusive to: {league}"));
    }
    if item.unreleased {
        tt.add_line(big, format!("{}Not yet available", ColorCode::Negative.escape()));
    }
    if let Some(source) = &item.source {
        tt.add_line(big, format!("{}Source: {}", ColorCode::Source.escape(), format_item_source(source)));
    }
    for path in &item.upgrade_paths {
        tt.add_line(big, format!("{}{}", ColorCode::Source.escape(), format_item_source(path)));
    }
    tt.add_separator(10.0);
}

fn sockets_and_requirements(tt: &mut Tooltip, cx: &TipContext, item: &Item, big: f32) {
    if let (Some(catalyst), Some(quality)) = (item.catalyst, item.catalyst_quality)
        && catalyst > 0
        && quality > 0.0
        && let Some(format) = CATALYST_QUALITY_FORMAT.get(catalyst - 1)
    {
        tt.add_line(big, fmt(&format!("^x7F7F7FQuality ({format}): {}+%d%% (augmented)", ColorCode::Magic.escape()), &[quality.into()]));
        tt.add_separator(10.0);
    }
    if item.item_socket_count > 0 {
        tt.add_line(big, format!("^x7F7F7FSockets: {}", vec!["S"; item.item_socket_count].join(" ")));
    }
    if item.jewel_socket_count > 0 {
        tt.add_line(big, format!("^x7F7F7FSockets: {}", vec!["J"; item.jewel_socket_count].join(" ")));
    }
    tt.add_separator(10.0);
    if let Some(tier) = item.talisman_tier {
        tt.add_line(big, format!("^x7F7F7FTalisman Tier ^xFFFFFF{}", Value::Num(tier).to_lua_string()));
        tt.add_separator(10.0);
    }
    let req = &item.requirements;
    add_requirements(tt, cx, req.level, [req.str_mod, req.dex_mod, req.int_mod], [req.str, req.dex, req.int], big);
}

/// `buildMode:AddRequirementsToTooltip` for items.
fn add_requirements(tt: &mut Tooltip, cx: &TipContext, level: Option<f64>, attrs: [Option<f64>; 3], bases: [f64; 3], big: f32) {
    let mut req: Vec<String> = Vec::new();
    if let Some(level) = level.filter(|l| *l > 0.0) {
        let color = stat_color(level, None, Some(cx.build.doc.build.character_level));
        req.push(fmt(&format!("^x7F7F7FLevel {color}%d"), &[level.into()]));
    }
    if cx.mod_flag("OmniscienceRequirements") {
        let satisfy = cx.mod_sum(ModType::Inc, "OmniAttributeRequirements");
        let highest = attrs.iter().flatten().fold(0.0f64, |a, b| if *b > a { *b } else { a });
        let omni = (highest * (100.0 / satisfy)).floor();
        let have = cx.output_num("Omni");
        if omni > 0.0 || omni > have {
            req.push(fmt(&format!("{}%d ^x7F7F7FOmni", stat_color(omni, Some(0.0), Some(have))), &[omni.into()]));
        }
    } else {
        let names = [("Str", "Str"), ("Dex", "Dex"), ("Int", "Int")];
        for ((value, base), (output, label)) in attrs.iter().zip(bases).zip(names) {
            let Some(value) = *value else { continue };
            let have = cx.output_num(output);
            if value > 7.0 || value > have {
                let label = if level.is_some() { label } else { full_attribute_name(label) };
                req.push(fmt(&format!("{}%d ^x7F7F7F{label}", stat_color(value, Some(base), Some(have))), &[value.into()]));
            }
        }
    }
    if req.is_empty() {
        return;
    }
    tt.add_line(big, format!("^x7F7F7FRequires {}", req.join("^x7F7F7F, ")));
    tt.add_separator(10.0);
}

fn full_attribute_name(short: &str) -> &'static str {
    match short {
        "Str" => "Strength",
        "Dex" => "Dexterity",
        _ => "Intelligence",
    }
}

/// The effect bonus of a tree socket that boosts its jewel (the Lich's Phylactery), shown
/// above the mods. Only the tooltip scales by it here; the calculation scales the jewel's mods
/// in `CalcSetup`.
fn jewel_effect_scale(tt: &mut Tooltip, cx: &TipContext, slot: Option<&SlotView>, big: f32) -> f64 {
    let Some(node_id) = slot.and_then(|s| s.def.node_id) else { return 1.0 };
    let spec = cx.build.spec();
    let Some(node) = spec.nodes.get(&node_id).filter(|n| n.base.contain_jewel_socket) else { return 1.0 };
    let effect = node_mod_sum(node, ModType::Inc, "SocketedJewelEffect");
    if effect > 0.0 {
        tt.add_separator(10.0);
        tt.add_line(big, fmt(&format!("^x7F7F7FSocketed Jewel Effect: {}+%d%%", ColorCode::Magic.escape()), &[effect.into()]));
        tt.add_separator(10.0);
    }
    1.0 + effect / 100.0
}

fn mod_lines(tt: &mut Tooltip, cx: &TipContext, item: &Item, scale: f64, db_mode: bool, big: f32) {
    for section in [Section::Enchant, Section::Rune, Section::Implicit, Section::Explicit] {
        let list = item.section(section);
        if list.is_empty() {
            continue;
        }
        for (index, line) in list.iter().enumerate() {
            let count = item.get_mod_line_variant_count(line);
            if count == 0 {
                continue;
            }
            let scaled = (scale != 1.0).then(|| scaled_mod_line(line, scale));
            if let Some(text) = pob_items::tools::format_mod_line(cx.item_ctx, scaled.as_ref().unwrap_or(line), db_mode, false) {
                for _ in 0..count {
                    tt.add_mod_line(big, &text, Some((section, index)), line.desecrated, line.disabled);
                }
            }
            let Some(first) = line.mod_list.first().filter(|m| m.name == "GrantedPassive") else { continue };
            granted_passive_lines(tt, cx, &first.value, big);
            tt.add_separator(10.0);
        }
        tt.add_separator(10.0);
    }
}

/// The line with its first number replaced by each scaled mod value in turn, so the last
/// numeric mod's value is the one shown.
fn scaled_mod_line(line: &ModLine, scale: f64) -> ModLine {
    let scaled = ModStore::new_list(None);
    let mods: Vec<ModRef> = line.mod_list.iter().cloned().map(Rc::new).collect();
    scaled.scale_add_list(&mods, scale, false);
    let mut copy = line.clone();
    for m in scaled.mods() {
        let value = match &m.value {
            Value::Table(t) => match t.get("mod") {
                Some(Value::Mod(inner)) => inner.value.as_num(),
                _ => t.get("value").and_then(Value::as_num),
            },
            other => other.as_num(),
        };
        let Some(value) = value else { continue };
        copy.line = pob_lua_pattern::gsub(&copy.line, "%d*%.?%d+", Repl::Str(&num_to_string(value.abs())), Some(1)).0;
    }
    copy
}

fn granted_passive_lines(tt: &mut Tooltip, cx: &TipContext, value: &Value, big: f32) {
    let passive = match value {
        Value::Str(name) => GrantedPassive::Name(name.clone()),
        Value::Table(t) if t.get("type").and_then(Value::as_str) == Some("SinisterJewelSockets") => {
            GrantedPassive::SinisterJewelSockets { count: t.get("count").and_then(Value::as_num).unwrap_or(0.0) as u32 }
        }
        _ => return,
    };
    let spec = cx.build.spec();
    for id in spec.resolve_granted_passive_nodes(&passive) {
        let Some(node) = spec.tree.nodes.get(&id) else { continue };
        for stat in node.sd() {
            tt.add_line(big, format!("^x7F7F7F{stat}"));
        }
        if node.sd().is_empty() && node.is_jewel_socket {
            let name = if node.dn().is_empty() { "Jewel Socket" } else { node.dn() };
            tt.add_line(big, format!("^x7F7F7F{name}"));
        }
    }
}

fn corrupted_lines(tt: &mut Tooltip, item: &Item, big: f32) {
    if !(item.corrupted || item.mirrored || item.double_corrupted || item.sanctified) {
        return;
    }
    if item.explicit_mod_lines.is_empty() {
        tt.add_separator(10.0);
    }
    if item.mirrored {
        tt.add_line(big, format!("{}Mirrored", ColorCode::Magic.escape()));
    }
    if item.sanctified {
        tt.add_line(big, format!("{}Sanctified", pob_items::color::FRACTURED));
    }
    if item.double_corrupted {
        tt.add_line(big, format!("{}Twice Corrupted", ColorCode::Negative.escape()));
    } else if item.corrupted {
        tt.add_line(big, format!("{}Corrupted", ColorCode::Negative.escape()));
    }
    tt.add_separator(10.0);
}

const CATALYST_QUALITY_FORMAT: [&str; 13] = [
    "Life Modifiers",
    "Mana Modifiers",
    "Defence Modifiers",
    "Physical",
    "Fire Modifiers",
    "Cold Modifiers",
    "Lightning Modifiers",
    "Chaos Modifiers",
    "Attack Modifiers",
    "Caster Modifiers",
    "Speed Modifiers",
    "Attribute Modifiers",
    "Minion Modifiers",
];

struct Flavour {
    origin: Option<String>,
    text: Vec<String>,
}

/// The flavour text of a unique (`data.flavourText`), shown when the setting is on.
fn flavour(cx: &TipContext, item: &Item) -> Option<Flavour> {
    let base = item.base?;
    let limb = base.item_type == "Transcendent Limb";
    if !cx.settings.show_flavour_text || !(item.is_unique_or_relic() || limb) {
        return None;
    }
    let name = if limb { "Transcendent Limb" } else { item.title.as_deref()? };
    let entries: Vec<&serde_json::Value> = flavour_entries().iter().filter(|e| e["name"].as_str() == Some(name) && e["id"].is_string() && e["text"].is_array()).collect();
    let entry = if item.title.as_deref() == Some("Grand Spectrum") {
        let id = match item.base_name.as_deref() {
            Some("Ruby") => "FourUniqueJewel1",
            Some("Emerald") => "FourUniqueJewel2",
            Some("Sapphire") => "FourUniqueJewel3",
            _ => return None,
        };
        entries.into_iter().find(|e| e["id"].as_str() == Some(id))?
    } else {
        entries.into_iter().next()?
    };
    Some(Flavour {
        origin: entry["origin"].as_str().map(str::to_string),
        text: entry["text"].as_array().into_iter().flatten().filter_map(|t| t.as_str().map(str::to_string)).collect(),
    })
}

fn flavour_entries() -> &'static [serde_json::Value] {
    static ENTRIES: std::sync::OnceLock<Vec<serde_json::Value>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| {
        let path = pob_data::global().dir.join("flavour_text.json");
        std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    })
}

/// `data.weaponTypeInfo[type].label`.
fn weapon_label(item_type: &str) -> String {
    let info = pob_data::global().constant("weaponTypeInfo").get(item_type);
    info.get("label").as_str().unwrap_or(item_type).to_string()
}

/// `baseName:gsub(" %(.+%)", "")`.
fn strip_parenthesised(name: &str) -> String {
    match (name.find(" ("), name.rfind(')')) {
        (Some(start), Some(end)) if end > start + 2 => format!("{}{}", &name[..start], &name[end + 1..]),
        _ => name.to_string(),
    }
}

/// `ItemsTab:FormatItemSource`.
pub fn format_item_source(text: &str) -> String {
    let source = ColorCode::Source.escape();
    let mut out = text.to_string();
    for (tag, colour) in [("unique", ColorCode::Unique.escape()), ("normal", ColorCode::Normal.escape()), ("currency", ColorCode::Currency.escape()), ("prophecy", "^xB54BFF")] {
        out = pob_lua_pattern::replace(&out, &format!("{tag}{{([^}}]+)}}"), &format!("{colour}%1{source}"));
    }
    out
}

/// `main:StatColor(stat, base, limit)`.
pub fn stat_color(stat: f64, base: Option<f64>, limit: Option<f64>) -> &'static str {
    if limit.is_some_and(|l| stat > l) {
        ColorCode::Negative.escape()
    } else if base.is_some_and(|b| stat != b) {
        ColorCode::Magic.escape()
    } else {
        "^7"
    }
}

/// `string.format` with Lua semantics.
pub fn fmt(format: &str, args: &[Value]) -> String {
    lua_format(format, args).unwrap_or_default()
}
