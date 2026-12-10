//! The stateless mod line helpers of `Classes/TradeHelpers.lua`.

use std::sync::OnceLock;

use pob_lua_pattern as lp;

use crate::data::trade_stats;

/// `modLineTemplate`: numbers replaced by `#`.
pub fn mod_line_template(line: &str) -> String {
    lp::replace(line, "%-?[%d]+%.?[%d]*", "#")
}

/// `modLineValue`: the midpoint of a `# to #` range, else (unless `only_from_to`) the
/// first number.
pub fn mod_line_value(line: &str, only_from_to: bool) -> Option<f64> {
    if let Some(c) = lp::matches(line, "(%-?%d+%.?%d*) to (%-?%d+%.?%d*)") {
        let (low, high) = (c.str(0).parse::<f64>().ok()?, c.str(1).parse::<f64>().ok()?);
        return Some((low + high) / 2.0);
    }
    if only_from_to {
        return None;
    }
    lp::matches(line, "%-?[%d]+%.?[%d]*").and_then(|c| c.str(0).parse().ok())
}

/// `swapInverse`: the line with its first increased/reduced, more/less or slower/faster
/// swapped and the number negated, and the word that was swapped.
pub fn swap_inverse(line: &str) -> (String, Option<&'static str>) {
    let pairs: [(&str, &str, &str, &'static str); 6] = [
        ("increased", "([^ ]+) increased", "-%1 reduced", "increased"),
        ("reduced", "([^ ]+) reduced", "-%1 increased", "reduced"),
        ("more", "([^ ]+) more", "-%1 less", "more"),
        ("less", "([^ ]+) less", "-%1 more", "less"),
        ("expires ([^ ]+) slower", "([^ ]+) slower", "-%1 faster", "slower"),
        ("expires ([^ ]+) faster", "([^ ]+) faster", "-%1 slower", "faster"),
    ];
    for (test, pattern, repl, key) in pairs {
        if lp::matches(line, test).is_some() {
            let swapped = lp::replace(line, pattern, repl);
            let changed = swapped != line;
            return (swapped, changed.then_some(key));
        }
    }
    (line.to_string(), None)
}

struct OptionStat {
    category: String,
    text: String,
    trade_id: String,
    pattern: Option<String>,
}

/// `getOptionTradeStatMap`: the option stats (ids with a `|option` part) of the enchant,
/// explicit and implicit categories.
fn option_stats() -> &'static [OptionStat] {
    static CELL: OnceLock<Vec<OptionStat>> = OnceLock::new();
    CELL.get_or_init(|| {
        let mut out = Vec::new();
        for category in trade_stats().iter().filter(|c| matches!(c.id.as_str(), "enchant" | "explicit" | "implicit")) {
            for entry in category.entries.iter().filter(|e| e.id.contains('|')) {
                // Only the first line: PoB splits timeless jewel mods into separate lines.
                let pattern = entry.text.contains('#').then(|| {
                    let first = lp::replace(&entry.text, "\n.*", "");
                    lp::replace(&lp::replace(&first, "(%+)", "%%+"), "#", "(%%d+)").to_lowercase()
                });
                out.push(OptionStat { category: category.id.clone(), text: entry.text.clone(), trade_id: entry.id.clone(), pattern });
            }
        }
        out
    })
}

/// `findTradeIdOption`: the option trade id a line matches, with its value for `#` options.
pub fn find_trade_id_option(line: &str, mod_type: &str) -> Option<(String, Option<f64>)> {
    let line = line.replace('\n', " ").to_lowercase();
    for stat in option_stats().iter().filter(|s| s.category == mod_type) {
        match &stat.pattern {
            Some(pattern) => {
                let Ok(Some(c)) = lp::try_match(line.as_bytes(), pattern.as_bytes(), 1) else { continue };
                return Some((stat.trade_id.clone(), c.get(0).and_then(|v| v.text().parse().ok())));
            }
            None if stat.text.to_lowercase() == line => return Some((stat.trade_id.clone(), None)),
            None => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec/System/TestTradeHelpers_spec.lua
    #[test]
    fn mod_line_values() {
        assert_eq!(mod_line_value("+50 to maximum Life", false), Some(50.0));
        assert_eq!(mod_line_value("Adds 10 to 20 Fire Damage", false), Some(15.0));
        assert_eq!(mod_line_value("Adds 10 to 15 Fire Damage", false), Some(12.5));
        assert_eq!(mod_line_value("-10% to Fire Resistance", false), Some(-10.0));
        assert_eq!(mod_line_value("+50 to maximum Life", true), None);
        assert_eq!(mod_line_template("Adds 1.5 to 20 Fire Damage"), "Adds # to # Fire Damage");
    }

    #[test]
    fn inverse() {
        assert_eq!(swap_inverse("10% increased Damage"), ("-10% reduced Damage".to_string(), Some("increased")));
        assert_eq!(swap_inverse("+5 to Strength"), ("+5 to Strength".to_string(), None));
    }

    #[test]
    fn trade_id_options() {
        assert_eq!(find_trade_id_option("+2 to Level of all Arc Skills", "explicit"), Some(("explicit.stat_448592698|98".to_string(), Some(2.0))));
        assert_eq!(find_trade_id_option("Allocates Abasement", "enchant"), Some(("enchant.stat_2954116742|7338".to_string(), None)));
        assert_eq!(find_trade_id_option("+100 to IQ", "explicit"), None);
    }
}
