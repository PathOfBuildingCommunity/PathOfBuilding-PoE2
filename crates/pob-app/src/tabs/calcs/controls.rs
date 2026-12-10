//! The widgets of the skill selection section, placed in their cells like the Lua controls
//! (`x + 4`, vertically centred on the row).

use eframe::egui::{self, Rect, Response, Ui, pos2, vec2};

use super::sections::Control;
use crate::build::state::BuildState;
use crate::tabs::skills::{ensure_display_skills, group_tooltip, hover_tip};
use crate::build::spectre_library::lists::Library;
use crate::build::spectre_library::request_open;
use super::selectors::{Action, BUFF_MODES, DropDown, MODE_TOOLTIP, Selectors};

/// Edit buffers of the numeric boxes, kept while the user types.
#[derive(Default)]
pub struct EditBuffers {
    pub stage_count: Option<String>,
    pub mine_count: Option<String>,
}

/// The tooltip of a socket group dropdown row (0-based), shown beside its response.
pub type GroupTip<'a> = dyn Fn(&Response, usize) + 'a;

/// `maxDroppedWidth` of the Compare tab's calcs socket group dropdowns
/// (`primCalcsSocketGroup`, `cmpCalcsSocketGroup`).
pub const COMPARE_GROUP_LIST_MAX: f32 = 400.0;

/// Draws the control of one cell; returns the change the user made, if any. The socket
/// group list fits its entries up to `group_list_max` (the default maximum when `None`).
#[allow(clippy::too_many_arguments)]
pub fn control_ui(ui: &mut Ui, control: Control, cell: Rect, sel: &Selectors, mode: &str, show_minion: bool, edits: &mut EditBuffers, group_list_max: Option<f32>) -> Option<Action> {
    control_ui_with_tips(ui, control, cell, sel, mode, show_minion, edits, &|_, _| {}, group_list_max)
}

/// [`control_ui`] with `controls.mainSocketGroup.tooltipFunc`.
#[allow(clippy::too_many_arguments)]
pub fn control_ui_with_tips(
    ui: &mut Ui,
    control: Control,
    cell: Rect,
    sel: &Selectors,
    mode: &str,
    show_minion: bool,
    edits: &mut EditBuffers,
    group_tip: &GroupTip,
    group_list_max: Option<f32>,
) -> Option<Action> {
    let at = |width: f32| Rect::from_min_size(pos2(cell.min.x + 4.0, cell.min.y - 1.0), vec2(width, 20.0));
    match control {
        Control::MainSocketGroup => {
            let dropdown = crate::widgets::dropdown::Dropdown::new("calcs_socket_group");
            let dropdown = match group_list_max {
                Some(max) => dropdown.fit_entries_up_to(max),
                None => dropdown.fit_entries(),
            };
            drop_down_with_tips(ui, at(300.0), dropdown, &sel.socket_group, group_tip).map(Action::SocketGroup)
        }
        Control::MainSkill => drop_down(ui, at(300.0), "calcs_main_skill", sel.main_skill.as_ref()?).map(Action::MainSkill),
        Control::StatSet => drop_down(ui, at(300.0), "calcs_stat_set", sel.stat_set.as_ref()?).map(Action::StatSet),
        Control::SkillPart => None,
        Control::StageCount => number_box(ui, at(52.0), sel.stage_count.as_ref()?, &mut edits.stage_count).map(Action::StageCount),
        Control::MineCount => number_box(ui, at(52.0), sel.mine_count.as_ref()?, &mut edits.mine_count).map(Action::MineCount),
        Control::ShowMinion => {
            let mut state = show_minion;
            let response = ui.put(at(18.0), egui::Checkbox::without_text(&mut state)).on_hover_text("Show stats for the minion instead of the player.");
            response.changed().then_some(Action::ShowMinion(state))
        }
        Control::Minion => {
            let index = drop_down(ui, at(160.0), "calcs_minion", sel.minion.as_ref()?)?;
            let choice = sel.minion_choices.get(index - 1)?.clone();
            let label = sel.minion.as_ref()?.list.get(index - 1)?.clone();
            Some(Action::Minion(choice, label))
        }
        Control::SpectreLibrary | Control::BeastLibrary => {
            let shown = if control == Control::SpectreLibrary { sel.spectre_library } else { sel.beast_library };
            let (text, library) = if control == Control::SpectreLibrary { ("Manage Spectres...", Library::Spectre) } else { ("Manage Beasts...", Library::Beast) };
            if shown && ui.put(at(120.0), egui::Button::new(text).small().wrap_mode(egui::TextWrapMode::Extend)).clicked() {
                request_open(ui.ctx(), library);
            }
            None
        }
        Control::MinionSkill => drop_down(ui, at(200.0), "calcs_minion_skill", sel.minion_skill.as_ref()?).map(Action::MinionSkill),
        Control::MinionSkillStatSet => drop_down(ui, at(200.0), "calcs_minion_stat_set", sel.minion_skill_stat_set.as_ref()?).map(Action::MinionSkillStatSet),
        Control::Mode => {
            let selected = BUFF_MODES.iter().position(|(_, m)| *m == mode);
            let labels: Vec<&str> = BUFF_MODES.iter().map(|(l, _)| *l).collect();
            let mut chosen = None;
            ui.put(at(130.0), |ui: &mut Ui| {
                let output = crate::widgets::dropdown::Dropdown::new("calcs_mode").width(120.0).show(ui, selected, &labels);
                chosen = output.chosen.map(|i| Action::Mode(BUFF_MODES[i].1));
                output.response.on_hover_text(MODE_TOOLTIP)
            });
            chosen
        }
    }
}

/// `controls.mainSocketGroup.tooltipFunc`: `AddSocketGroupTooltip` for the group (0-based)
/// a dropdown row or box shows.
pub(crate) fn socket_group_tip(build: &BuildState, response: &Response, index: usize) {
    let Some(group) = build.calc.socket_groups().get(index).cloned() else { return };
    ensure_display_skills(build, &group);
    let tip = group_tooltip(build, &group.borrow());
    if !tip.lines.is_empty() {
        hover_tip(response, &tip);
    }
}

/// A drop-down; returns the chosen entry (1-based) when it changes.
fn drop_down(ui: &mut Ui, rect: Rect, id: &str, list: &DropDown) -> Option<usize> {
    drop_down_with_tips(ui, rect, crate::widgets::dropdown::Dropdown::new(id), list, &|_, _| {})
}

/// A drop-down whose rows, and the closed box (its selected row), have tooltips.
fn drop_down_with_tips(ui: &mut Ui, rect: Rect, dropdown: crate::widgets::dropdown::Dropdown, list: &DropDown, tip: &GroupTip) -> Option<usize> {
    let mut chosen = None;
    ui.put(rect, |ui: &mut Ui| {
        ui.add_enabled_ui(list.enabled, |ui| {
            let selected = list.sel.checked_sub(1);
            let output = dropdown.width(rect.width()).show_with(ui, selected, &list.list, |response, index| tip(response, index));
            if let Some(selected) = selected.filter(|_| output.response.hovered()) {
                tip(&output.response, selected);
            }
            chosen = output.chosen.map(|i| i + 1).filter(|i| *i != list.sel);
            output.response
        })
        .inner
    });
    chosen
}

/// A digits-only edit box (`"%D"` filter); returns the new number (`None` when empty) on change.
fn number_box(ui: &mut Ui, rect: Rect, value: &str, buffer: &mut Option<String>) -> Option<Option<f64>> {
    let text = buffer.get_or_insert_with(|| value.to_string());
    let response = ui.put(rect, crate::widgets::edit::Edit::number(text, crate::widgets::edit::Filter::Digits).width(rect.width()));
    if response.changed() {
        return Some(text.parse().ok());
    }
    if !response.has_focus() {
        *buffer = None;
    }
    None
}
