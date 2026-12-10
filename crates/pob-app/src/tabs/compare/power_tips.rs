//! `ComparePowerReportListClass:AddValueTooltip`: a tree row shows the open build's node
//! tooltip (with stat differences), an item row the open build's full item tooltip of the
//! compared item.

use eframe::egui::Response;
use pob_items::Item;
use pob_tree::NodeId;

use super::power::CompareRow;
use crate::build::state::BuildState;
use crate::settings::Settings;
use crate::tabs::items::db::item_context;
use crate::tabs::items::model::Model;
use crate::tabs::items::tooltip::{ItemOrigin, TipContext};
use crate::tabs::items::tooltip_ui::{TooltipCache, on_hover};
use crate::tabs::items::{env_flags, fingerprint};
use crate::tabs::tree::node_tooltip_doc;
use crate::widgets::tooltip::{self, Doc};

#[derive(Default)]
pub struct PowerTips {
    /// The last node tooltip, by node, the open build's revision and the stat difference flag.
    node: Option<((NodeId, u64, bool), Option<Doc>)>,
    /// The open build's items, reloaded when they change.
    fingerprint: u64,
    model: Option<Model>,
    /// The last compared item parsed, by its text.
    item: Option<(String, Item)>,
    tips: TooltipCache,
}

impl PowerTips {
    /// Shows the row's tooltip beside the hovered `response`.
    pub fn show(&mut self, response: &Response, primary: &BuildState, settings: &Settings, row: &CompareRow) {
        if !response.hovered() {
            return;
        }
        if let Some(id) = row.node_id.filter(|_| row.category == "Tree") {
            let diff = primary.doc.tree_view.show_stat_differences;
            let key = (id, primary.revision, diff);
            if self.node.as_ref().is_none_or(|(k, _)| *k != key) {
                self.node = Some((key, node_tooltip_doc(&response.ctx, primary, settings, id, diff)));
            }
            if let Some((_, Some(doc))) = &self.node {
                tooltip::hover(response, doc);
            }
            return;
        }
        let Some(raw) = row.item_raw.as_deref().filter(|_| row.category == "Item") else { return };
        self.item_tooltip(response, primary, settings, raw);
    }

    fn item_tooltip(&mut self, response: &Response, primary: &BuildState, settings: &Settings, raw: &str) {
        let ctx = item_context(settings);
        let print = fingerprint(&primary.doc.items);
        if self.model.is_none() || print != self.fingerprint {
            self.model = Some(Model::load(&ctx, &primary.doc.items));
            self.fingerprint = print;
            self.tips.clear();
        }
        if self.item.as_ref().is_none_or(|(r, _)| r != raw) {
            self.item = Some((raw.to_string(), Item::new(&ctx, raw, None, false)));
        }
        let (Some(model), Some((_, item))) = (&self.model, &self.item) else { return };
        let flags = env_flags(primary);
        let views = model.slot_views(&primary.doc.items, &flags, Some(&primary.spec()));
        let cx = TipContext {
            build: primary,
            settings,
            item_ctx: &ctx,
            model,
            views: &views,
            flags,
            show_stat_differences: primary.doc.items.show_stat_differences,
            in_items_tab: false,
            shift: response.ctx.input(|i| i.modifiers.shift),
        };
        let tt = self.tips.get(&cx, item, ItemOrigin::Other, None, false);
        on_hover(response, &tt);
    }
}
