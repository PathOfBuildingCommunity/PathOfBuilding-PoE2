//! The "Socket Groups" list (`SkillListControl.lua`): selection, the New / Delete /
//! Delete All buttons and the Delete key, Ctrl+click toggles, the main group, drag
//! reordering, the item slot icons and the group tooltips.

use std::collections::HashMap;
use std::sync::OnceLock;

use eframe::egui::{self, Color32, Sense, TextureHandle, Ui, vec2};
use pob_calc::model::CalcBuild;

use super::context::ensure_display_skills;
use super::group_tooltip::group_tooltip;
use super::tooltip::hover_tip;
use crate::build::state::BuildState;
use crate::format::{ColorCode, colored_job};
use crate::widgets::list::{self, List};

/// What the list asks the tab to do.
pub enum ListAction {
    Select(usize),
    New,
    Delete(usize),
    DeleteAll,
    ToggleEnabled(usize),
    ToggleFullDps(usize),
    SetMain(usize),
    Move(usize, usize),
}

/// `slot_map`: the icon of each item slot a group can come from.
const SLOT_ICONS: [(&str, &str); 17] = [
    ("Weapon 1", "icon_weapon.png"),
    ("Weapon 2", "icon_weapon_2.png"),
    ("Weapon 1 Swap", "icon_weapon_swap.png"),
    ("Weapon 2 Swap", "icon_weapon_2_swap.png"),
    ("Bow", "icon_bow.png"),
    ("Quiver", "icon_quiver.png"),
    ("Shield", "icon_shield.png"),
    ("Shield Swap", "icon_shield_swap.png"),
    ("Helmet", "icon_helmet.png"),
    ("Body Armour", "icon_body_armour.png"),
    ("Gloves", "icon_gloves.png"),
    ("Boots", "icon_boots.png"),
    ("Amulet", "icon_amulet.png"),
    ("Ring 1", "icon_ring_left.png"),
    ("Ring 2", "icon_ring_right.png"),
    ("Ring 3", "icon_ring_right.png"),
    ("Belt", "icon_belt.png"),
];
const ICON_SIZE: f32 = 16.0;

/// Confirmation dialogs of the list.
pub enum Confirm {
    Delete(usize, String),
    DeleteAll,
    Message(&'static str, &'static str),
}

pub fn show(ui: &mut Ui, build: &BuildState, selected: Option<usize>) -> Option<ListAction> {
    let groups = build.calc.socket_groups();
    let mut action = None;
    ui.horizontal(|ui| {
        ui.label("Socket Groups:");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let deletable = selected.and_then(|i| groups.get(i)).is_some_and(|g| g.borrow().source.is_none());
            if ui.add_enabled(deletable, egui::Button::new("Delete")).clicked() {
                action = selected.map(ListAction::Delete);
            }
            if ui.add_enabled(!groups.is_empty(), egui::Button::new("Delete All")).clicked() {
                action = Some(ListAction::DeleteAll);
            }
            if ui.button("New").clicked() {
                action = Some(ListAction::New);
            }
        });
    });
    let main = build.main_socket_group();
    let list = List::new(ui, "socket_group_list");
    let keys = list.keys(ui, selected, groups.len());
    if let Some(index) = keys.select {
        action = Some(ListAction::Select(index));
    }
    if keys.delete {
        action = selected.map(ListAction::Delete).or(action);
    }
    let frame = list::frame(list.has_focus(ui.ctx()), false).show(ui, |ui| {
        ui.set_width(356.0);
        egui::ScrollArea::vertical().id_salt("socket_group_list").max_height(300.0).min_scrolled_height(300.0).auto_shrink([false, false]).show(ui, |ui| {
            for (index, group) in groups.iter().enumerate() {
                let label = row_label(&group.borrow(), main == index + 1);
                if let Some(a) = row(ui, &list, build, group, index, selected == Some(index), &label) {
                    action = Some(a);
                }
            }
        });
    });
    list.finish(ui, frame.response.rect);
    action
}

/// `GetRowValue`: the label with its disabled, main and Full DPS markers.
fn row_label(group: &pob_calc::model::SocketGroup, is_main: bool) -> String {
    let mut label = group.display_label.clone().unwrap_or_else(|| "?".into());
    if !group.enabled {
        let colour = if is_main { "" } else { "^x7F7F7F" };
        label = format!("{colour}{label} (Disabled)");
    }
    if is_main {
        let active = if group.enabled { " (Active)" } else { " (Forced Active)" };
        label.push_str(&format!("{}{active}", ColorCode::Relic.escape()));
    }
    if group.include_in_full_dps {
        label.push_str(&format!("{} (FullDPS)", ColorCode::Custom.escape()));
    }
    label
}

fn row(ui: &mut Ui, list: &List, build: &BuildState, group: &pob_calc::model::GroupRef, index: usize, selected: bool, label: &str) -> Option<ListAction> {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::click_and_drag());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if selected {
        ui.painter().rect_filled(rect, 0.0, Color32::from_gray(60));
    } else if response.hovered() {
        ui.painter().rect_filled(rect, 0.0, Color32::from_gray(35));
    }
    let mut text_x = rect.left() + 4.0;
    if let Some(icon) = row_icon(&build.calc, group.borrow().slot.as_deref()).and_then(|name| slot_icon(ui.ctx(), name)) {
        let icon_rect = egui::Rect::from_min_size(egui::pos2(text_x, rect.center().y - ICON_SIZE / 2.0), vec2(ICON_SIZE, ICON_SIZE));
        ui.painter().image(icon.id(), icon_rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
        text_x += ICON_SIZE + 2.0;
    }
    let job = colored_job(label, egui::FontId::proportional(14.0), Color32::WHITE);
    let galley = ui.painter().layout_job(job);
    ui.painter().with_clip_rect(rect).galley(egui::pos2(text_x, rect.center().y - galley.size().y / 2.0), galley, Color32::WHITE);
    list.row(&response, index);
    if let Some((from, to)) = list.reorder_row(ui, &response, index) {
        return Some(ListAction::Move(from, to));
    }
    if response.hovered() && crate::links::wiki_key_released(ui.ctx()) {
        open_first_gem_wiki(&group.borrow());
    }
    if response.hovered() && !response.dragged() {
        ensure_display_skills(build, group);
        let tip = group_tooltip(build, &group.borrow());
        if !tip.lines.is_empty() {
            hover_tip(&response, &tip);
        }
    }
    let ctrl = ui.input(|i| i.modifiers.command);
    if response.secondary_clicked() {
        return Some(if ctrl { ListAction::ToggleFullDps(index) } else { ListAction::SetMain(index) });
    }
    if response.clicked() {
        return Some(if ctrl { ListAction::ToggleEnabled(index) } else { ListAction::Select(index) });
    }
    if response.drag_started() {
        return Some(ListAction::Select(index));
    }
    None
}

/// `OnHoverKeyUp` F1: the wiki page of the group's first gem, or of the skill an item or
/// passive grants.
fn open_first_gem_wiki(group: &pob_calc::model::SocketGroup) {
    let Some(gem) = group.gem_list.first() else { return };
    let gem = gem.borrow();
    if let Some(data) = gem.gem_data {
        crate::links::open_gem_wiki(&data.name, data.tags.contains("support"));
        return;
    }
    if let Some(effect) = gem.effect() {
        crate::links::open_wiki(&effect.name);
    }
}

/// `GetRowIcon`: the group's slot, with bows, quivers and shields shown as such.
fn row_icon(calc: &CalcBuild, slot: Option<&str>) -> Option<&'static str> {
    let slot = slot?;
    let item_type = |name: &str| calc.items_tab.slot_item(name).map(|i| i.item_type.clone()).unwrap_or_default();
    let shown = match slot {
        "Weapon 1" | "Weapon 1 Swap" if item_type(slot) == "Bow" => format!("Bow{}", &slot[8..]),
        "Weapon 2" | "Weapon 2 Swap" if matches!(item_type(slot).as_str(), "Quiver" | "Shield") => format!("{}{}", item_type(slot), &slot[8..]),
        _ => slot.to_string(),
    };
    SLOT_ICONS.iter().find(|(name, _)| *name == shown).map(|(name, _)| *name)
}

/// The slot icons, loaded on first use from `Assets/`.
fn slot_icon(ctx: &egui::Context, slot: &str) -> Option<TextureHandle> {
    static ICONS: OnceLock<HashMap<&'static str, TextureHandle>> = OnceLock::new();
    let icons = ICONS.get_or_init(|| {
        let load = |file: &str| {
            let image = image::open(pob_data::paths::ui_asset(file)).ok()?.to_rgba8();
            let size = [image.width() as usize, image.height() as usize];
            Some(ctx.load_texture(file, egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()), egui::TextureOptions::LINEAR))
        };
        SLOT_ICONS.iter().filter_map(|(slot, file)| Some((*slot, load(file)?))).collect()
    });
    icons.get(slot).cloned()
}

/// The confirmation popups. Returns the confirmed action.
pub fn confirm_popup(ctx: &egui::Context, confirm: &mut Option<Confirm>) -> Option<ListAction> {
    let current = confirm.as_ref()?;
    let mut result = None;
    let mut close = false;
    let (title, text, button) = match current {
        Confirm::Delete(_, label) => ("Delete Socket Group", format!("Are you sure you want to delete '{label}'?"), Some("Delete")),
        Confirm::DeleteAll => ("Delete All", "Are you sure you want to delete all socket groups in this build?".to_string(), Some("Delete")),
        Confirm::Message(title, text) => (*title, text.to_string(), None),
    };
    crate::build_list::modal(ctx, title, |ui| {
        ui.label(text);
        ui.horizontal(|ui| {
            if let Some(button) = button {
                if ui.button(button).clicked() || crate::widgets::popup::enter(ui) {
                    result = match current {
                        Confirm::Delete(index, _) => Some(ListAction::Delete(*index)),
                        _ => Some(ListAction::DeleteAll),
                    };
                    close = true;
                }
                if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                    close = true;
                }
            } else if ui.button("Ok").clicked() || crate::widgets::popup::enter(ui) || crate::widgets::popup::escape(ui) {
                close = true;
            }
        });
    });
    if close {
        *confirm = None;
    }
    result
}
