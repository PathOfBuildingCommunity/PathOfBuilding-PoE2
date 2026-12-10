//! `modLib.createMod` with its positional-argument rules.

use pob_core::{Mod, ModTag, ModType, Value};

use crate::lua::{coerce_str, type_name};

/// `modLib.createMod(name, type, value, ...)`.
///
/// The trailing arguments follow Lua's rules exactly: the first is the source if it
/// is a string, the second the flags if it is a number, the third the keyword flags
/// if it is a number; tags start after the last of those that matched. Tags stop at
/// the first `nil`, matching how `ipairs` reads the resulting table.
pub fn create_mod(name: Value, ty: Value, value: Value, args: Vec<Value>) -> Value {
    Value::Mod(Box::new(build_mod(name, ty, value, args)))
}

pub fn build_mod(name: Value, ty: Value, value: Value, args: Vec<Value>) -> Mod {
    let mut tag_start = 0;
    let mut source = None;
    let mut flags = 0;
    let mut keyword_flags = 0;
    if let Some(Value::Str(s)) = args.first() {
        source = Some(s.clone());
        tag_start = 1;
    }
    if let Some(Value::Num(n)) = args.get(1) {
        flags = *n as u64;
        tag_start = 2;
    }
    if let Some(Value::Num(n)) = args.get(2) {
        keyword_flags = *n as u64;
        tag_start = 3;
    }
    let tags = args
        .into_iter()
        .skip(tag_start)
        .take_while(|t| !t.is_nil())
        .map(to_tag)
        .collect();
    Mod {
        name: coerce_str(&name),
        ty: mod_type(&ty),
        value,
        flags,
        keyword_flags,
        source,
        tags,
        parsed_line: None,
        source_slot: None,
        source_slot_num: None,
    }
}

pub fn mod_type(ty: &Value) -> ModType {
    match ty {
        Value::Nil => ModType::Untyped,
        Value::Str(s) => ModType::parse(s).unwrap_or_else(|| panic!("unknown mod type {s}")),
        other => panic!("mod type must be a string, got {}", type_name(other)),
    }
}

pub fn to_tag(t: Value) -> ModTag {
    match t {
        Value::Table(t) => ModTag::from_table(*t).unwrap_or_else(|e| panic!("{e}")),
        other => panic!("mod tag must be a table, got {}", type_name(&other)),
    }
}

/// A tag as the Lua table it came from.
pub fn tag_value(tag: &ModTag) -> Value {
    Value::table(tag.to_table())
}
