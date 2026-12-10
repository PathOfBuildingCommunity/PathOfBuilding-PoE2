//! The groups and nodes of the tree, one psg group at a time.

use anyhow::Result;

use super::sheets::Meta;
use super::psg::{Passive, Psg};
use super::tree::{Group, Node, arr, obj, opt_s, s, set};
use super::{Gen, ignored};
use crate::dat::{Row, Value};
use crate::lj_table::LjTable;
use crate::lua_lit::{Lit, LitTable};
use crate::lua_util::{escape_ggg_string, num, round};
use crate::paths::list_dir;

/// `[DNT]` passives that are kept anyway.
const KEPT_DNT: [&str; 5] = ["[DNT] Kite Fisher", "[DNT] Troller", "[DNT] Spearfisher", "[DNT] Angler", "[DNT] Whaler"];

/// What one passive row adds besides its node table.
struct RowInfo {
    classes_start: Option<Vec<String>>,
}

impl Gen<'_> {
    pub(super) fn generate_groups(&mut self, psg: &Psg) -> Result<()> {
        for (gi, group) in psg.groups.iter().enumerate() {
            let gi = (gi + 1) as i64;
            let mut is_ascendancy = false;
            let mut orbits = LjTable::new();
            let mut node_ids = Vec::new();
            for passive in &group.passives {
                let Some(node) = self.node(gi, passive, &mut is_ascendancy)? else {
                    continue;
                };
                orbits.set(passive.radius + 1.0, Some(()));
                let key = (passive.radius + 1.0) as i64;
                let seen = self.orbit_max.get(&key).copied().unwrap_or(1.0);
                self.orbit_max.insert(key, seen.max(passive.position));
                self.tree.nodes.insert(passive.id as i64, node);
                node_ids.push(passive.id);
            }
            if node_ids.is_empty() {
                continue;
            }
            let orbits = arr(orbits.iter().map(|(k, _)| Lit::Num(k - 1.0)));
            let x = round(group.x, Some(2));
            let y = round(group.y, Some(2));
            self.tree.groups.insert(gi, Group { x, y, orbits, nodes: node_ids });
            if !is_ascendancy {
                self.tree.min_x = self.tree.min_x.min(group.x);
                self.tree.min_y = self.tree.min_y.min(group.y);
                self.tree.max_x = self.tree.max_x.max(group.x);
                self.tree.max_y = self.tree.max_y.max(group.y);
            }
        }
        Ok(())
    }

    /// One node; `None` when the passive is skipped.
    fn node(&mut self, gi: i64, passive: &Passive, is_ascendancy: &mut bool) -> Result<Option<Node>> {
        let mut f = LitTable::default();
        set(&mut f, "skill", Lit::Num(passive.id));
        set(&mut f, "group", Lit::Num(gi as f64));
        set(&mut f, "orbit", Lit::Num(passive.radius));
        set(&mut f, "orbitIndex", Lit::Num(passive.position));
        let mut classes_start = None;
        if let Some(row) = self.ctx.dat("passiveskills").get_row("PassiveSkillNodeId", &Value::Num(passive.id)) {
            let Some(info) = self.describe_node(&mut f, gi, passive, row, is_ascendancy)? else {
                return Ok(None);
            };
            classes_start = info.classes_start;
        }
        let connections = passive.connections.iter().map(|&(id, orbit)| obj([("id", Lit::Num(id)), ("orbit", Lit::Num(orbit))]));
        set(&mut f, "connections", arr(connections));
        Ok(Some(Node { group: gi, orbit: passive.radius, orbit_index: passive.position, classes_start, fields: f }))
    }

    fn describe_node(&mut self, f: &mut LitTable, gi: i64, passive: &Passive, row: Row<'_>, is_ascendancy: &mut bool) -> Result<Option<RowInfo>> {
        let name = row.str("Name");
        if name.is_empty() || (ignored(&name) && !KEPT_DNT.contains(&name.as_str())) {
            return Ok(None);
        }
        set(f, "name", s(escape_ggg_string(&name)));
        set(f, "stringId", s(row.str("Id")));
        let icon = row.str("Icon");
        set(f, "icon", s(&icon));
        let flavour = row.str("FlavourText");
        if !flavour.is_empty() {
            set(f, "flavourText", s(flavour.replace('\r', "").replace('\n', "\\n")));
        }
        let kind = if row.bool("Keystone") {
            Some(("isKeystone", "keystone"))
        } else if row.bool("Notable") {
            Some(("isNotable", "notable"))
        } else if row.bool("IsOnlyImage") {
            set(f, "isOnlyImage", Lit::Bool(true));
            None
        } else if row.bool("JewelSocket") {
            Some(("isJewelSocket", "socket"))
        } else {
            Some(("", "normal"))
        };
        if let Some((flag, section)) = kind {
            if !flag.is_empty() {
                set(f, flag, Lit::Bool(true));
            }
            self.add("skills", Some(&icon), &format!("{section}Active"), Meta::default());
            self.add("skills-disabled", Some(&icon), &format!("{section}Inactive"), Meta::default());
        }
        if row.bool("JewelSocket") && row.bool("AnointOnly") {
            set(f, "aliasPassiveSocket", s(row.str("Id")));
            set(f, "sinister", Lit::Bool(true));
            set(f, "noRadius", Lit::Bool(true));
        }

        if let Some(asc) = row.row("Ascendancy") {
            *is_ascendancy = true;
            if !self.ascendancy_node(f, gi, passive, row, asc)? {
                return Ok(None);
            }
        }
        if let Some(frame_art) = row.row("FrameArt").filter(|_| !has(f, "isOnlyImage")) {
            let overlay = self.frame_overlay(frame_art)?;
            set(f, "nodeOverlay", overlay);
        }
        if row.get("ConstraintNode").lua_len() > 0 {
            let ascendancy = row.row("AscendancyUnlock").map(|a| a.str("Name"));
            let nodes = arr(row.rows("ConstraintNode").iter().map(|n| Lit::Num(n.num("PassiveSkillNodeId"))));
            set(f, "unlockConstraint", obj([("ascendancy", opt_s(ascendancy.as_deref())), ("nodes", nodes)]));
            set(f, "connectionArt", s("CharacterPlanned"));
        }

        let mut stats = self.node_stats(row, passive);
        if let Some(mastery) = row.row("MasteryGroup") {
            let effect = mastery.row("MasteryArt").expect("mastery art").str("Effect");
            set(f, "activeEffectImage", s(&effect));
            let path = self.ui_path(&effect)?;
            self.add("mastery-active-effect", path.as_deref(), "masteryActiveEffect", Meta::alias(&effect));
        }
        if matches!(row.get("Attribute"), Value::Bool(true)) {
            set(f, "options", self.attribute_options());
            set(f, "isAttribute", Lit::Bool(true));
        }
        if let Some(granted) = row.row("GrantedSkill") {
            self.granted_skill(granted, &mut stats);
        }
        let points = row.num("PassivePointsGranted");
        if points > 0.0 {
            stats.push(format!("Grants {} Passive Skill Point", num(points)));
        }
        let weapon_points = row.num("WeaponPointsGranted");
        if weapon_points > 0.0 {
            stats.push(format!("{} Passive Skill Points become Weapon Set Skill Points", num(weapon_points)));
        }
        set(f, "stats", arr(stats.into_iter().map(s)));

        self.oil_recipe(f, row);
        self.class_switch(f, row);
        self.ascendancy_switch(f, row)?;

        let mut classes_start = None;
        if row.get("ClassStart").lua_len() > 0 {
            let names: Vec<String> = row.rows("ClassStart").iter().map(|c| c.str("Name")).filter(|n| !ignored(n)).collect();
            set(f, "classesStart", arr(names.iter().map(s)));
            classes_start = Some(names);
        }
        for (col, flag) in [("MultipleChoice", "isMultipleChoice"), ("MultipleChoiceOption", "isMultipleChoiceOption")] {
            if row.bool(col) {
                set(f, flag, Lit::Bool(true));
            }
        }
        for (col, flag) in [("FreeAllocate", "isFreeAllocate"), ("ApplyToArmour?", "applyToArmour")] {
            if matches!(row.get(col), Value::Bool(true)) {
                set(f, flag, Lit::Bool(true));
            }
        }
        Ok(Some(RowInfo { classes_start }))
    }

    /// Ascendancy fields and frames; `false` when the ascendancy is excluded.
    fn ascendancy_node(&mut self, f: &mut LitTable, gi: i64, passive: &Passive, row: Row<'_>, asc: Row<'_>) -> Result<bool> {
        let asc_name = asc.str("Name");
        if ignored(&asc_name) || asc.bool("isDisabled") {
            return Ok(false);
        }
        set(f, "ascendancyName", s(&asc_name));
        let is_start = row.bool("AscendancyStart");
        if is_start {
            set(f, "isAscendancyStart", Lit::Bool(true));
            set(f, "name", s(&asc_name));
        }
        if row.bool("JewelSocket") {
            set(f, "containJewelSocket", Lit::Bool(true));
            let jewel_frame = asc.row("UIArt").expect("ascendancy UIArt").row("JewelFrame");
            if let Some(frame) = jewel_frame {
                let overlay = self.frame_overlay(frame)?;
                set(f, "nodeOverlay", overlay);
            }
        } else if !has(f, "isOnlyImage") {
            let size = if has(f, "isNotable") { "Large" } else { "Small" };
            set(f, "nodeOverlay", ascendancy_overlay(&asc_name, size));
        }
        let groups = self.ascendancy_groups.entry(asc_name).or_default();
        if is_start {
            groups.start_id = Some(passive.id as i64);
        }
        groups.add_group(gi);
        Ok(true)
    }

    /// Adds a frame art's three states to the sheet and returns them as a node overlay.
    fn frame_overlay(&mut self, frame: Row<'_>) -> Result<Lit> {
        let normal = self.ui_path(&frame.str("Normal"))?;
        let active = self.ui_path(&frame.str("Active"))?;
        let can_allocate = self.ui_path(&frame.str("CanAllocate"))?;
        for path in [&normal, &active, &can_allocate] {
            self.add("group-background", path.as_deref(), "frame", Meta::default());
        }
        Ok(obj([
            ("alloc", opt_s(active.as_deref())),
            ("path", opt_s(can_allocate.as_deref())),
            ("unalloc", opt_s(normal.as_deref())),
        ]))
    }

    /// Described stat lines, logging passives with stats that have no description.
    fn node_stats(&mut self, row: Row<'_>, passive: &Passive) -> Vec<String> {
        let stat_rows = row.rows("Stats");
        let (lines, missing) = self.describe(row);
        if lines.len() < stat_rows.len() {
            let names: String = stat_rows.iter().map(|r| format!("{} | ", r.str("Id"))).collect();
            let m = &mut self.missing_stats;
            m.push("====================================".into());
            m.push(format!("Stats not found for passive {} {}", row.str("Name"), num(passive.id)));
            m.push(format!("Stats found: {}", stat_rows.len()));
            m.push(names);
            m.push(format!("Stats out: {}", lines.len()));
            m.extend(lines.iter().cloned());
            m.push("Missing: ".into());
            m.extend(missing);
            m.push("====================================".into());
        }
        lines
    }

    fn granted_skill(&mut self, granted: Row<'_>, stats: &mut Vec<String>) {
        for effect in granted.raw_list("GemEffects").iter().filter_map(Value::as_row) {
            let skill_name = granted.row("BaseItemType").expect("granted skill item").str("Name");
            stats.push(format!("Grants Skill: {skill_name}"));
            let active = effect.row("GrantedEffect").and_then(|g| g.row("ActiveSkill")).expect("granted active skill");
            let lower = active.str("StatDescription").to_ascii_lowercase();
            let stat_description = lower.get(..lower.len().saturating_sub(4)).unwrap_or_default().to_string();
            if !self.stat_file_exists(&stat_description) {
                self.missing_stats.push(format!("===================================>Missing stat{stat_description}"));
            }
        }
    }

    /// `NewFileSearch("ggpk/" .. name .. ".csd")` finding anything.
    fn stat_file_exists(&self, name: &str) -> bool {
        let rel = format!("{name}.csd");
        let (dir, pattern) = rel.rsplit_once('/').unwrap_or(("", &rel));
        !list_dir(&self.ctx.ws.data.join(dir), pattern, false).is_empty()
    }

    fn oil_recipe(&mut self, f: &mut LitTable, row: Row<'_>) {
        let ctx = self.ctx;
        let Some(result) = ctx.dat("blightcraftingresults").get_row("PassiveSkillsKey", &Value::Row(row)) else {
            return;
        };
        let mut recipe = Vec::new();
        if let Some(craft) = ctx.dat("blightcraftingrecipes").get_row("BlightCraftingResultsKey", &Value::Row(result)) {
            for item in craft.rows("Recipe") {
                let name = item.str("NameShort");
                let dds = item.row("Oil").and_then(|o| o.row("ItemVisualIdentityKey")).expect("oil visual").str("DDSFile");
                self.add("oils", Some(&dds), "oil", Meta::alias(&name));
                recipe.push(s(name));
            }
        }
        set(f, "recipe", arr(recipe));
    }

    /// Nodes another class sees as a different passive.
    fn class_switch(&mut self, f: &mut LitTable, row: Row<'_>) {
        let Some(switch) = self.ctx.dat("classpassiveskilloverrides").get_row("OriginalNode", &Value::Row(row)) else {
            return;
        };
        set(f, "isSwitchable", Lit::Bool(true));
        let switched = switch.row("SwitchedNode").expect("switched node");
        let info = self.switched_node_info(switched, LitTable::default());
        let character = switch.row("Character").expect("override class").str("Name");
        set(f, "options", obj([(character.as_str(), Lit::Table(info))]));
    }

    /// Nodes of an ascendancy that another ascendancy replaces.
    fn ascendancy_switch(&mut self, f: &mut LitTable, row: Row<'_>) -> Result<()> {
        let ctx = self.ctx;
        let Some(asc) = row.row("Ascendancy") else {
            return Ok(());
        };
        let asc_name = asc.str("Name");
        let Some(to) = self.replacements.iter().find(|(from, _)| *from == asc_name).map(|(_, to)| to.clone()) else {
            return Ok(());
        };
        set(f, "isSwitchable", Lit::Bool(true));
        let asc_row = ctx.dat("ascendancy").get_row_str("Name", &to).expect("replacing ascendancy");
        let mut info = LitTable::default();
        set(&mut info, "ascendancyName", s(&to));
        if let Some(switch) = ctx.dat("ascendancypassiveskilloverrides").get_row("OriginalNode", &Value::Row(row)) {
            let switched = switch.row("SwitchedNode").expect("switched node");
            info = self.switched_node_info(switched, info);
        }
        let jewel_frame =
            if row.bool("JewelSocket") { asc_row.row("UIArt").expect("ascendancy UIArt").row("JewelFrame") } else { None };
        match jewel_frame {
            Some(frame) => {
                let overlay = self.frame_overlay(frame)?;
                set(&mut info, "nodeOverlay", overlay);
            }
            None if !has(f, "isOnlyImage") => set(&mut info, "nodeOverlay", ascendancy_overlay(&asc_row.str("Name"), "Small")),
            None => {}
        }
        set(f, "options", obj([(to.as_str(), Lit::Table(info))]));
        Ok(())
    }

    fn switched_node_info(&mut self, switched: Row<'_>, mut info: LitTable) -> LitTable {
        let icon = switched.str("Icon");
        set(&mut info, "id", Lit::Num(switched.num("PassiveSkillNodeId")));
        set(&mut info, "name", s(switched.str("Name")));
        set(&mut info, "icon", s(&icon));
        self.add("skills", Some(&icon), "normalActive", Meta::default());
        self.add("skills-disabled", Some(&icon), "normalInactive", Meta::default());
        let (stats, _) = self.describe(switched);
        set(&mut info, "stats", arr(stats.into_iter().map(s)));
        info
    }
}

fn ascendancy_overlay(name: &str, size: &str) -> Lit {
    obj([
        ("alloc", s(format!("{name}Frame{size}Allocated"))),
        ("path", s(format!("{name}Frame{size}CanAllocate"))),
        ("unalloc", s(format!("{name}Frame{size}Normal"))),
    ])
}

fn has(t: &LitTable, key: &str) -> bool {
    t.get(key).is_some()
}
