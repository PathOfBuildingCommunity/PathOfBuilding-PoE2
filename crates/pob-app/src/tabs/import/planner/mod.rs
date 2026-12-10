//! Export to the in-game build planner (`Modules/BuildExportPoE2.lua`): one passive tree,
//! skill set and item set of the build as a `.build` JSON file.
//! See <https://www.pathofexile.com/developer/docs/game#buildplanner>.

pub mod loadouts;
pub mod paths;

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use anyhow::{Context, Result};
use pob_build::BuildDocument;
use pob_build::sections::TreeSpec;
use pob_build::skills::{GemInstance, SocketGroup};
use pob_core::lua_fmt::num_to_string;
use pob_items::Item;
use pob_items::tools::format_mod_line;
use pob_tree::{NoParser, NodeId, PassiveTree};
use serde_json::{Map, Value as Json, json};

use crate::format::color_code;

/// Ids of tree nodes the planner knows; larger ids are cluster jewel subgraph nodes.
const MAX_TREE_NODE_ID: NodeId = 65536;

/// The file's name, author and description, and whether items without a note get one
/// generated from their mods.
#[derive(Clone, Debug, PartialEq)]
pub struct Metadata {
    pub name: String,
    pub author: String,
    pub description: String,
    pub use_generated_item_text: bool,
}

/// The sets to export: a 1-based spec index and skill and item set ids.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Selection {
    pub spec_index: usize,
    pub skill_set_id: u32,
    pub item_set_id: u32,
}

/// `WriteFile`: writes the selected sets to `path`, creating its folder.
pub fn write_file(doc: &BuildDocument, live_tree: &Arc<PassiveTree>, path: &str, metadata: &Metadata, selection: Selection) -> Result<()> {
    let json = serde_json::to_string_pretty(&build_table(doc, live_tree, metadata, selection)?)?;
    if let Some(dir) = paths::directory(path) {
        std::fs::create_dir_all(&dir).with_context(|| format!("creating {dir}"))?;
    }
    std::fs::write(path, json).context("Couldn't open the file for writing.")
}

/// `BuildTable`: the JSON written to the file.
pub fn build_table(doc: &BuildDocument, live_tree: &Arc<PassiveTree>, metadata: &Metadata, selection: Selection) -> Result<Json> {
    let mut root = Map::new();
    root.insert("name".into(), json!(if metadata.name.is_empty() { "Unnamed" } else { &metadata.name }));
    let spec = doc.tree.specs.get(selection.spec_index.saturating_sub(1));
    if let Some(ascendancy) = spec.and_then(|s| s.ascendancy_internal_id.as_deref()).filter(|a| !a.is_empty()) {
        root.insert("ascendancy".into(), json!(ascendancy));
    }
    root.insert("author".into(), json!(metadata.author));
    root.insert("description".into(), json!(metadata.description));
    let passives = match spec {
        Some(spec) => passives(spec, spec_tree(spec, live_tree)?.as_ref()),
        None => Vec::new(),
    };
    root.insert("passives".into(), Json::Array(passives));
    let groups = doc.skills.skill_sets.get(&selection.skill_set_id).map_or(&[][..], |s| s.socket_groups.as_slice());
    root.insert("skills".into(), Json::Array(groups.iter().filter_map(skill_entry).collect()));
    root.insert("inventory_slots".into(), Json::Array(inventory_slots(doc, selection.item_set_id, metadata.use_generated_item_text)));
    Ok(Json::Object(root))
}

/// The tree version of the 1-based spec; a spec saved without one is on the latest tree.
pub fn spec_tree_version(doc: &BuildDocument, spec_index: usize) -> Option<&str> {
    let spec = doc.tree.specs.get(spec_index.checked_sub(1)?)?;
    Some(spec.tree_version.as_deref().unwrap_or(pob_engine::LATEST_TREE_VERSION))
}

/// The tree a spec was made on: the build's own when the versions match, else loaded.
fn spec_tree(spec: &TreeSpec, live_tree: &Arc<PassiveTree>) -> Result<Arc<PassiveTree>> {
    let version = spec.tree_version.as_deref().unwrap_or(&live_tree.tree_version);
    if version == live_tree.tree_version {
        return Ok(live_tree.clone());
    }
    let tree = PassiveTree::load(version, pob_data::global(), &NoParser).with_context(|| format!("loading tree {version}"))?;
    Ok(Arc::new(tree))
}

/// `buildPassives`: allocated nodes by string id with their weapon set and note.
fn passives(spec: &TreeSpec, tree: &PassiveTree) -> Vec<Json> {
    let mut weapon_set: BTreeMap<NodeId, u8> = ids(spec.nodes.as_deref().unwrap_or_default()).map(|id| (id, 0)).collect();
    for (set, nodes) in &spec.weapon_sets {
        weapon_set.extend(ids(nodes).map(|id| (id, *set)));
    }
    let notes: BTreeMap<NodeId, &str> = spec.notes.iter().filter_map(|(id, note)| Some((id.parse().ok()?, note.as_str()))).collect();
    weapon_set
        .into_iter()
        .filter(|(id, _)| *id < MAX_TREE_NODE_ID)
        .filter_map(|(id, set)| {
            let string_id = tree.nodes.get(&id)?.string_id.clone()?;
            let mut entry = json!({ "id": string_id, "weapon_set": set });
            if let Some(note) = notes.get(&id).filter(|n| !n.is_empty()) {
                entry["additional_text"] = json!(note);
            }
            Some(entry)
        })
        .collect()
}

fn ids(list: &str) -> impl Iterator<Item = NodeId> + '_ {
    list.split(',').filter_map(|id| id.trim().parse().ok())
}

/// `buildSkills` for one group: the main active gem by game id with its supports.
fn skill_entry(group: &SocketGroup) -> Option<Json> {
    if !group.enabled || group.gem_list.is_empty() {
        return None;
    }
    let index = (group.main_active_skill.unwrap_or(1.0).max(1.0) as usize).saturating_sub(1);
    let active = active_skill_gems(group).into_iter().nth(index)?;
    let mut entry = json!({ "id": gem_data(active)?.game_id });
    if let Some(text) = gem_text(active, false) {
        entry["additional_text"] = json!(text);
    }
    let supports: Vec<Json> = group
        .gem_list
        .iter()
        .filter(|g| !std::ptr::eq(*g, active) && g.enabled)
        .filter_map(|g| {
            let gem = gem_data(g)?;
            pob_data::global().gem_effect(gem).filter(|e| e.support)?;
            Some(match gem_text(g, true) {
                Some(text) => json!({ "id": gem.game_id, "additional_text": text }),
                None => json!(gem.game_id),
            })
        })
        .collect();
    if !supports.is_empty() {
        entry["support_skills"] = Json::Array(supports);
    }
    Some(entry)
}

/// `activeSkillGems`: a gem for each active (non-support, shown) effect it grants.
fn active_skill_gems(group: &SocketGroup) -> Vec<&GemInstance> {
    let data = pob_data::global();
    let mut out = Vec::new();
    for gem in group.gem_list.iter().filter(|g| g.enabled) {
        let effects: Vec<_> = match gem_data(gem) {
            Some(g) => g.granted_effect_list.iter().filter_map(|id| data.skill(id)).collect(),
            None => gem.granted_effect.as_deref().and_then(|id| data.skill(id)).into_iter().collect(),
        };
        for (index, effect) in effects.iter().enumerate() {
            // `gemInstance["enableGlobal" .. index]`: only the first two effects have a flag.
            let global_enabled = match index {
                0 => gem.enable_global1,
                1 => gem.enable_global2,
                _ => false,
            };
            if !effect.support && !effect.hide_from_side_bar && (!effect.has_global_effect || global_enabled) {
                out.push(gem);
            }
        }
    }
    out
}

fn gem_data(gem: &GemInstance) -> Option<&'static pob_data::Gem> {
    let id = gem.gem_data.as_deref().or(gem.gem_id.as_deref())?;
    pob_data::global().gem(id)
}

/// `gemAdditionalText`: the gem's note, else its level and quality. Supports at the default
/// level 1 and 0% quality get nothing.
fn gem_text(gem: &GemInstance, support: bool) -> Option<String> {
    if let Some(note) = gem.note.as_deref().filter(|n| !n.is_empty()) {
        return Some(note.to_string());
    }
    let level = gem.level.filter(|l| *l > 0.0)?;
    let quality = gem.quality.unwrap_or(0.0);
    if support && level == 1.0 && quality == 0.0 {
        return None;
    }
    let level = num_to_string(level);
    Some(if quality > 0.0 { format!("Level {level}, {}% Quality", num_to_string(quality)) } else { format!("Level {level}") })
}

/// `buildItems`: each planner slot with a note, or with an item when generated text is on.
fn inventory_slots(doc: &BuildDocument, item_set_id: u32, use_generated_item_text: bool) -> Vec<Json> {
    let Some(set) = doc.items.item_sets.get(&item_set_id) else { return Vec::new() };
    let ctx = super::character::item_context();
    let mut out = Vec::new();
    for (slot_name, mapping) in inventory_slot_map() {
        let slot = set.slot(slot_name);
        let note = slot.and_then(|s| s.note.as_deref()).filter(|n| !n.is_empty());
        let item_id = slot.and_then(|s| s.item_id).filter(|id| *id != 0.0);
        let raw = item_id.and_then(|id| doc.items.items.iter().find(|e| e.id == Some(id))).map(|e| e.raw.as_str());
        let text = match (note, raw) {
            (Some(note), _) => note.to_string(),
            (None, Some(raw)) if use_generated_item_text => item_text(&Item::new(&ctx, raw, None, false), &ctx),
            _ => continue,
        };
        out.push(json!({ "inventory_id": mapping.id, "slot_x": mapping.slot_x, "additional_text": text }));
    }
    out
}

/// `ItemAdditionalText`: the item's name in its rarity colour, then its mod lines in their
/// colours, in the planner's custom text markup.
pub fn item_text(item: &Item, ctx: &pob_items::ItemContext) -> String {
    let rarity = color_code(&item.rarity).unwrap_or("^7");
    let mut parts = vec![format!("{}{{<b>{{{}}}}}\n", markup_colour(rarity), item.name.replace(", ", "\n"))];
    let sections = [&item.enchant_mod_lines, &item.rune_mod_lines, &item.implicit_mod_lines, &item.explicit_mod_lines];
    for mod_line in sections.into_iter().flatten() {
        let count = if mod_line.line.is_empty() { 0 } else { item.get_mod_line_variant_count(mod_line) };
        if count == 0 {
            continue;
        }
        let Some(formatted) = format_mod_line(ctx, mod_line, false, true) else { continue };
        let colour = pob_lua_pattern::matches(&formatted, "%^x%x%x%x%x%x%x").map(|c| c.str(0).to_string());
        let text = pob_lua_pattern::replace(&formatted, "%^x%x%x%x%x%x%x", "").replace(['{', '}'], "");
        let line = format!("{}{{{text}}}", markup_colour(colour.as_deref().unwrap_or(rarity)));
        parts.extend(std::iter::repeat_n(line, count));
    }
    parts.join("\n")
}

/// `colorCodeToMarkupColour`: `^xRRGGBB` as `<rgb(r, g, b)>`.
fn markup_colour(code: &str) -> String {
    let hex = code.trim_start_matches("^x");
    let channel = |i: usize| hex.get(i..i + 2).and_then(|h| u8::from_str_radix(h, 16).ok()).unwrap_or(255);
    format!("<rgb({}, {}, {})>", channel(0), channel(2), channel(4))
}

/// Whether the planner export has an inventory slot for the item slot, which then takes a
/// note (`data.buildFileInventorySlotMap[slotName]`).
pub fn has_inventory_slot(slot_name: &str) -> bool {
    inventory_slot_map().contains_key(slot_name)
}

/// A planner inventory slot (`data.buildFileInventorySlotMap`).
#[derive(serde::Deserialize)]
struct PlannerSlot {
    id: String,
    slot_x: u32,
}

fn inventory_slot_map() -> &'static BTreeMap<String, PlannerSlot> {
    static MAP: OnceLock<BTreeMap<String, PlannerSlot>> = OnceLock::new();
    MAP.get_or_init(|| {
        let path = pob_data::global().dir.join("inventory_slots.json");
        let text = std::fs::read(&path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
        serde_json::from_slice(&text).unwrap_or_else(|e| panic!("parsing {}: {e}", path.display()))
    })
}

#[cfg(test)]
mod tests {
    use pob_build::sections::{ItemEntry, ItemSetEntry, ItemSlot};

    use super::*;

    fn build() -> (BuildDocument, Arc<PassiveTree>) {
        let doc = BuildDocument::new();
        let calc = pob_engine::load_build(&doc.save()).expect("empty build");
        let tree = calc.spec.borrow().tree.clone();
        (doc, tree)
    }

    fn metadata(use_generated_item_text: bool) -> Metadata {
        Metadata { name: String::new(), author: "Author".into(), description: String::new(), use_generated_item_text }
    }

    fn selection(doc: &BuildDocument) -> Selection {
        Selection { spec_index: 1, skill_set_id: doc.skills.active_skill_set_id, item_set_id: doc.items.active_item_set_id }
    }

    fn gem(id: &str, level: f64) -> GemInstance {
        let mut gem = GemInstance::new("", level, 0.0);
        gem.gem_id = Some(id.into());
        gem
    }

    /// TestBuildExportPoE2: "uses game ids for active and support gems".
    #[test]
    fn uses_game_ids_for_gems() {
        let (mut doc, tree) = build();
        let group = SocketGroup {
            enabled: true,
            main_active_skill: Some(1.0),
            gem_list: vec![gem("Metadata/Items/Gems/SkillGemExplosiveGrenade", 20.0), gem("Metadata/Items/Gems/SkillGemFocusedCurseSupport", 1.0)],
            ..Default::default()
        };
        doc.skills.active_mut().socket_groups = vec![group];
        let exported = build_table(&doc, &tree, &metadata(true), selection(&doc)).unwrap();
        let data = pob_data::global();
        let skill = &exported["skills"][0];
        assert_eq!(skill["id"], json!(data.gem("Metadata/Items/Gems/SkillGemExplosiveGrenade").unwrap().game_id));
        assert_eq!(skill["additional_text"], json!("Level 20"));
        assert_eq!(skill["support_skills"][0], json!(data.gem("Metadata/Items/Gems/SkillGemFocusedCurseSupport").unwrap().game_id));
        assert_eq!(exported["name"], json!("Unnamed"));
        assert!(exported.get("useGeneratedItemText").is_none());
    }

    /// TestBuildExportPoE2: "resolves secondary active effects in inactive skill sets".
    #[test]
    fn resolves_secondary_active_effects_in_inactive_skill_sets() {
        let (mut doc, tree) = build();
        let group = SocketGroup { enabled: true, main_active_skill: Some(2.0), gem_list: vec![gem("Metadata/Items/Gems/SkillGemShatteringPalm", 20.0)], ..Default::default() };
        doc.skills.skill_sets.insert(99, pob_build::skills::SkillSet { id: 99, socket_groups: vec![group], ..Default::default() });
        assert_ne!(doc.skills.active_skill_set_id, 99);
        let exported = build_table(&doc, &tree, &metadata(true), Selection { skill_set_id: 99, ..selection(&doc) }).unwrap();
        assert_eq!(exported["skills"][0]["id"], json!(pob_data::global().gem("Metadata/Items/Gems/SkillGemShatteringPalm").unwrap().game_id));
    }

    /// The belt's exported text, with `raw` equipped.
    fn belt_text(raw: &str) -> String {
        let (mut doc, tree) = build();
        doc.items.items.push(ItemEntry { id: Some(1.0), raw: raw.into(), ..Default::default() });
        let set_id = doc.items.active_item_set_id;
        let set = doc.items.item_sets.get_mut(&set_id).unwrap();
        set.entries.retain(|e| !matches!(e, ItemSetEntry::Slot(s) if s.name == "Belt"));
        set.entries.push(ItemSetEntry::Slot(ItemSlot { name: "Belt".into(), item_id: Some(1.0), ..Default::default() }));
        let exported = build_table(&doc, &tree, &metadata(true), selection(&doc)).unwrap();
        let id = &inventory_slot_map()["Belt"].id;
        let entry = exported["inventory_slots"].as_array().unwrap().iter().find(|e| e["inventory_id"] == json!(id)).cloned().expect("belt entry");
        entry["additional_text"].as_str().unwrap().to_string()
    }

    /// TestBuildExportPoE2: "exports only the selected item variant".
    #[test]
    fn exports_only_the_selected_item_variant() {
        let text = belt_text(
            "Rarity: UNIQUE\nVariant Test\nPlate Belt\nVariant: First\nVariant: Second\nSelected Variant: 2\nImplicits: 0\n{variant:1}+1 to Strength\n{variant:2}+2 to Strength",
        );
        assert!(text.contains("+2 to Strength"), "{text}");
        assert!(!text.contains("+1 to Strength"), "{text}");
    }

    /// TestBuildExportPoE2: "exports duplicate Mageblood variants": the alt variant picking
    /// the same line exports it twice.
    #[test]
    fn exports_duplicate_mageblood_variants() {
        let ctx = crate::tabs::import::character::item_context();
        let raw = pob_data::global().uniques["belt"].iter().find(|r| r.contains("Mageblood")).expect("Mageblood");
        let mut item = Item::new(&ctx, &format!("Rarity: UNIQUE\n{raw}"), None, false);
        item.variant_alt[0] = item.variant;
        item.build_and_parse_raw(&ctx);
        assert_eq!(belt_text(&item.raw).matches("Legacy of Amethyst").count(), 2);
    }

    fn add_ring(doc: &mut BuildDocument, note: Option<&str>, with_item: bool) {
        if with_item {
            let raw = "Rarity: RARE\nExport Ring\nGold Ring\nImplicits: 0\n+10 to maximum Life";
            doc.items.items.push(ItemEntry { id: Some(1.0), raw: raw.into(), ..Default::default() });
        }
        let set_id = doc.items.active_item_set_id;
        let set = doc.items.item_sets.get_mut(&set_id).unwrap();
        set.entries.retain(|e| !matches!(e, ItemSetEntry::Slot(s) if s.name == "Ring 1"));
        let slot = ItemSlot { name: "Ring 1".into(), item_id: with_item.then_some(1.0), note: note.map(str::to_string), ..Default::default() };
        set.entries.push(ItemSetEntry::Slot(slot));
    }

    fn ring_entry(exported: &Json) -> Option<Json> {
        let id = &inventory_slot_map()["Ring 1"].id;
        exported["inventory_slots"].as_array().unwrap().iter().find(|e| e["inventory_id"] == json!(id)).cloned()
    }

    /// TestBuildExportPoE2: generated item text, notes and slots without items.
    #[test]
    fn exports_item_notes_and_generated_text() {
        let (mut doc, tree) = build();
        add_ring(&mut doc, None, true);
        let exported = build_table(&doc, &tree, &metadata(true), selection(&doc)).unwrap();
        let text = ring_entry(&exported).unwrap()["additional_text"].as_str().unwrap().to_string();
        assert!(text.starts_with("<rgb(255, 255, 119)>{<b>{Export Ring\nGold Ring}}\n"), "{text}");
        assert!(text.contains("{+10 to maximum Life}"), "{text}");
        let exported = build_table(&doc, &tree, &metadata(false), selection(&doc)).unwrap();
        assert!(ring_entry(&exported).is_none());

        add_ring(&mut doc, Some("My note"), true);
        for generated in [true, false] {
            let exported = build_table(&doc, &tree, &metadata(generated), selection(&doc)).unwrap();
            assert_eq!(ring_entry(&exported).unwrap()["additional_text"], json!("My note"));
        }
        add_ring(&mut doc, Some("Standalone note"), false);
        let exported = build_table(&doc, &tree, &metadata(false), selection(&doc)).unwrap();
        assert_eq!(ring_entry(&exported).unwrap()["additional_text"], json!("Standalone note"));
    }

    #[test]
    fn exports_allocated_passives_by_string_id() {
        let (mut doc, tree) = build();
        let (id, node) = tree.nodes.iter().find(|(id, n)| **id < MAX_TREE_NODE_ID && n.string_id.is_some()).unwrap();
        doc.tree.specs[0].nodes = Some(id.to_string());
        doc.tree.specs[0].notes = vec![(id.to_string(), "note".into())];
        let exported = build_table(&doc, &tree, &metadata(true), selection(&doc)).unwrap();
        assert_eq!(exported["passives"], json!([{ "id": node.string_id, "weapon_set": 0, "additional_text": "note" }]));
    }

    #[test]
    fn markup_colours() {
        assert_eq!(markup_colour("^xAF6025"), "<rgb(175, 96, 37)>");
    }
}
