//! The top bar: navigation, saving, the point counter, level and class selection.


use eframe::egui::{self, Ui};

use super::{BuildAction, BuildScreen, ExitMode, save_as::SaveAsPopup};
use crate::format::{colored_job, plain_text};

/// The widest the build name is drawn before it is cut.
const NAME_LIMIT: f32 = 203.0;

pub fn show(ui: &mut Ui, screen: &mut BuildScreen) -> Option<BuildAction> {
    let mut action = None;
    ui.horizontal_centered(|ui| {
        if ui.button("<< Back").clicked() && screen.can_exit(ExitMode::List) {
            action = Some(BuildAction::Back);
        }
        let can_save = screen.state.file_path.is_none() || screen.state.unsaved;
        if ui.add_enabled(can_save, egui::Button::new("Save")).clicked() {
            screen.save();
        }
        if ui.button("Save As").clicked() {
            screen.save_as = Some(SaveAsPopup::new(&screen.state));
        }
        build_name(ui, screen);
        ui.separator();
        point_display(ui, screen);
        ui.separator();
        level_controls(ui, screen);
        class_controls(ui, screen);
        screen.loadouts.ui(ui, &mut screen.state);
    });
    action
}

/// The build name label, cut to `NAME_LIMIT`; hovering shows the name with its folder, or
/// the whole name when it is cut (`controls.buildName.Draw`).
fn build_name(ui: &mut Ui, screen: &BuildScreen) {
    let state = &screen.state;
    let text = format!("Current build:  {}{}", state.name, if state.unsaved { " (Unsaved)" } else { "" });
    let font = egui::TextStyle::Body.resolve(ui.style());
    let width = ui.fonts_mut(|f| f.layout_no_wrap(state.name.clone(), font, egui::Color32::WHITE).size().x);
    let response = ui.scope(|ui| {
        ui.set_max_width(NAME_LIMIT + 98.0);
        ui.add(egui::Label::new(text).truncate())
    });
    let tip = match state.sub_path.as_str() {
        "" if width > NAME_LIMIT => state.name.clone(),
        "" => return,
        sub_path => format!("{sub_path}{}", state.name),
    };
    response.inner.on_hover_text(tip);
}

/// The used/available points; clicking cycles the weapon set allocation mode.
fn point_display(ui: &mut Ui, screen: &mut BuildScreen) {
    let job = colored_job(&screen.progress.point_display, egui::FontId::monospace(14.0), egui::Color32::WHITE);
    let response = ui.add(egui::Label::new(job).sense(egui::Sense::click())).on_hover_text(plain_text(&screen.progress.tooltip));
    if response.clicked() {
        let mode = screen.state.spec().alloc_mode;
        screen.state.spec_mut().alloc_mode = (mode + 1) % 3;
    }
}

fn level_controls(ui: &mut Ui, screen: &mut BuildScreen) {
    let auto = screen.state.doc.build.character_level_auto_mode;
    let mode_label = if auto { "Auto" } else { "Manual" };
    let tip = "Toggle between automatically calculating the character level from the number of allocated points and entering it manually.";
    if ui.button(mode_label).on_hover_text(tip).clicked() {
        screen.state.doc.build.character_level_auto_mode = !auto;
        screen.state.unsaved = true;
        screen.refresh();
    }
    let edit = crate::widgets::edit::Edit::number(&mut screen.level_text, crate::widgets::edit::Filter::Digits).prompt("Level").width(106.0).limit(3);
    let level = screen.state.doc.build.character_level;
    let response = ui.add(edit).on_hover_ui(|ui| experience_tooltip(ui, level));
    if response.lost_focus() {
        screen.level_text = format!("{}", screen.state.doc.build.character_level as i64);
    }
    if !response.changed() {
        return;
    }
    // The Lua changeFunc: any edit sets the level (clamped to 1..100) and switches to Manual.
    let level = pob_build::lua::lua_tonumber(&screen.level_text).unwrap_or(1.0).clamp(1.0, 100.0);
    screen.state.doc.build.character_level_auto_mode = false;
    if level == screen.state.doc.build.character_level && !auto {
        return;
    }
    screen.state.doc.build.character_level = level;
    screen.level_shown = level;
    screen.state.unsaved = true;
    screen.state.rebuild();
}

/// `controls.characterLevel.tooltipFunc`: the experience multiplier against each monster
/// level.
fn experience_tooltip(ui: &mut Ui, level: f64) {
    ui.label(egui::RichText::new("Experience multiplier:").size(16.0));
    for line in pob_data::global().experience_multipliers(level) {
        ui.label(egui::RichText::new(line.line()).size(14.0));
    }
}

fn class_controls(ui: &mut Ui, screen: &mut BuildScreen) {
    let (tree, class_id, ascend_id) = {
        let spec = screen.state.spec();
        (spec.tree.clone(), spec.cur_class_id, spec.cur_ascend_class_id.unwrap_or(0))
    };
    let Some(class) = class_id.and_then(|id| tree.class(id)) else { return };
    let classes = class_order(&tree);
    let class_ids: Vec<_> = classes.iter().map(|(id, _)| *id).collect();
    let class_names: Vec<&str> = classes.iter().map(|(_, name)| *name).collect();
    let selected_class = class_ids.iter().position(|id| Some(*id) == class_id);
    let chosen_class = crate::widgets::dropdown::Dropdown::new("class_select").show(ui, selected_class, &class_names).chosen.map(|i| class_ids[i]).filter(|id| Some(*id) != class_id);
    let ascend_name = class.ascendancy(ascend_id).map_or("None", |a| a.name.as_str()).to_string();
    let ascend_names: Vec<&str> = class.ascendancies.iter().map(|a| a.name.as_str()).collect();
    let chosen_ascend = crate::widgets::dropdown::Dropdown::new("ascend_select").fit_entries().selected_text(ascend_name).show(ui, Some(ascend_id), &ascend_names).chosen.filter(|i| *i != ascend_id);
    if let Some(id) = chosen_class {
        screen.pending_class = Some(id);
    }
    if let Some(i) = chosen_ascend {
        screen.state.push_undo();
        screen.state.spec_mut().select_ascend_class(i);
        screen.state.modified();
    }
}

/// `UpdateClassDropdowns`: the classes sorted by name.
pub fn class_order(tree: &pob_tree::PassiveTree) -> Vec<(u32, &str)> {
    let mut classes: Vec<(u32, &str)> = tree.classes.iter().map(|(id, c)| (*id, c.name.as_str())).collect();
    classes.sort_by(|a, b| a.1.as_bytes().cmp(b.1.as_bytes()));
    classes
}

/// `buildMode` class change: switching keeps the tree when it is connected to (or can be
/// connected to) the new class's start, otherwise asks before resetting it.
pub fn class_change_popup(ctx: &egui::Context, screen: &mut BuildScreen) {
    let Some(class_id) = screen.pending_class else { return };
    let used = screen.state.spec().count_alloc_nodes().used;
    let connected = used == 0 || screen.state.spec_mut().is_class_connected(class_id);
    if connected {
        screen.pending_class = None;
        change_class(screen, class_id);
        return;
    }
    let name = screen.state.spec().tree.class(class_id).map(|c| c.name.clone()).unwrap_or_default();
    let mut close = false;
    crate::build_list::modal(ctx, "Class Change", |ui| {
        ui.label(format!(
            "Changing class to {name} will reset your passive tree.\nThis can be avoided by connecting one of the {name} starting nodes to your tree."
        ));
        ui.horizontal(|ui| {
            if ui.button("Continue").clicked() || crate::widgets::popup::enter(ui) {
                change_class(screen, class_id);
                close = true;
            }
            if ui.button("Connect Path").clicked() {
                screen.state.push_undo();
                if screen.state.spec_mut().connect_to_class(class_id) {
                    screen.state.spec_mut().select_class(class_id);
                }
                screen.state.modified();
                close = true;
            }
            if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                close = true;
            }
        });
    });
    if close {
        screen.pending_class = None;
    }
}

fn change_class(screen: &mut BuildScreen, class_id: u32) {
    screen.state.push_undo();
    screen.state.spec_mut().select_class(class_id);
    screen.state.modified();
}

#[cfg(test)]
mod tests {
    use pob_oracle::Oracle;

    #[test]
    fn class_order_matches_update_class_dropdowns() {
        let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
        oracle.new_build().expect("new build");
        let lua: Vec<String> = serde_json::from_value(
            oracle
                .eval_json("build:UpdateClassDropdowns(); local out = { }; for i, c in ipairs(build.controls.classDrop.list) do out[i] = c.label end; return out")
                .expect("class list"),
        )
        .unwrap();
        let tree = pob_engine::passive_tree(pob_engine::LATEST_TREE_VERSION).expect("tree");
        let rust: Vec<&str> = super::class_order(&tree).into_iter().map(|(_, name)| name).collect();
        assert_eq!(rust, lua);
    }
}
