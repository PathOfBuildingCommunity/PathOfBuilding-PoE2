//! The mod line `GenerateModWeights` puts on the test item for a trade stat.

use pob_core::lua_fmt::num_to_string;
use pob_lua_pattern as lp;

use crate::data::QueryMod;

/// The test line and the stat value it was made with (`tradeModValue`, which the weight is
/// divided by).
pub fn test_mod_line(entry: &QueryMod, category: &str, affix_quality: f64) -> Option<(String, f64)> {
    let range = entry.ranges.get(category)?;
    let trade_value = ((range.max - range.min) * affix_quality + range.min).ceil();
    let mut value = trade_value;
    let special = &entry.special_case_data;
    let template = if (value == 1.0 || value == -1.0) && special.override_mod_line_singular.is_some() {
        special.override_mod_line_singular.clone()
    } else if value != 1.0 && value != -1.0 && special.override_mod_line_plural.is_some() {
        special.override_mod_line_plural.clone()
    } else {
        special.override_mod_line.clone()
    };
    let mut line = template.unwrap_or_else(|| entry.trade_mod.text.clone());
    if entry.invert_on_negative && value < 0.0 {
        line = swap_inverse(&line);
        value = -value;
    }
    let number = num_to_string(value);
    line = if line.contains("+#") && value >= 0.0 {
        line.replace('#', &number)
    } else if entry.use_positive_sign && value >= 0.0 {
        line.replace('#', &format!("+{number}"))
    } else {
        lp::replace(&line, "+?#", &lp_escape_repl(&number))
    };
    Some((line.replace("(Local)", ""), trade_value))
}

/// The generator's `swapInverse`: swaps the first increased/reduced, more/less or
/// slower/faster word for its antonym.
pub fn swap_inverse(line: &str) -> String {
    let pairs = [
        ("increased", "([^ ]+) increased", "%1 reduced"),
        ("reduced", "([^ ]+) reduced", "%1 increased"),
        ("more", "([^ ]+) more", "%1 less"),
        ("less", "([^ ]+) less", "%1 more"),
        ("expires ([^ ]+) slower", "([^ ]+) slower", "%1 faster"),
        ("expires ([^ ]+) faster", "([^ ]+) faster", "%1 slower"),
    ];
    for (test, pattern, repl) in pairs {
        if lp::matches(line, test).is_some() {
            return lp::replace(line, pattern, repl);
        }
    }
    line.to_string()
}

/// A gsub replacement string that inserts `text` literally.
fn lp_escape_repl(text: &str) -> String {
    text.replace('%', "%%")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::data::{ModRange, SpecialCase, TradeStat};

    fn entry(text: &str, min: f64, max: f64) -> QueryMod {
        QueryMod {
            trade_mod: TradeStat { id: "explicit.stat_1".into(), text: text.into(), kind: None },
            special_case_data: SpecialCase::default(),
            invert_on_negative: false,
            use_positive_sign: false,
            ranges: BTreeMap::from([("Ring".to_string(), ModRange { min, max })]),
        }
    }

    #[test]
    fn midpoint_rounds_up() {
        assert_eq!(test_mod_line(&entry("#% increased Attack Speed", 5.0, 10.0), "Ring", 0.5), Some(("8% increased Attack Speed".into(), 8.0)));
        assert_eq!(test_mod_line(&entry("+# to maximum Life", 10.0, 20.0), "Ring", 0.5), Some(("+15 to maximum Life".into(), 15.0)));
        assert_eq!(test_mod_line(&entry("+# to maximum Life", 10.0, 20.0), "Belt", 0.5), None);
    }

    #[test]
    fn signs_and_inversion() {
        let mut e = entry("# to Strength", 5.0, 5.0);
        e.use_positive_sign = true;
        assert_eq!(test_mod_line(&e, "Ring", 0.5).unwrap().0, "+5 to Strength");

        let mut e = entry("#% increased Mana Cost", -20.0, -10.0);
        e.invert_on_negative = true;
        assert_eq!(test_mod_line(&e, "Ring", 0.5), Some(("15% reduced Mana Cost".into(), -15.0)));

        assert_eq!(test_mod_line(&entry("+#% to Fire Resistance", -20.0, -20.0), "Ring", 0.5).unwrap().0, "-20% to Fire Resistance");
        assert_eq!(test_mod_line(&entry("# to Armour (Local)", 1.0, 1.0), "Ring", 0.5).unwrap().0, "1 to Armour ");
    }

    #[test]
    fn special_cases() {
        let mut e = entry("You can apply # additional Curses", 1.0, 1.0);
        e.special_case_data.override_mod_line_singular = Some("You can apply an additional Curse".into());
        assert_eq!(test_mod_line(&e, "Ring", 0.5).unwrap().0, "You can apply an additional Curse");
    }

    #[test]
    fn inverse_words() {
        assert_eq!(swap_inverse("10% increased Damage"), "10% reduced Damage");
        assert_eq!(swap_inverse("Debuffs on you expire 10% faster"), "Debuffs on you expire 10% faster");
        assert_eq!(swap_inverse("Curses expires 10% slower"), "Curses expires 10% faster");
        assert_eq!(swap_inverse("plain"), "plain");
    }
}
