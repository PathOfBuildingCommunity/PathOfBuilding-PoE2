//! Static game data (`Modules/Data.lua`).
//!
//! [`GameData::load`] reads the JSON under the data root (see [`paths`] and
//! `data/README.md`) and applies the same post-processing the
//! Lua loader performs: skill/gem linking, mod sources, item base grouping, etc.

pub mod assets;
pub mod experience;
pub mod items;
pub mod paths;
pub mod serde_util;
pub mod skills;
pub mod stat_describer;

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use pob_core::common::sanitise_text;
use pob_core::modifier::TagType;
use pob_core::{Mod, SkillType, Table, Value, tag};
use serde::de::DeserializeOwned;

pub use assets::{AssetAtlas, AtlasImage, DdsCoord};
pub use experience::ExperienceMultiplier;
pub use items::{Gem, ItemBase, MinionData, Requirements};
pub use skills::{GrantedEffect, SkillLevel, StatSet, StatSetLevel};

const SKILL_FILES: &[&str] = &["act_str", "act_dex", "act_int", "other", "minion", "spectre", "sup_str", "sup_dex", "sup_int"];
const ITEM_TYPES: &[&str] = &[
    "axe", "bow", "claw", "crossbow", "dagger", "fishing", "flail", "focus", "mace", "spear", "staff", "sceptre", "sword",
    "talisman", "wand", "body", "gloves", "helmet", "boots", "shield", "quiver", "amulet", "ring", "belt", "jewel", "flask",
    "incursionlimb",
];

/// An entry of `data.itemBaseLists[type]`.
#[derive(Clone, Debug)]
pub struct ItemBaseListEntry {
    pub label: String,
    pub name: String,
    pub id: String,
}

pub struct GameData {
    pub dir: PathBuf,
    /// `data.skills`, keyed by granted effect id.
    pub skills: HashMap<String, GrantedEffect>,
    /// `data.skillStatMap`: stat id -> mods (or mod groups) and scalar parameters.
    pub skill_stat_map: BTreeMap<String, Table>,
    pub gems: BTreeMap<String, Gem>,
    /// `data.gemForSkill`: granted effect id -> gem id.
    pub gem_for_skill: HashMap<String, String>,
    /// `data.gemForBaseName`: lower-cased base name -> gem id.
    pub gem_for_base_name: HashMap<String, String>,
    /// `data.gemsByGameId[gameId][variantId]` -> gem id.
    pub gems_by_game_id: HashMap<String, BTreeMap<String, String>>,
    /// `data.gemNameForModSource`: `"Skill:<id>"` -> gem name.
    pub gem_name_for_mod_source: HashMap<String, String>,
    pub gem_granted_effect_id_for_vaal_gem_id: HashMap<String, String>,
    pub gem_vaal_gem_id_for_base_gem_id: HashMap<String, String>,
    pub minions: BTreeMap<String, MinionData>,
    pub item_bases: BTreeMap<String, ItemBase>,
    /// `data.itemBasesByName`: display name -> base ids, best default first.
    pub item_bases_by_name: BTreeMap<String, Vec<String>>,
    pub item_base_lists: BTreeMap<String, Vec<ItemBaseListEntry>>,
    pub item_base_type_list: Vec<String>,
    /// `data.uniques[type]`: raw unique item texts.
    pub uniques: BTreeMap<String, Vec<String>>,
    pub rares: Value,
    /// Modules/Data.lua literal constants (`data.misc`, `data.keystones`, ...).
    pub constants: Table,
    /// `Data/Misc.lua` (character constants, monster tables, ...), merged into `data`.
    pub misc: Table,
    /// `data.itemMods.<kind>`.
    pub item_mods: BTreeMap<String, Value>,
    pub character_melee_skills: Value,
    pub essences: Value,
    pub costs: Value,
    pub mod_scalability: Value,
    /// `data.runeforgingCrafts`: unique base name -> runeforged bases it can become.
    pub runeforging_crafts: BTreeMap<String, Vec<RuneforgingCraft>>,
    /// `data.assets`: monster category icons.
    pub assets: AssetAtlas,
    /// `data.skillAssets`: gem icons and gem backgrounds.
    pub skill_assets: AssetAtlas,
}

/// An entry of `data.runeforgingCrafts[baseName]`.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuneforgingCraft {
    pub base_type_id: String,
    pub name: String,
}

static GLOBAL: std::sync::OnceLock<GameData> = std::sync::OnceLock::new();

/// The process-wide game data (Lua's global `data`), loaded from the default
/// directory on first use.
pub fn global() -> &'static GameData {
    GLOBAL.get_or_init(|| GameData::load_default().expect("loading game data"))
}

impl GameData {
    /// The data root (see [`paths`]).
    pub fn default_dir() -> PathBuf {
        paths::data_root().to_path_buf()
    }

    pub fn load_default() -> Result<Self> {
        Self::load(&Self::default_dir())
    }

    pub fn load(dir: &Path) -> Result<Self> {
        let mut skills: HashMap<String, GrantedEffect> = HashMap::new();
        for f in SKILL_FILES {
            let part: BTreeMap<String, GrantedEffect> = read(dir, &format!("skills/{f}"))?;
            skills.extend(part);
        }
        let skill_stat_map: BTreeMap<String, Table> = read(dir, "skill_stat_map")?;
        for (id, effect) in skills.iter_mut() {
            effect.name = sanitise_text(&effect.name);
            effect.id = id.clone();
            effect.mod_source = format!("Skill:{id}");
            process_skill_mods(effect);
        }

        let mut data = GameData {
            dir: dir.to_path_buf(),
            skills,
            skill_stat_map,
            gems: read(dir, "gems")?,
            gem_for_skill: HashMap::new(),
            gem_for_base_name: HashMap::new(),
            gems_by_game_id: HashMap::new(),
            gem_name_for_mod_source: HashMap::new(),
            gem_granted_effect_id_for_vaal_gem_id: HashMap::new(),
            gem_vaal_gem_id_for_base_gem_id: HashMap::new(),
            minions: BTreeMap::new(),
            item_bases: BTreeMap::new(),
            item_bases_by_name: BTreeMap::new(),
            item_base_lists: BTreeMap::new(),
            item_base_type_list: Vec::new(),
            uniques: BTreeMap::new(),
            rares: read(dir, "rares")?,
            constants: read(dir, "constants")?,
            misc: read(dir, "misc")?,
            item_mods: BTreeMap::new(),
            character_melee_skills: read(dir, "character_melee_skills")?,
            essences: read(dir, "essences")?,
            costs: read(dir, "costs")?,
            mod_scalability: read(dir, "mod_scalability")?,
            runeforging_crafts: read(dir, "verisium_crafts")?,
            assets: AssetAtlas::load_assets(dir)?,
            skill_assets: AssetAtlas::load_skill_assets(dir)?,
        };
        data.setup_gems();
        data.load_minions(dir)?;
        data.load_item_bases(dir)?;
        for (kind, file) in [
            ("Item", "item"),
            ("Flask", "flask"),
            ("Charm", "charm"),
            ("IncursionLimb", "incursion_limb"),
            ("Jewel", "jewel"),
            ("Corruption", "corrupted"),
            ("Runes", "runes"),
            ("Exclusive", "item_exclusive"),
            ("Desecrated", "veiled"),
        ] {
            data.item_mods.insert(kind.to_string(), read(dir, &format!("mods/{file}"))?);
        }
        data.prefix_jewel_radius_mods();
        for t in ITEM_TYPES {
            data.uniques.insert(t.to_string(), read_strings(dir, &format!("uniques/{t}"))?);
        }
        data.uniques.insert("race".into(), read_strings(dir, "uniques_race")?);
        data.uniques.insert("generated".into(), read_strings(dir, "uniques_generated")?);
        Ok(data)
    }

    /// Data.lua prefixes the first line of Time-Lost jewel radius mods with the node type
    /// they apply to.
    fn prefix_jewel_radius_mods(&mut self) {
        for key in ["Jewel", "Desecrated"] {
            let Some(Value::Table(mods)) = self.item_mods.get_mut(key) else { continue };
            for (id, m) in mods.map.iter_mut() {
                if !id.contains("JewelRadius") && !id.contains("AbyssModRadiusJewel") {
                    continue;
                }
                let Some(t) = m.as_table_mut() else { continue };
                let prefix = match t.get("nodeType").and_then(Value::as_num) {
                    Some(1.0) => "Small Passive Skills in Radius also grant ",
                    Some(2.0) => "Notable Passive Skills in Radius also grant ",
                    _ => continue,
                };
                if let Some(Value::Str(first)) = t.seq.first_mut() {
                    *first = format!("{prefix}{first}");
                }
            }
        }
    }

    pub fn skill(&self, id: &str) -> Option<&GrantedEffect> {
        self.skills.get(id)
    }

    pub fn gem(&self, id: &str) -> Option<&Gem> {
        self.gems.get(id)
    }

    /// The granted effect of a gem.
    pub fn gem_effect(&self, gem: &Gem) -> Option<&GrantedEffect> {
        self.skills.get(&gem.granted_effect_id)
    }

    /// `data.getItemBase(name)`: the default base for a display name, also accepting
    /// names with a trailing ` (...)` distinction.
    pub fn get_item_base(&self, name: &str) -> Option<&ItemBase> {
        let list = self.item_bases_by_name.get(name).or_else(|| {
            let stripped = pob_lua_pattern::replace(name, " %(.+%)$", "");
            self.item_bases_by_name.get(&stripped)
        })?;
        list.first().and_then(|id| self.item_bases.get(id))
    }

    /// `calcLib.getGameIdFromGemName`: the game id shared by a gem and its transfigured
    /// variants. The Lua `dropVaal` branch reads a `vaalGem` field no gem data sets, so
    /// it never applies.
    pub fn game_id_from_gem_name(&self, gem_name: &str) -> Option<&str> {
        let gem_id = self.gem_for_base_name.get(&gem_name.to_lowercase())?;
        self.gems.get(gem_id).map(|g| g.game_id.as_str())
    }

    /// `data.highPrecisionMods[name][type]`.
    pub fn high_precision(&self, name: &str, ty: &str) -> Option<f64> {
        self.constant("highPrecisionMods").get(name).get(ty).as_num()
    }

    /// `data.defaultHighPrecision`.
    pub fn default_high_precision(&self) -> f64 {
        self.constant("defaultHighPrecision").num_or(1.0)
    }

    /// A value from `data.misc` (Data.lua magic numbers).
    pub fn misc_num(&self, key: &str) -> f64 {
        self.constants.get("misc").map(|m| m.get(key)).and_then(Value::as_num).unwrap_or(0.0)
    }

    /// A constant table entry from Data.lua (e.g. `"keystones"`).
    pub fn constant(&self, key: &str) -> &Value {
        static NIL: Value = Value::Nil;
        self.constants.get(key).unwrap_or(&NIL)
    }

    /// Resolves a stat's mapping for a stat set: the skill's own `statMap` entry if
    /// present, else a processed copy of the global skill stat map entry (the lazy
    /// `skillStatMapMeta.__index` in Data.lua).
    pub fn stat_map_entry(&self, effect: &GrantedEffect, stat_set: Option<&StatSet>, stat: &str) -> Option<Table> {
        let local = match stat_set {
            Some(s) => s.stat_map.get(stat),
            None => None,
        };
        if let Some(t) = local {
            return Some(t.clone());
        }
        let mut map = self.skill_stat_map.get(stat)?.clone();
        for entry in map.seq.iter_mut() {
            process_mod_or_group(effect, entry, Some(stat));
        }
        Some(map)
    }

    fn setup_gems(&mut self) {
        let ids: Vec<String> = self.gems.keys().cloned().collect();
        for gem_id in &ids {
            let gem = self.gems.get_mut(gem_id).unwrap();
            gem.name = sanitise_text(&gem.name);
            gem.id = gem_id.clone();
            let Some(effect) = self.skills.get(&gem.granted_effect_id) else { continue };
            self.gem_for_skill.insert(effect.id.clone(), gem_id.clone());
            self.gems_by_game_id
                .entry(gem.game_id.clone())
                .or_default()
                .insert(gem.variant_id.clone(), gem_id.clone());
            self.gem_name_for_mod_source.insert(effect.mod_source.clone(), gem.name.clone());
            gem.unique_triggered = effect.from_item && effect.skill_types.contains(&SkillType::InbuiltTrigger);
            let mut base_name = gem.name.clone();
            if effect.support && gem.granted_effect_id != "SupportBarrage" {
                base_name.push_str(" Support");
            }
            // Data.lua lets whichever gem pairs() visits last win a shared base name, which
            // varies between runs. Here a regular gem wins over a unique-sourced one, and
            // otherwise the first id in sorted order wins.
            let mut claim = |name: String| {
                let replace = match self.gem_for_base_name.get(&name) {
                    None => true,
                    Some(existing) => existing.contains("Unique") && !gem_id.contains("Unique"),
                };
                if replace {
                    self.gem_for_base_name.insert(name, gem_id.clone());
                }
            };
            if !gem.unique_triggered {
                claim(base_name.to_lowercase());
                if let Some(btn) = &gem.base_type_name {
                    if *btn != base_name {
                        claim(btn.to_lowercase());
                    }
                }
            }

            let mut list = vec![gem.granted_effect_id.clone()];
            let mut additional = Vec::new();
            for extra in [&gem.additional_granted_effect_id1, &gem.additional_granted_effect_id2, &gem.additional_granted_effect_id3]
                .into_iter()
                .map_while(|x| x.clone())
            {
                // Lua's table.insert(list, nil) is a no-op, so unknown skills are skipped.
                let Some(skill) = self.skills.get_mut(&extra) else { continue };
                // Command abilities have a placeholder display name in the data.
                if skill.name == "Command: {0} " {
                    skill.name = "Command".into();
                }
                list.push(extra.clone());
                additional.push(extra);
            }
            if gem.name.starts_with("Barbs I") {
                let id = match gem.name.as_str() {
                    "Barbs II" => "TriggeredBarbsPlayerTwo",
                    "Barbs III" => "TriggeredBarbsPlayerThree",
                    _ => "TriggeredBarbsPlayer",
                };
                if self.skills.contains_key(id) {
                    list.push(id.into());
                    additional.push(id.into());
                }
            }
            if !gem.granted_effect_display_order.is_empty() {
                let mut ordered: Vec<Option<String>> = Vec::new();
                let mut used = vec![false; list.len()];
                for (i, order) in gem.granted_effect_display_order.iter().enumerate() {
                    let index = *order as usize;
                    if index < list.len() && !used[index] {
                        ordered.push(Some(list[index].clone()));
                        used[index] = true;
                    } else {
                        ordered.push(list.get(i).cloned());
                        if i < used.len() {
                            used[i] = true;
                        }
                    }
                }
                for (i, effect) in list.iter().enumerate() {
                    if !used[i] {
                        ordered.push(Some(effect.clone()));
                    }
                }
                list = ordered.into_iter().flatten().collect();
            }
            gem.granted_effect_list = list;
            gem.additional_granted_effects = additional;
        }
        for gem_id in &ids {
            if !gem_id.contains("Vaal") {
                continue;
            }
            let Some(secondary) = self.gems[gem_id].secondary_granted_effect_id.clone() else { continue };
            self.gem_granted_effect_id_for_vaal_gem_id.insert(secondary.clone(), gem_id.clone());
            if let Some((other, _)) = self.gems.iter().find(|(_, g)| g.granted_effect_id == secondary) {
                self.gem_vaal_gem_id_for_base_gem_id.insert(gem_id.clone(), other.clone());
            }
        }
    }

    fn load_minions(&mut self, dir: &Path) -> Result<()> {
        let mut minions: BTreeMap<String, MinionData> = read(dir, "minions")?;
        let spectres: BTreeMap<String, MinionData> = read(dir, "spectres")?;
        for (name, mut spectre) in spectres {
            spectre.limit = Some("ActiveSpectreLimit".into());
            minions.insert(name, spectre);
        }
        for (id, minion) in minions.iter_mut() {
            minion.id = id.clone();
            let source = format!("Minion:{}", minion.name);
            for m in minion.mod_list.iter_mut() {
                m.source = Some(source.clone());
            }
        }
        self.minions = minions;
        Ok(())
    }

    fn load_item_bases(&mut self, dir: &Path) -> Result<()> {
        for t in ITEM_TYPES {
            let part: BTreeMap<String, ItemBase> = read(dir, &format!("bases/{t}"))?;
            self.item_bases.extend(part);
        }
        for (id, base) in self.item_bases.iter_mut() {
            base.id = id.clone();
            base.implicit_lines = base
                .implicit
                .as_deref()
                .map(|s| s.split('\n').filter(|l| !l.is_empty()).map(str::to_string).collect())
                .unwrap_or_default();
            self.item_bases_by_name.entry(base.name.clone()).or_default().push(id.clone());
        }
        let bases = &self.item_bases;
        for list in self.item_bases_by_name.values_mut() {
            list.sort_by(|a, b| {
                let (a, b) = (&bases[a], &bases[b]);
                b.hidden
                    .cmp(&a.hidden)
                    .reverse()
                    .then_with(|| {
                        let (la, lb) = (a.req.level.unwrap_or(1.0), b.req.level.unwrap_or(1.0));
                        la.partial_cmp(&lb).unwrap()
                    })
                    .then_with(|| a.id.cmp(&b.id))
            });
        }
        for (name, list) in &self.item_bases_by_name {
            let visible: Vec<&ItemBase> = list.iter().map(|id| &bases[id]).filter(|b| !b.hidden).collect();
            for base in &visible {
                let mut ty = base.item_type.clone();
                if let Some(sub) = &base.sub_type {
                    ty = format!("{ty}: {sub}");
                }
                let label = if visible.len() > 1 {
                    format!("{name} ({})", self.item_base_distinction(base, &visible))
                } else {
                    name.clone()
                };
                self.item_base_lists.entry(ty).or_default().push(ItemBaseListEntry {
                    label,
                    name: name.clone(),
                    id: base.id.clone(),
                });
            }
        }
        for (ty, list) in self.item_base_lists.iter_mut() {
            self.item_base_type_list.push(ty.clone());
            list.sort_by(|a, b| {
                let (la, lb) = (bases[&a.id].req.level, bases[&b.id].req.level);
                if la == lb {
                    a.label.cmp(&b.label)
                } else {
                    lb.unwrap_or(1.0).partial_cmp(&la.unwrap_or(1.0)).unwrap()
                }
            });
        }
        self.item_base_type_list.sort();
        Ok(())
    }

    /// `data.getItemBaseDistinction`.
    pub fn item_base_distinction(&self, base: &ItemBase, others: &[&ItemBase]) -> String {
        for (index, line) in base.implicit_lines.iter().enumerate() {
            let unique = others.iter().all(|o| o.id == base.id || o.implicit_lines.get(index) != Some(line));
            if unique {
                return pob_lua_pattern::replace(line, "^Grants Skill: Level %(%d+%-%d+%) ", "");
            }
        }
        let unique_level = others.iter().all(|o| o.id == base.id || o.req.level != base.req.level);
        if unique_level {
            return format!("Level {}", pob_core::lua_fmt::num_to_string(base.req.level.unwrap_or(1.0)));
        }
        let pos = self.item_bases_by_name[&base.name].iter().position(|id| *id == base.id).unwrap_or(0);
        format!("#{}", pos + 1)
    }
}

/// Data.lua's `processMod` applied to every mod a granted effect defines.
fn process_skill_mods(effect: &mut GrantedEffect) {
    let snapshot = effect.clone();
    let mut has_global = false;
    for set in effect.stat_sets.iter_mut() {
        for m in set.base_mods.iter_mut() {
            has_global |= process_mod(&snapshot, m, None);
        }
        for (stat, entry) in set.stat_map.iter_mut() {
            for item in entry.seq.iter_mut() {
                has_global |= process_mod_or_group(&snapshot, item, Some(stat));
            }
        }
    }
    effect.has_global_effect = has_global;
}

fn process_mod_or_group(effect: &GrantedEffect, item: &mut Value, stat: Option<&str>) -> bool {
    match item {
        Value::Mod(m) => process_mod(effect, m, stat),
        Value::Table(group) => {
            let mut any = false;
            for v in group.seq.iter_mut() {
                if let Value::Mod(m) = v {
                    any |= process_mod(effect, m, stat);
                }
            }
            any
        }
        _ => false,
    }
}

/// Sets the mod source, and adds the "not for minions" actor condition for stats a
/// stat set lists in `notMinionStat`. Returns whether the mod has a global effect.
fn process_mod(effect: &GrantedEffect, m: &mut Mod, stat: Option<&str>) -> bool {
    m.source = Some(effect.mod_source.clone());
    if let Value::Table(t) = &mut m.value {
        if let Some(Value::Mod(inner)) = t.map.get_mut("mod") {
            inner.source = Some(format!("Skill:{}", effect.id));
        }
    }
    let global = m.tags.iter().any(|t| t.ty == TagType::GlobalEffect);
    let mut not_minion_stat = false;
    if let Some(stat) = stat {
        for set in &effect.stat_sets {
            if !set.not_minion_stat.is_empty() && (effect.support || effect.has_skill_type(SkillType::Buff)) {
                not_minion_stat |= set.not_minion_stat.iter().any(|s| s == stat);
            }
        }
    }
    if not_minion_stat {
        m.tags.push(tag!(ActorCondition, actor = "parent", neg = true));
    }
    global
}

/// A Lua array of strings (an empty one is dumped as `{}`).
fn read_strings(dir: &Path, name: &str) -> Result<Vec<String>> {
    let v: Value = read(dir, name)?;
    Ok(v.as_table().map(|t| t.seq.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default())
}

fn read<T: DeserializeOwned>(dir: &Path, name: &str) -> Result<T> {
    let path = dir.join(format!("{name}.json"));
    let bytes = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_slice(&bytes).with_context(|| format!("parsing {}", path.display()))
}

