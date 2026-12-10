//! The Options popup (`main:OpenOptionsPopup`). Most options change the settings at once, as
//! the Lua controls do, so the app reflects them while the popup is open; Cancel restores the
//! values from when it opened. The connection protocol, proxy and build path are applied on
//! Save only.

mod ui;

#[cfg(test)]
mod tests;

use pob_core::lua_fmt::num_to_string;

use crate::format::{ColorCode, update_color_code};
use crate::settings::Settings;

pub const PROTOCOLS: [(&str, u8); 3] = [("Auto", 0), ("IPv4", 1), ("IPv6", 2)];
pub const PROXY_SCHEMES: [(&str, &str); 3] = [("HTTP", "http"), ("SOCKS", "socks5"), ("SOCKS5H", "socks5h")];
pub const DPI_SCALES: [(&str, f64); 8] =
    [("Use system default", 0.0), ("100%", 100.0), ("125%", 125.0), ("150%", 150.0), ("175%", 175.0), ("200%", 200.0), ("225%", 225.0), ("250%", 250.0)];
pub const NODE_POWER_THEMES: [(&str, &str); 3] = [("Red & Blue", "RED/BLUE"), ("Red & Green", "RED/GREEN"), ("Green & Blue", "GREEN/BLUE")];
const COLOR_CODES: [ColorCode; 3] = [ColorCode::Positive, ColorCode::Negative, ColorCode::Highlight];

/// The check boxes, in the popup's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    BetaTest,
    EdgeSearchHighlight,
    ShowFlavourText,
    ShowAnimations,
    ShowAllItemAffixes,
    DisableScrollControlInteraction,
    ShowThousandsSeparators,
    TitlebarName,
    ShowWarnings,
    SlotOnlyTooltips,
    MigrateAugments,
    NotSupportedModTooltips,
    InvertSliderScrollDirection,
}

impl Check {
    fn get(self, s: &Settings) -> bool {
        match self {
            Check::BetaTest => s.beta_test.unwrap_or(false),
            Check::EdgeSearchHighlight => s.edge_search_highlight,
            Check::ShowFlavourText => s.show_flavour_text,
            Check::ShowAnimations => s.show_animations,
            Check::ShowAllItemAffixes => s.show_all_item_affixes,
            Check::DisableScrollControlInteraction => s.disable_scroll_control_interaction,
            Check::ShowThousandsSeparators => s.number_format.show_thousands_separators,
            Check::TitlebarName => s.show_titlebar_name,
            Check::ShowWarnings => s.show_warnings,
            Check::SlotOnlyTooltips => s.slot_only_tooltips,
            Check::MigrateAugments => s.migrate_augments,
            Check::NotSupportedModTooltips => s.not_supported_mod_tooltips,
            Check::InvertSliderScrollDirection => s.invert_slider_scroll_direction.unwrap_or(false),
        }
    }

    fn set(self, s: &mut Settings, on: bool) {
        match self {
            Check::BetaTest => s.beta_test = Some(on),
            Check::EdgeSearchHighlight => s.edge_search_highlight = on,
            Check::ShowFlavourText => s.show_flavour_text = on,
            Check::ShowAnimations => s.show_animations = on,
            Check::ShowAllItemAffixes => s.show_all_item_affixes = on,
            Check::DisableScrollControlInteraction => s.disable_scroll_control_interaction = on,
            Check::ShowThousandsSeparators => s.number_format.show_thousands_separators = on,
            Check::TitlebarName => s.show_titlebar_name = on,
            Check::ShowWarnings => s.show_warnings = on,
            Check::SlotOnlyTooltips => s.slot_only_tooltips = on,
            Check::MigrateAugments => s.migrate_augments = on,
            Check::NotSupportedModTooltips => s.not_supported_mod_tooltips = on,
            Check::InvertSliderScrollDirection => s.invert_slider_scroll_direction = Some(on),
        }
    }
}

/// A change made through one of the popup's controls.
#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    Protocol(u8),
    /// An index into [`PROXY_SCHEMES`].
    ProxyScheme(usize),
    ProxyHost(String),
    DpiScale(f64),
    BuildPath(String),
    NodePowerTheme(&'static str),
    /// POSITIVE, NEGATIVE or HIGHLIGHT (0, 1, 2) as typed, `0xRRGGBB`.
    Color(usize, String),
    Check(Check, bool),
    ThousandsSeparator(String),
    DecimalSeparator(String),
    GemQuality(String),
    ItemQuality(String),
    CharLevel(String),
    AffixQuality(f64),
}

pub struct OptionsPopup {
    saved: Settings,
    protocol: u8,
    proxy_scheme: usize,
    proxy_host: String,
    build_path: String,
    colors: [String; 3],
    gem_quality: String,
    item_quality: String,
    char_level: String,
}

/// What closing the popup asks of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Open,
    Saved,
    Cancelled,
}

impl OptionsPopup {
    pub fn open(settings: &Settings) -> Self {
        let (proxy_scheme, proxy_host) = settings
            .proxy_url
            .as_deref()
            .and_then(|url| url.split_once("://"))
            .map(|(scheme, host)| (PROXY_SCHEMES.iter().position(|(_, s)| *s == scheme).unwrap_or(0), host.to_string()))
            .unwrap_or_default();
        let colors = [&settings.color_positive, &settings.color_negative, &settings.color_highlight].map(|c| match c.strip_prefix('^') {
            Some(rest) => format!("0{rest}"),
            None => c.clone(),
        });
        Self {
            saved: settings.clone(),
            protocol: settings.connection_protocol.unwrap_or(0.0) as u8,
            proxy_scheme,
            proxy_host,
            build_path: settings.build_path.clone().unwrap_or_default(),
            colors,
            gem_quality: num_to_string(settings.default_gem_quality),
            item_quality: num_to_string(settings.default_item_quality),
            char_level: settings.default_char_level.map(num_to_string).unwrap_or_default(),
        }
    }

    /// A control's change callback.
    pub fn edit(&mut self, settings: &mut Settings, edit: Edit) {
        match edit {
            Edit::Protocol(p) => self.protocol = p,
            Edit::ProxyScheme(i) => self.proxy_scheme = i.min(PROXY_SCHEMES.len() - 1),
            Edit::ProxyHost(text) => self.proxy_host = text,
            Edit::DpiScale(percent) => settings.dpi_scale_override_percent = percent,
            Edit::BuildPath(text) => self.build_path = text,
            Edit::NodePowerTheme(theme) => settings.node_power_theme = theme.to_string(),
            Edit::Color(slot, text) => self.edit_color(settings, slot, text),
            Edit::Check(check, on) => check.set(settings, on),
            Edit::ThousandsSeparator(text) => settings.number_format.thousands_separator = separator(&text),
            Edit::DecimalSeparator(text) => settings.number_format.decimal_separator = separator(&text),
            Edit::GemQuality(text) => {
                self.gem_quality = digits(&text, 2);
                settings.default_gem_quality = self.gem_quality.parse().unwrap_or(0.0f64).min(23.0);
            }
            Edit::ItemQuality(text) => {
                self.item_quality = digits(&text, 2);
                settings.default_item_quality = self.item_quality.parse().unwrap_or(0.0f64).min(20.0);
            }
            Edit::CharLevel(text) => {
                self.char_level = digits(&text, 3);
                settings.default_char_level = Some(self.char_level.parse().unwrap_or(1.0f64).clamp(1.0, 100.0));
            }
            Edit::AffixQuality(value) => settings.default_item_affix_quality = (value.clamp(0.0, 1.0) * 100.0).round() / 100.0,
        }
    }

    /// A colour takes effect once it is a whole `0xRRGGBB`.
    fn edit_color(&mut self, settings: &mut Settings, slot: usize, text: String) {
        let text: String = text.chars().take(8).collect();
        let valid = pob_lua_pattern::matches(&text, "0x%x+").is_some_and(|c| c.str(0).len() == 8);
        if valid {
            update_color_code(COLOR_CODES[slot], &text);
            let target = [&mut settings.color_positive, &mut settings.color_negative, &mut settings.color_highlight];
            *target.into_iter().nth(slot).expect("three colours") = text.clone();
        }
        self.colors[slot] = text;
    }

    /// Save: applies the connection and build path fields.
    pub fn save(self, settings: &mut Settings) {
        settings.connection_protocol = Some(f64::from(self.protocol));
        settings.proxy_url = self.proxy_host.chars().any(char::is_alphanumeric).then(|| format!("{}://{}", PROXY_SCHEMES[self.proxy_scheme].1, self.proxy_host));
        settings.build_path = (!self.build_path.trim().is_empty()).then(|| {
            let path = self.build_path.clone();
            if path.ends_with(['/', '\\']) { path } else { format!("{path}/") }
        });
    }

    /// Cancel: every option back to its value when the popup opened.
    pub fn cancel(self, settings: &mut Settings) {
        let mut restored = self.saved;
        restored.mode = settings.mode.take();
        restored.shared_items = std::mem::take(&mut settings.shared_items);
        restored.other_sections = std::mem::take(&mut settings.other_sections);
        restored.build_sort_mode = std::mem::take(&mut settings.build_sort_mode);
        *settings = restored;
        apply_color_codes(settings);
    }
}

/// `updateColorCode` for the three configurable colours, as `LoadSettings` does.
pub fn apply_color_codes(settings: &Settings) {
    for (code, color) in COLOR_CODES.into_iter().zip([&settings.color_positive, &settings.color_negative, &settings.color_highlight]) {
        update_color_code(code, color);
    }
}

/// The separator boxes take one character that isn't a letter or digit.
fn separator(text: &str) -> String {
    text.chars().filter(|c| !c.is_ascii_alphanumeric()).take(1).collect()
}

/// The number boxes take up to `limit` digits.
fn digits(text: &str, limit: usize) -> String {
    text.chars().filter(char::is_ascii_digit).take(limit).collect()
}
