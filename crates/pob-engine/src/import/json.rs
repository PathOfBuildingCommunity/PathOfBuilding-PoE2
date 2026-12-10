//! Reading the PoE API's JSON the way the Lua reads `dkjson` tables.

use pob_lua_pattern::replace;
use serde_json::Value as Json;

pub trait JsonExt {
    fn str(&self, key: &str) -> Option<&str>;
    /// A number, or a string holding one.
    fn num(&self, key: &str) -> Option<f64>;
    /// Lua truthiness: present and not `false`/`null`.
    fn flag(&self, key: &str) -> bool;
    /// An array field, empty when missing.
    fn array(&self, key: &str) -> &[Json];
}

impl JsonExt for Json {
    fn str(&self, key: &str) -> Option<&str> {
        self.get(key).and_then(Json::as_str)
    }

    fn num(&self, key: &str) -> Option<f64> {
        match self.get(key)? {
            Json::Number(n) => n.as_f64(),
            Json::String(s) => lua_number(s),
            _ => None,
        }
    }

    fn flag(&self, key: &str) -> bool {
        !matches!(self.get(key), None | Some(Json::Null) | Some(Json::Bool(false)))
    }

    fn array(&self, key: &str) -> &[Json] {
        self.get(key).and_then(Json::as_array).map_or(&[], Vec::as_slice)
    }
}

/// Lua `tonumber` on a string.
pub fn lua_number(text: &str) -> Option<f64> {
    pob_build::lua::lua_tonumber(text)
}

/// `escapeGGGString`: the game's `[Tag|Text]` and `<style>{text}` markup reduced to text.
pub fn escape_ggg_string(text: &str) -> String {
    let s = replace(text, "<[^>]+>{([^}]+)}", "%1");
    let s = replace(&s, "%[([^|%]]+)%]", "%1");
    replace(&s, "%[[^|]+|([^|]+)%]", "%1")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_fields() {
        let v = json!({ "a": "x", "n": "12", "m": 3, "t": true, "f": false, "list": [1] });
        assert_eq!(v.str("a"), Some("x"));
        assert_eq!(v.num("n"), Some(12.0));
        assert_eq!(v.num("m"), Some(3.0));
        assert!(v.flag("t") && !v.flag("f") && !v.flag("missing"));
        assert_eq!(v.array("list").len(), 1);
        assert!(v.array("missing").is_empty());
    }

    #[test]
    fn escapes_game_markup() {
        assert_eq!(escape_ggg_string("[Ward|Runic Ward]"), "Runic Ward");
        assert_eq!(escape_ggg_string("+30 to [Spirit|Spirit]"), "+30 to Spirit");
        assert_eq!(escape_ggg_string("[Charm] Slot"), "Charm Slot");
        assert_eq!(escape_ggg_string("<unique>{Doom Loop}"), "Doom Loop");
    }
}
