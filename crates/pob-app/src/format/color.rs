//! `colorCodes` (`Data/Global.lua`) and the colour escapes SimpleGraphic understands.

use std::cell::Cell;
use std::sync::Mutex;

use eframe::egui::Color32;

thread_local! {
    /// The POSITIVE, NEGATIVE and HIGHLIGHT entries the options replace (`updateColorCode`).
    /// Per thread: the UI thread does all the colouring, and tests stay isolated.
    static OVERRIDES: Cell<[Option<&'static str>; 3]> = const { Cell::new([None; 3]) };
}

/// A named entry of `colorCodes`; the value is the `^xRRGGBB` escape. Mirrors the whole Lua
/// table, including entries only the unported tabs use.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorCode {
    Normal,
    Magic,
    Rare,
    Unique,
    Relic,
    Gem,
    Currency,
    Custom,
    Source,
    Unsupported,
    Disabled,
    Warning,
    Tip,
    Fire,
    Cold,
    Lightning,
    Chaos,
    Positive,
    Negative,
    Highlight,
    Strength,
    Dexterity,
    Intelligence,
    Life,
    Mana,
    Es,
    Ward,
    Armour,
    Evasion,
    Rage,
    Phys,
    Spirit,
}

impl ColorCode {
    pub fn escape(self) -> &'static str {
        if let Some(slot) = override_slot(self)
            && let Some(code) = OVERRIDES.get()[slot]
        {
            return code;
        }
        match self {
            ColorCode::Normal | ColorCode::Armour | ColorCode::Phys => "^xC8C8C8",
            ColorCode::Magic => "^x8888FF",
            ColorCode::Rare | ColorCode::Ward => "^xFFFF77",
            ColorCode::Unique => "^xAF6025",
            ColorCode::Relic => "^x60C060",
            ColorCode::Gem => "^x74CABF",
            ColorCode::Currency => "^xAA9E82",
            ColorCode::Custom => "^x5CF0BB",
            ColorCode::Source | ColorCode::Es => "^x88FFFF",
            ColorCode::Unsupported => "^xF05050",
            ColorCode::Disabled => "^x7F7F7F",
            ColorCode::Warning | ColorCode::Rage => "^xFF9922",
            ColorCode::Tip => "^x80A080",
            ColorCode::Fire => "^xB97123",
            ColorCode::Cold => "^x3F6DB3",
            ColorCode::Lightning => "^xADAA47",
            ColorCode::Chaos => "^xD02090",
            ColorCode::Positive | ColorCode::Evasion => "^x33FF77",
            ColorCode::Negative => "^xDD0022",
            ColorCode::Highlight => "^xFF0000",
            ColorCode::Strength | ColorCode::Life => "^xE05030",
            ColorCode::Dexterity => "^x70FF70",
            ColorCode::Intelligence | ColorCode::Mana => "^x7070FF",
            ColorCode::Spirit => "^xF5D076",
        }
    }

    pub fn color(self) -> Color32 {
        parse_hex_color(&self.escape()[2..]).unwrap_or(Color32::WHITE)
    }
}

/// `updateColorCode`: replaces the POSITIVE, NEGATIVE or HIGHLIGHT code; `color` is the
/// settings' `0xRRGGBB` or `^xRRGGBB` form.
pub fn update_color_code(code: ColorCode, color: &str) {
    let Some(slot) = override_slot(code) else { return };
    let escape = match color.strip_prefix('0') {
        Some(rest) => format!("^{rest}"),
        None => color.to_string(),
    };
    let mut overrides = OVERRIDES.get();
    overrides[slot] = Some(intern(escape));
    OVERRIDES.set(overrides);
}

fn override_slot(code: ColorCode) -> Option<usize> {
    match code {
        ColorCode::Positive => Some(0),
        ColorCode::Negative => Some(1),
        ColorCode::Highlight => Some(2),
        _ => None,
    }
}

/// Codes are handed out as `&'static str`; each distinct one is leaked once.
fn intern(code: String) -> &'static str {
    static SEEN: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    let Ok(mut seen) = SEEN.lock() else { return Box::leak(code.into_boxed_str()) };
    if let Some(existing) = seen.iter().find(|s| **s == code) {
        return existing;
    }
    let leaked: &'static str = Box::leak(code.into_boxed_str());
    seen.push(leaked);
    leaked
}

/// `colorCodes[name]` for the class and rarity names the UI looks up dynamically
/// (`colorCodes[className:upper()]`).
pub fn color_code(name: &str) -> Option<&'static str> {
    Some(match name {
        "NORMAL" => "^xC8C8C8",
        "MAGIC" => "^x8888FF",
        "RARE" => "^xFFFF77",
        "UNIQUE" => "^xAF6025",
        "RELIC" => "^x60C060",
        "SCION" => "^xFFF0F0",
        "MARAUDER" | "WARRIOR" => "^xE05030",
        "RANGER" | "HUNTRESS" => "^x70FF70",
        "WITCH" | "SORCERESS" => "^x7070FF",
        "DUELIST" | "MERCENARY" => "^xE0E070",
        "TEMPLAR" | "DRUID" => "^xC040FF",
        "SHADOW" | "MONK" => "^x30C0D0",
        _ => return None,
    })
}

/// The colour of a `^0`-`^9` escape.
pub fn escape_color(digit: u8) -> Color32 {
    let (r, g, b) = match digit {
        b'0' => (0.0, 0.0, 0.0),
        b'1' => (1.0, 0.0, 0.0),
        b'2' => (0.0, 1.0, 0.0),
        b'3' => (0.0, 0.0, 1.0),
        b'4' => (1.0, 1.0, 0.0),
        b'5' => (1.0, 0.0, 1.0),
        b'6' => (0.0, 1.0, 1.0),
        b'8' => (0.7, 0.7, 0.7),
        b'9' => (0.4, 0.4, 0.4),
        _ => (1.0, 1.0, 1.0),
    };
    Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}

/// Parses `RRGGBB`.
pub fn parse_hex_color(hex: &str) -> Option<Color32> {
    if hex.len() != 6 {
        return None;
    }
    let channel = |i: usize| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok();
    Some(Color32::from_rgb(channel(0)?, channel(2)?, channel(4)?))
}
