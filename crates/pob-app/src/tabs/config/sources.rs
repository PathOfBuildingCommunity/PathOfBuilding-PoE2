//! `ConfigTab:GetConditionSources`: for a check option whose conditions the build already
//! has from somewhere else, the names of those sources ("Already active from: ...").

use std::collections::HashMap;

use pob_build::config::apply::ApplyCtx;
use pob_build::config::{BuildEnv, ConfigOption, ConfigTab, OptionKind};
use pob_calc::model::Env;
use pob_calc::{ModStore, StoreRef};
use pob_core::ModType;
use pob_tree::PassiveSpec;

use crate::build::state::{BuildState, guarded};

/// The mods a check option adds when ticked (`varData.apply(true, ...)` on empty lists).
struct OptionMods {
    player: StoreRef,
    enemy: StoreRef,
}

/// Per-option sources, recomputed after each calculation.
#[derive(Default)]
pub struct ConditionSources {
    option_mods: HashMap<String, Option<OptionMods>>,
    revision: u64,
    sources: HashMap<String, Option<String>>,
}

impl ConditionSources {
    /// The sources granting every condition the option sets, or `None` when one of them is
    /// not granted elsewhere (or the option sets no condition).
    pub fn get(&mut self, row: &ConfigOption, build: &BuildState) -> Option<String> {
        let var = row.var.as_deref()?;
        if row.kind != Some(OptionKind::Check) || row.apply.is_none() {
            return None;
        }
        if self.revision != build.revision {
            self.revision = build.revision;
            self.sources.clear();
        }
        if let Some(cached) = self.sources.get(var) {
            return cached.clone();
        }
        let mods = self.option_mods.entry(var.to_string()).or_insert_with(|| option_mods(row, build.doc.build.character_level));
        let found = match (mods.as_ref(), build.env.as_deref()) {
            (Some(mods), Some(env)) => condition_sources(mods, env, &build.spec(), build),
            _ => None,
        };
        self.sources.insert(var.to_string(), found.clone());
        found
    }
}

impl ConditionSources {
    /// Whether the option's sources are known for the calculation of `revision`.
    #[cfg(test)]
    pub fn is_cached(&self, var: &str, revision: u64) -> bool {
        self.revision == revision && self.sources.contains_key(var)
    }
}

fn option_mods(row: &ConfigOption, character_level: f64) -> Option<OptionMods> {
    let apply = row.apply.clone()?;
    guarded(|| {
        let mods = OptionMods { player: ModStore::new_list(None), enemy: ModStore::new_list(None) };
        let mut scratch = ConfigTab::new();
        let env = BuildEnv { character_level, mod_parser: None };
        let mut ctx = ApplyCtx { mod_list: &mods.player, enemy_mod_list: &mods.enemy, tab: &mut scratch, env: &env };
        apply(&true.into(), &mut ctx);
        mods
    })
    .ok()
}

fn condition_sources(mods: &OptionMods, env: &Env, spec: &PassiveSpec, build: &BuildState) -> Option<String> {
    let mut names: Vec<String> = Vec::new();
    for (list, db) in [(&mods.player, env.player.mod_db()), (&mods.enemy, env.enemy.mod_db())] {
        for option_mod in list.mods() {
            if option_mod.ty != ModType::Flag || !option_mod.name.starts_with("Condition:") {
                continue;
            }
            let mut granted = false;
            for row in db.tabulate(Some(ModType::Flag), None, &[option_mod.name.as_str()]) {
                let source = row.m.source.as_deref().unwrap_or_default();
                if !row.value.truthy() || source == option_mod.source.as_deref().unwrap_or_default() || source == "Base" {
                    continue;
                }
                granted = true;
                let name = source_name(source, spec, build);
                if !names.contains(&name) {
                    names.push(name);
                }
            }
            if !granted {
                return None;
            }
        }
    }
    (!names.is_empty()).then(|| names.join(", "))
}

/// A mod source as a reader knows it: the node or item name, or "Custom modifiers".
fn source_name(source: &str, spec: &PassiveSpec, build: &BuildState) -> String {
    let kind_len = source.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(source.len());
    let (kind, rest) = source.split_at(kind_len);
    let id: String = rest.strip_prefix(':').unwrap_or(rest).chars().take_while(char::is_ascii_digit).collect();
    let named = match kind {
        "Tree" => id.parse().ok().and_then(|id| spec.node(id)).map(|n| n.dn().to_string()),
        "Item" => id.parse().ok().and_then(|id| build.calc.items_tab.item(id)).map(|i| i.name.clone()),
        "Custom" => Some("Custom modifiers".to_string()),
        _ => None,
    };
    named.unwrap_or_else(|| source.to_string())
}
