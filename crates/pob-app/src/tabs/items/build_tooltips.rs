//! The Items tab's item tooltips for a build shown elsewhere (`hoverItemsTab:AddItemTooltip`
//! in the Compare tab), with the build's items loaded again only when they change.

use eframe::egui;

use super::db;
use super::model::Model;
use super::tooltip::{ItemOrigin, TipContext};
use super::tooltip_ui::{TooltipCache, on_hover};
use super::{env_flags, fingerprint};
use crate::build::state::BuildState;
use crate::settings::Settings;

#[derive(Default)]
pub struct BuildTooltips {
    fingerprint: u64,
    model: Option<Model>,
    tips: TooltipCache,
}

impl BuildTooltips {
    /// The full tooltip of the build's stored item `id` beside the hovered response.
    pub fn on_hover(&mut self, ui: &egui::Ui, response: &egui::Response, build: &BuildState, settings: &Settings, id: i64) {
        if !response.hovered() {
            return;
        }
        let ctx = db::item_context(settings);
        let print = fingerprint(&build.doc.items);
        if self.model.is_none() || print != self.fingerprint {
            self.model = Some(Model::load(&ctx, &build.doc.items));
            self.fingerprint = print;
            self.tips.clear();
        }
        let Some(model) = &self.model else { return };
        let Some(item) = model.items.get(&id) else { return };
        let flags = env_flags(build);
        let views = model.slot_views(&build.doc.items, &flags, Some(&build.spec()));
        let cx = TipContext {
            build,
            settings,
            item_ctx: &ctx,
            model,
            views: &views,
            flags,
            show_stat_differences: build.doc.items.show_stat_differences,
            in_items_tab: false,
            shift: ui.input(|i| i.modifiers.shift),
        };
        let tt = self.tips.get(&cx, item, ItemOrigin::Stored(id), None, false);
        on_hover(response, &tt);
    }
}
