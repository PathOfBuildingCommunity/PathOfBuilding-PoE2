//! "Anoint Item" (`AnointDisplayItem`, `anointItem`, `getAnoint`, `AppendAnointTooltip`):
//! a `NotableDBControl` of the anointable notables, sorted by what each anoint adds.

use eframe::egui::{self, Color32, FontId};
use pob_items::{Item, ItemContext, ModLine};
use pob_tree::NodeId;

use crate::build_list::modal;
use crate::format::colored_job;
use crate::tabs::items::display::DisplayState;
use crate::tabs::items::stat_sort::output_with_item;
use crate::tabs::items::tooltip::{TipContext, stat_compare_lines};
use crate::tabs::tree::notable_db::NotableDb;
use crate::tabs::tree::notable_tooltip_doc;
use crate::widgets::tooltip::Doc;
use crate::tabs::tree::power::calculate_power_stat;

const LIST_SIZE: egui::Vec2 = egui::vec2(360.0, 400.0);

pub struct Anoint {
    /// Which enchant line (1-based) the anoint replaces (`anointEnchantSlot`).
    slot: usize,
    pub(in crate::tabs::items) db: NotableDb,
    selected: Option<NodeId>,
    /// The hovered notable's tooltip and the build revision it was made for
    /// (`CheckForUpdate`).
    hover_tip: Option<(NodeId, u64, Doc)>,
}

impl Anoint {
    pub fn new(slot: usize) -> Self {
        Self { slot, db: NotableDb::default(), selected: None, hover_tip: None }
    }
}

/// `getAnoint`: the names after "Allocates " in the enchant lines.
pub fn anoints(item: &Item) -> Vec<String> {
    item.enchant_mod_lines.iter().filter_map(|l| anointed_name(&l.line)).collect()
}

/// `line:find("Allocates ([a-zA-Z ]+)")`, then the rest of the line after "Allocates ".
fn anointed_name(line: &str) -> Option<String> {
    let start = line.match_indices("Allocates ").find(|(i, _)| line[i + 10..].starts_with(|c: char| c.is_ascii_alphabetic() || c == ' '))?.0;
    Some(line[start + 10..].to_string())
}

/// `anointItem`: a copy with enchant line `slot` replaced by the notable, or removed.
pub fn anoint_item(ctx: &ItemContext, item: &Item, slot: usize, notable: Option<&str>) -> Item {
    let mut source = item.clone();
    let mut anointed = Item::new(ctx, &source.build_raw(ctx), None, false);
    anointed.id = item.id;
    let index = slot - 1;
    if anointed.enchant_mod_lines.len() > index {
        anointed.enchant_mod_lines.remove(index);
    }
    if let Some(name) = notable {
        let line = ModLine { line: format!("Allocates {name}"), enchant: true, ..Default::default() };
        anointed.enchant_mod_lines.insert(index.min(anointed.enchant_mod_lines.len()), line);
    }
    anointed.build_and_parse_raw(ctx);
    anointed
}

pub fn show(ctx: &egui::Context, cx: &TipContext, state: &mut Anoint, display: &mut Option<DisplayState>) -> bool {
    let Some(item) = display.as_ref().map(|d| d.item.clone()) else { return true };
    let tree = cx.build.spec().tree.clone();
    update_list(cx, state, &item, &tree);
    let mut done = None;
    modal(ctx, "Anoint Item", |ui| {
        let (rect, _) = ui.allocate_exact_size(LIST_SIZE, egui::Sense::hover());
        let hover_tip = &mut state.hover_tip;
        let clicked = state.db.ui(ui, rect, &tree, |row, id| {
            if hover_tip.as_ref().is_none_or(|(tip_id, revision, _)| *tip_id != id || *revision != cx.build.revision) {
                let name = tree.nodes.get(&id).map(|n| n.content.dn.as_str());
                let lines = anoint_tooltip(cx, &item, state.slot, name.map(|name| (id, name)));
                *hover_tip = notable_tooltip_doc(&row.ctx, cx.build, cx.settings, id, &lines).map(|doc| (id, cx.build.revision, doc));
            }
            if let Some((_, _, doc)) = hover_tip.as_ref() {
                crate::widgets::tooltip::hover(row, doc);
            }
        });
        if let Some(id) = clicked {
            state.selected = Some(id);
        }
        let node = state.selected.and_then(|id| tree.nodes.get(&id));
        let label = match (node, anoints(&item).get(state.slot - 1)) {
            (Some(node), _) => format!("Anoint {}", node.content.dn),
            (None, Some(current)) => format!("Remove {current}"),
            (None, None) => "No Anoint".into(),
        };
        ui.horizontal(|ui| {
            let save = ui.button(label);
            if save.clicked() {
                done = Some(true);
            }
            save.on_hover_ui(|ui| {
                for line in anoint_tooltip(cx, &item, state.slot, node.map(|n| (n.id, n.content.dn.as_str()))) {
                    ui.label(colored_job(&line, FontId::proportional(14.0), Color32::WHITE));
                }
            });
            if ui.button("Cancel").clicked() || crate::widgets::popup::escape(ui) {
                done = Some(false);
            }
        });
    });
    if state.db.status().is_some_and(|s| s.starts_with("^7Sorting")) {
        ctx.request_repaint();
    }
    if done == Some(true)
        && let Some(d) = display.as_mut()
    {
        let name = state.selected.and_then(|id| tree.nodes.get(&id)).map(|n| n.content.dn.clone());
        d.item = anoint_item(cx.item_ctx, &d.item, state.slot, name.as_deref());
    }
    done.is_some()
}

/// The NotableDB list, measuring each anoint against the item without one.
pub(in crate::tabs::items) fn update_list(cx: &TipContext, state: &mut Anoint, item: &Item, tree: &pob_tree::PassiveTree) {
    let Some(item_type) = item.base.map(|b| b.item_type.clone()) else { return };
    let ctx = cx.item_ctx;
    let mut base = None;
    state.db.update(tree, cx.build.revision, |node, stat| {
        let base = base.get_or_insert_with(|| output_with_item(cx.build, ctx, &item_type, &anoint_item(ctx, item, state.slot, None), false));
        let anointed = anoint_item(ctx, item, state.slot, Some(&node.content.dn));
        match (base.as_ref(), output_with_item(cx.build, ctx, &item_type, &anointed, false)) {
            (Some(base), Some(output)) => calculate_power_stat(stat, &output, base),
            _ => 0.0,
        }
    });
}

/// `AppendAnointTooltip`.
fn anoint_tooltip(cx: &TipContext, item: &Item, slot: usize, node: Option<(NodeId, &str)>) -> Vec<String> {
    let header = match node {
        Some((id, _)) if cx.build.spec().alloc_nodes.contains(&id) => {
            return vec![format!("^7Anointing {} changes nothing because this node is already allocated on the tree.", node.map_or("", |n| n.1))];
        }
        Some((_, name)) if anoints(item).iter().any(|a| a == name) => {
            return vec![format!("^7Anointing {name} changes nothing because this node is already anointed.")];
        }
        Some((_, name)) => format!("^7Anointing {name} will give you: "),
        None => "^7Anointing nothing will give you: ".to_string(),
    };
    let slot_name = item.get_primary_slot();
    let anointed = anoint_item(cx.item_ctx, item, slot, node.map(|n| n.1));
    let base = output_with_item(cx.build, cx.item_ctx, &slot_name, item, false);
    let new = output_with_item(cx.build, cx.item_ctx, &slot_name, &anointed, false);
    let (Some(base), Some(new)) = (base, new) else { return Vec::new() };
    let lines = stat_compare_lines(cx, &base, &new, &header);
    match node {
        Some((_, name)) if lines.is_empty() => vec![format!("^7Anointing {name} changes nothing.")],
        _ => lines,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_anointed_names() {
        assert_eq!(anointed_name("Allocates Heart of the Warrior"), Some("Heart of the Warrior".into()));
        assert_eq!(anointed_name("Allocates 12345"), None);
        assert_eq!(anointed_name("+10 to Strength"), None);
    }
}
