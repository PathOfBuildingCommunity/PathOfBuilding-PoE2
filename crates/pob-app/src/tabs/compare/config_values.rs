//! Config values as the Compare tab shows and compares them (`FormatConfigValue`,
//! `NormalizeConfigVals`).

use pob_build::config::{ConfigOption, ConfigValue, OptionKind};

use crate::format::ColorCode;

/// `FormatConfigValue`.
pub fn format_config_value(option: &ConfigOption, value: Option<&ConfigValue>) -> String {
    let Some(value) = value else { return "^8(not set)".into() };
    match option.kind {
        Some(OptionKind::Check) => {
            if value_truthy(value) {
                format!("{}Yes", ColorCode::Positive.escape())
            } else {
                format!("{}No", ColorCode::Negative.escape())
            }
        }
        Some(OptionKind::List) => option.list.iter().find(|c| c.val == *value).map_or_else(|| value.to_lua_string(), |c| c.label.clone()),
        _ => value.to_lua_string(),
    }
}

/// `NormalizeConfigVals`: unset checks are false and unset numbers 0, so they compare equal
/// to explicit defaults.
pub fn normalize(option: &ConfigOption, value: Option<&ConfigValue>) -> Option<ConfigValue> {
    match option.kind {
        Some(OptionKind::Check) => Some(value.cloned().filter(value_truthy).unwrap_or(ConfigValue::Bool(false))),
        Some(OptionKind::Count | OptionKind::Integer | OptionKind::Float) => Some(value.cloned().unwrap_or(ConfigValue::Num(0.0))),
        _ => value.cloned(),
    }
}

/// Lua truthiness: everything but `false` (an unset value is `None`).
fn value_truthy(value: &ConfigValue) -> bool {
    *value != ConfigValue::Bool(false)
}
