//! The Options popup against Lua's: the same control changes, then Save (or Cancel and a
//! settings save), give the same `<Misc>` attributes in `Settings.xml`.

use std::collections::BTreeMap;
use std::path::PathBuf;

use pob_build::xml::{self, XmlChild};
use pob_oracle::Oracle;

use super::{Check, Edit, OptionsPopup};
use crate::format::ColorCode;
use crate::settings::Settings;

/// Each control change as Lua drives it on `main.popups[1].controls` (`c`) and as the popup's
/// edit. The DPI dropdown reopens the Lua popup, so it goes first.
fn edits() -> Vec<(&'static str, Edit)> {
    let checks = [
        ("betaTest", Check::BetaTest, true),
        ("edgeSearchHighlight", Check::EdgeSearchHighlight, false),
        ("showFlavourText", Check::ShowFlavourText, false),
        ("showAnimations", Check::ShowAnimations, false),
        ("showAllItemAffixes", Check::ShowAllItemAffixes, false),
        ("disableScrollControlInteraction", Check::DisableScrollControlInteraction, true),
        ("showThousandsSeparators", Check::ShowThousandsSeparators, false),
        ("titlebarName", Check::TitlebarName, false),
        ("showWarnings", Check::ShowWarnings, false),
        ("slotOnlyTooltips", Check::SlotOnlyTooltips, false),
        ("migrateAugments", Check::MigrateAugments, false),
        ("notSupportedModTooltips", Check::NotSupportedModTooltips, false),
        ("invertSliderScrollDirection", Check::InvertSliderScrollDirection, true),
    ];
    let mut edits = vec![
        ("c.dpiScaleOverride:SetSel(3); c = main.popups[1].controls", Edit::DpiScale(125.0)),
        ("c.connectionProtocol:SetSel(3)", Edit::Protocol(2)),
        ("c.proxyType:SetSel(2)", Edit::ProxyScheme(1)),
        ("c.proxyURL:SetText('localhost:1080', true)", Edit::ProxyHost("localhost:1080".into())),
        ("c.buildPath:SetText('C:/PoB Builds', true)", Edit::BuildPath("C:/PoB Builds".into())),
        ("c.nodePowerTheme:SetSel(3)", Edit::NodePowerTheme("GREEN/BLUE")),
        ("c.colorPositive:SetText('0x12AB34', true)", Edit::Color(0, "0x12AB34".into())),
        ("c.colorNegative:SetText('0xZZ', true)", Edit::Color(1, "0xZZ".into())),
        ("c.colorHighlight:SetText('0x00FFFF', true)", Edit::Color(2, "0x00FFFF".into())),
        ("c.thousandsSeparator:SetText('.', true)", Edit::ThousandsSeparator(".".into())),
        ("c.decimalSeparator:SetText(',', true)", Edit::DecimalSeparator(",".into())),
        ("c.defaultGemQuality:SetText('30', true)", Edit::GemQuality("30".into())),
        ("c.defaultItemQuality:SetText('25', true)", Edit::ItemQuality("25".into())),
        ("c.defaultCharLevel:SetText('250', true)", Edit::CharLevel("250".into())),
        ("c.defaultItemAffixQualitySlider:SetVal(0.734)", Edit::AffixQuality(0.734)),
    ];
    for (control, check, on) in checks {
        let lua: &'static str = format!("c.{control}.state = {on}; c.{control}.changeFunc({on})").leak();
        edits.push((lua, Edit::Check(check, on)));
    }
    edits
}

/// Opens Lua's popup, runs the changes, presses the button and saves the settings into
/// `__dir`.
fn lua_settings(oracle: &Oracle, dir: &str, edits: &[(&str, Edit)], button: &str) -> String {
    let steps: Vec<&str> = edits.iter().map(|(lua, _)| *lua).collect();
    let code = format!(
        r#"
newBuild()
-- SimpleGraphic's default; the headless stub answers 1.
main.dpiScaleOverridePercent = 0
main.userPath = __dir
build.dbFileName = __dir .. "build.xml"
main:OpenOptionsPopup()
local c = main.popups[1].controls
{}
c.{button}.onClick()
main:SaveSettings()
local f = assert(io.open(__dir .. "Settings.xml", "r"))
local text = f:read("*a")
f:close()
return {{ text = text, popups = #main.popups, error = launch.promptMsg or false }}
"#,
        steps.join("\n")
    );
    oracle.lua().globals().set("__dir", dir).unwrap();
    let out = oracle.eval_json(&code).expect("Lua options popup");
    assert_eq!(out["error"], false, "Lua error prompt");
    assert_eq!(out["popups"], 0, "Lua popup still open");
    out["text"].as_str().expect("Settings.xml text").to_string()
}

fn misc(text: &str) -> BTreeMap<String, String> {
    let roots = xml::parse(text).expect("Settings.xml parses");
    let Some(XmlChild::Node(root)) = roots.into_iter().next() else { panic!("no root") };
    root.nodes().find(|n| n.elem == "Misc").expect("Misc").attrib.clone()
}

fn temp_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("pob-app-options-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn save_and_cancel_match_lua_settings() {
    let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let dir = temp_dir();
    let lua_dir = format!("{}/", dir.to_string_lossy().replace('\\', "/"));
    let edits = edits();

    let lua_saved = misc(&lua_settings(&oracle, &lua_dir, &edits, "save"));
    let mut settings = Settings::default();
    let mut popup = OptionsPopup::open(&settings);
    for (_, edit) in &edits {
        popup.edit(&mut settings, edit.clone());
    }
    assert_eq!(ColorCode::Positive.escape(), "^x12AB34", "colours change while the popup is open");
    assert_eq!(ColorCode::Negative.escape(), "^xDD0022", "an incomplete colour is ignored");
    popup.save(&mut settings);
    assert_eq!(misc(&settings.compose()), lua_saved, "after Save");

    // Cancel on a fresh Lua state: every option is back to its default when saved.
    let fresh = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
    let lua_cancelled = misc(&lua_settings(&fresh, &lua_dir, &edits, "cancel"));
    let mut settings = Settings::default();
    let mut popup = OptionsPopup::open(&settings);
    for (_, edit) in &edits {
        popup.edit(&mut settings, edit.clone());
    }
    assert_ne!(settings, Settings::default());
    popup.cancel(&mut settings);
    assert_eq!(settings, Settings::default());
    assert_eq!(misc(&settings.compose()), lua_cancelled, "after Cancel");
    assert_eq!(ColorCode::Positive.escape(), "^x33FF77", "Cancel restores the colours");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn reopening_shows_the_saved_connection_and_path() {
    let mut settings = Settings::default();
    let mut popup = OptionsPopup::open(&settings);
    popup.edit(&mut settings, Edit::ProxyScheme(2));
    popup.edit(&mut settings, Edit::ProxyHost("proxy:8080".into()));
    popup.edit(&mut settings, Edit::BuildPath(r"D:\Builds\".into()));
    popup.edit(&mut settings, Edit::ThousandsSeparator("a".into()));
    popup.edit(&mut settings, Edit::CharLevel("4x2".into()));
    popup.save(&mut settings);
    assert_eq!(settings.proxy_url.as_deref(), Some("socks5h://proxy:8080"));
    assert_eq!(settings.build_path.as_deref(), Some(r"D:\Builds\"));
    assert_eq!(settings.number_format.thousands_separator, "", "letters are filtered out");
    assert_eq!(settings.default_char_level, Some(42.0));

    let reopened = OptionsPopup::open(&settings);
    assert_eq!((reopened.proxy_scheme, reopened.proxy_host.as_str(), reopened.build_path.as_str()), (2, "proxy:8080", r"D:\Builds\"));
    let mut cleared = OptionsPopup::open(&settings);
    cleared.edit(&mut settings, Edit::ProxyHost("  ".into()));
    cleared.edit(&mut settings, Edit::BuildPath(" ".into()));
    cleared.save(&mut settings);
    assert_eq!((settings.proxy_url.as_deref(), settings.build_path.as_deref()), (None, None));
}
