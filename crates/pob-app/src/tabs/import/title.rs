//! `main:SetWindowTitleSubtext` after a passive tree import: the window title shows
//! "<build> (<character>, <class>, <league>)" until the build's own subtext would change (a
//! rename, a class or ascendancy change), as Lua's next `SetWindowTitleWithBuildClass` does.

use eframe::egui::{Context, Id};
use serde_json::Value as Json;

use crate::build::state::BuildState;

#[derive(Clone, Default)]
struct Subtext {
    text: String,
    /// The build's name and class when the subtext was set.
    owner: String,
}

/// Sets the subtext for the imported character.
pub fn set(ctx: &Context, build: &BuildState, character: &Json) {
    let field = |key: &str| character.get(key).and_then(Json::as_str).unwrap_or_default();
    let text = format!("{} ({}, {}, {})", build.name, field("name"), field("class"), field("league"));
    let subtext = Subtext { text, owner: owner(build) };
    ctx.data_mut(|d| d.insert_temp(id(), subtext));
}

/// The import's subtext while it still belongs to `build`; a stale one is forgotten.
pub fn subtext(ctx: &Context, build: &BuildState) -> Option<String> {
    let subtext = ctx.data(|d| d.get_temp::<Subtext>(id()))?;
    if subtext.owner == owner(build) {
        return Some(subtext.text);
    }
    ctx.data_mut(|d| d.remove_temp::<Subtext>(id()));
    None
}

fn owner(build: &BuildState) -> String {
    let spec = build.spec();
    format!("{}\n{}\n{}", build.name, spec.cur_class_name, spec.cur_ascend_class_name)
}

fn id() -> Id {
    Id::unique("import_window_title_subtext")
}
