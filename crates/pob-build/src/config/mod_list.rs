//! `ConfigTab:BuildModList`: applies every option to fresh player and enemy mod
//! lists, then adds the enabled custom modifier blocks.

use pob_calc::{ModStore, StoreRef};
use pob_lua_pattern::{gmatch, replace};

use super::apply::ApplyCtx;
use super::options::{OptionKind, config_options};
use super::{BuildEnv, ConfigTab};

impl ConfigTab {
    /// Rebuilds `mod_list` and `enemy_mod_list` from the active config set. The enemy
    /// options also refresh the enemy stat placeholders of the active set.
    pub fn build_mod_list(&mut self, env: &BuildEnv<'_>) {
        let mod_list: StoreRef = ModStore::new_list(None);
        let enemy_mod_list: StoreRef = ModStore::new_list(None);
        self.mod_list = mod_list.clone();
        self.enemy_mod_list = enemy_mod_list.clone();
        self.update_level(env.character_level);
        for row in config_options() {
            let (Some(apply), Some(var), Some(kind)) = (&row.apply, &row.var, row.kind) else { continue };
            let input = self.input(var).cloned();
            let value = match kind {
                OptionKind::Check => input.filter(is_truthy).map(|_| true.into()),
                k if k.is_numeric() => {
                    let usable = |v: &super::ConfigValue| is_truthy(v) && (*v != 0.0 || k != OptionKind::Count);
                    input.filter(usable).or_else(|| self.placeholder(var).filter(|p| usable(p)).cloned())
                }
                _ => input.filter(is_truthy),
            };
            let Some(value) = value else { continue };
            let mut ctx = ApplyCtx { mod_list: &mod_list, enemy_mod_list: &enemy_mod_list, tab: self, env };
            apply(&value, &mut ctx);
        }
        self.add_custom_mods(&mod_list, env);
    }

    fn add_custom_mods(&self, mod_list: &ModStore, env: &BuildEnv<'_>) {
        let mut has_block_text = false;
        for block in &self.active().custom_mods {
            if !block.enabled || block.text.is_empty() {
                continue;
            }
            has_block_text = true;
            let source = format!("Custom:{}", block.title);
            for_each_line(&block.text, |line| add_parsed_mods(mod_list, env, line, &source));
        }
        // The legacy single-text input, still used by tests and headless callers.
        if has_block_text {
            return;
        }
        let Some(text) = self.input("customMods").map(|v| v.to_lua_string()).filter(|t| !t.is_empty()) else { return };
        for_each_line(&text, |line| add_parsed_mods(mod_list, env, line, "Custom"));
    }
}

/// Lua truthiness of a stored value (only `false` is falsy; `nil` is absent).
fn is_truthy(v: &super::ConfigValue) -> bool {
    v.as_bool() != Some(false)
}

/// `for line in text:gmatch("([^\n]*)\n?")`, with escapes and surrounding
/// whitespace stripped from each line.
fn for_each_line(text: &str, mut f: impl FnMut(&str)) {
    for caps in gmatch(text, "([^\n]*)\n?") {
        let stripped = strip_escapes(&caps.str(0));
        let trimmed =
            pob_lua_pattern::matches(&stripped, "^%s*(.-)%s*$").map(|c| c.str(0).into_owned()).unwrap_or_default();
        f(&trimmed);
    }
}

/// Parses `line` and adds its mods with `source`, when the whole line parses.
pub(crate) fn add_parsed_mods(mod_list: &ModStore, env: &BuildEnv<'_>, line: &str, source: &str) {
    let Some(mods) = env.parse_mod(line) else { return };
    for mut m in mods {
        m.set_source(source);
        mod_list.add_mod(m);
    }
}

/// `StripEscapes`: removes `^N` and `^xRRGGBB` colour codes.
pub(crate) fn strip_escapes(text: &str) -> String {
    replace(&replace(text, "%^%d", ""), "%^x%x%x%x%x%x%x", "")
}
