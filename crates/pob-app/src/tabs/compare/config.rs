//! The Config view of the Compare tab (`DrawConfig`, `LayoutConfigView`,
//! `RebuildConfigControls`): every config option with an editable control for each build,
//! the differing ones first in each section, sections flowed into 560 px columns.

use std::collections::HashMap;
use std::sync::OnceLock;

use eframe::egui::{self, Align2, Color32, FontId, Key, Modifiers, Rect, Ui, pos2, vec2};
use pob_build::config::{ConfigOption, ConfigTab, ConfigValue, Gate, OptionKind, config_options};
use pob_build::lua::lua_tonumber;

use super::ViewContext;
use super::config_values::normalize;
use crate::build::state::BuildState;
use crate::format::{ColorCode, colored_job};
use crate::tabs::config::OptionTips;
use crate::tabs::tree::search::{escape_literal, match_or_pattern};

const ROW_HEIGHT: f32 = 22.0;
const COLUMN_HEADER_HEIGHT: f32 = 20.0;
const FIXED_HEADER_HEIGHT: f32 = 92.0;
const SECTION_WIDTH: f32 = 560.0;
const SECTION_GAP: f32 = 18.0;
const SECTION_INNER_PAD: f32 = 20.0;
const LABEL_OFFSET: f32 = 10.0;
const COL2: f32 = 234.0;
const COL3: f32 = 400.0;
/// Options about recent events or PvP, hidden unless they differ (`isKeywordExcluded`).
const EXCLUDED_KEYWORDS: [&str; 6] = ["recently", "in the last", "in the past", "in last", "in past", "pvp"];
const DIFF_ROW_COLOR: Color32 = Color32::from_rgb(46, 36, 20);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Side {
    Primary,
    Compare,
}

#[derive(Default)]
pub struct ConfigView {
    /// "Show All Configurations" (`configToggle`).
    show_all: bool,
    search: String,
    /// Number edit buffers, kept while an edit has focus.
    buffers: HashMap<(Side, &'static str), String>,
    /// The Config tab's option tooltips of the open and the compared build.
    tips: [OptionTips; 2],
}

/// A config section and its options that have a control (`configSections`).
struct SectionDef {
    name: &'static str,
    col: u8,
    items: Vec<ItemDef>,
}

#[derive(Clone, Copy)]
struct ItemDef {
    option: &'static ConfigOption,
    var: &'static str,
    always_show: bool,
    show_with_toggle: bool,
}

/// A section with the rows shown this frame and its place in the columns.
#[derive(Debug, PartialEq)]
struct VisibleSection {
    name: &'static str,
    col: u8,
    /// (var, differs between the builds), differing rows first.
    rows: Vec<(&'static str, bool)>,
    diff_count: usize,
    height: f32,
    x: f32,
    y: f32,
}

impl ConfigView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut ViewContext) {
        let rect = ui.max_rect();
        ui.painter().rect_filled(Rect::from_min_size(rect.min, vec2(rect.width(), FIXED_HEADER_HEIGHT)), 0.0, Color32::from_gray(13));
        self.header(ui, rect, cx);
        let mut sections = visible_sections(&cx.primary.doc.config, &cx.entry.state.doc.config, self.show_all, &self.search);
        let body = Rect::from_min_max(pos2(rect.min.x, rect.min.y + FIXED_HEADER_HEIGHT), rect.max);
        let total = place_sections(&mut sections, body.width(), body.height());
        let mut edits = Vec::new();
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body));
        egui::ScrollArea::vertical().id_salt("compare_config").auto_shrink([false, false]).show(&mut child, |ui| {
            let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), total.max(1.0)), egui::Sense::hover());
            if sections.is_empty() {
                let text = format!("{}No configuration options to display.", ColorCode::Positive.escape());
                ui.put(Rect::from_min_size(area.min + vec2(10.0, 0.0), vec2(400.0, 20.0)), egui::Label::new(colored_job(&text, FontId::proportional(16.0), Color32::WHITE)));
            }
            for section in &sections {
                self.section(ui, area.min, section, cx, &mut edits);
            }
        });
        for (side, var, value) in edits {
            let build = match side {
                Side::Primary => &mut *cx.primary,
                Side::Compare => &mut cx.entry.state,
            };
            build.doc.config.set_input(var, value);
            commit(build);
        }
    }

    /// The fixed header: config set, copy and toggle buttons, search, and the column names.
    fn header(&mut self, ui: &mut Ui, rect: Rect, cx: &mut ViewContext) {
        let row1 = Rect::from_min_size(rect.min + vec2(10.0, 4.0), vec2(rect.width() - 20.0, 20.0));
        let mut top = ui.new_child(egui::UiBuilder::new().max_rect(row1).layout(egui::Layout::left_to_right(egui::Align::Center)));
        top.label("Config set:");
        if let Some(id) = primary_set_select(&mut top, &cx.primary.doc.config) {
            cx.primary.doc.config.set_active_config_set(Some(id));
            commit(cx.primary);
        }
        if top.add_sized([240.0, 20.0], egui::Button::new("Copy Config from Compare Build")).clicked() {
            copy_compare_config(cx.primary, &cx.entry.state.doc.config);
        }
        let row2 = Rect::from_min_size(rect.min + vec2(10.0, 28.0), vec2(rect.width() - 20.0, 20.0));
        let mut second = ui.new_child(egui::UiBuilder::new().max_rect(row2).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let search = second.add(crate::widgets::edit::Edit::singleline(&mut self.search).hint("Search").width(295.0).limit(100).clearable());
        if second.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::F)) {
            search.request_focus();
        }
        let toggle = if self.show_all { "Hide Ineligible Configurations" } else { "Show All Configurations" };
        if second.add_sized([240.0, 20.0], egui::Button::new(toggle)).clicked() {
            self.show_all = !self.show_all;
        }
        let painter = ui.painter_at(rect);
        let y = rect.min.y + 54.0;
        let font = FontId::proportional(COLUMN_HEADER_HEIGHT);
        let left = painter.layout_job(colored_job(&format!("{}{}", ColorCode::Positive.escape(), cx.primary_name), font.clone(), Color32::WHITE));
        painter.galley(pos2(rect.min.x + 10.0 + COL3 - 8.0 - left.size().x, y), left, Color32::WHITE);
        let right = painter.layout_job(colored_job(&format!("{}{}", ColorCode::Warning.escape(), cx.entry.label), font, Color32::WHITE));
        painter.galley(pos2(rect.min.x + 10.0 + COL3, y), right, Color32::WHITE);
        painter.rect_filled(Rect::from_min_size(pos2(rect.min.x + 4.0, y + COLUMN_HEADER_HEIGHT + 4.0), vec2(rect.width() - 8.0, 2.0)), 0.0, Color32::from_gray(128));
    }

    /// A section box, its label badge and a row per option with both builds' controls.
    fn section(&mut self, ui: &mut Ui, origin: egui::Pos2, section: &VisibleSection, cx: &mut ViewContext, edits: &mut Vec<(Side, &'static str, Option<ConfigValue>)>) {
        let painter = ui.painter().clone();
        let boxed = Rect::from_min_size(origin + vec2(section.x, section.y), vec2(SECTION_WIDTH, section.height));
        painter.rect_filled(boxed, 0.0, Color32::from_gray(168));
        painter.rect_filled(boxed.shrink(2.0), 0.0, Color32::from_gray(26));
        let label = if section.diff_count > 0 { format!("{}  ({} diff)", section.name, section.diff_count) } else { section.name.to_string() };
        let galley = painter.layout_no_wrap(label, FontId::proportional(14.0), Color32::WHITE);
        let badge = Rect::from_min_size(boxed.min + vec2(6.0, -8.0), vec2(galley.size().x + 6.0, 18.0));
        painter.rect_filled(badge, 0.0, Color32::from_gray(168));
        painter.rect_filled(badge.shrink(1.0), 0.0, Color32::BLACK);
        painter.galley(boxed.min + vec2(9.0, -7.0), galley, Color32::WHITE);
        let mut y = boxed.min.y + SECTION_INNER_PAD;
        for &(var, diff) in &section.rows {
            let row = Rect::from_min_size(pos2(boxed.min.x, y), vec2(SECTION_WIDTH, ROW_HEIGHT));
            y += ROW_HEIGHT;
            if !ui.is_rect_visible(row) {
                continue;
            }
            if diff {
                painter.rect_filled(Rect::from_min_size(row.min + vec2(3.0, 0.0), vec2(SECTION_WIDTH - 6.0, ROW_HEIGHT)), 0.0, DIFF_ROW_COLOR);
            }
            let Some(option) = option(var) else { continue };
            let text = option.label.as_deref().unwrap_or(var);
            let size = if painter.layout_no_wrap(text.to_string(), FontId::proportional(14.0), Color32::WHITE).size().x > 228.0 { 12.0 } else { 14.0 };
            painter.text(row.min + vec2(LABEL_OFFSET, 2.0), Align2::LEFT_TOP, text, FontId::proportional(size), Color32::WHITE);
            for (side, x) in [(Side::Primary, COL2), (Side::Compare, COL3)] {
                let control = Rect::from_min_size(row.min + vec2(x, 2.0), vec2(control_width(option), 18.0));
                if let Some(value) = self.control(ui, control, side, option, var, cx) {
                    edits.push((side, var, value));
                }
            }
        }
    }

    /// `makeConfigControl`: a check box, a number edit or a list, with the Config tab's
    /// tooltip; returns the new input.
    fn control(&mut self, ui: &mut Ui, rect: Rect, side: Side, option: &'static ConfigOption, var: &'static str, cx: &mut ViewContext) -> Option<Option<ConfigValue>> {
        let settings = cx.ctx.settings;
        let (build, tips) = match side {
            Side::Primary => (&mut *cx.primary, &mut self.tips[0]),
            Side::Compare => (&mut cx.entry.state, &mut self.tips[1]),
        };
        let value = build.doc.config.input(var).cloned();
        let value = value.as_ref();
        let (response, change) = match option.kind? {
            OptionKind::Check => {
                let mut state = value.is_some_and(|v| *v != ConfigValue::Bool(false));
                let response = ui.put(rect, egui::Checkbox::without_text(&mut state));
                let change = response.changed().then_some(Some(ConfigValue::Bool(state)));
                (response, change)
            }
            OptionKind::List => {
                let mut hovered = None;
                let (response, change) = list(ui, rect, side, option, var, value, |row, i| hovered = Some((row.clone(), i)));
                if let Some((row, i)) = hovered {
                    tips.show(&row, build, settings, option, Some(&option.list[i].val));
                } else if !response.has_focus() {
                    tips.show(&response, build, settings, option, value.or(option.list.first().map(|c| &c.val)));
                }
                return change;
            }
            kind => {
                let id = egui::Id::unique(("compare_config_edit", side, var));
                let buf = self.buffers.entry((side, var)).or_default();
                if !ui.memory(|m| m.has_focus(id)) {
                    *buf = value.map(ConfigValue::to_lua_string).unwrap_or_default();
                }
                let response = ui.put(rect, crate::widgets::edit::Edit::number(buf, number_filter(kind)).id(id).limit(7).margin(vec2(3.0, 1.0)));
                let change = response.changed().then(|| lua_tonumber(buf).map(ConfigValue::Num));
                (response, change)
            }
        };
        tips.show(&response, build, settings, option, None);
        change
    }
}

/// `RebuildConfigControls`: the options of each section that get controls, with their
/// visibility class (matching the Config tab's "show all" rules).
fn section_defs() -> &'static [SectionDef] {
    static DEFS: OnceLock<Vec<SectionDef>> = OnceLock::new();
    DEFS.get_or_init(|| {
        let mut sections: Vec<SectionDef> = Vec::new();
        let mut current = false;
        for option in config_options() {
            if let Some((name, col)) = &option.section {
                current = name != "Custom Modifiers";
                if current {
                    sections.push(SectionDef { name: name.as_str(), col: *col, items: Vec::new() });
                }
                continue;
            }
            let (Some(var), Some(section)) = (option.var.as_deref(), sections.last_mut().filter(|_| current)) else { continue };
            if !has_control(option) {
                continue;
            }
            let (always_show, show_with_toggle) = eligibility(option);
            section.items.push(ItemDef { option, var, always_show, show_with_toggle });
        }
        sections
    })
}

fn has_control(option: &ConfigOption) -> bool {
    match option.kind {
        Some(OptionKind::Check) => true,
        Some(OptionKind::List) => !option.list.is_empty(),
        Some(kind) => kind.is_numeric(),
        None => false,
    }
}

/// (`alwaysShow`, `showWithToggle`): unconditional options always show; options gated only by
/// soft conditions show with the toggle; keyword-excluded ones only when they differ.
fn eligibility(option: &ConfigOption) -> (bool, bool) {
    let label = option.label.as_deref().unwrap_or_default().to_lowercase();
    let excluded = EXCLUDED_KEYWORDS.iter().any(|kw| label.contains(kw));
    let gated = |gates: &[Gate]| gates.iter().any(|g| option.gate(*g).is_some());
    let hard = option.legacy || gated(&[Gate::Option, Gate::Skill, Gate::SkillData, Gate::SkillFlag]);
    let any = option.legacy
        || gated(&[Gate::Cond, Gate::Option, Gate::Skill, Gate::SkillFlag, Gate::SkillData, Gate::Node, Gate::Mod, Gate::Mult, Gate::EnemyStat, Gate::EnemyCond]);
    (!any && !excluded, !hard && !excluded)
}

/// The first pass of `LayoutConfigView`: per section, the options matching the search that
/// differ, then the ones shown anyway.
fn visible_sections(primary: &ConfigTab, compare: &ConfigTab, show_all: bool, search: &str) -> Vec<VisibleSection> {
    let search = escape_literal(&search.to_lowercase());
    let has_search = search.chars().any(|c| !c.is_whitespace());
    let matches = |option: &ConfigOption| !has_search || match_or_pattern(&option.label.as_deref().unwrap_or_default().to_lowercase(), &search).unwrap_or(false);
    let mut out = Vec::new();
    for section in section_defs() {
        let mut diffs = Vec::new();
        let mut commons = Vec::new();
        for item in section.items.iter().filter(|i| matches(i.option)) {
            if differs(item.option, primary.input(item.var), compare.input(item.var)) {
                diffs.push((item.var, true));
            } else if item.always_show || (show_all && item.show_with_toggle) {
                commons.push((item.var, false));
            }
        }
        if diffs.is_empty() && commons.is_empty() {
            continue;
        }
        let diff_count = diffs.len();
        diffs.extend(commons);
        let height = SECTION_INNER_PAD + diffs.len() as f32 * ROW_HEIGHT + 8.0;
        out.push(VisibleSection { name: section.name, col: section.col, rows: diffs, diff_count, height, x: 0.0, y: 0.0 });
    }
    out
}

/// `tostring(pVal) ~= tostring(cVal)` of the normalized values.
fn differs(option: &ConfigOption, primary: Option<&ConfigValue>, compare: Option<&ConfigValue>) -> bool {
    let text = |v: Option<ConfigValue>| v.map_or_else(|| "nil".to_string(), |v| v.to_lua_string());
    text(normalize(option, primary)) != text(normalize(option, compare))
}

/// The second pass of `LayoutConfigView`: a section goes into its preferred column when that
/// fits, else into the shortest column. Returns the content height.
fn place_sections(sections: &mut [VisibleSection], width: f32, scrollable_h: f32) -> f32 {
    let max_col = (((width - 10.0) / SECTION_WIDTH).floor() as usize).max(1);
    let mut col_y: Vec<f32> = vec![0.0; max_col.max(sections.iter().map(|s| usize::from(s.col)).max().unwrap_or(1))];
    let mut max_y: f32 = 0.0;
    for section in sections.iter_mut() {
        let preferred = usize::from(section.col);
        let fits = preferred >= 1 && col_y[preferred - 1] + section.height + 28.0 <= scrollable_h && 10.0 + preferred as f32 * SECTION_WIDTH <= width;
        let col = if fits { preferred - 1 } else { (1..max_col).fold(0, |best, c| if col_y[c] < col_y[best] { c } else { best }) };
        section.x = 10.0 + col as f32 * SECTION_WIDTH;
        section.y = col_y[col] + SECTION_GAP;
        col_y[col] += section.height + SECTION_GAP;
        max_y = max_y.max(col_y[col]);
    }
    max_y + SECTION_GAP
}

fn option(var: &str) -> Option<&'static ConfigOption> {
    section_defs().iter().flat_map(|s| &s.items).find(|i| i.var == var).map(|i| i.option)
}

/// The primary build's config set dropdown, enabled with more than one set.
fn primary_set_select(ui: &mut Ui, config: &ConfigTab) -> Option<u32> {
    let title = |id: &u32| config.config_sets.get(id).and_then(|s| s.title.clone()).unwrap_or_else(|| "Default".into());
    let titles: Vec<String> = config.config_set_order.iter().map(title).collect();
    let selected = config.config_set_order.iter().position(|id| *id == config.active_config_set_id);
    ui.add_enabled_ui(config.config_set_order.len() > 1, |ui| crate::widgets::dropdown::Dropdown::new("compare_config_primary_set").width(225.0).fit_entries().show(ui, selected, &titles).chosen)
        .inner
        .map(|i| config.config_set_order[i])
        .filter(|id| *id != config.active_config_set_id)
}

/// `CopyCompareConfig`: every input of the compared build's active set copied over; the
/// open build's other inputs stay.
fn copy_compare_config(primary: &mut BuildState, compare: &ConfigTab) {
    for (var, value) in &compare.active().input {
        primary.doc.config.set_input(var, Some(value.clone()));
    }
    commit(primary);
}

/// `BuildModList` and `buildFlag` after a config change.
fn commit(build: &mut BuildState) {
    build.doc.build_config_mod_list(None);
    build.unsaved = true;
    build.rebuild();
}

fn list(
    ui: &mut Ui,
    rect: Rect,
    side: Side,
    option: &'static ConfigOption,
    var: &str,
    value: Option<&ConfigValue>,
    row_hover: impl FnMut(&egui::Response, usize),
) -> (egui::Response, Option<Option<ConfigValue>>) {
    let selected = value.or(option.list.first().map(|c| &c.val));
    let index = option.list.iter().position(|c| Some(&c.val) == selected);
    let labels: Vec<&str> = option.list.iter().map(|c| c.label.as_str()).collect();
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    let output = crate::widgets::dropdown::Dropdown::new(("compare_config_list", side, var)).width(rect.width()).show_with(&mut child, index, &labels, row_hover);
    let chosen = output.chosen.filter(|i| Some(*i) != index).map(|i| option.list[i].val.clone());
    (output.response, chosen.map(Some))
}

fn control_width(option: &ConfigOption) -> f32 {
    match option.kind {
        Some(OptionKind::Check) => 18.0,
        Some(OptionKind::List) => 150.0,
        _ => 90.0,
    }
}

/// The Lua edit filter of each number edit.
fn number_filter(kind: OptionKind) -> crate::widgets::edit::Filter {
    use crate::widgets::edit::Filter;
    match kind {
        OptionKind::Integer => Filter::SignedDigits,
        OptionKind::Float => Filter::Decimal,
        _ => Filter::Digits,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_modifiers_and_text_options_have_no_rows() {
        assert!(section_defs().iter().all(|s| s.name != "Custom Modifiers"));
        assert!(section_defs().iter().flat_map(|s| &s.items).all(|i| i.option.kind != Some(OptionKind::Text)));
        assert!(section_defs().len() > 3);
    }

    #[test]
    fn eligibility_follows_conditions_and_keywords() {
        let recent = section_defs().iter().flat_map(|s| &s.items).find(|i| i.option.label.as_deref().is_some_and(|l| l.to_lowercase().contains("recently"))).unwrap();
        assert!(!recent.always_show && !recent.show_with_toggle);
        let gated = section_defs().iter().flat_map(|s| &s.items).find(|i| i.option.gate(Gate::Cond).is_some() && !i.option.legacy).unwrap();
        assert!(!gated.always_show);
        let plain = section_defs().iter().flat_map(|s| &s.items).find(|i| i.option.gates.is_empty() && !i.option.legacy).unwrap();
        let label = plain.option.label.as_deref().unwrap_or_default().to_lowercase();
        if !EXCLUDED_KEYWORDS.iter().any(|k| label.contains(k)) {
            assert!(plain.always_show && plain.show_with_toggle);
        }
    }

    #[test]
    fn differing_rows_come_first_and_count() {
        let primary = ConfigTab::new();
        let mut compare = ConfigTab::new();
        let item = section_defs().iter().flat_map(|s| &s.items).find(|i| i.option.kind == Some(OptionKind::Check) && !i.always_show).unwrap();
        compare.set_input(item.var, Some(ConfigValue::Bool(true)));
        let sections = visible_sections(&primary, &compare, false, "");
        let section = sections.iter().find(|s| s.rows.iter().any(|(v, _)| *v == item.var)).expect("differing option shown");
        assert_eq!(section.rows[0], (item.var, true));
        assert_eq!(section.diff_count, 1);
        assert!(section.rows[1..].iter().all(|(_, d)| !d));
    }

    #[test]
    fn unset_and_default_values_do_not_differ() {
        let check = section_defs().iter().flat_map(|s| &s.items).find(|i| i.option.kind == Some(OptionKind::Check)).unwrap();
        assert!(!differs(check.option, None, Some(&ConfigValue::Bool(false))));
        assert!(differs(check.option, None, Some(&ConfigValue::Bool(true))));
    }

    #[test]
    fn search_filters_by_label() {
        let tab = ConfigTab::new();
        let all = visible_sections(&tab, &tab, true, "");
        let some = visible_sections(&tab, &tab, true, "zzzz-not-an-option");
        assert!(!all.is_empty());
        assert!(some.is_empty());
    }

    #[test]
    fn sections_flow_into_the_shortest_column() {
        let section = |col: u8, height: f32| VisibleSection { name: "s", col, rows: Vec::new(), diff_count: 0, height, x: 0.0, y: 0.0 };
        let mut sections = vec![section(1, 100.0), section(1, 500.0), section(2, 50.0)];
        let total = place_sections(&mut sections, 1200.0, 400.0);
        assert_eq!((sections[0].x, sections[0].y), (10.0, SECTION_GAP));
        assert_eq!(sections[1].x, 10.0 + SECTION_WIDTH, "too tall for column 1, so the shortest column");
        assert_eq!(sections[2].x, 10.0, "column 2 is full, so back to the shortest column");
        assert_eq!(total, 500.0 + SECTION_GAP + SECTION_GAP);
    }
}
