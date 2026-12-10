//! The "enter URL or code" box shared by the Import/Export and Party tabs (`importCodeHandle`):
//! what the text is, and the status line shown next to it.

use pob_lua_pattern::{matches, replace};
use serde_json::Value as Json;

use super::sites::{SITES, site_for_url, url_decode};
use crate::format::ColorCode;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum CodeInput {
    #[default]
    Empty,
    Invalid,
    /// A build site link (index into [`SITES`]) still to be downloaded.
    Site { site: usize, url: String },
    /// A decoded build code.
    Xml(String),
    /// A character from the PoE API (`{"character": {...}}`).
    Character(Json),
}

impl CodeInput {
    pub fn is_valid(&self) -> bool {
        !matches!(self, CodeInput::Empty | CodeInput::Invalid)
    }
}

/// The classified input and its status text.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CodeState {
    pub input: CodeInput,
    pub detail: String,
}

/// Classifies the box's text. `allow_json` accepts character JSON (the Lua accepts it in dev
/// mode only); the party tab never does.
pub fn classify(buf: &str, allow_json: bool) -> CodeState {
    if buf.is_empty() {
        return CodeState::default();
    }
    let invalid = |detail: &str| CodeState { input: CodeInput::Invalid, detail: format!("{}{detail}", ColorCode::Negative.escape()) };
    let valid = |input: CodeInput, detail: String| CodeState { input, detail: format!("{}{detail}", ColorCode::Positive.escape()) };
    let mut url = replace(&replace(buf, "^[%s?]+", ""), "[%s?]+$", "");
    if matches(&url, "youtube%.com/redirect%?").is_some() || matches(&url, "google%.com/url%?").is_some() {
        url = url_decode(&replace(&url, ".*[?&]q=([^&]+).*", "%1"));
    }
    if let Some(site) = site_for_url(&url) {
        let detail = format!("URL is valid ({})", SITES[site].label);
        return valid(CodeInput::Site { site, url }, detail);
    }
    if allow_json && matches(&url, "^%{.*%}$").is_some() {
        let Ok(json) = serde_json::from_str::<Json>(&url) else { return invalid("Invalid JSON format (decode error)") };
        let Some(character) = json.get("character") else { return invalid("Invalid JSON format (character missing)") };
        if character.get("equipment").is_none() || character.get("passives").is_none() {
            return invalid("Invalid JSON format (equipment or passives missing)");
        }
        return valid(CodeInput::Character(character.clone()), "JSON is valid".into());
    }
    match pob_build::share::decode_build_code(buf) {
        Ok(xml) => valid(CodeInput::Xml(xml), "Code is valid".into()),
        Err(_) => invalid("Invalid input"),
    }
}

/// The trimmed (and unwrapped) link to show in the box once a site link is recognised.
pub fn normalised_text(state: &CodeState) -> Option<&str> {
    match &state.input {
        CodeInput::Site { url, .. } => Some(url),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_invalid() {
        assert_eq!(classify("", true), CodeState::default());
        let state = classify("!!!", true);
        assert_eq!(state.input, CodeInput::Invalid);
        assert!(state.detail.ends_with("Invalid input"));
    }

    #[test]
    fn site_links_are_trimmed_and_unwrapped() {
        let state = classify("  https://pobb.in/abc ?", false);
        assert_eq!(state.input, CodeInput::Site { site: 2, url: "https://pobb.in/abc".into() });
        assert!(state.detail.ends_with("URL is valid (pobb.in)"));
        let redirect = "https://www.youtube.com/redirect?event=x&q=https%3A%2F%2Fpobb.in%2Fxyz&v=1";
        assert_eq!(normalised_text(&classify(redirect, false)), Some("https://pobb.in/xyz"));
    }

    #[test]
    fn build_codes() {
        let code = pob_build::BuildDocument::new().to_code().unwrap();
        let state = classify(&code, false);
        assert!(matches!(state.input, CodeInput::Xml(ref xml) if xml.contains("PathOfBuilding2")));
        assert!(state.detail.ends_with("Code is valid"));
    }

    #[test]
    fn character_json() {
        let json = r#"{"character":{"name":"A","equipment":[],"passives":{}}}"#;
        assert!(matches!(classify(json, true).input, CodeInput::Character(_)));
        assert_eq!(classify(json, false).input, CodeInput::Invalid);
        assert!(classify(r#"{"character":{"name":"A"}}"#, true).detail.ends_with("(equipment or passives missing)"));
        assert!(classify(r#"{"foo":1}"#, true).detail.ends_with("(character missing)"));
        assert!(classify("{not json}", true).detail.ends_with("(decode error)"));
    }
}
