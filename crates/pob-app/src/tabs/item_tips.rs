//! The Items tab's full item tooltip (`itemsTab:AddItemTooltip`) for views outside the
//! Items tab: socketed jewels on the tree and item sources in calculation breakdowns. The
//! build's items are parsed again only when they change.

use std::rc::Rc;

use eframe::egui::Ui;

use super::items::db::item_context;
use super::items::model::Model;
use super::items::tooltip::{ItemOrigin, TipContext, Tooltip};
use super::items::tooltip_ui::{TooltipCache, framed};
use super::items::{env_flags, fingerprint};
use crate::build::state::BuildState;
use crate::settings::Settings;

#[derive(Default)]
pub struct ItemTips {
    fingerprint: u64,
    model: Option<Model>,
    tips: TooltipCache,
}

impl ItemTips {
    /// The tooltip of the build's stored item `id`, compared against the item in `slot`
    /// (a slot name such as `Jewel 26725`) when given.
    pub fn tooltip(&mut self, build: &BuildState, settings: &Settings, id: i64, slot: Option<&str>, shift: bool) -> Option<Rc<Tooltip>> {
        let ctx = item_context(settings);
        let print = fingerprint(&build.doc.items);
        if self.model.is_none() || print != self.fingerprint {
            self.model = Some(Model::load(&ctx, &build.doc.items));
            self.fingerprint = print;
            self.tips.clear();
        }
        let model = self.model.as_ref()?;
        let item = model.items.get(&id)?;
        let flags = env_flags(build);
        let views = model.slot_views(&build.doc.items, &flags, Some(&build.spec()));
        let view = slot.and_then(|name| views.iter().find(|v| v.def.name == name));
        let cx = TipContext {
            build,
            settings,
            item_ctx: &ctx,
            model,
            views: &views,
            flags,
            show_stat_differences: build.doc.items.show_stat_differences,
            in_items_tab: false,
            shift,
        };
        Some(self.tips.get(&cx, item, ItemOrigin::Stored(id), view, false))
    }
}

/// Draws an item tooltip at the current position, with the granted skills' gem tooltips
/// beside it.
pub fn draw(ui: &mut Ui, tt: &Tooltip) {
    framed(ui, tt, 600.0, false);
}
