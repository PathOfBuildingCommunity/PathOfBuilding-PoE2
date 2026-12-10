//! `spec/System/TestUtils_spec.lua`: `utils.stringify` and reading its output back with
//! `lua_literal`. Every string is also checked against the Lua original on the same value.

use std::sync::{Mutex, OnceLock};

use pob_core::lua_literal::parse_return;
use pob_core::lua_stringify::{STable, SVal, stringify};
use pob_oracle::Oracle;
use serde_json::{Value as Json, json};

static ORACLE: OnceLock<Mutex<Oracle>> = OnceLock::new();

/// `utils.stringify(value, allow_newlines, tabs)`, asserted equal to Lua's output for
/// `lua_value`, the same value written as a Lua expression.
fn stringify_like_lua(value: &SVal, lua_value: &str, allow_newlines: bool, tabs: usize) -> String {
    let got = stringify(value, allow_newlines, tabs).unwrap();
    let want = lua_stringify(&format!("{lua_value}, {allow_newlines}, {tabs}"));
    assert_eq!(Some(got.as_str()), want.as_deref(), "Lua stringify({lua_value})");
    got
}

/// `utils.stringify(<lua_args>)` run by the Lua original; `None` when it raises.
fn lua_stringify(lua_args: &str) -> Option<String> {
    let oracle = ORACLE.get_or_init(|| Mutex::new(Oracle::boot(&Oracle::repo_root()).unwrap()));
    let oracle = oracle.lock().unwrap_or_else(|e| e.into_inner());
    let code = format!(r#"local ok, s = pcall(require("Modules/Utils").stringify, {lua_args}) return ok and s or false"#);
    oracle.eval_json(&code).unwrap().as_str().map(str::to_string)
}

/// The spec's `serializeAndLoad`: the loaded value and the literal.
fn serialize_and_load(value: &SVal, lua_value: &str, allow_newlines: bool) -> (Json, String) {
    let text = stringify_like_lua(value, lua_value, allow_newlines, 0);
    let loaded = parse_return(&format!("return {text}")).unwrap_or_else(|e| panic!("{e} in {text:?}"));
    (loaded, text)
}

fn table(array: Vec<SVal>, map: Vec<(SVal, SVal)>) -> SVal {
    SVal::Table(STable { array, map })
}

fn s(text: &str) -> SVal {
    SVal::Str(text.to_string())
}

#[test]
fn scalars_stringifies_strings_with_quotes() {
    assert_eq!(stringify_like_lua(&s("hello"), r#""hello""#, false, 0), r#""hello""#);
}

#[test]
fn scalars_strips_newlines_from_strings_by_default() {
    assert_eq!(stringify_like_lua(&s("a\nb"), r#""a\nb""#, false, 0), r#""a b""#);
}

#[test]
fn scalars_preserves_newlines_when_allowed() {
    let (out, _) = serialize_and_load(&s("a\nb"), r#""a\nb""#, true);
    assert_eq!(out, json!("a\nb"));
}

#[test]
fn scalars_does_not_use_long_string_form_for_newline_free_strings() {
    assert_eq!(stringify_like_lua(&s("ab"), r#""ab""#, true, 0), r#""ab""#);
}

#[test]
fn scalars_escapes_quotes_and_backslashes() {
    let input = "a\"b\\c";
    let (out, _) = serialize_and_load(&s(input), r#"'a"b\\c'"#, true);
    assert_eq!(out, json!(input));
}

#[test]
fn scalars_preserves_carriage_returns_and_long_string_delimiters_when_allowed() {
    let input = "a\r\n]]b";
    let (out, _) = serialize_and_load(&s(input), r#""a\r\n]]b""#, true);
    assert_eq!(out, json!(input));
}

#[test]
fn scalars_normalizes_all_newline_forms_when_newlines_are_disabled() {
    assert_eq!(stringify_like_lua(&s("a\r\nb\rc"), r#""a\r\nb\rc""#, false, 0), r#""a b c""#);
}

#[test]
fn scalars_stringifies_numbers() {
    assert_eq!(stringify_like_lua(&SVal::Num(42.0), "42", false, 0), "42");
    assert_eq!(stringify_like_lua(&SVal::Num(-3.5), "-3.5", false, 0), "-3.5");
}

#[test]
fn scalars_stringifies_booleans() {
    assert_eq!(stringify_like_lua(&SVal::Bool(true), "true", false, 0), "true");
    assert_eq!(stringify_like_lua(&SVal::Bool(false), "false", false, 0), "false");
}

#[test]
fn scalars_stringifies_nil() {
    assert_eq!(stringify_like_lua(&SVal::Nil, "nil", false, 0), "nil");
}

#[test]
fn scalars_errors_on_disallowed_types() {
    let function = SVal::Opaque("function");
    assert!(stringify(&function, false, 0).is_err());
    assert!(stringify(&table(vec![], vec![(function, s("hello"))]), false, 0).is_err());

    assert_eq!(lua_stringify("function() end"), None);
    assert_eq!(lua_stringify(r#"{[ function() end ] = "hello"}"#), None);
}

#[test]
fn tables_serializes_and_loads_an_empty_table() {
    let (out, _) = serialize_and_load(&table(vec![], vec![]), "{}", false);
    assert_eq!(out, json!([]));
}

#[test]
fn tables_serializes_and_loads_an_array_using_array_syntax() {
    let input = table(vec![SVal::Num(1.0), SVal::Num(2.0), SVal::Num(3.0)], vec![]);
    let (out, text) = serialize_and_load(&input, "{ 1, 2, 3 }", false);
    assert_eq!(out, json!([1, 2, 3]));
    assert!(!text.contains("[1]"), "array entries have explicit keys: {text}");
}

#[test]
fn tables_serializes_and_loads_a_string_keyed_map() {
    let input = table(vec![], vec![(s("foo"), s("bar")), (s("baz"), SVal::Num(1.0))]);
    let (out, _) = serialize_and_load(&input, r#"{ foo = "bar", baz = 1 }"#, false);
    assert_eq!(out, json!({ "foo": "bar", "baz": 1 }));
}

#[test]
fn tables_serializes_and_loads_nested_tables_no_mixed_array_map_levels() {
    let c = table(vec![], vec![(s("deep"), SVal::Bool(true)), (s("value"), SVal::Num(3.0))]);
    let b = table(vec![], vec![(s("c"), c)]);
    let a = table(vec![], vec![(s("b"), b)]);
    let input = table(vec![], vec![(s("a"), a), (s("list"), table(vec![s("x"), s("y")], vec![]))]);
    let lua = r#"{ a = { b = { c = { deep = true, value = 3 } } }, list = { "x", "y" } }"#;
    let (out, _) = serialize_and_load(&input, lua, false);
    assert_eq!(out, json!({ "a": { "b": { "c": { "deep": true, "value": 3 } } }, "list": ["x", "y"] }));
}

#[test]
fn tables_sorts_map_keys_deterministically() {
    let one = SVal::Num(1.0);
    let input = table(vec![], vec![(s("c"), one.clone()), (s("a"), one.clone()), (s("b"), one)]);
    let text = stringify_like_lua(&input, "{ c = 1, a = 1, b = 1 }", false, 0);
    let pos = |key: &str| text.find(&format!("[\"{key}\"]")).unwrap_or_else(|| panic!("no key {key} in {text}"));
    assert!(pos("a") < pos("b") && pos("b") < pos("c"), "{text}");
}

#[test]
fn tables_serializes_and_loads_numeric_non_sequential_keys() {
    let input = table(vec![], vec![(SVal::Num(5.0), s("five")), (SVal::Num(10.0), s("ten"))]);
    let (out, _) = serialize_and_load(&input, r#"{ [5] = "five", [10] = "ten" }"#, false);
    assert_eq!(out, json!({ "5": "five", "10": "ten" }));
}

#[test]
fn tables_serializes_and_loads_multiline_string_values_when_allowed() {
    let input = table(vec![], vec![(s("text"), s("line1\nline2"))]);
    let (out, _) = serialize_and_load(&input, r#"{ text = "line1\nline2" }"#, true);
    assert_eq!(out, json!({ "text": "line1\nline2" }));
}

#[test]
fn tables_serializes_and_loads_escaped_multiline_string_keys() {
    let key = "a\"\\b\n]]c";
    let input = table(vec![], vec![(s(key), SVal::Bool(true))]);
    let (out, _) = serialize_and_load(&input, r#"{ ['a"\\b\n]]c'] = true }"#, true);
    assert_eq!(out, json!({ key: true }));
}

#[test]
fn tables_serializes_and_loads_mixed_tables() {
    let input = table(
        vec![s("one"), s("two"), SVal::Num(3.0), SVal::Num(4.0)],
        vec![(s("six"), SVal::Num(7.0)), (s("five"), s("six"))],
    );
    let lua = r#"{"one", "two", six = 7, 3, 4, five = "six"}"#;
    let text = stringify_like_lua(&input, lua, false, 1);
    assert_eq!(text, "{\n\t\"one\",\n\t\"two\",\n\t3,\n\t4,\n\t[\"five\"] = \"six\",\n\t[\"six\"] = 7,\n}");
    let (out, _) = serialize_and_load(&input, lua, false);
    assert_eq!(out, json!({ "1": "one", "2": "two", "3": 3, "4": 4, "five": "six", "six": 7 }));
}
