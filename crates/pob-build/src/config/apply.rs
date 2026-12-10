//! The context an option's `apply` function runs in: the player and enemy mod lists
//! being built (`modList`, `enemyModList`) and the config tab, which the enemy options
//! use to rewrite placeholders (`build.configTab.varControls[...]:SetPlaceholder`).

use pob_calc::ModStore;
use pob_core::{Mod, ModTag, ModType, Value};

use super::{BuildEnv, ConfigTab};

pub struct ApplyCtx<'a> {
    pub mod_list: &'a ModStore,
    pub enemy_mod_list: &'a ModStore,
    pub tab: &'a mut ConfigTab,
    pub env: &'a BuildEnv<'a>,
}

impl ApplyCtx<'_> {
    /// `modList:NewMod(name, type, value, source, tags...)`.
    pub fn player(
        &self,
        name: &str,
        ty: ModType,
        value: impl Into<Value>,
        source: &str,
        tags: impl IntoIterator<Item = ModTag>,
    ) {
        self.mod_list.add_mod(new_mod(name, ty, value, source, tags));
    }

    /// `enemyModList:NewMod(name, type, value, source, tags...)`.
    pub fn enemy(
        &self,
        name: &str,
        ty: ModType,
        value: impl Into<Value>,
        source: &str,
        tags: impl IntoIterator<Item = ModTag>,
    ) {
        self.enemy_mod_list.add_mod(new_mod(name, ty, value, source, tags));
    }

    /// `modList:ReplaceMod(...)`.
    pub fn player_replace(
        &self,
        name: &str,
        ty: ModType,
        value: impl Into<Value>,
        source: &str,
        tags: impl IntoIterator<Item = ModTag>,
    ) {
        self.mod_list.replace_mod(new_mod(name, ty, value, source, tags));
    }

    /// `enemyModList:ReplaceMod(...)`.
    pub fn enemy_replace(
        &self,
        name: &str,
        ty: ModType,
        value: impl Into<Value>,
        source: &str,
        tags: impl IntoIterator<Item = ModTag>,
    ) {
        self.enemy_mod_list.replace_mod(new_mod(name, ty, value, source, tags));
    }

    /// `modList:NewMod(...)` for mods created without a source.
    pub fn player_mod(&self, m: Mod) {
        self.mod_list.add_mod(m);
    }

    pub fn enemy_mod(&self, m: Mod) {
        self.enemy_mod_list.add_mod(m);
    }

    /// `build.configTab.varControls[var]:SetPlaceholder(value, true)`: the edit
    /// control stores the text and reports `tonumber(text)` back as the placeholder,
    /// so an empty string clears it.
    pub fn set_placeholder(&mut self, var: &str, value: Option<f64>) {
        self.tab.set_placeholder(var, value);
    }

    /// The selected value of a dropdown, which the UI keeps in sync with the input.
    pub fn selected(&self, var: &str) -> Option<super::ConfigValue> {
        self.tab.selected_value(var)
    }
}

fn new_mod(
    name: &str,
    ty: ModType,
    value: impl Into<Value>,
    source: &str,
    tags: impl IntoIterator<Item = ModTag>,
) -> Mod {
    Mod::new(name, ty, value).with_source(source).with_tags(tags)
}
