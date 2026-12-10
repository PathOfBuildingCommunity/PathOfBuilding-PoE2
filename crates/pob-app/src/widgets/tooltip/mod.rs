//! `Classes/Tooltip.lua`: the tooltip every screen draws, with its header art, separator
//! images, per-line fonts and backgrounds, column splitting and placement.
//!
//! Fonts: SimpleGraphic's faces exist only as bitmap atlases
//! (`runtime/SimpleGraphic/Fonts/*.tga`). Bold, which egui has no face for, is drawn from its
//! atlases (`widgets::bitmap_font`); the others map to egui's proportional font, the italic
//! faces with egui's synthetic italics.

pub mod art;
mod columns;
mod draw;
mod header;
mod placement;
#[cfg(test)]
mod spec_tests;
#[cfg(test)]
mod tests;

use eframe::egui::Color32;

use super::bitmap_font::Face;

pub use art::Image;
pub use draw::{hover, inline, show_at};
pub use placement::node_anchor;

/// A SimpleGraphic font name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Font {
    #[default]
    Var,
    VarBold,
    Fontin,
    FontinItalic,
    FontinSc,
    FontinScItalic,
}

impl Font {
    fn italic(self) -> bool {
        matches!(self, Font::FontinItalic | Font::FontinScItalic)
    }

    fn bitmap(self) -> Option<Face> {
        (self == Font::VarBold).then_some(Face::VarBold)
    }
}

/// The image drawn behind a line (`AddLine`'s `background`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LineBackground {
    /// `GemHoverModBg`: every other stat line of a gem.
    GemMod,
    /// `HoverModBgAbyss`: a desecrated item mod.
    Desecrated,
}

/// `influenceHeader1/2`: the icons on the header's end caps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Influence {
    Desecrated,
    Mutated,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub size: f32,
    pub text: String,
    pub font: Font,
    pub centered: bool,
    pub background: Option<LineBackground>,
    /// The line is a mod line: its bounds are reported, so a click can toggle it.
    pub clickable: bool,
    /// A disabled mod line, struck through.
    pub strike: bool,
}

impl Line {
    pub fn new(size: f32, text: impl Into<String>) -> Self {
        Self { size, text: text.into(), font: Font::Var, centered: false, background: None, clickable: false, strike: false }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    Text(Line),
    Separator(f32),
}

/// The GEM header: `gemIcon`, `gemBackground` (the skill id) and `isUniqueGem`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GemArt {
    pub icon: Option<String>,
    pub background: String,
    pub unique: bool,
}

/// One oil of a notable's anoint recipe (`SetRecipe`).
#[derive(Clone, Debug, PartialEq)]
pub struct Oil {
    pub name: String,
    pub image: Option<Image>,
}

/// A tooltip as `Tooltip.lua` holds it once built.
#[derive(Clone, Debug, PartialEq)]
pub struct Doc {
    pub entries: Vec<Entry>,
    /// `tooltipHeader`: an item rarity, `GEM`, or a passive node kind.
    pub header: Option<String>,
    /// `runicItem`: the runic variants of the header art.
    pub runic: bool,
    pub influence: [Option<Influence>; 2],
    pub gem: Option<GemArt>,
    pub recipe: Vec<Oil>,
    pub min_width: Option<f32>,
    /// Lines wider than this wrap (`maxWidth`).
    pub max_width: Option<f32>,
    /// `tooltip.color`: the border and divider colour.
    pub color: Color32,
    /// `childTooltips`: drawn to the right of this one, stacked downwards.
    pub children: Vec<Doc>,
}

/// `Tooltip:Clear`'s colour.
pub const DEFAULT_COLOR: Color32 = Color32::from_rgb(128, 77, 0);

impl Default for Doc {
    fn default() -> Self {
        Self { entries: Vec::new(), header: None, runic: false, influence: [None; 2], gem: None, recipe: Vec::new(), min_width: None, max_width: None, color: DEFAULT_COLOR, children: Vec::new() }
    }
}

impl Doc {
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn header_key(&self) -> Option<String> {
        self.header.as_deref().map(str::to_uppercase)
    }
}
