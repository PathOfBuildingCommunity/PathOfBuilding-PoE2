//! The side bar: tab buttons, the main skill selectors, the stat list with its breakdown
//! popup, and the warnings.

mod breakdown;
mod stat_list;

use std::rc::Rc;

use eframe::egui::{self, Color32, RichText, Ui};

use super::BuildScreen;
pub use breakdown::SidebarBreakdown;
use breakdown::Hover;
use crate::format::ColorCode;
use crate::settings::Settings;
use crate::stats::stat_rows;
use crate::tabs::TabId;
use crate::tabs::calcs::controls::socket_group_tip;
use crate::tabs::calcs::mouse_button_pressed;
use crate::tabs::skills::{main_skill_heading, main_skill_label, skill_dropdown};
use crate::widgets::dropdown::Dropdown;
use crate::widgets::scroll::Scroll;

pub fn show(ui: &mut Ui, screen: &mut BuildScreen, settings: &Settings) {
    ui.add_space(4.0);
    tab_buttons(ui, screen);
    ui.add_space(6.0);
    main_skill_selectors(ui, screen);
    ui.separator();
    let (rows, _) = stat_rows(&screen.state.stats, &settings.number_format);
    let warnings = if settings.show_warnings { screen.warnings.clone() } else { Vec::new() };
    let list_rect = ui.available_rect_before_wrap();
    let hovered = Scroll::new("stat_box").show(ui, |ui| {
        let hovered = stat_list::show(ui, &rows);
        if !warnings.is_empty() {
            ui.add_space(8.0);
            for line in &warnings {
                ui.label(RichText::new(line).color(ColorCode::Negative.color()).size(14.0));
            }
        }
        hovered
    }).inner;
    let pointer = ui.input(|i| i.pointer.latest_pos());
    let on_list = pointer.is_some_and(|p| list_rect.contains(p)) && ui.ui_contains_pointer();
    let hover = hovered.map(|h| Hover::new(&rows, h, list_rect));
    screen.sidebar_breakdown.update(&screen.state, hover, mouse_button_pressed(ui), on_list, pointer);
}

fn tab_buttons(ui: &mut Ui, screen: &mut BuildScreen) {
    let rows: [&[TabId]; 3] = [
        &[TabId::Import, TabId::Notes, TabId::Config],
        &[TabId::Tree, TabId::Skills, TabId::Items, TabId::Calcs],
        &[TabId::Party, TabId::Compare],
    ];
    for row in rows {
        ui.horizontal(|ui| {
            let font = egui::TextStyle::Button.resolve(ui.style());
            let padding = ui.spacing().button_padding.x * 2.0;
            let text_widths: Vec<f32> = row.iter().map(|t| ui.fonts_mut(|f| f.layout_no_wrap(t.label().into(), font.clone(), Color32::WHITE).size().x) + padding).collect();
            let free = ui.available_width() - ui.spacing().item_spacing.x * (row.len() as f32 - 1.0);
            let extra = ((free - text_widths.iter().sum::<f32>()) / row.len() as f32).max(0.0);
            for (tab, text_width) in row.iter().zip(text_widths) {
                let width = text_width + extra;
                let button = egui::Button::selectable(screen.tab == *tab, tab.label()).wrap_mode(egui::TextWrapMode::Truncate);
                if ui.add_sized([width, 20.0], button).clicked() {
                    screen.set_tab(*tab);
                }
            }
        });
    }
}

/// `RefreshSkillSelectControls`: the main socket group and its active skill.
fn main_skill_selectors(ui: &mut Ui, screen: &mut BuildScreen) {
    ui.label(main_skill_heading(&screen.state));
    let groups = screen.state.calc.socket_groups();
    let main = screen.state.main_socket_group();
    let width = ui.available_width();
    if groups.is_empty() {
        Dropdown::new("main_socket_group").width(width).fit_entries_up_to(500.0).show(ui, Some(0), &["<No skills added yet>"]);
        return;
    }
    let labels: Vec<String> = groups.iter().map(|g| g.borrow().display_label.clone().unwrap_or_else(|| "?".into())).collect();
    let selected = main.checked_sub(1);
    let output = Dropdown::new("main_socket_group").width(width).fit_entries_up_to(500.0).show_with(ui, selected, &labels, |r, i| socket_group_tip(&screen.state, r, i));
    if let Some(selected) = selected.filter(|_| output.response.hovered()) {
        socket_group_tip(&screen.state, &output.response, selected);
    }
    let chosen_group = output.chosen.map(|i| i + 1).filter(|i| *i != main);
    let Some(group) = groups.get(main.saturating_sub(1)) else { return };
    let (skills, current) = {
        let g = group.borrow();
        let skills: Vec<String> = g
            .display_skill_list
            .iter()
            .flatten()
            .filter_map(|w| w.upgrade())
            .map(|s| main_skill_label(Rc::as_ref(&s)))
            .collect();
        (skills, g.main_active_skill.unwrap_or(1.0) as usize)
    };
    let chosen_skill = skill_dropdown(ui, "main_active_skill", &skills, current, width);
    if let Some(i) = chosen_group {
        screen.state.set_main_socket_group(i);
    }
    if let Some(i) = chosen_skill {
        screen.state.set_main_active_skill(main, i);
    }
    if let Some(drop) = screen.skills_tab.main_skill_ui(ui, &mut screen.state) {
        screen.items_tab.equip_in_set(drop.item, drop.set_id, drop.second);
    }
}
