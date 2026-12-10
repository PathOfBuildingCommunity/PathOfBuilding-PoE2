//! The configuration options (`Modules/ConfigOptions.lua`): one row per option or
//! section header, in display order, each with the gates that decide whether the
//! option is shown and the `apply` function that turns its value into mods.
//!
//! Rows are listed in the same order as the Lua table; `BuildModList` applies them in
//! that order, which matters because the enemy options rewrite each other's
//! placeholders.

mod combat;
mod combat_2;
mod combat_3;
mod effective_dps;
mod effective_dps_2;
mod enemy;
mod general;
mod quest;
mod skills;
mod skills_2;

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use pob_core::{Mod, ModTag, ModType, SkillType, Table, Value};

use super::ConfigValue;
use super::apply::ApplyCtx;

pub type ApplyFn = Arc<dyn Fn(&ConfigValue, &mut ApplyCtx<'_>) + Send + Sync>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionKind {
    Check,
    Count,
    Integer,
    CountAllowZero,
    Float,
    List,
    Text,
}

impl OptionKind {
    pub fn as_str(self) -> &'static str {
        match self {
            OptionKind::Check => "check",
            OptionKind::Count => "count",
            OptionKind::Integer => "integer",
            OptionKind::CountAllowZero => "countAllowZero",
            OptionKind::Float => "float",
            OptionKind::List => "list",
            OptionKind::Text => "text",
        }
    }

    /// The types edited as numbers.
    pub fn is_numeric(self) -> bool {
        matches!(self, OptionKind::Count | OptionKind::Integer | OptionKind::CountAllowZero | OptionKind::Float)
    }
}

/// Conditions under which the UI shows an option; each lists names that are OR-ed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Gate {
    Option,
    Node,
    Cond,
    MinionCond,
    EnemyCond,
    Mult,
    EnemyMult,
    Stat,
    EnemyStat,
    TagType,
    Flag,
    PlayerFlag,
    MinionFlag,
    Mod,
    Skill,
    SkillFlag,
    SkillData,
    GemFamily,
}

impl Gate {
    pub const ALL: [Gate; 18] = [
        Gate::Option,
        Gate::Node,
        Gate::Cond,
        Gate::MinionCond,
        Gate::EnemyCond,
        Gate::Mult,
        Gate::EnemyMult,
        Gate::Stat,
        Gate::EnemyStat,
        Gate::TagType,
        Gate::Flag,
        Gate::PlayerFlag,
        Gate::MinionFlag,
        Gate::Mod,
        Gate::Skill,
        Gate::SkillFlag,
        Gate::SkillData,
        Gate::GemFamily,
    ];

    /// The field name in the Lua option table.
    pub fn lua_key(self) -> &'static str {
        match self {
            Gate::Option => "ifOption",
            Gate::Node => "ifNode",
            Gate::Cond => "ifCond",
            Gate::MinionCond => "ifMinionCond",
            Gate::EnemyCond => "ifEnemyCond",
            Gate::Mult => "ifMult",
            Gate::EnemyMult => "ifEnemyMult",
            Gate::Stat => "ifStat",
            Gate::EnemyStat => "ifEnemyStat",
            Gate::TagType => "ifTagType",
            Gate::Flag => "ifFlag",
            Gate::PlayerFlag => "ifPlayerFlag",
            Gate::MinionFlag => "ifMinionFlag",
            Gate::Mod => "ifMod",
            Gate::Skill => "ifSkill",
            Gate::SkillFlag => "ifSkillFlag",
            Gate::SkillData => "ifSkillData",
            Gate::GemFamily => "ifGemFamily",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ListChoice {
    pub val: ConfigValue,
    pub label: String,
}

/// A row of the options table: a section header, a label-only row or an option.
#[derive(Clone, Default)]
pub struct ConfigOption {
    /// Section header rows: the section name and its column.
    pub section: Option<(String, u8)>,
    pub var: Option<String>,
    pub kind: Option<OptionKind>,
    pub label: Option<String>,
    pub tooltip: Option<String>,
    pub list: Vec<ListChoice>,
    /// 1-based, as in Lua.
    pub default_index: Option<usize>,
    pub default_state: Option<ConfigValue>,
    pub default_placeholder_state: Option<ConfigValue>,
    pub gates: Vec<(Gate, Vec<String>)>,
    pub if_skill_type: Vec<SkillType>,
    pub include_transfigured: bool,
    pub imply_cond: Option<String>,
    pub imply_cond_list: Vec<String>,
    pub hide_if_invalid: bool,
    pub legacy: bool,
    pub apply: Option<ApplyFn>,
}

impl ConfigOption {
    pub fn gate(&self, gate: Gate) -> Option<&[String]> {
        self.gates.iter().find(|(g, _)| *g == gate).map(|(_, v)| v.as_slice())
    }

    /// The value the UI starts with: the selected list entry for lists with a
    /// default index, else `defaultState`.
    pub fn initial_input(&self) -> Option<ConfigValue> {
        match self.default_index {
            Some(i) => self.list.get(i - 1).map(|c| c.val.clone()),
            None => self.default_state.clone(),
        }
    }

    /// `ConfigTab.defaultState[var]`: the value treated as "unchanged" when saving.
    pub fn default_value(&self) -> Option<ConfigValue> {
        match self.kind? {
            OptionKind::Check => Some(self.default_state.clone().unwrap_or(ConfigValue::Bool(false))),
            k if k.is_numeric() => Some(self.default_state.clone().unwrap_or(ConfigValue::Num(0.0))),
            OptionKind::List => self.list.get(self.default_index.unwrap_or(1) - 1).map(|c| c.val.clone()),
            OptionKind::Text => Some(self.default_state.clone().unwrap_or_else(|| ConfigValue::Str(String::new()))),
            _ => self.default_state.clone(),
        }
    }

    // Builder methods used by the option tables.

    pub(crate) fn gated(mut self, gate: Gate, names: impl NameList) -> Self {
        self.gates.push((gate, names.names()));
        self
    }
    pub(crate) fn if_option(self, n: impl NameList) -> Self {
        self.gated(Gate::Option, n)
    }
    pub(crate) fn if_cond(self, n: impl NameList) -> Self {
        self.gated(Gate::Cond, n)
    }
    pub(crate) fn if_minion_cond(self, n: impl NameList) -> Self {
        self.gated(Gate::MinionCond, n)
    }
    pub(crate) fn if_enemy_cond(self, n: impl NameList) -> Self {
        self.gated(Gate::EnemyCond, n)
    }
    pub(crate) fn if_mult(self, n: impl NameList) -> Self {
        self.gated(Gate::Mult, n)
    }
    pub(crate) fn if_enemy_mult(self, n: impl NameList) -> Self {
        self.gated(Gate::EnemyMult, n)
    }
    pub(crate) fn if_stat(self, n: impl NameList) -> Self {
        self.gated(Gate::Stat, n)
    }
    pub(crate) fn if_tag_type(self, n: impl NameList) -> Self {
        self.gated(Gate::TagType, n)
    }
    pub(crate) fn if_flag(self, n: impl NameList) -> Self {
        self.gated(Gate::Flag, n)
    }
    pub(crate) fn if_player_flag(self, n: impl NameList) -> Self {
        self.gated(Gate::PlayerFlag, n)
    }
    pub(crate) fn if_minion_flag(self, n: impl NameList) -> Self {
        self.gated(Gate::MinionFlag, n)
    }
    pub(crate) fn if_mod(self, n: impl NameList) -> Self {
        self.gated(Gate::Mod, n)
    }
    pub(crate) fn if_skill(self, n: impl NameList) -> Self {
        self.gated(Gate::Skill, n)
    }
    pub(crate) fn if_skill_flag(self, n: impl NameList) -> Self {
        self.gated(Gate::SkillFlag, n)
    }
    pub(crate) fn if_skill_data(self, n: impl NameList) -> Self {
        self.gated(Gate::SkillData, n)
    }
    pub(crate) fn if_gem_family(self, n: impl NameList) -> Self {
        self.gated(Gate::GemFamily, n)
    }
    pub(crate) fn if_skill_type(mut self, types: &[SkillType]) -> Self {
        self.if_skill_type = types.to_vec();
        self
    }
    pub(crate) fn transfigured(mut self) -> Self {
        self.include_transfigured = true;
        self
    }
    pub(crate) fn tooltip(mut self, text: impl Into<String>) -> Self {
        self.tooltip = Some(text.into());
        self
    }
    pub(crate) fn default_state(mut self, v: impl Into<ConfigValue>) -> Self {
        self.default_state = Some(v.into());
        self
    }
    pub(crate) fn placeholder(mut self, v: impl Into<ConfigValue>) -> Self {
        self.default_placeholder_state = Some(v.into());
        self
    }
    pub(crate) fn default_index(mut self, i: usize) -> Self {
        self.default_index = Some(i);
        self
    }
    pub(crate) fn imply_cond(mut self, c: &str) -> Self {
        self.imply_cond = Some(c.to_string());
        self
    }
    pub(crate) fn imply_cond_list(mut self, n: impl NameList) -> Self {
        self.imply_cond_list = n.names();
        self
    }
    pub(crate) fn hide_if_invalid(mut self) -> Self {
        self.hide_if_invalid = true;
        self
    }
    pub(crate) fn legacy(mut self) -> Self {
        self.legacy = true;
        self
    }
    pub(crate) fn apply(mut self, f: impl Fn(&ConfigValue, &mut ApplyCtx<'_>) + Send + Sync + 'static) -> Self {
        self.apply = Some(Arc::new(f));
        self
    }
}

/// One name or a list of names, as the Lua gate fields accept either.
pub(crate) trait NameList {
    fn names(self) -> Vec<String>;
}

impl NameList for &str {
    fn names(self) -> Vec<String> {
        vec![self.to_string()]
    }
}

impl<const N: usize> NameList for [&str; N] {
    fn names(self) -> Vec<String> {
        self.iter().map(|s| s.to_string()).collect()
    }
}

pub(crate) fn section(name: &str, col: u8) -> ConfigOption {
    ConfigOption { section: Some((name.to_string(), col)), ..Default::default() }
}

/// A label-only row (a sub-heading inside a section).
pub(crate) fn heading(label: &str) -> ConfigOption {
    ConfigOption { label: Some(label.to_string()), ..Default::default() }
}

fn option(var: &str, kind: OptionKind, label: &str) -> ConfigOption {
    ConfigOption { var: Some(var.to_string()), kind: Some(kind), label: Some(label.to_string()), ..Default::default() }
}

pub(crate) fn check(var: &str, label: &str) -> ConfigOption {
    option(var, OptionKind::Check, label)
}
pub(crate) fn count(var: &str, label: &str) -> ConfigOption {
    option(var, OptionKind::Count, label)
}
pub(crate) fn count0(var: &str, label: &str) -> ConfigOption {
    option(var, OptionKind::CountAllowZero, label)
}
pub(crate) fn integer(var: &str, label: &str) -> ConfigOption {
    option(var, OptionKind::Integer, label)
}
pub(crate) fn float(var: &str, label: &str) -> ConfigOption {
    option(var, OptionKind::Float, label)
}
pub(crate) fn list(var: &str, label: &str, choices: Vec<ListChoice>) -> ConfigOption {
    ConfigOption { list: choices, ..option(var, OptionKind::List, label) }
}

pub(crate) fn ch(val: impl Into<ConfigValue>, label: &str) -> ListChoice {
    ListChoice { val: val.into(), label: label.to_string() }
}

// Value constructors for the apply functions.

/// `{ mod = modLib.createMod(...) }`, the payload of `MinionModifier`, `ExtraSkillMod`, etc.
pub(crate) fn wrap_mod(m: Mod) -> Value {
    Value::table(Table::new().with("mod", m))
}

/// `{ key = key, value = value }`, the payload of `SkillData` and similar LIST mods.
pub(crate) fn key_value(key: &str, value: impl Into<Value>) -> Value {
    Value::table(Table::new().with("key", key).with("value", value))
}

/// `modLib.createMod(name, type, value, source, tags...)`.
pub(crate) fn create_mod(
    name: &str,
    ty: ModType,
    value: impl Into<Value>,
    source: &str,
    tags: impl IntoIterator<Item = ModTag>,
) -> Mod {
    Mod::new(name, ty, value).with_source(source).with_tags(tags)
}

/// `SkillType.X` as stored in tag parameters.
pub(crate) fn st(t: SkillType) -> f64 {
    f64::from(t.0)
}

/// Every row, in display order.
pub fn config_options() -> &'static [ConfigOption] {
    static OPTIONS: OnceLock<Vec<ConfigOption>> = OnceLock::new();
    OPTIONS.get_or_init(|| {
        let mut rows = Vec::new();
        general::rows(&mut rows);
        skills::rows(&mut rows);
        skills_2::rows(&mut rows);
        combat::rows(&mut rows);
        combat_2::rows(&mut rows);
        combat_3::rows(&mut rows);
        effective_dps::rows(&mut rows);
        effective_dps_2::rows(&mut rows);
        enemy::rows(&mut rows);
        quest::rows(&mut rows);
        rows
    })
}

/// The option row defining `var`.
pub fn option_for(var: &str) -> Option<&'static ConfigOption> {
    static INDEX: OnceLock<HashMap<String, usize>> = OnceLock::new();
    let index = INDEX.get_or_init(|| {
        let mut map = HashMap::new();
        for (i, row) in config_options().iter().enumerate() {
            if let Some(v) = &row.var {
                map.insert(v.clone(), i);
            }
        }
        map
    });
    index.get(var).map(|&i| &config_options()[i])
}
