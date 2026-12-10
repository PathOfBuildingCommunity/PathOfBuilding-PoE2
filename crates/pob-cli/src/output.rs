//! Printing the main output as JSON or a table.

use pob_core::lua_fmt::num_to_string;
use serde_json::{Map, Value as Json};

/// Keeps only the named stats, in the order given; unknown names are reported as missing.
pub fn filter(output: Map<String, Json>, stats: &[String]) -> (Map<String, Json>, Vec<String>) {
    if stats.is_empty() {
        return (output, Vec::new());
    }
    let mut kept = Map::new();
    let mut missing = Vec::new();
    for stat in stats {
        match output.get(stat) {
            Some(v) => {
                kept.insert(stat.clone(), v.clone());
            }
            None => missing.push(stat.clone()),
        }
    }
    (kept, missing)
}

pub fn json(output: &Map<String, Json>) -> String {
    serde_json::to_string_pretty(output).expect("output is plain JSON")
}

/// `name  value` rows sorted by name, numbers in Lua's `tostring` form.
pub fn table(output: &Map<String, Json>) -> String {
    let width = output.keys().map(String::len).max().unwrap_or(0);
    let mut rows: Vec<(&String, String)> = output.iter().map(|(k, v)| (k, cell(v))).collect();
    rows.sort_by(|a, b| a.0.cmp(b.0));
    rows.iter().map(|(k, v)| format!("{k:<width$}  {v}\n")).collect()
}

fn cell(value: &Json) -> String {
    match value {
        Json::Number(n) => n.as_f64().map_or_else(|| n.to_string(), num_to_string),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample() -> Map<String, Json> {
        json!({ "Life": 1234.0, "TotalDPS": 56.5, "CanLeech": true }).as_object().unwrap().clone()
    }

    #[test]
    fn table_is_sorted_and_aligned() {
        assert_eq!(table(&sample()), "CanLeech  true\nLife      1234\nTotalDPS  56.5\n");
    }

    #[test]
    fn filters_named_stats() {
        let (kept, missing) = filter(sample(), &["TotalDPS".into(), "Nope".into()]);
        assert_eq!(kept.keys().collect::<Vec<_>>(), ["TotalDPS"]);
        assert_eq!(missing, ["Nope"]);
    }
}
