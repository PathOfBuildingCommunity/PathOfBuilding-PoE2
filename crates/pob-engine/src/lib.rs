//! Wires the build document, items, passive tree and mod parser into a
//! [`pob_calc::model::CalcBuild`] for `calcs.initEnv`.

pub mod doc_sync;
pub mod import;
pub mod items;
pub mod party;
mod skills;
mod tree;
pub mod weapon_sets;

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::sync::Arc;

use anyhow::Result;
use pob_build::BuildDocument;
use pob_build::config::{ConfigValue, ModParser};
use pob_calc::model::{CalcBuild, ConfigState, NoHooks};
use pob_calc::{ModStore, model::Mode};
use pob_core::{Mod, Table};
use pob_items::{ItemContext, ParsedMod};
use pob_tree::spec::ItemSlot as SpecSlot;

pub use pob_calc::model::InitEnv;
pub use skills::{process_groups, skills_tab};
pub use tree::{LATEST_TREE_VERSION, TREE_VERSION_LIST, load_saved_spec, saved_spec, tree as passive_tree, write_spec_to_doc};

/// Loads a build file into the calculation model (the Lua `build` object after
/// `loadBuildFromXML`).
pub fn load_build(xml_text: &str) -> Result<Rc<CalcBuild>> {
    let mut doc = BuildDocument::load(xml_text)?;
    doc.build_config_mod_list(Some(&LineParser));
    let ctx = ItemContext::new(&parse_item_line);
    let parsed_items = items::load_items(&ctx, &doc.items);

    let spec_slots: Vec<SpecSlot> = equipment_spec_slots(&doc);
    let view = Arc::new(tree::SpecItemsView::new(&parsed_items, spec_slots));
    let spec = tree::load_spec(xml_text, view)?;
    let calc_items = parsed_items.iter().map(|(id, item)| (*id, Rc::new(items::calc_item(&ctx, item)))).collect();
    let items_tab = items::items_tab(&doc.items, calc_items, &spec.jewels);

    let build = Rc::new(CalcBuild {
        character_level: doc.build.character_level,
        main_socket_group: Cell::new(doc.build.main_socket_group.max(1.0) as usize),
        spec: Rc::new(RefCell::new(spec)),
        items_tab,
        skills_tab: RefCell::new(skills::skills_tab(&doc.skills)),
        config: config_state(&doc),
        calcs_input: RefCell::new(to_table(&doc.calcs.input)),
        party_enemy_mod_list: ModStore::new_list(None),
        party: Default::default(),
        party_export_buffs: Cell::new(doc.import.export_party),
        buff_exports: Default::default(),
        spectre_list: doc.build.spectres.clone(),
        beast_list: doc.build.beasts.clone(),
        output_revision: 1.0,
        hooks: Box::new(NoHooks),
    });
    skills::process_groups(&build);
    Ok(build)
}

/// Loads a build file and runs `calcs.initEnv(build, mode)` on it.
pub fn init_env(xml_text: &str, mode: Mode) -> Result<(Rc<CalcBuild>, InitEnv)> {
    let build = load_build(xml_text)?;
    let env = pob_calc::setup::init_env(&build, mode, Default::default(), None);
    Ok((build, env))
}

/// Runs calculation code, turning a panic into an error so one bad build or unported
/// calculation can't take its caller down.
pub fn guarded<T>(f: impl FnOnce() -> T) -> Result<T> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|e| {
        let msg = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()));
        anyhow::anyhow!("calculation failed: {}", msg.unwrap_or_else(|| "panic".into()))
    })
}

/// `modLib.parseMod` for config lines: only fully parsed lines yield mods.
struct LineParser;

impl ModParser for LineParser {
    fn parse_mod(&self, line: &str) -> Option<Vec<Mod>> {
        match pob_modparser::parse_mod(line, false) {
            (Some(mods), None) => Some(mods),
            _ => None,
        }
    }
}

/// `modLib.parseMod` for item lines.
pub fn parse_item_line(line: &str) -> ParsedMod {
    pob_modparser::parse_mod(line, false)
}

/// `itemsTab.orderedSlots`: the equipment slots, then one slot per jewel socket in node
/// id order. Socket slots take their item from the spec's jewels, so only sockets the
/// spec lists matter.
fn equipment_spec_slots(doc: &BuildDocument) -> Vec<SpecSlot> {
    let mut slots: Vec<SpecSlot> = doc
        .items
        .active_item_set()
        .map(|set| {
            set.slots()
                .map(|slot| SpecSlot {
                    slot_name: slot.name.clone(),
                    node_id: None,
                    weapon_set: slot.name.starts_with("Weapon").then(|| if slot.name.contains("Swap") { 2 } else { 1 }),
                    sel_item_id: slot.item_id.map_or(0, |id| id as u32),
                })
                .collect()
        })
        .unwrap_or_default();
    let mut sockets: Vec<(u32, u32)> = doc
        .tree
        .active()
        .map(|spec| spec.sockets.iter().filter_map(|(node, item)| Some((node.parse().ok()?, item.parse().ok()?))).collect())
        .unwrap_or_default();
    sockets.sort_unstable();
    slots.extend(sockets.into_iter().map(|(node_id, item_id)| SpecSlot {
        slot_name: format!("Jewel {node_id}"),
        node_id: Some(node_id),
        weapon_set: None,
        sel_item_id: item_id,
    }));
    slots
}

fn config_state(doc: &BuildDocument) -> ConfigState {
    let set = doc.config.active();
    ConfigState {
        input: to_table(&set.input),
        placeholder: to_table(&set.placeholder),
        enemy_level: Some(doc.config.enemy_level),
        mod_list: doc.config.mod_list.clone(),
        enemy_mod_list: doc.config.enemy_mod_list.clone(),
    }
}

fn to_table(values: &BTreeMap<String, ConfigValue>) -> Table {
    let mut table = Table::new();
    for (key, value) in values {
        table.set(key.as_str(), value.to_value());
    }
    table
}
