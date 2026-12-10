//! The header art across a tooltip's top (`headerConfigs`, the GEM header), the separator
//! images (`separatorConfigs`) and the influence icons (`headerInfluence`).

use eframe::egui::{Color32, Context, Painter, Rect, pos2, vec2};

use super::art::{self, Image};
use super::columns::BORDER_WIDTH;
use super::{Doc, GemArt, Influence};

/// One `headerConfigs` entry: the three images and their sizes.
pub struct HeaderConfig {
    pub left: &'static str,
    pub middle: &'static str,
    pub right: &'static str,
    pub height: f32,
    pub side_width: f32,
    pub middle_width: f32,
    /// How far the title sits below the top (`textYOffset`).
    pub text_y_offset: f32,
    pub allow_influence_icon: bool,
}

#[allow(clippy::too_many_arguments)]
const fn config(left: &'static str, middle: &'static str, right: &'static str, height: f32, side_width: f32, middle_width: f32, text_y_offset: f32, allow_influence_icon: bool) -> HeaderConfig {
    HeaderConfig { left, middle, right, height, side_width, middle_width, text_y_offset, allow_influence_icon }
}

// spell-checker: disable
const HEADERS: &[(&str, HeaderConfig)] = &[
    ("RELIC", config("itemsheaderfoilleft.png", "itemsheaderfoilmiddle.png", "itemsheaderfoilright.png", 58.0, 47.0, 47.0, 4.0, true)),
    ("UNIQUE", config("itemsheaderuniqueleft.png", "itemsheaderuniquemiddle.png", "itemsheaderuniqueright.png", 58.0, 47.0, 47.0, 4.0, true)),
    ("RARE", config("itemsheaderrareleft.png", "itemsheaderraremiddle.png", "itemsheaderrareright.png", 58.0, 47.0, 47.0, 4.0, true)),
    ("MAGIC", config("itemsheadermagicleft.png", "itemsheadermagicmiddle.png", "itemsheadermagicright.png", 38.0, 32.0, 32.0, 6.0, true)),
    ("NORMAL", config("itemsheaderwhiteleft.png", "itemsheaderwhitemiddle.png", "itemsheaderwhiteright.png", 38.0, 32.0, 32.0, 6.0, true)),
    ("JEWEL", config("jewelpassiveheaderleft.png", "jewelpassiveheadermiddle.png", "jewelpassiveheaderright.png", 38.0, 32.0, 32.0, 6.0, false)),
    ("NOTABLE", config("notablepassiveheaderleft.png", "notablepassiveheadermiddle.png", "notablepassiveheaderright.png", 38.0, 38.0, 32.0, 6.0, false)),
    ("PASSIVE", config("normalpassiveheaderleft.png", "normalpassiveheadermiddle.png", "normalpassiveheaderright.png", 38.0, 32.0, 32.0, 6.0, false)),
    ("KEYSTONE", config("keystonepassiveheaderleft.png", "keystonepassiveheadermiddle.png", "keystonepassiveheaderright.png", 38.0, 32.0, 32.0, 6.0, false)),
    ("ASCENDANCY", config("ascendancypassiveheaderleft.png", "ascendancypassiveheadermiddle.png", "ascendancypassiveheaderright.png", 38.0, 32.0, 32.0, 6.0, false)),
    ("ORACLE_PASSIVE", config("oraclenormalpassiveheaderleft.png", "oraclenormalpassiveheadermiddle.png", "oraclenormalpassiveheaderright.png", 38.0, 32.0, 32.0, 6.0, false)),
    ("ORACLE_NOTABLE", config("oraclenotablepassiveheaderleft.png", "oraclenotablepassiveheadermiddle.png", "oraclenotablepassiveheaderright.png", 38.0, 38.0, 32.0, 6.0, false)),
    ("ORACLE_KEYSTONE", config("oraclekeystonepassiveheaderleft.png", "oraclekeystonepassiveheadermiddle.png", "oraclekeystonepassiveheaderright.png", 38.0, 32.0, 32.0, 6.0, false)),
];

const SEPARATORS: &[(&str, &str)] = &[
    ("RELIC", "itemsseparatorfoil.png"),
    ("UNIQUE", "itemsseparatorunique.png"),
    ("RARE", "itemsseparatorrare.png"),
    ("MAGIC", "itemsseparatormagic.png"),
    ("NORMAL", "itemsseparatorwhite.png"),
    ("GEM", "itemsseparatorgem.png"),
];
// spell-checker: enable

/// Tooltip kinds whose first separator image is left out, as the header art already ends there.
const FIRST_SEPARATOR_SKIPPED: [&str; 6] = ["RELIC", "UNIQUE", "RARE", "MAGIC", "GEM", "JEWEL"];

/// `headerConfigs[header] or headerConfigs.NORMAL`.
pub fn config_for(header: &str) -> &'static HeaderConfig {
    let normal = &HEADERS[4].1;
    HEADERS.iter().find(|(name, _)| *name == header).map_or(normal, |(_, c)| c)
}

/// The separator image of a header (`separatorConfigs`, defaulting to `NORMAL`'s).
pub fn separator_file(header: &str) -> &'static str {
    SEPARATORS.iter().find(|(name, _)| *name == header).map_or("itemsseparatorwhite.png", |(_, file)| file)
}

pub fn skips_first_separator(header: &str) -> bool {
    FIRST_SEPARATOR_SKIPPED.contains(&header)
}

fn influence_file(influence: Influence) -> &'static str {
    match influence {
        Influence::Desecrated => "veileditemsymbol.png",
        Influence::Mutated => "vaalitemicon.png",
    }
}

/// The RELIC header's shimmer: three phase-shifted sine waves from light green through
/// bright yellow to white, at `time` seconds.
pub fn relic_tint(time: f64) -> Color32 {
    let t = time * 1000.0 * 0.003;
    let (s1, s2, s3) = (t.sin(), (t + 2.094).sin(), (t + 4.188).sin());
    let r = 0.8 + 0.2 * ((s1 + 1.0) / 2.0);
    let g = 0.75 + 0.25 * ((s2 + 1.0) / 2.0);
    let b = 0.6 + 0.15 * ((s3 + 1.0) / 2.0);
    Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}

/// Draws the header art inside the top border of a tooltip at `(x, y)` whose first column
/// is `width` wide.
pub fn paint(painter: &Painter, doc: &Doc, header: &str, x: f32, y: f32, width: f32, animate: bool) {
    let ctx = painter.ctx();
    let header_x = x + BORDER_WIDTH;
    let header_y = y + BORDER_WIDTH;
    let total = width - 2.0 * BORDER_WIDTH;
    if header == "GEM" {
        paint_gem(ctx, painter, doc.gem.as_ref(), header_x, header_y, total);
        return;
    }
    let config = config_for(header);
    let shimmer = header == "RELIC" && animate;
    let tint = if shimmer { relic_tint(ctx.input(|i| i.time)) } else { Color32::WHITE };
    if shimmer {
        ctx.request_repaint();
    }
    let runic = if doc.runic { "runic" } else { "" };
    let image = |file: &str| art::asset(ctx, &format!("{runic}{file}"));
    let draw = |image: Option<Image>, rx: f32, rw: f32| {
        if let Some(image) = image {
            art::paint(painter, image, Rect::from_min_size(pos2(rx, header_y), vec2(rw, config.height)), tint);
        }
    };
    let icon_size = config.height / 2.0;
    let icon_y = header_y + (config.height - icon_size) / 2.0;
    draw(image(config.left), header_x, config.side_width);
    if config.allow_influence_icon {
        influence_icon(ctx, painter, doc.influence[0], header_x + 2.0, icon_y, icon_size);
    }
    if total - 2.0 * config.side_width > 0.0 {
        let middle = image(config.middle);
        let end = header_x + total - config.side_width;
        let mut draw_x = header_x + config.side_width;
        while draw_x + config.middle_width <= end {
            draw(middle, draw_x, config.middle_width);
            draw_x += config.middle_width;
        }
        if end - draw_x > 0.0 {
            draw(middle, draw_x, end - draw_x);
        }
    }
    draw(image(config.right), header_x + total - config.side_width, config.side_width);
    if config.allow_influence_icon {
        influence_icon(ctx, painter, doc.influence[1], header_x + total - icon_size - 2.0, icon_y, icon_size);
    }
}

fn influence_icon(ctx: &Context, painter: &Painter, influence: Option<Influence>, x: f32, y: f32, size: f32) {
    let Some(image) = influence.and_then(|i| art::asset(ctx, influence_file(i))) else { return };
    art::paint(painter, image, Rect::from_min_size(pos2(x, y), vec2(size, size)), Color32::WHITE);
}

/// The GEM header: the title bar, the gem icon in its frame, and the skill's background art
/// (or the empty one) against the right edge.
fn paint_gem(ctx: &Context, painter: &Painter, gem: Option<&GemArt>, x: f32, y: f32, total: f32) {
    let unique = gem.is_some_and(|g| g.unique);
    let title = if unique { "gemhovertitleunique.png" } else { "gemhovertitle.png" };
    let at = |rx: f32, ry: f32, w: f32, h: f32| Rect::from_min_size(pos2(rx, ry), vec2(w, h));
    if let Some(image) = art::asset(ctx, title) {
        art::paint(painter, image, at(x, y, 375.0, 59.0), Color32::WHITE);
    }
    if let Some(icon) = gem.and_then(|g| g.icon.as_deref()).and_then(|name| art::skill_asset(ctx, name)) {
        art::paint(painter, icon, at(x + 21.0, y + 6.0, 46.0, 46.0), Color32::WHITE);
        if let Some(frame) = art::asset(ctx, "skillpanelskilliconframe.png") {
            art::paint(painter, frame, at(x + 21.0, y + 6.0, 48.0, 48.0), Color32::WHITE);
        }
    }
    let background = gem.and_then(|g| art::skill_asset(ctx, &g.background)).or_else(|| art::asset(ctx, "gemhoverimageempty.png"));
    if let Some(image) = background {
        art::paint(painter, image, at(x + total - 500.0, y, 500.0, 266.0), Color32::WHITE);
    }
}
