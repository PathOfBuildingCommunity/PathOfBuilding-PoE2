//! Modifiers (`modLib` in `Modules/ModTools.lua`).
//!
//! A [`Mod`] is a named, typed value with modifier/keyword flags and an ordered list
//! of [`ModTag`]s that gate or scale it. Tags carry open-ended parameters (`var`,
//! `limit`, `actor`, ...) stored as `(key, Value)` pairs, so every parameter the
//! Lua code attaches survives unchanged.

use std::borrow::Cow;
use std::fmt;
use std::sync::Arc;

use crate::flags::{KeywordFlag, KeywordFlags, ModFlag, ModFlags, format_flags};
use crate::lua_fmt::num_to_string;
use crate::value::{Table, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ModType {
    Base,
    Inc,
    More,
    Override,
    Flag,
    List,
    Max,
    Min,
    Chance,
    Dummy,
    /// `"Flag"` (mixed case), used only with `CanNotUseItem`.
    FlagLower,
    /// A mod created with a `nil` type; it is stored but no query ever matches it.
    Untyped,
}

impl ModType {
    pub fn as_str(self) -> &'static str {
        match self {
            ModType::Base => "BASE",
            ModType::Inc => "INC",
            ModType::More => "MORE",
            ModType::Override => "OVERRIDE",
            ModType::Flag => "FLAG",
            ModType::List => "LIST",
            ModType::Max => "MAX",
            ModType::Min => "MIN",
            ModType::Chance => "CHANCE",
            ModType::Dummy => "DUMMY",
            ModType::FlagLower => "Flag",
            ModType::Untyped => "nil",
        }
    }

    pub fn parse(s: &str) -> Option<ModType> {
        Some(match s {
            "BASE" => ModType::Base,
            "INC" => ModType::Inc,
            "MORE" => ModType::More,
            "OVERRIDE" => ModType::Override,
            "FLAG" => ModType::Flag,
            "LIST" => ModType::List,
            "MAX" => ModType::Max,
            "MIN" => ModType::Min,
            "CHANCE" => ModType::Chance,
            "DUMMY" => ModType::Dummy,
            "Flag" => ModType::FlagLower,
            _ => return None,
        })
    }
}

impl fmt::Display for ModType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

macro_rules! tag_types {
    ($($name:ident),* $(,)?) => {
        #[derive(Clone, Debug, PartialEq, Eq, Hash)]
        pub enum TagType {
            $($name,)*
            Other(String),
        }

        impl TagType {
            pub fn as_str(&self) -> &str {
                match self {
                    $(TagType::$name => stringify!($name),)*
                    TagType::Other(s) => s,
                }
            }

            pub fn parse(s: &str) -> TagType {
                match s {
                    $(stringify!($name) => TagType::$name,)*
                    other => TagType::Other(other.to_string()),
                }
            }
        }
    };
}

tag_types!(
    Condition,
    ActorCondition,
    Multiplier,
    MultiplierThreshold,
    PerStat,
    PercentStat,
    StatThreshold,
    DistanceRamp,
    Limit,
    ItemCondition,
    SocketedIn,
    SkillName,
    SkillId,
    SkillPart,
    SkillType,
    GemTag,
    BaseFlag,
    SlotName,
    ModFlagOr,
    KeywordFlagAnd,
    MonsterTag,
    GlobalEffect,
    Global,
    SlotNumber,
    InSlot,
    DisablesItem,
    IgnoreCond,
);

pub type TagKey = Cow<'static, str>;

/// A modifier tag: a type plus named parameters.
#[derive(Clone, Debug, PartialEq)]
pub struct ModTag {
    pub ty: TagType,
    pub fields: Vec<(TagKey, Value)>,
}

static NIL: Value = Value::Nil;

impl ModTag {
    pub fn new(ty: TagType) -> Self {
        Self { ty, fields: Vec::new() }
    }

    /// Builder-style parameter setter. Setting `Nil` removes the parameter.
    pub fn with(mut self, key: impl Into<TagKey>, value: impl Into<Value>) -> Self {
        self.set(key, value);
        self
    }

    pub fn set(&mut self, key: impl Into<TagKey>, value: impl Into<Value>) {
        let key = key.into();
        let value = value.into();
        let pos = self.fields.iter().position(|(k, _)| *k == key);
        match (pos, value.is_nil()) {
            (Some(i), true) => {
                self.fields.remove(i);
            }
            (Some(i), false) => self.fields[i].1 = value,
            (None, true) => {}
            (None, false) => self.fields.push((key, value)),
        }
    }

    /// `tag[key]`, or `Nil` when absent.
    pub fn get(&self, key: &str) -> &Value {
        self.fields.iter().find(|(k, _)| k == key).map(|(_, v)| v).unwrap_or(&NIL)
    }

    pub fn has(&self, key: &str) -> bool {
        self.fields.iter().any(|(k, _)| k == key)
    }

    pub fn str(&self, key: &str) -> Option<&str> {
        self.get(key).as_str()
    }

    pub fn num(&self, key: &str) -> Option<f64> {
        self.get(key).as_num()
    }

    /// Lua truthiness of `tag[key]`.
    pub fn flag(&self, key: &str) -> bool {
        self.get(key).truthy()
    }

    /// String entries of a list parameter such as `varList`.
    pub fn str_list(&self, key: &str) -> Vec<&str> {
        self.get(key).as_table().map(|t| t.seq.iter().filter_map(|v| v.as_str()).collect()).unwrap_or_default()
    }

    pub fn to_table(&self) -> Table {
        let mut t = Table::new();
        t.set("type", self.ty.as_str());
        for (k, v) in &self.fields {
            t.set(k.to_string(), v.clone());
        }
        t
    }

    pub fn from_table(mut t: Table) -> Result<Self, String> {
        let ty = match t.map.remove("type") {
            Some(Value::Str(s)) => TagType::parse(&s),
            other => return Err(format!("tag without type: {other:?}")),
        };
        let fields = t.map.into_iter().map(|(k, v)| (Cow::Owned(k), v)).collect();
        Ok(Self { ty, fields })
    }
}

/// `tag!(Condition, var = "Foo", neg = true)` builds a [`ModTag`].
#[macro_export]
macro_rules! tag {
    ($ty:ident $(, $key:ident = $val:expr)* $(,)?) => {
        $crate::modifier::ModTag::new($crate::modifier::TagType::$ty)
            $(.with(stringify!($key), $val))*
    };
}

#[derive(Clone, Debug)]
pub struct Mod {
    pub name: String,
    pub ty: ModType,
    pub value: Value,
    pub flags: ModFlags,
    pub keyword_flags: KeywordFlags,
    pub source: Option<String>,
    pub tags: Vec<ModTag>,
    /// `mod.parsedLine`: the display text radius jewel functions attach to the mods they
    /// grant. Not part of the mod's identity, so equality ignores it.
    pub parsed_line: Option<String>,
    /// `mod.sourceSlot`: the slot an item mod's list was built for (`Jewel` for jewels).
    /// Ignored by equality.
    pub source_slot: Option<Arc<str>>,
    /// `mod.sourceSlotNum`: the tree socket of a jewel in a node that contains a socket.
    /// Ignored by equality.
    pub source_slot_num: Option<usize>,
}

impl PartialEq for Mod {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
            && self.ty == other.ty
            && self.value == other.value
            && self.flags == other.flags
            && self.keyword_flags == other.keyword_flags
            && self.source == other.source
            && self.tags == other.tags
    }
}

impl Mod {
    /// `modLib.createMod(name, type, value)` with no flags, keyword flags or tags.
    pub fn new(name: impl Into<String>, ty: ModType, value: impl Into<Value>) -> Self {
        Self {
            name: name.into(),
            ty,
            value: value.into(),
            flags: 0,
            keyword_flags: 0,
            source: None,
            tags: Vec::new(),
            parsed_line: None,
            source_slot: None,
            source_slot_num: None,
        }
    }

    pub fn flag(name: impl Into<String>) -> Self {
        Self::new(name, ModType::Flag, true)
    }

    pub fn with_flags(mut self, flags: ModFlags) -> Self {
        self.flags = flags;
        self
    }

    pub fn with_keyword_flags(mut self, keyword_flags: KeywordFlags) -> Self {
        self.keyword_flags = keyword_flags;
        self
    }

    pub fn with_source(mut self, source: impl Into<String>) -> Self {
        self.source = Some(source.into());
        self
    }

    pub fn with_tag(mut self, tag: ModTag) -> Self {
        self.tags.push(tag);
        self
    }

    pub fn with_tags(mut self, tags: impl IntoIterator<Item = ModTag>) -> Self {
        self.tags.extend(tags);
        self
    }

    pub fn num(&self) -> f64 {
        self.value.as_num().unwrap_or(0.0)
    }

    /// `modLib.setSource`: sets the source on the mod and on a nested `value.mod`.
    pub fn set_source(&mut self, source: &str) {
        self.source = Some(source.to_string());
        if let Value::Table(t) = &mut self.value {
            if let Some(Value::Mod(inner)) = t.map.get_mut("mod") {
                inner.source = Some(source.to_string());
            }
        }
    }

    /// `modLib.hasTag`: position (0-based) of a tag equal in type and every key of `search`.
    pub fn find_tag(&self, search: &ModTag) -> Option<usize> {
        self.tags.iter().position(|t| {
            t.ty == search.ty && search.fields.iter().all(|(k, v)| t.get(k) == v) && t.fields.len() == search.fields.len()
        })
    }

    pub(crate) fn looks_like_mod(t: &Table) -> bool {
        matches!(t.map.get("name"), Some(Value::Str(_)))
            && match t.map.get("type") {
                None => true,
                Some(Value::Str(s)) => ModType::parse(s).is_some(),
                _ => false,
            }
            && t.map.contains_key("flags")
            && t.map.contains_key("keywordFlags")
    }

    pub fn from_table(mut t: Table) -> Result<Self, String> {
        let name = match t.map.remove("name") {
            Some(Value::Str(s)) => s,
            other => return Err(format!("mod without name: {other:?}")),
        };
        let ty = match t.map.remove("type") {
            Some(Value::Str(s)) => ModType::parse(&s).ok_or_else(|| format!("bad mod type {s}"))?,
            None => ModType::Untyped,
            other => return Err(format!("mod {name} with bad type: {other:?}")),
        };
        let value = t.map.remove("value").unwrap_or_default();
        let flags = t.map.remove("flags").and_then(|v| v.as_num()).unwrap_or(0.0) as u64;
        let keyword_flags = t.map.remove("keywordFlags").and_then(|v| v.as_num()).unwrap_or(0.0) as u64;
        let source = match t.map.remove("source") {
            Some(Value::Str(s)) => Some(s),
            _ => None,
        };
        let parsed_line = match t.map.remove("parsedLine") {
            Some(Value::Str(s)) => Some(s),
            _ => None,
        };
        let source_slot = match t.map.remove("sourceSlot") {
            Some(Value::Str(s)) => Some(Arc::from(s)),
            _ => None,
        };
        let source_slot_num = t.map.remove("sourceSlotNum").and_then(|v| v.as_num()).map(|n| n as usize);
        // Non-table positional entries can only come from malformed data (e.g. mod-style
        // arguments passed to a skill-data constructor); Lua would fail on them when
        // evaluating tags, so they are dropped.
        let tags = t
            .seq
            .into_iter()
            .filter_map(|v| match v {
                Value::Table(tt) => Some(ModTag::from_table(*tt)),
                _ => None,
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { name, ty, value, flags, keyword_flags, source, tags, parsed_line, source_slot, source_slot_num })
    }

    pub fn to_table(&self) -> Table {
        let mut t = Table::new();
        t.set("name", self.name.as_str());
        if self.ty != ModType::Untyped {
            t.set("type", self.ty.as_str());
        }
        t.set("value", self.value.clone());
        t.set("flags", self.flags as f64);
        t.set("keywordFlags", self.keyword_flags as f64);
        if let Some(s) = &self.source {
            t.set("source", s.as_str());
        }
        if let Some(line) = &self.parsed_line {
            t.set("parsedLine", line.as_str());
        }
        if let Some(slot) = &self.source_slot {
            t.set("sourceSlot", &**slot);
        }
        if let Some(num) = self.source_slot_num {
            t.set("sourceSlotNum", num as f64);
        }
        t.seq = self.tags.iter().map(|tag| Value::table(tag.to_table())).collect();
        t
    }
}

impl<'de> serde::Deserialize<'de> for Mod {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        match Value::deserialize(d)? {
            Value::Mod(m) => Ok(*m),
            Value::Table(t) => Mod::from_table(*t).map_err(serde::de::Error::custom),
            other => Err(serde::de::Error::custom(format!("expected mod, got {other:?}"))),
        }
    }
}

impl serde::Serialize for Mod {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.to_table().serialize(s)
    }
}

// ---------------------------------------------------------------------------
// Formatting (byte-identical to modLib.format*)

/// `modLib.formatTag`.
pub fn format_tag(tag: &ModTag) -> String {
    format_tag_table(&tag.to_table())
}

fn format_tag_table(t: &Table) -> String {
    // Lua sorts all keys together; positional keys are numbers and precede strings.
    let mut entries: Vec<(String, &Value)> =
        t.seq.iter().enumerate().map(|(i, v)| ((i + 1).to_string(), v)).collect();
    let mut names: Vec<&str> = t.map.keys().map(String::as_str).filter(|k| *k != "type").collect();
    names.sort_unstable();
    if t.map.contains_key("type") {
        names.insert(0, "type");
    }
    let positional = std::mem::take(&mut entries);
    entries.extend(names.iter().take_while(|n| **n == "type").map(|n| (n.to_string(), &t.map[*n])));
    entries.extend(positional);
    entries.extend(names.iter().filter(|n| **n != "type").map(|n| (n.to_string(), &t.map[*n])));
    entries
        .iter()
        .map(|(name, val)| format!("{name}={}", format_tag_param(val)))
        .collect::<Vec<_>>()
        .join("/")
}

fn format_tag_param(val: &Value) -> String {
    match val {
        Value::Table(t) => {
            let inner = match t.seq.first() {
                Some(Value::Table(_)) | Some(Value::Mod(_)) => {
                    let parts: Vec<String> = t
                        .seq
                        .iter()
                        .map(|v| match v {
                            Value::Table(tt) => format_tag_table(tt),
                            Value::Mod(m) => format_tag_table(&m.to_table()),
                            other => other.to_lua_string(),
                        })
                        .collect();
                    if parts.is_empty() { "-".to_string() } else { parts.join(",") }
                }
                Some(_) => t.seq.iter().map(Value::to_lua_string).collect::<Vec<_>>().join(","),
                None => format_tag_table(t),
            };
            format!("{{{inner}}}")
        }
        Value::Mod(m) => format!("{{{}}}", format_tag_table(&m.to_table())),
        other => other.to_lua_string(),
    }
}

/// `modLib.formatTags`.
pub fn format_tags(tags: &[ModTag]) -> String {
    if tags.is_empty() {
        return "-".to_string();
    }
    tags.iter().map(format_tag).collect::<Vec<_>>().join(",")
}

/// `modLib.formatValue`.
pub fn format_value(value: &Value) -> String {
    match value {
        Value::Table(t) => format_value_table(t),
        Value::Mod(m) => format_value_table(&m.to_table()),
        other => other.to_lua_string(),
    }
}

fn format_value_table(t: &Table) -> String {
    // Numeric keys (the positional part) sort first, then string keys; "type" leads.
    let mut parts: Vec<String> = Vec::new();
    if t.map.contains_key("type") {
        parts.push(format!("type={}", format_value(&t.map["type"])));
    }
    for (i, v) in t.seq.iter().enumerate() {
        parts.push(format!("{}={}", i + 1, format_value(v)));
    }
    let mut keys: Vec<&String> = t.map.keys().filter(|k| *k != "type").collect();
    keys.sort_unstable();
    for k in keys {
        let v = &t.map[k];
        if k == "mod" {
            let inner = match v {
                Value::Mod(m) => format_mod(m),
                Value::Table(tt) => match Mod::from_table((**tt).clone()) {
                    Ok(m) => format_mod(&m),
                    Err(_) => format_value(v),
                },
                other => format_value(other),
            };
            parts.push(format!("mod=[{inner}]"));
        } else {
            parts.push(format!("{k}={}", format_value(v)));
        }
    }
    format!("{{{}}}", parts.join("/"))
}

/// `modLib.formatModParams`.
pub fn format_mod_params(m: &Mod) -> String {
    format!(
        "{}|{}|{}|{}|{}",
        m.name,
        m.ty.as_str(),
        format_flags(m.flags, ModFlag::NAMES),
        format_flags(m.keyword_flags, KeywordFlag::NAMES),
        format_tags(&m.tags)
    )
}

/// `modLib.formatMod`.
pub fn format_mod(m: &Mod) -> String {
    format!("{} = {}", format_value(&m.value), format_mod_params(m))
}

/// `modLib.formatSourceMod`.
pub fn format_source_mod(m: &Mod) -> String {
    format!(
        "{}|{}|{}",
        format_value(&m.value),
        m.source.as_deref().map(str::to_string).unwrap_or_else(|| "nil".into()),
        format_mod_params(m)
    )
}

/// `modLib.compareModParams`: same name, type, flags and equivalent tags.
pub fn compare_mod_params(a: &Mod, b: &Mod) -> bool {
    a.name == b.name
        && a.ty == b.ty
        && a.flags == b.flags
        && a.keyword_flags == b.keyword_flags
        && a.tags.len() == b.tags.len()
        && a.tags.iter().zip(&b.tags).all(|(x, y)| x.ty == y.ty && format_tag(x) == format_tag(y))
}

/// Lua number formatting for callers that build display strings.
pub fn fmt_num(n: f64) -> String {
    num_to_string(n)
}
