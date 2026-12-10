//! Tooltip content as the Lua `Tooltip` calls receive it (`AddLine` / `AddSeparator`), and
//! its drawing.

use eframe::egui::{Color32, Response};

use crate::widgets::tooltip::{self, Doc, Entry, Font, GemArt, Line, LineBackground};

#[derive(Clone, Debug, PartialEq)]
pub enum TipLine {
    Text { size: f32, text: String, centered: bool, font: Font, background: Option<LineBackground> },
    Separator(f32),
}

impl TipLine {
    /// `AddLine(size, text)` without a font or background.
    pub fn text(size: f32, text: impl Into<String>) -> Self {
        TipLine::Text { size, text: text.into(), centered: false, font: Font::Var, background: None }
    }
}

/// A tooltip being built, with the `tooltip.center` flag and font later lines take.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tip {
    pub lines: Vec<TipLine>,
    pub center: bool,
    pub font: Font,
    /// `tooltipHeader = "GEM"` and its art.
    pub gem: Option<GemArt>,
    pub min_width: Option<f32>,
    pub max_width: Option<f32>,
    /// `tooltip.color`.
    pub color: Option<Color32>,
}

impl Tip {
    pub fn line(&mut self, size: f32, text: impl Into<String>) {
        self.line_with(size, text, None);
    }

    pub fn line_with(&mut self, size: f32, text: impl Into<String>, background: Option<LineBackground>) {
        self.lines.push(TipLine::Text { size, text: text.into(), centered: self.center, font: self.font, background });
    }

    /// A line in `font`, whatever the tooltip's current font.
    pub fn line_font(&mut self, size: f32, text: impl Into<String>, font: Font) {
        self.lines.push(TipLine::Text { size, text: text.into(), centered: self.center, font, background: None });
    }

    pub fn sep(&mut self, size: f32) {
        self.lines.push(TipLine::Separator(size));
    }

    pub fn doc(&self) -> Doc {
        let mut doc = lines_doc(&self.lines);
        if let Some(gem) = &self.gem {
            doc.header = Some("GEM".into());
            doc.gem = Some(gem.clone());
        }
        doc.min_width = self.min_width;
        doc.max_width = self.max_width;
        if let Some(color) = self.color {
            doc.color = color;
        }
        doc
    }
}

/// The lines as a header-less tooltip.
pub fn lines_doc(lines: &[TipLine]) -> Doc {
    let entries = lines
        .iter()
        .map(|line| match line {
            TipLine::Separator(size) => Entry::Separator(*size),
            TipLine::Text { size, text, centered, font, background } => Entry::Text(Line { font: *font, centered: *centered, background: *background, ..Line::new(*size, text.clone()) }),
        })
        .collect();
    Doc { entries, ..Doc::default() }
}

/// Shows the tooltip beside `response` while it is hovered.
pub fn hover_tip(response: &Response, tip: &Tip) {
    tooltip::hover(response, &tip.doc());
}

/// Shows header-less tooltip lines beside `response` while it is hovered.
pub fn hover_lines(response: &Response, lines: &[TipLine]) {
    tooltip::hover(response, &lines_doc(lines));
}
