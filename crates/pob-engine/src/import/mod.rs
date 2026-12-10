//! Character import: the PoE API's character JSON mapped onto a build
//! (`ImportTab:ImportPassiveTreeAndJewels` and `ImportItemsAndSkills`), for the app's import
//! tab and for headless use (`HeadlessWrapper.lua` `loadBuildFromJSON`).

pub mod doc_items;
mod headless;
pub mod items;
mod jewel_data;
pub mod json;
mod quests;
mod skills;

use std::collections::BTreeMap;
use std::rc::Rc;

use pob_build::BuildDocument;
use pob_build::config::ConfigValue;
use pob_calc::model::CalcBuild;
use pob_items::Item;
use pob_tree::NodeId;
use pob_tree::spec::{ImportedJewelData, NodeListImport};
use serde_json::Value as Json;

use self::doc_items::{DocItems, RUNE_SLOT_ORDER};
pub use self::headless::{HeadlessBuild, load_build_from_json};
pub use self::items::{ItemImporter, item_context};
use self::json::JsonExt;
use self::skills::{ImportedMinions, PriorSkills, Weapons};

/// "Endgame (-60%)", the resistance penalty `ImportPassiveTreeAndJewels` selects: Lua's act
/// estimate is a string, so its per-act branches never apply.
const IMPORTED_RESISTANCE_PENALTY: f64 = -60.0;

/// The import tab's checkboxes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImportOptions {
    pub clear_jewels: bool,
    pub clear_items: bool,
    pub clear_skills: bool,
    pub ignore_weapon_swap: bool,
}

impl Default for ImportOptions {
    fn default() -> Self {
        Self { clear_jewels: true, clear_items: true, clear_skills: true, ignore_weapon_swap: false }
    }
}

/// The build an import writes into: the document and the calculation model built from it.
pub trait ImportTarget {
    fn doc_mut(&mut self) -> &mut BuildDocument;
    fn calc(&self) -> &Rc<CalcBuild>;
    /// Writes the live spec and socket groups back into the document.
    fn sync_spec_to_doc(&mut self);
    /// Rebuilds the calculation model from the document as it is, then recalculates.
    fn reload(&mut self);
    /// [`Self::reload`] with every socket group's weapon sets validated
    /// (`calcsTab:BuildOutput(true)`).
    fn reload_validating_weapon_sets(&mut self);
    fn recalc(&mut self);
    /// `spec.jewel_data`: the document doesn't keep it, so the active spec gets it back on
    /// every reload.
    fn set_imported_jewel_data(&mut self, data: Option<ImportedJewelData>);
    fn mark_unsaved(&mut self);
}

/// `ImportPassiveTreeAndJewels`: the class, allocated passives (with weapon set
/// specialisations and attribute choices), tree jewels, quest rewards and level.
pub fn import_passive_tree_and_jewels(build: &mut (impl ImportTarget + ?Sized), character: &Json, options: &ImportOptions) {
    build.sync_spec_to_doc();
    use_latest_tree(build);
    let cleared_jewels = import_tree_jewels(build, character, options);
    let passives = character.get("passives").unwrap_or(&Json::Null);
    let quest_stats: Vec<String> = passives.array("quest_stats").iter().filter_map(Json::as_str).map(str::to_string).collect();
    let doc = build.doc_mut();
    quests::import_quest_rewards(&mut doc.config, &quest_stats);
    if let Some(level) = character.num("level") {
        doc.build.character_level = level;
        doc.build.character_level_auto_mode = false;
    }
    doc.config.set_input("resistancePenalty", Some(ConfigValue::Num(IMPORTED_RESISTANCE_PENALTY)));
    // The live spec only sees the items it was loaded with, so jewels such as Split
    // Personality need a reload before the node list is applied. The node list then goes
    // into the live spec, keeping the result of its single dependency pass as Lua does.
    build.sync_spec_to_doc();
    build.set_imported_jewel_data(jewel_data::jewel_data(passives));
    build.reload();
    {
        let calc = build.calc().clone();
        let mut spec = calc.spec.borrow_mut();
        spec.ignore_allocating_subgraph |= cleared_jewels;
        spec.import_from_node_list(node_list(character, passives));
        apply_attribute_choices(&mut spec, passives);
    }
    build.sync_spec_to_doc();
    build.mark_unsaved();
    build.recalc();
}

/// `ImportItemsAndSkills`: equipment (optionally replacing what is equipped), then a socket
/// group per skill, keeping the state of groups that match the previous ones.
pub fn import_items_and_skills(build: &mut (impl ImportTarget + ?Sized), character: &Json, options: &ImportOptions) {
    build.sync_spec_to_doc();
    let weapons = {
        let calc = build.calc().clone();
        let mut spec = calc.spec.borrow_mut();
        let spec = &mut *spec;
        let jewel_slots = spec.tree.jewel_slots.clone();
        let mut items = DocItems { doc: build.doc_mut(), tree_jewels: &mut spec.jewels };
        if options.clear_items {
            for id in items.equipped_ids() {
                items.delete(id);
            }
            for slot in RUNE_SLOT_ORDER {
                items.set_rune(slot, "None");
            }
        }
        let mut importer = ItemImporter { items: &mut items, jewel_slots: &jewel_slots, ignore_weapon_swap: options.ignore_weapon_swap };
        for item in character.array("equipment") {
            importer.import_item(item, None);
        }
        equipped_weapons(&items)
    };
    build.sync_spec_to_doc();
    let doc = build.doc_mut();
    let main_socket_group = doc.build.main_socket_group;
    let groups = &mut doc.skills.active_mut().socket_groups;
    let main_skill_empty = groups.is_empty();
    let prior = options.clear_skills.then(|| PriorSkills::take(groups, main_socket_group));
    let mut minions = ImportedMinions::default();
    groups.extend(skills::import_skill_groups(character.array("skills"), &weapons, &mut minions));
    let mut main = prior.and_then(|p| p.restore(groups));
    if main_skill_empty {
        main = Some(skills::guess_main_socket_group(groups));
    }
    if let Some(main) = main {
        doc.build.main_socket_group = main;
    }
    add_missing(&mut doc.build.spectres, minions.spectres);
    add_missing(&mut doc.build.beasts, minions.beasts);
    if let Some(level) = character.num("level") {
        doc.build.character_level = level;
    }
    build.mark_unsaved();
    build.reload_validating_weapon_sets();
}

/// Moves the active spec to the latest tree, which the API's node ids refer to.
fn use_latest_tree(build: &mut (impl ImportTarget + ?Sized)) {
    if build.calc().spec.borrow().tree_version == crate::LATEST_TREE_VERSION {
        return;
    }
    let doc = build.doc_mut();
    let index = (doc.tree.active_spec.max(1.0) as usize).saturating_sub(1);
    let Some(spec) = doc.tree.specs.get_mut(index) else { return };
    spec.tree_version = Some(crate::LATEST_TREE_VERSION.to_string());
    build.reload();
}

/// Imports `character.jewels` into the tree sockets, first deleting the socketed jewels
/// when asked; returns whether any were deleted.
fn import_tree_jewels(build: &mut (impl ImportTarget + ?Sized), character: &Json, options: &ImportOptions) -> bool {
    let calc = build.calc().clone();
    let mut spec = calc.spec.borrow_mut();
    let spec = &mut *spec;
    let jewel_slots = spec.tree.jewel_slots.clone();
    let mut items = DocItems { doc: build.doc_mut(), tree_jewels: &mut spec.jewels };
    let socketed: Vec<u32> = if options.clear_jewels { items.tree_jewels.values().copied().filter(|id| *id != 0).collect() } else { Vec::new() };
    for &id in &socketed {
        items.delete(id);
    }
    let mut importer = ItemImporter { items: &mut items, jewel_slots: &jewel_slots, ignore_weapon_swap: options.ignore_weapon_swap };
    for jewel in character.array("jewels") {
        importer.import_item(jewel, None);
    }
    !socketed.is_empty()
}

/// The allocation of `passives`: `hashes` plus the weapon set specialisations
/// (`specialisations.set1`, `set2`).
fn node_list(character: &Json, passives: &Json) -> NodeListImport {
    let mut hash_list: Vec<NodeId> = passives.array("hashes").iter().filter_map(node_id).collect();
    let mut weapon_sets = BTreeMap::new();
    if let Some(sets) = passives.get("specialisations").and_then(Json::as_object) {
        for (name, nodes) in sets {
            let set = name.strip_prefix("set").and_then(|s| s.get(..1)).and_then(|d| d.parse::<u8>().ok());
            for id in nodes.as_array().into_iter().flatten().filter_map(node_id) {
                if let Some(set) = set {
                    weapon_sets.insert(id, set);
                }
                hash_list.push(id);
            }
        }
    }
    let mastery_effects = passives
        .get("mastery_effects")
        .and_then(Json::as_object)
        .map(|m| m.iter().filter_map(|(k, v)| Some((k.parse().ok()?, v.as_f64()? as u32))).collect())
        .unwrap_or_default();
    NodeListImport {
        class_name: character.str("class").map(str::to_string),
        class_id: 0,
        ascend_class_id: 0,
        secondary_ascend_class_id: Some(passives.num("alternate_ascendancy").unwrap_or(0.0) as usize),
        hash_list,
        weapon_sets,
        hash_overrides: BTreeMap::new(),
        mastery_effects,
        tree_version: Some(crate::LATEST_TREE_VERSION.to_string()),
    }
}

/// `skill_overrides`: attribute passives set to Strength, Dexterity or Intelligence.
fn apply_attribute_choices(spec: &mut pob_tree::PassiveSpec, passives: &Json) {
    let Some(overrides) = passives.get("skill_overrides").and_then(Json::as_object) else { return };
    for (id, info) in overrides {
        let attribute = match info.str("name") {
            Some("Strength") => 1,
            Some("Dexterity") => 2,
            Some("Intelligence") => 3,
            _ => continue,
        };
        let Ok(id) = id.parse::<NodeId>() else { continue };
        spec.switch_attribute_node(id, attribute);
        if let Some(content) = spec.hash_overrides.get(&id).cloned()
            && spec.nodes.contains_key(&id)
        {
            spec.replace_node(id, &content);
        }
    }
}

fn node_id(value: &Json) -> Option<NodeId> {
    value.as_u64().and_then(|v| NodeId::try_from(v).ok())
}

/// The bases of the weapons in both weapon sets.
fn equipped_weapons(items: &DocItems) -> Weapons {
    let ctx = item_context();
    let base = |slot: &str| items.equipped(slot).and_then(|e| Item::new(&ctx, &e.raw, None, false).base);
    Weapons { main: base("Weapon 1"), off: base("Weapon 2"), main_swap: base("Weapon 1 Swap"), off_swap: base("Weapon 2 Swap") }
}

fn add_missing(list: &mut Vec<String>, ids: Vec<String>) {
    for id in ids {
        if !list.contains(&id) {
            list.push(id);
        }
    }
}
