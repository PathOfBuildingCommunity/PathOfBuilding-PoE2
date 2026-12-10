//! The Spectre and Beast Library popup (`buildMode:OpenSpectreLibrary`): the build's list,
//! the searchable list of available monsters, and the stats of the selected one. Opened
//! from the side bar and the Calcs tab through [`request_open`].

pub mod lists;
#[cfg(test)]
mod tests;

use eframe::egui::{self, Color32, FontId, Sense, Ui, vec2};

use self::lists::{CATEGORIES, DEFAULT_GEM_LEVEL, Library, SEARCH_MODES, SORT_LABELS, SourceFilter, filter_list, minion_stats, minion_tooltip, source_list, sort_list, spawn_tooltip};
use crate::build::state::BuildState;
use crate::format::{ColorCode, colored_job};
use crate::widgets::list::{self, List, drag_text};

const ROW_HEIGHT: f32 = 16.0;
const LIST_WIDTH: f32 = 210.0;
/// The monster category boxes: 26 wide, 37 apart.
const CATEGORY_SIZE: f32 = 26.0;
const CATEGORY_GAP: f32 = 11.0;

/// Asks the build screen to open the library.
pub fn request_open(ctx: &egui::Context, library: Library) {
    ctx.data_mut(|d| d.insert_temp(request_id(), Some(library)));
}

/// The library asked for this frame, if any.
pub fn take_request(ctx: &egui::Context) -> Option<Library> {
    ctx.data_mut(|d| d.remove_temp::<Option<Library>>(request_id())).flatten()
}

fn request_id() -> egui::Id {
    egui::Id::unique("pob_spectre_library_request")
}

/// The library's lists; the available list's rows drag into the build's list
/// (`dragTargetList = { dest }`).
struct Lists {
    dest: List,
    source: List,
    spawns: List,
}

pub struct SpectreLibrary {
    library: Library,
    /// The build's list being edited.
    dest: Vec<String>,
    dest_sel: Option<usize>,
    filter: SourceFilter,
    unfiltered: Vec<String>,
    shown: Vec<String>,
    source_sel: Option<String>,
    search: String,
    search_mode: usize,
    sort: usize,
    /// `lastSelectedMinion`.
    selected: Option<String>,
    gem_level: String,
    spawn_sel: Option<usize>,
}

pub enum Outcome {
    Open,
    Cancel,
    Save,
}

impl SpectreLibrary {
    pub fn new(build: &BuildState, library: Library) -> Self {
        let dest = match library {
            Library::Spectre => build.doc.build.spectres.clone(),
            Library::Beast => build.doc.build.beasts.clone(),
        };
        let filter = SourceFilter::default();
        let unfiltered = source_list(library, &filter);
        let mut library = Self {
            library,
            dest,
            dest_sel: None,
            filter,
            unfiltered,
            shown: Vec::new(),
            source_sel: None,
            search: String::new(),
            search_mode: 0,
            sort: 0,
            selected: None,
            gem_level: pob_core::lua_fmt::num_to_string(DEFAULT_GEM_LEVEL),
            spawn_sel: None,
        };
        library.refilter();
        library
    }

    /// The edited list goes into the build on Save.
    pub fn apply(self, build: &mut BuildState) {
        match self.library {
            Library::Spectre => build.doc.build.spectres = self.dest,
            Library::Beast => build.doc.build.beasts = self.dest,
        }
        build.unsaved = true;
        build.rebuild();
    }

    pub fn show(&mut self, ctx: &egui::Context) -> Outcome {
        let mut outcome = Outcome::Open;
        let title = format!("{} Library", if self.library == Library::Beast { "Beast" } else { "Spectre" });
        crate::build_list::modal(ctx, &title, |ui| {
            ui.set_width(720.0);
            let lists = Lists { dest: List::new(ui, "spectre_library_dest"), source: List::new(ui, "spectre_library_source"), spawns: List::new(ui, "spectre_library_spawns") };
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| self.dest_list(ui, &lists));
                ui.add_space(10.0);
                ui.vertical(|ui| self.source_column(ui, &lists));
                ui.add_space(10.0);
                ui.vertical(|ui| self.stats_panel(ui, &lists));
            });
            ui.add_space(8.0);
            let gem = if self.library == Library::Beast { "Companion" } else { "Raise Spectre" };
            ui.vertical_centered(|ui| {
                ui.label(format!("{} in your Library must be assigned to an active", self.library.plural()));
                ui.label(format!("{gem} gem for their buffs and curses to activate"));
                ui.horizontal(|ui| {
                    ui.add_space(250.0);
                    if ui.add_sized([80.0, 20.0], egui::Button::new("Save")).clicked() {
                        outcome = Outcome::Save;
                    }
                    if ui.add_sized([80.0, 20.0], egui::Button::new("Cancel")).clicked() || crate::widgets::popup::escape(ui) {
                        outcome = Outcome::Cancel;
                    }
                });
            });
        });
        outcome
    }

    fn refilter(&mut self) {
        self.shown = filter_list(&self.unfiltered, &self.search, self.search_mode);
        sort_list(&mut self.shown, self.sort, self.library.companion());
    }

    fn select(&mut self, id: &str) {
        self.selected = Some(id.to_string());
    }

    /// "Spectres in Build:" with Remove, drops from the available list, drag reorder and
    /// Delete.
    fn dest_list(&mut self, ui: &mut Ui, lists: &Lists) {
        ui.set_width(LIST_WIDTH + 6.0);
        ui.add_space(40.0);
        ui.horizontal(|ui| {
            ui.label(format!("{} in Build:", self.library.plural()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add_enabled(self.dest_sel.is_some(), egui::Button::new("Remove")).clicked() {
                    self.remove_selected();
                }
            });
        });
        let keys = lists.dest.keys(ui, self.dest_sel, self.dest.len());
        if let Some(index) = keys.select {
            self.dest_sel = Some(index);
            self.selected = Some(self.dest[index].clone());
        }
        if keys.delete {
            self.remove_selected();
        }
        let incoming = lists.source.dragged_row(ui.ctx()).and_then(|i| self.shown.get(i)).filter(|id| !self.dest.contains(id)).cloned();
        let mut clicked = None;
        let mut moved = None;
        let mut dropped = None;
        let frame = list_frame(ui, &lists.dest, "spectre_library_dest", 270.0, incoming.is_some(), |ui| {
            for (index, id) in self.dest.iter().enumerate() {
                let response = minion_row(ui, id, self.dest_sel == Some(index), self.library.companion());
                lists.dest.row(&response, index);
                moved = moved.or(lists.dest.reorder_row(ui, &response, index));
                if incoming.is_some()
                    && let Some((_, before)) = lists.source.dropped_on_row(ui, &response, index)
                {
                    dropped = Some(before);
                }
                if response.clicked() || response.drag_started() {
                    clicked = Some(index);
                }
            }
        });
        if let Some(index) = clicked {
            self.dest_sel = Some(index);
            let id = self.dest[index].clone();
            self.select(&id);
        }
        if let Some((from, to)) = moved {
            list::apply_reorder(&mut self.dest, from, to);
            self.dest_sel = Some(to);
        }
        if incoming.is_some() && lists.source.dropped_on(&frame).is_some() {
            dropped = Some(self.dest.len());
        }
        if let (Some(id), Some(before)) = (incoming, dropped) {
            self.dest.insert(before.min(self.dest.len()), id);
        }
    }

    fn remove_selected(&mut self) {
        let Some(index) = self.dest_sel.take() else { return };
        if index < self.dest.len() {
            self.dest.remove(index);
        }
    }

    /// Sort, search and "Available Spectres:" with Add, then the category filters.
    fn source_column(&mut self, ui: &mut Ui, lists: &Lists) {
        ui.set_width(LIST_WIDTH + 6.0);
        let mut changed = false;
        changed |= crate::widgets::dropdown::Dropdown::new("spectre_library_sort").width(LIST_WIDTH - 8.0).show_index(ui, &mut self.sort, &SORT_LABELS).changed();
        ui.horizontal(|ui| {
            changed |= ui.add(crate::widgets::edit::Edit::singleline(&mut self.search).hint("Search").width(140.0).clearable()).changed();
            changed |= crate::widgets::dropdown::Dropdown::new("spectre_library_search_mode").width(52.0).show_index(ui, &mut self.search_mode, &SEARCH_MODES).changed();
        });
        ui.horizontal(|ui| {
            ui.label(format!("Available {}:", self.library.plural()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let addable = self.source_sel.as_ref().is_some_and(|id| !self.dest.contains(id));
                if ui.add_enabled(addable, egui::Button::new("Add")).clicked() {
                    self.add_selected();
                }
            });
        });
        let selected = self.source_sel.as_ref().and_then(|id| self.shown.iter().position(|s| s == id));
        let mut clicked = lists.source.keys(ui, selected, self.shown.len()).select.map(|i| self.shown[i].clone());
        let mut add = false;
        list_frame(ui, &lists.source, "spectre_library_source", 230.0, false, |ui| {
            for (index, id) in self.shown.iter().enumerate() {
                let response = minion_row(ui, id, self.source_sel.as_ref() == Some(id), self.library.companion());
                lists.source.row(&response, index);
                lists.source.drag_source(&response, index);
                drag_text(&response, format!("^7{}", minion_name(id)), None);
                if response.clicked() || response.drag_started() {
                    clicked = Some(id.clone());
                }
                if response.double_clicked() {
                    clicked = Some(id.clone());
                    add = true;
                }
            }
        });
        if let Some(id) = clicked {
            self.select(&id);
            self.source_sel = Some(id);
        }
        if add {
            self.add_selected();
        }
        changed |= self.filter_controls(ui);
        if changed {
            self.unfiltered = source_list(self.library, &self.filter);
            self.refilter();
            if !self.search.trim().is_empty() {
                self.source_sel = self.shown.first().cloned();
            }
        }
    }

    fn add_selected(&mut self) {
        if let Some(id) = &self.source_sel
            && !self.dest.contains(id)
        {
            self.dest.push(id.clone());
        }
    }

    /// The monster category checkboxes (spectres only) and "Show All".
    fn filter_controls(&mut self, ui: &mut Ui) -> bool {
        let mut changed = false;
        let label = if self.library == Library::Beast { "Beasts" } else { "Spectres" };
        changed |= ui.checkbox(&mut self.filter.show_all, format!("Show All {label}")).changed();
        if self.library == Library::Beast {
            return changed;
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = CATEGORY_GAP;
            for (index, category) in CATEGORIES.iter().enumerate() {
                let icon = crate::widgets::tooltip::art::monster_category(ui.ctx(), category);
                changed |= crate::widgets::check::image(ui, &mut self.filter.categories[index], icon, CATEGORY_SIZE, category).changed();
            }
        });
        changed
    }

    /// "Minion Stats": the selected monster at the gem level.
    fn stats_panel(&mut self, ui: &mut Ui, lists: &Lists) {
        ui.set_width(250.0);
        let level = pob_build::lua::lua_tonumber(&self.gem_level).unwrap_or(1.0);
        let stats = self.selected.as_deref().and_then(|id| minion_stats(id, level, self.library.companion()));
        let name = stats.as_ref().map_or("Minion Stats", |s| s.name.as_str());
        egui::Frame::new().stroke((2.0, ColorCode::Relic.color())).inner_margin(6.0).show(ui, |ui| {
            ui.set_width(236.0);
            ui.vertical_centered(|ui| ui.label(egui::RichText::new(name).size(18.0).strong()));
        });
        ui.add_space(6.0);
        let value = |v: fn(&lists::MinionStats) -> String| stats.as_ref().map(v);
        egui::Grid::new("spectre_library_stats").num_columns(2).spacing([6.0, 6.0]).show(ui, |ui| {
            stat_box(ui, "LIFE", ColorCode::Life.color(), value(|s| pob_core::lua_fmt::num_to_string(s.life)));
            stat_box(ui, "ENERGY SHIELD", ColorCode::Es.color(), value(|s| pob_core::lua_fmt::num_to_string(s.energy_shield)));
            ui.end_row();
            stat_box(ui, "ARMOUR", ColorCode::Normal.color(), value(|s| pob_core::lua_fmt::num_to_string(s.armour)));
            stat_box(ui, "EVASION", ColorCode::Evasion.color(), value(|s| pob_core::lua_fmt::num_to_string(s.evasion)));
            ui.end_row();
            stat_box(ui, "BLOCK", ColorCode::Normal.color(), value(|s| pob_core::lua_fmt::num_to_string(s.block)));
            stat_box(ui, "MOVEMENT SPEED", ColorCode::Normal.color(), value(|s| s.movement_speed.clone()));
            ui.end_row();
        });
        ui.add_space(4.0);
        if let Some(stats) = &stats {
            ui.label(colored_job(&format!("^7Resistances: {}", stats.resists), FontId::proportional(14.0), Color32::WHITE));
        }
        ui.horizontal(|ui| {
            ui.label("Gem Level:");
            ui.add(crate::widgets::edit::Edit::number(&mut self.gem_level, crate::widgets::edit::Filter::Digits).width(60.0).limit(3));
        });
        ui.label("Spawn Locations:");
        let spawns: Vec<&String> = stats.iter().flat_map(|s| &s.spawn_locations).collect();
        if let Some(index) = lists.spawns.keys(ui, self.spawn_sel, spawns.len()).select {
            self.spawn_sel = Some(index);
        }
        list_frame(ui, &lists.spawns, "spectre_library_spawns", 90.0, false, |ui| {
            for (index, location) in spawns.iter().enumerate() {
                let response = ui.add(egui::Button::selectable(self.spawn_sel == Some(index), location.as_str()).wrap_mode(egui::TextWrapMode::Truncate).min_size(vec2(ui.available_width(), ROW_HEIGHT)));
                lists.spawns.row(&response, index);
                if response.clicked() {
                    self.spawn_sel = Some(index);
                }
                let tip = spawn_tooltip(location);
                if !tip.is_empty() {
                    response.on_hover_ui(|ui| tooltip_lines(ui, tip.iter().map(|(s, t)| (*s, t.as_str(), false))));
                }
            }
        });
    }
}

/// A list box of the given height; the response covers the whole box.
fn list_frame(ui: &mut Ui, list: &List, id: &str, height: f32, drop_target: bool, add: impl FnOnce(&mut Ui)) -> egui::Response {
    let response = list::frame(list.has_focus(ui.ctx()), drop_target)
        .show(ui, |ui| {
            ui.set_width(LIST_WIDTH);
            ui.set_height(height);
            egui::ScrollArea::vertical().id_salt(id).auto_shrink([false, false]).show(ui, add);
        })
        .response;
    list.finish(ui, response.rect);
    response
}

/// A minion's name with its `MinionListControl` tooltip.
fn minion_row(ui: &mut Ui, id: &str, selected: bool, companion: bool) -> egui::Response {
    let name = minion_name(id);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click_and_drag());
    if selected {
        ui.painter().rect_filled(rect, 0.0, Color32::from_gray(84));
    } else if response.hovered() {
        ui.painter().rect_filled(rect, 0.0, Color32::from_gray(40));
    }
    ui.painter().text(rect.left_center() + vec2(2.0, 0.0), egui::Align2::LEFT_CENTER, name, FontId::proportional(14.0), Color32::WHITE);
    if response.hovered() && !response.dragged() {
        let tip = minion_tooltip(id, companion);
        response.clone().on_hover_ui(|ui| tooltip_lines(ui, tip.iter().map(|(s, t, c)| (*s, t.as_str(), *c))));
    }
    response
}

/// Tooltip lines; an empty line is a separator of that size.
fn tooltip_lines<'a>(ui: &mut Ui, lines: impl Iterator<Item = (f32, &'a str, bool)>) {
    ui.set_max_width(460.0);
    for (size, text, centred) in lines {
        if text.is_empty() {
            ui.separator();
            continue;
        }
        let job = colored_job(text, FontId::proportional(size - 2.0), Color32::WHITE);
        if centred {
            ui.vertical_centered(|ui| ui.label(job));
        } else {
            ui.label(job);
        }
    }
}

/// A labelled figure in a coloured box.
fn stat_box(ui: &mut Ui, label: &str, color: Color32, value: Option<String>) {
    egui::Frame::new().stroke((2.0, color)).inner_margin(4.0).show(ui, |ui| {
        ui.set_width(108.0);
        ui.vertical_centered(|ui| {
            ui.label(egui::RichText::new(label).strong().size(13.0));
            ui.label(value.unwrap_or_default());
        });
    });
}

fn minion_name(id: &str) -> &str {
    pob_data::global().minions.get(id).map_or(id, |m| m.name.as_str())
}
