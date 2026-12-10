//! Lua value conversions the build file format depends on.

pub use pob_core::lua_fmt::lua_tonumber;
use pob_core::lua_fmt::num_to_string;

/// `tostring(v)` of an optional number: `"nil"` when absent.
pub fn tostring_opt(v: Option<f64>) -> String {
    v.map_or_else(|| "nil".to_string(), num_to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tonumber() {
        assert_eq!(lua_tonumber(" 12 "), Some(12.0));
        assert_eq!(lua_tonumber("-1.5"), Some(-1.5));
        assert_eq!(lua_tonumber("0x10"), Some(16.0));
        assert_eq!(lua_tonumber("1e3"), Some(1000.0));
        assert_eq!(lua_tonumber(""), None);
        assert_eq!(lua_tonumber("abc"), None);
        assert_eq!(lua_tonumber("inf"), None);
    }
}
