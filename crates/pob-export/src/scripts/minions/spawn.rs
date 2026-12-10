//! Spawn locations: display names of the world areas whose monster packs, directly
//! or through endgame map native packs, contain a monster with a given name.

use std::collections::{BTreeSet, HashMap, HashSet};

use anyhow::Result;
use pob_lua_pattern as pat;

use super::super::lua_error;
use crate::context::Ctx;
use crate::dat::Row;
use crate::lua_util::num;

/// Pack membership and area names, gathered once instead of rescanning the pack
/// tables for every `#emit`.
pub struct SpawnIndex {
    /// `MonsterPackEntries` with a pack: pack id and the entry's monster name.
    entries: Vec<(String, Option<String>)>,
    /// Every pack id referenced by an entry, with its additional and boss monster names.
    pack_monsters: Vec<(String, Vec<String>)>,
    /// Pack id -> display names of its `WorldAreas`.
    pack_areas: HashMap<String, Vec<String>>,
    /// Native pack id -> endgame map area display names, `None` for a map without an area.
    native_areas: HashMap<String, Vec<Option<String>>>,
}

impl SpawnIndex {
    pub fn build(ctx: &Ctx) -> Result<Self> {
        let packs = ctx.dat("MonsterPacks");
        let areas = ctx.dat("WorldAreas");
        let mut entries = Vec::new();
        let mut pack_ids = Vec::new();
        let mut seen = HashSet::new();
        for entry in ctx.dat("MonsterPackEntries").rows() {
            let Some(pack) = entry.row("MonsterPacksKey") else { continue };
            let pack_id = pack.str("Id");
            if seen.insert(pack_id.clone()) {
                pack_ids.push(pack_id.clone());
            }
            entries.push((pack_id, entry.row("MonsterVarietiesKey").map(|v| v.str("Name"))));
        }
        let mut pack_monsters = Vec::with_capacity(pack_ids.len());
        for pack_id in pack_ids {
            let Some(pack) = packs.get_row_str("Id", &pack_id) else { return lua_error("attempt to index local 'pack' (a nil value)") };
            let names = pack.rows("AdditionalMonsters").into_iter().chain(pack.rows("BossMonsters")).map(|m| m.str("Name")).collect();
            pack_monsters.push((pack.str("Id"), names));
        }

        let mut pack_areas: HashMap<String, Vec<String>> = HashMap::new();
        for pack in packs.rows() {
            let id = pack.str("Id");
            if pack_areas.contains_key(&id) {
                continue;
            }
            let names = pack
                .rows("WorldAreas")
                .iter()
                .filter_map(|r| areas.get_row_str("Id", &r.str("Id")))
                .filter_map(|area| display_name(&area, true))
                .collect();
            pack_areas.insert(id, names);
        }
        let mut native_areas: HashMap<String, Vec<Option<String>>> = HashMap::new();
        for map in ctx.dat("EndGameMaps").rows() {
            let area = map.row("Id").map(|a| areas.get_row_str("Id", &a.str("Id")).and_then(|area| display_name(&area, false)));
            for native in map.rows("NativePacks") {
                let slot = native_areas.entry(native.str("Id")).or_default();
                match &area {
                    Some(name) => slot.extend(name.iter().cloned().map(Some)),
                    None => slot.push(None),
                }
            }
        }
        Ok(Self { entries, pack_monsters, pack_areas, native_areas })
    }

    /// Sorted display names, with "The Ziggurat Refuge" reported as "Found in Maps".
    pub fn locations(&self, monster_name: &str) -> Result<Vec<String>> {
        let mut names = BTreeSet::new();
        for pack_id in self.matching_packs(monster_name) {
            names.extend(self.pack_areas.get(pack_id).into_iter().flatten().cloned());
            for area in self.native_areas.get(pack_id).into_iter().flatten() {
                let Some(name) = area else { return lua_error("attempt to index field 'Id' (a nil value)") };
                names.insert(name.clone());
            }
        }
        Ok(names.into_iter().map(|n| if n == "The Ziggurat Refuge" { "Found in Maps".to_string() } else { n }).collect())
    }

    /// Pack ids listing the monster as an entry, additional monster or boss.
    fn matching_packs<'s>(&'s self, monster_name: &'s str) -> impl Iterator<Item = &'s String> {
        let from_entries = self.entries.iter().filter(move |(_, name)| name.as_deref() == Some(monster_name)).map(|(id, _)| id);
        let from_packs = self
            .pack_monsters
            .iter()
            .flat_map(move |(id, names)| names.iter().filter(move |n| *n == monster_name).map(move |_| id));
        from_entries.chain(from_packs)
    }
}

/// Area name with a map, sanctum floor or act suffix; `None` for hidden areas.
/// Native endgame packs skip the sanctum and Trial of the Sekhemas special cases.
fn display_name(area: &Row<'_>, from_pack: bool) -> Option<String> {
    let name = area.str("Name");
    if name == "NULL" || name.contains("DNT") {
        return None;
    }
    let act = area.num("Act");
    if area.rows("Tags").iter().any(|t| t.str("Id") == "map") {
        return Some(format!("{name} (Map)"));
    }
    if from_pack && let Some(c) = pat::matches(&area.str("Id"), "^Sanctum_(%d+)") {
        return Some(format!("{name} (Floor {})", c.str(0)));
    }
    if act != 10.0 && !(from_pack && name == "Trial of the Sekhemas") {
        return Some(format!("{name} (Act {})", num(act)));
    }
    Some(name)
}
