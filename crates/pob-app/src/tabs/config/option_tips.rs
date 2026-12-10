//! The option tooltips for controls outside the tab: the Compare tab's config controls show
//! the same ones, as `makeConfigControl` copies the Config tab control's `tooltipFunc`.

use std::collections::HashMap;

use eframe::egui::Response;
use pob_build::config::{ConfigOption, ConfigValue};

use super::compare::CompareCache;
use super::sources::ConditionSources;
use super::tooltip;
use super::visibility::{Filter, GateContext, row_state};
use super::widgets::{RowCtx, RowView, row_tooltip};
use crate::build::state::BuildState;
use crate::settings::Settings;

/// One build's option tooltips, with their cached sources and stat differences.
#[derive(Default)]
pub struct OptionTips {
    sources: ConditionSources,
    compare: CompareCache,
}

impl OptionTips {
    /// Shows the tooltip of `row` of `build` beside `response`; for a list, `value` is the
    /// hovered entry, else the selected one.
    pub fn show(&mut self, response: &Response, build: &mut BuildState, settings: &Settings, row: &'static ConfigOption, value: Option<&ConfigValue>) {
        if !response.hovered() {
            return;
        }
        let state = {
            let spec = build.spec();
            let ctx = GateContext { config: &build.doc.config, env: build.env.as_deref(), spec: &spec };
            row_state(row, &ctx, &Filter::new("", false))
        };
        let sources = self.sources.get(row, build);
        let view = RowView { row, state, sources: sources.as_deref() };
        let mut buffers = HashMap::new();
        let mut cx = RowCtx { build, settings, compare: &mut self.compare, buffers: &mut buffers };
        let lines = row_tooltip(row, &view, value, &mut cx);
        if !lines.is_empty() {
            response.show_tooltip_ui(|ui| tooltip::show(ui, &lines));
        }
    }
}
