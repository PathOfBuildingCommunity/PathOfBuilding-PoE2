//! The configuration tab (`Classes/ConfigTab.lua`) without its controls: config
//! sets, their inputs and placeholders, defaults, and `BuildModList`.

pub mod apply;
mod io;
pub(crate) mod mod_list;
pub mod options;
mod value;

use std::collections::BTreeMap;

use pob_calc::{ModStore, StoreRef};
use pob_core::Mod;

pub use options::{ConfigOption, Gate, ListChoice, OptionKind, config_options, option_for};
pub use value::ConfigValue;

use crate::lua::lua_tonumber;

/// Parses modifier text (`modLib.parseMod`), used by custom modifiers and quest
/// rewards. Implemented by the mod parser crate.
pub trait ModParser {
    /// The mods of one line, or `None` unless the whole line was understood
    /// (Lua: `mods and not extra`).
    fn parse_mod(&self, line: &str) -> Option<Vec<Mod>>;
}

/// Build state the config options read.
#[derive(Clone, Copy)]
pub struct BuildEnv<'a> {
    pub character_level: f64,
    pub mod_parser: Option<&'a dyn ModParser>,
}

impl BuildEnv<'_> {
    pub fn parse_mod(&self, line: &str) -> Option<Vec<Mod>> {
        self.mod_parser.and_then(|p| p.parse_mod(line))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CustomModBlock {
    pub title: String,
    pub enabled: bool,
    pub text: String,
}

impl CustomModBlock {
    fn default_block(text: &str) -> Self {
        Self { title: "Default".into(), enabled: true, text: text.into() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConfigSet {
    pub id: u32,
    pub title: Option<String>,
    pub input: BTreeMap<String, ConfigValue>,
    pub placeholder: BTreeMap<String, ConfigValue>,
    pub custom_mods: Vec<CustomModBlock>,
}

pub struct ConfigTab {
    pub config_sets: BTreeMap<u32, ConfigSet>,
    /// Display order of the sets (`configSetOrderList`).
    pub config_set_order: Vec<u32>,
    pub active_config_set_id: u32,
    /// The enemy level resolved by `UpdateLevel`.
    pub enemy_level: f64,
    /// Lua: `varControls.enemyDamageType.enabled == false`. A boss skill preset chose
    /// the damage type; clearing the preset resets it to "Average".
    pub enemy_damage_type_locked: bool,
    pub mod_list: StoreRef,
    pub enemy_mod_list: StoreRef,
}

impl Default for ConfigTab {
    fn default() -> Self {
        Self::new()
    }
}

impl ConfigTab {
    pub fn new() -> Self {
        let mut tab = Self {
            config_sets: BTreeMap::new(),
            config_set_order: vec![1],
            active_config_set_id: 1,
            enemy_level: 1.0,
            enemy_damage_type_locked: false,
            mod_list: ModStore::new_list(None),
            enemy_mod_list: ModStore::new_list(None),
        };
        tab.create_config_set(Some(1), None);
        tab.set_active_config_set(Some(1));
        tab
    }

    pub fn active(&self) -> &ConfigSet {
        &self.config_sets[&self.active_config_set_id]
    }

    pub fn active_mut(&mut self) -> &mut ConfigSet {
        self.config_sets.get_mut(&self.active_config_set_id).expect("active config set")
    }

    /// `configTab.input[var]` for the active set.
    pub fn input(&self, var: &str) -> Option<&ConfigValue> {
        self.active().input.get(var)
    }

    pub fn set_input(&mut self, var: &str, value: Option<ConfigValue>) {
        let input = &mut self.active_mut().input;
        match value {
            Some(v) => input.insert(var.to_string(), v),
            None => input.remove(var),
        };
    }

    pub fn placeholder(&self, var: &str) -> Option<&ConfigValue> {
        self.active().placeholder.get(var)
    }

    /// The edit control's `SetPlaceholder(value, true)`: the value goes through
    /// `tostring` and back through `tonumber`, so `None` (Lua's `""`) clears it.
    pub fn set_placeholder(&mut self, var: &str, value: Option<f64>) {
        let value = value.and_then(|v| lua_tonumber(&pob_core::lua_fmt::num_to_string(v)));
        let placeholder = &mut self.active_mut().placeholder;
        match value {
            Some(v) => placeholder.insert(var.to_string(), ConfigValue::Num(v)),
            None => placeholder.remove(var),
        };
    }

    /// The value a dropdown shows: its input, else its default entry.
    pub fn selected_value(&self, var: &str) -> Option<ConfigValue> {
        self.input(var).cloned().or_else(|| option_for(var).and_then(ConfigOption::default_value))
    }

    /// `GetDefaultState(var, varType)`: the active set's placeholder, else the
    /// option's default, else the zero value of `var_type`. The active set is used
    /// even when saving other sets, as in Lua.
    pub fn default_state(&self, var: &str, var_type: Option<&str>) -> Option<ConfigValue> {
        if let Some(p) = self.placeholder(var) {
            return Some(p.clone());
        }
        if let Some(d) = option_for(var).and_then(ConfigOption::default_value) {
            return Some(d);
        }
        match var_type? {
            "number" => Some(ConfigValue::Num(0.0)),
            "boolean" => Some(ConfigValue::Bool(false)),
            "string" => Some(ConfigValue::Str(String::new())),
            _ => None,
        }
    }

    /// `UpdateLevel`: the enemy level from the input, else the placeholder, else the
    /// character level, capped at `data.misc.MaxEnemyLevel`.
    pub fn update_level(&mut self, character_level: f64) {
        let max = pob_data::global().misc_num("MaxEnemyLevel");
        let positive = |v: Option<&ConfigValue>| v.map(ConfigValue::num).filter(|n| *n > 0.0);
        let level = positive(self.input("enemyLevel"))
            .or_else(|| positive(self.placeholder("enemyLevel")))
            .unwrap_or(character_level);
        self.enemy_level = f64::min(max, level);
    }

    /// `CreateConfigSet`: a set holding every option's default input and placeholder.
    pub fn create_config_set(&mut self, id: Option<u32>, title: Option<&str>) -> u32 {
        let id = id.unwrap_or_else(|| lua_border(&self.config_sets) + 1);
        let mut set = ConfigSet {
            id,
            title: title.map(str::to_string),
            input: BTreeMap::new(),
            placeholder: BTreeMap::new(),
            custom_mods: vec![CustomModBlock::default_block("")],
        };
        for row in config_options() {
            let Some(var) = &row.var else { continue };
            match row.initial_input() {
                Some(v) => set.input.insert(var.clone(), v),
                None => set.input.remove(var),
            };
            match &row.default_placeholder_state {
                Some(v) => set.placeholder.insert(var.clone(), v.clone()),
                None => set.placeholder.remove(var),
            };
        }
        self.config_sets.insert(id, set);
        id
    }

    /// `NewConfigSet`.
    pub fn new_config_set(&mut self, id: Option<u32>, title: Option<&str>) -> u32 {
        let id = self.create_config_set(id, title);
        self.config_set_order.push(id);
        id
    }

    /// `CopyConfigSet`.
    pub fn copy_config_set(&mut self, source_id: u32, title: Option<&str>) -> Option<u32> {
        let mut copy = self.config_sets.get(&source_id)?.clone();
        copy.id = lua_border(&self.config_sets) + 1;
        copy.title = Some(match title {
            Some(t) => t.to_string(),
            None => format!("{} (Copy)", copy.title.as_deref().unwrap_or_default()),
        });
        let id = copy.id;
        self.config_sets.insert(id, copy);
        self.config_set_order.push(id);
        Some(id)
    }

    pub fn rename_config_set(&mut self, id: u32, title: &str) {
        if let Some(set) = self.config_sets.get_mut(&id) {
            set.title = Some(title.to_string());
        }
    }

    /// `DeleteConfigSet`; `order_index` is 0-based.
    pub fn delete_config_set(&mut self, id: u32, order_index: usize) {
        if order_index < self.config_set_order.len() {
            self.config_set_order.remove(order_index);
        }
        self.config_sets.remove(&id);
    }

    /// `SetActiveConfigSet`, minus the control refresh. `BuildModList` is left to the
    /// caller, which has the build state it needs.
    pub fn set_active_config_set(&mut self, id: Option<u32>) {
        if self.config_set_order.is_empty() {
            self.config_set_order.push(1);
            self.create_config_set(Some(1), None);
        }
        let mut id = id.unwrap_or(self.active_config_set_id);
        if !self.config_sets.contains_key(&id) {
            id = self.config_set_order[0];
        }
        self.active_config_set_id = id;
    }
}

/// Lua's `#t` for a table keyed by consecutive integers from 1.
fn lua_border<V>(map: &BTreeMap<u32, V>) -> u32 {
    let mut n = 0;
    while map.contains_key(&(n + 1)) {
        n += 1;
    }
    n
}
