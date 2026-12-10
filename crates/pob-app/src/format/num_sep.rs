//! `formatNumSep` from `Modules/Common.lua`.

use pob_lua_pattern::{find, matches, replace, replace_with};

/// The `main` options `formatNumSep` reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumberFormat {
    pub show_thousands_separators: bool,
    pub thousands_separator: String,
    pub decimal_separator: String,
}

impl Default for NumberFormat {
    fn default() -> Self {
        Self { show_thousands_separators: true, thousands_separator: ",".into(), decimal_separator: ".".into() }
    }
}

/// Inserts thousands separators and swaps the decimal separator in every number of
/// `text` that has at least two digits, keeping a leading colour escape attached.
pub fn format_num_sep(text: &str, fmt: &NumberFormat) -> String {
    replace_with(text, "(%^?x?%x?%x?%x?%x?%x?%x?-?%d+%.?%d+)", |caps| Some(format_inner(&caps.str(0), fmt)))
}

fn format_inner(m: &str, fmt: &NumberFormat) -> String {
    let colour = matches(m, "(^x%x%x%x%x%x%x)")
        .or_else(|| matches(m, "(%^%d)"))
        .map(|c| c.str(0).into_owned())
        .unwrap_or_default();
    let stripped = replace(&replace(m, "(^x%x%x%x%x%x%x)", ""), "(%^%d)", "");
    if stripped.is_empty() || (colour.is_empty() && find(m, "%^", 1, false).is_some()) {
        return m.to_string();
    }
    let Some(found) = find(&stripped, "(-?)(%d+)(%.?%d*)", 1, false) else { return m.to_string() };
    let minus = found.captures[0].text().into_owned();
    let mut integer = found.captures[1].text().into_owned();
    let fraction = found.captures[2].text().into_owned();
    if fmt.show_thousands_separators {
        let rev_sep = reverse(&fmt.thousands_separator);
        let grouped = replace_with(&reverse(&integer), "(%d%d%d)", |c| Some(format!("{}{rev_sep}", c.str(0))));
        integer = reverse(&grouped);
        // The separator is reversed but the search is a plain find on the restored string,
        // so only single-character separators get their leading copy removed.
        if !fmt.thousands_separator.is_empty() && find(&integer, &rev_sep, 1, true).is_some_and(|f| f.start == 1) {
            integer = integer.chars().skip(1).collect();
        }
    }
    format!("{colour}{minus}{integer}{}", replace(&fraction, "%.", &escape_repl(&fmt.decimal_separator)))
}

fn reverse(s: &str) -> String {
    s.chars().rev().collect()
}

/// Separators are inserted literally rather than as `gsub` replacement templates.
fn escape_repl(s: &str) -> String {
    s.replace('%', "%%")
}

#[cfg(test)]
mod tests {
    use pob_oracle::Oracle;

    use super::*;

    const INPUTS: [&str; 16] = [
        "0",
        "12",
        "123",
        "1234",
        "-1234567",
        "1234567.891",
        "999999.5",
        "^71234567",
        "^xFF00001234.5",
        "^x33FF77-98765.4321",
        "Life: 12345 / Mana: 678901",
        "1.5",
        "100%",
        "^",
        "x123456",
        "1e+20",
    ];

    #[test]
    fn matches_lua_format_num_sep() {
        let oracle = Oracle::boot(&Oracle::repo_root()).expect("boot oracle");
        let settings = [
            NumberFormat::default(),
            NumberFormat { show_thousands_separators: false, ..NumberFormat::default() },
            NumberFormat { show_thousands_separators: true, thousands_separator: ".".into(), decimal_separator: ",".into() },
            NumberFormat { show_thousands_separators: true, thousands_separator: " ".into(), decimal_separator: "'".into() },
            NumberFormat { show_thousands_separators: true, thousands_separator: String::new(), decimal_separator: ".".into() },
        ];
        for fmt in &settings {
            let globals = oracle.lua().globals();
            let main: pob_oracle::mlua::Table = globals.get("main").expect("main");
            main.set("showThousandsSeparators", fmt.show_thousands_separators).unwrap();
            main.set("thousandsSeparator", fmt.thousands_separator.as_str()).unwrap();
            main.set("decimalSeparator", fmt.decimal_separator.as_str()).unwrap();
            for input in INPUTS {
                globals.set("__input", input).unwrap();
                let lua = oracle.eval_json("return (formatNumSep(__input))").expect("formatNumSep");
                assert_eq!(format_num_sep(input, fmt), lua.as_str().unwrap(), "input {input:?} with {fmt:?}");
            }
        }
    }
}
