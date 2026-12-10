//! The line model of `Classes/Tooltip.lua` (`AddLine` / `AddSeparator`), without wrapping.

use pob_items::Section;

use crate::widgets::tooltip::{Doc, Entry, Font, Influence, Line, LineBackground};

#[derive(Clone, Debug, PartialEq)]
pub enum TipLine {
    Text {
        size: f32,
        text: String,
        /// The mod line shown, so a click on it can toggle it.
        mod_line: Option<(Section, usize)>,
        /// Desecrated lines get a tinted background.
        desecrated: bool,
        /// A mod line the user disabled, struck through.
        disabled: bool,
        font: Font,
    },
    Separator {
        size: f32,
    },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tooltip {
    pub lines: Vec<TipLine>,
    /// `tooltipHeader`: the item rarity; separators are only deduplicated with a header.
    pub header: Option<String>,
    pub center: bool,
    /// The icons on the header's left and right caps (`influenceHeader1/2`).
    pub influence: [Option<Influence>; 2],
    /// `runicItem`: the header uses the runic art.
    pub runic: bool,
    /// The font later lines take.
    pub font: Font,
    /// `childTooltips`: the granted skills' gem tooltips, shown beside the item's.
    pub children: Vec<crate::tabs::skills::Tip>,
}

impl Tooltip {
    pub fn new() -> Self {
        Self::default()
    }

    /// `AddLine`: one line per `\n`; a colour still active at the end of a line is closed
    /// with `^7` and reopened on the next.
    pub fn add_line(&mut self, size: f32, text: impl AsRef<str>) {
        self.add_mod_line(size, text.as_ref(), None, false, false);
    }

    pub fn add_mod_line(&mut self, size: f32, text: &str, mod_line: Option<(Section, usize)>, desecrated: bool, disabled: bool) {
        let font = self.font;
        let mut active: Option<String> = None;
        for line in text.split('\n') {
            let mut line = match &active {
                Some(colour) => format!("{colour}{line}"),
                None => line.to_string(),
            };
            active = active_colour(&line, active);
            if active.is_some() {
                line.push_str("^7");
            }
            self.lines.push(TipLine::Text { size, text: line, mod_line, desecrated, disabled, font });
        }
    }

    /// `AddSeparator`: back-to-back separators collapse when the tooltip has a header.
    pub fn add_separator(&mut self, size: f32) {
        if self.header.is_some() && matches!(self.lines.last(), Some(TipLine::Separator { .. })) {
            return;
        }
        self.lines.push(TipLine::Separator { size });
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// The tooltip to draw, its lines wrapping at `max_width`. A clicked line's entry index
    /// maps back to its mod line through [`Tooltip::mod_line_at`].
    pub fn doc(&self, max_width: f32) -> Doc {
        let entries = self
            .lines
            .iter()
            .map(|line| match line {
                TipLine::Separator { size } => Entry::Separator(*size),
                TipLine::Text { size, text, mod_line, desecrated, disabled, font } => Entry::Text(Line {
                    font: *font,
                    centered: self.center,
                    background: desecrated.then_some(LineBackground::Desecrated),
                    clickable: mod_line.is_some(),
                    strike: mod_line.is_some() && *disabled,
                    ..Line::new(*size, text.clone())
                }),
            })
            .collect();
        let rarity = self.header.as_deref().and_then(pob_items::color::color_code).and_then(|code| crate::format::parse_hex_color(&code[2..]));
        Doc {
            entries,
            header: self.header.clone(),
            runic: self.runic,
            influence: self.influence,
            max_width: Some(max_width),
            color: rarity.unwrap_or(crate::widgets::tooltip::DEFAULT_COLOR),
            children: self.children.iter().map(crate::tabs::skills::Tip::doc).collect(),
            ..Doc::default()
        }
    }

    pub fn mod_line_at(&self, entry: usize) -> Option<(Section, usize)> {
        match self.lines.get(entry)? {
            TipLine::Text { mod_line, .. } => *mod_line,
            TipLine::Separator { .. } => None,
        }
    }

    /// The lines as `(size, text)` pairs, separators as `(size, None)`.
    #[cfg(test)]
    pub fn flat(&self) -> Vec<(f32, Option<String>)> {
        self.lines
            .iter()
            .map(|l| match l {
                TipLine::Text { size, text, .. } => (*size, Some(text.clone())),
                TipLine::Separator { size } => (*size, None),
            })
            .collect()
    }
}

/// The `^xRRGGBB` colour in effect after `line`, as `Tooltip:AddLine` tracks it: a hex escape
/// sets it, `^7` clears it.
fn active_colour(line: &str, mut active: Option<String>) -> Option<String> {
    let bytes = line.as_bytes();
    for (pos, _) in line.match_indices('^') {
        match bytes.get(pos + 1) {
            Some(b'x') if line.get(pos + 2..pos + 8).is_some_and(|h| h.bytes().all(|b| b.is_ascii_hexdigit())) => {
                active = Some(line[pos..pos + 8].to_string());
            }
            Some(b'7') => active = None,
            _ => {}
        }
    }
    active
}
