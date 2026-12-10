//! The OAuth tokens `Main.lua` keeps in the `Accounts` element (`main.lastToken`,
//! `lastRefreshToken`, `tokenExpiry`), shared by the character import and the trader.

use pob_build::xml::XmlNode;

use super::Settings;

const ELEM: &str = "Accounts";

/// An access token and what renews it.
#[derive(Clone, Debug, PartialEq)]
pub struct ApiTokens {
    pub access: String,
    pub refresh: String,
    /// Unix time the access token expires at.
    pub expiry: i64,
}

impl Settings {
    /// The saved tokens, expired or not; `None` without both tokens.
    pub fn api_tokens(&self) -> Option<ApiTokens> {
        let accounts = self.other_sections.iter().find(|n| n.elem == ELEM)?;
        Some(ApiTokens {
            access: accounts.attr("lastToken").filter(|t| !t.is_empty())?.to_string(),
            refresh: accounts.attr("lastRefreshToken")?.to_string(),
            expiry: accounts.attr("tokenExpiry").and_then(|e| e.parse::<f64>().ok()).unwrap_or(0.0) as i64,
        })
    }

    /// Stores or clears the tokens. Lua writes `tostring(nil)` for a cleared expiry.
    pub(super) fn set_api_tokens(&mut self, tokens: Option<&ApiTokens>) {
        let index = match self.other_sections.iter().position(|n| n.elem == ELEM) {
            Some(i) => i,
            None => {
                self.other_sections.insert(0, XmlNode::new(ELEM));
                0
            }
        };
        let accounts = &mut self.other_sections[index];
        accounts.set_attr("lastToken", tokens.map(|t| t.access.clone()));
        accounts.set_attr("lastRefreshToken", tokens.map(|t| t.refresh.clone()));
        let expiry = tokens.map_or_else(|| "nil".to_string(), |t| t.expiry.to_string());
        accounts.set_attr("tokenExpiry", Some(expiry));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_round_trip_through_accounts() {
        let mut settings = Settings::default();
        assert_eq!(settings.api_tokens(), None);
        let tokens = ApiTokens { access: "a".into(), refresh: "r".into(), expiry: 12 };
        settings.set_api_tokens(Some(&tokens));
        let reparsed = Settings::parse(&settings.compose()).unwrap();
        assert_eq!(reparsed.api_tokens(), Some(tokens));
        settings.set_api_tokens(None);
        let accounts = settings.other_sections.iter().find(|n| n.elem == ELEM).unwrap();
        assert_eq!((accounts.attr("lastToken"), accounts.attr("tokenExpiry")), (None, Some("nil")));
        assert_eq!(settings.api_tokens(), None);
    }

    #[test]
    fn keeps_the_other_account_attributes() {
        let mut settings = Settings::default();
        settings.other_sections.push(XmlNode::new(ELEM).with_attr("lastAccountName", "someone"));
        settings.set_api_tokens(Some(&ApiTokens { access: "a".into(), refresh: "r".into(), expiry: 5 }));
        let accounts = &settings.other_sections[0];
        assert_eq!((accounts.attr("lastAccountName"), accounts.attr("lastToken")), (Some("someone"), Some("a")));
    }
}
