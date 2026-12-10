use std::rc::Rc;

use super::encode::to_json;
use super::interp::{Chunk, Interp};
use super::jobs::globals;
use super::value::{Func, Native, Value};

fn eval(src: &str) -> String {
    let chunk = Chunk::new("Data/Test.lua", src.as_bytes()).unwrap();
    let interp = Interp::new(globals());
    let value = interp.run_chunk(&chunk).unwrap().into_iter().next().unwrap_or(Value::Nil);
    String::from_utf8(to_json(&value)).unwrap()
}

#[test]
fn encodes_tables_like_dump_data() {
    assert_eq!(eval("return { 1, 2.5, 'a' }"), r#"[1,2.5,"a"]"#);
    assert_eq!(eval("return { }"), "{}");
    assert_eq!(eval("return { 'x', b = true, [10] = 1, a = 0.1 }"), r#"{"10":1,"a":0.10000000000000001,"b":true,"[]":["x"]}"#);
    assert_eq!(eval("return { [1] = 'a', [2] = 'b' }"), r#"["a","b"]"#);
    assert_eq!(eval("return { [2] = 'b', [3] = 'c' }"), r#"{"2":"b","3":"c"}"#);
    assert_eq!(eval("return { 'a', nil, 'c' }"), r#"{"1":"a","3":"c"}"#);
}

#[test]
fn reads_strings_with_escapes_and_long_brackets() {
    assert_eq!(eval(r#"return "a\"b\n\65\x41\\""#), r#""a\"b\nAA\\""#);
    assert_eq!(eval("return [==[\r\nline]]\r\nnext]==]"), r#""line]]\nnext""#);
    assert_eq!(eval("return '\\1\\127'"), r#""\u0001\u007f""#);
}

#[test]
fn runs_locals_assignments_and_expressions() {
    let src = "local t = {}\nt.a = 2 ^ 3\nt['b'] = -(1 + 2) * 4 % 5\nt.c = 'x' .. 1 .. 'y'\nt.d = nil and 1 or 2\nt.e = #{ 1, 2, 3 }\nreturn t";
    assert_eq!(eval(src), r#"{"a":8,"b":3,"c":"x1y","d":2,"e":3}"#);
}

#[test]
fn stores_uncalled_functions_as_markers() {
    let src = "return {\n  f = function(a)\n    if a then for i = 1, 2 do end end\n    return a:Method()\n  end,\n  g = 1,\n}";
    assert_eq!(eval(src), r#"{"f":{"$fn":"Data/Test.lua:2"},"g":1}"#);
}

#[test]
fn calls_module_functions_with_mod_makers() {
    let chunk = Chunk::new(
        "Data/Test.lua",
        b"return function(t, mod, flag, skill)\n t.m = mod('Life', 'BASE', nil, ModFlag.Attack, OR64(KeywordFlag.Hit, KeywordFlag.Ailment), { type = 'Condition' })\n t.f = flag('X')\n t.s = skill('radius', 4)\n t.b = bit.bor(1, 2^32, 4)\nend",
    )
    .unwrap();
    let interp = Interp::new(globals());
    let module = interp.run_chunk(&chunk).unwrap().remove(0);
    let target = Value::table(Default::default());
    let makers = [Native::SkillMod, Native::FlagMod, Native::SkillDataMod].map(|n| Value::Func(Rc::new(Func::Native(n))));
    let mut args = vec![target.clone()];
    args.extend(makers);
    interp.call(&module, args).unwrap();
    let hit_ailment = pob_core::KeywordFlag::Hit | pob_core::KeywordFlag::Ailment;
    assert_eq!(
        String::from_utf8(to_json(&target)).unwrap(),
        format!(
            r#"{{"b":5,"f":{{"flags":0,"keywordFlags":0,"name":"X","type":"FLAG","value":true}},"m":{{"flags":1,"keywordFlags":{hit_ailment},"name":"Life","type":"BASE","[]":[{{"type":"Condition"}}]}},"s":{{"flags":0,"keywordFlags":0,"name":"SkillData","type":"LIST","value":{{"key":"radius","value":4}}}}}}"#
        )
    );
}

fn eval_in(env: &str, expr: &str) -> String {
    let env = Interp::new(globals()).run_chunk(&Chunk::new("env", format!("return {env}").as_bytes()).unwrap()).unwrap().remove(0);
    let chunk = Chunk::new("expr", format!("return {expr}").as_bytes()).unwrap();
    Interp::check_syntax(&chunk).unwrap();
    match Interp::with_env(env).run_chunk(&chunk) {
        Ok(values) => values.iter().map(|v| String::from_utf8(to_json(v)).unwrap()).collect::<Vec<_>>().join(","),
        Err(e) => format!("error: {e}"),
    }
}

#[test]
fn calls_string_methods() {
    let env = "{ Id = 'FireResist3', Level = 44, Tags = { 'a', 'b' } }";
    assert_eq!(eval_in(env, "Id:match('Resist')"), r#""Resist""#);
    assert_eq!(eval_in(env, "Id:match('^(%a+)(%d+)$')"), r#""FireResist","3""#);
    assert_eq!(eval_in(env, "Id:find('Res', 1, true)"), "5,7");
    assert_eq!(eval_in(env, "Id:sub(-7, -2)"), r#""Resist""#);
    assert_eq!(eval_in(env, "Id:lower():upper()"), r#""FIRERESIST3""#);
    assert_eq!(eval_in(env, "Id:gsub('%d', '#')"), r#""FireResist#",1"#);
    assert_eq!(eval_in(env, "('%s=%d'):format(Id, Level)"), r#""FireResist3=44""#);
    assert_eq!(eval_in(env, "Id:len() + #Id"), "22");
    assert_eq!(eval_in(env, "Id:byte(1, 2)"), "70,105");
    assert_eq!(eval_in(env, "Id:rep(2, nil):reverse()"), r#""3tsiseReriF3tsiseReriF""#);
    assert_eq!(eval_in(env, "#Tags == 2 and Tags[2] == 'b' and Level >= 40"), "true");
    assert_eq!(eval_in(env, "Id:nope()"), "error: expr:1: attempt to call method 'nope' (a nil value)");
    assert_eq!(eval_in(env, "Nope.x"), "error: expr:1: attempt to index global 'Nope' (a nil value)");
    assert_eq!(eval_in(env, "Tags.x.y"), "error: expr:1: attempt to index field 'x' (a nil value)");
    assert_eq!(eval_in(env, "Level()"), "error: expr:1: attempt to call global 'Level' (a number value)");
    assert_eq!(eval_in(env, "(Level).x"), "error: expr:1: attempt to index a number value");
}

#[test]
fn reports_syntax_errors_before_running() {
    for bad in ["return Id:", "return Id ==", "return (Id", "return Id Id"] {
        let chunk = Chunk::new("expr", bad.as_bytes()).unwrap();
        assert!(Interp::check_syntax(&chunk).is_err(), "{bad}");
    }
}
