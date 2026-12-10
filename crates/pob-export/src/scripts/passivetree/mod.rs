//! `Scripts/passivetree.lua`: builds `TreeData/<version>/tree.lua` and
//! `tree.json` from the passive skill graph and the passive tables, plus the
//! sprite sheet coordinates and the orbit line batch files.

pub(super) mod lines;
mod nodes;
mod psg;
pub(super) mod tree;

use std::collections::{BTreeMap, HashMap};

use anyhow::{Context, Result};
use pob_lua_pattern as pat;

use super::asset_sheets::{self as sheets, Meta, Sheet, UiImages};
use super::lua_error;
use crate::context::Ctx;
use crate::dat::{Row, Value};
use crate::lj_table::LjTable;
use crate::lua_lit::Lit;
use crate::paths::slash;
use crate::statdesc::{StatRange, StatSet};
pub use lines::orbit_sources;
use tree::{AscendancyGroups, Ascendancy, Class, Tree, arr, obj, s, set};

const TREE_ID: &str = "Default";
const VERSION: &str = "0_5";
const UI_IMAGES_FILE: &str = "art/uiimages1.txt";
const IGNORE_FILTER: &str = "^%[DNT";
const USE_4K: bool = false;

const SHEETS: [&str; 9] = [
    "skills",
    "skills-disabled",
    "group-background",
    "mastery-active-effect",
    "ascendancy-background",
    "oils",
    "lines",
    "jewel-sockets",
    "legion",
];

/// Tree-wide frames: `(UIArt column, frame state, section, published name)`.
const TREE_FRAMES: [(&str, Option<&str>, &str, &str); 18] = [
    ("GroupBackgroundSmall", None, "groupBackground", "PSGroupBackground1"),
    ("GroupBackgroundMedium", None, "groupBackground", "PSGroupBackground2"),
    ("GroupBackgroundLarge", None, "groupBackground", "PSGroupBackground3"),
    ("PassiveFrame", Some("Normal"), "frame", "PSSkillFrame"),
    ("PassiveFrame", Some("Active"), "frame", "PSSkillFrameActive"),
    ("PassiveFrame", Some("CanAllocate"), "frame", "PSSkillFrameHighlighted"),
    ("KeystoneFrame", Some("Normal"), "frame", "KeystoneFrameUnallocated"),
    ("KeystoneFrame", Some("Active"), "frame", "KeystoneFrameAllocated"),
    ("KeystoneFrame", Some("CanAllocate"), "frame", "KeystoneFrameCanAllocate"),
    ("NotableFrame", Some("Normal"), "frame", "NotableFrameUnallocated"),
    ("NotableFrame", Some("Active"), "frame", "NotableFrameAllocated"),
    ("NotableFrame", Some("CanAllocate"), "frame", "NotableFrameCanAllocate"),
    ("GroupBackgroundSmall", None, "groupBackground", "PSGroupBackgroundSmallBlank"),
    ("GroupBackgroundMedium", None, "groupBackground", "PSGroupBackgroundMediumBlank"),
    ("GroupBackgroundLarge", None, "groupBackground", "PSGroupBackgroundLargeBlank"),
    ("JewelFrame", Some("CanAllocate"), "frame", "JewelFrameCanAllocate"),
    ("JewelFrame", Some("Active"), "frame", "JewelFrameAllocated"),
    ("JewelFrame", Some("Normal"), "frame", "JewelFrameUnallocated"),
];

/// Per-ascendancy frames: `(UIArt column, frame state, name suffix)`.
const ASCENDANCY_FRAMES: [(&str, &str, &str); 6] = [
    ("PassiveFrame", "CanAllocate", "FrameSmallCanAllocate"),
    ("PassiveFrame", "Normal", "FrameSmallNormal"),
    ("PassiveFrame", "Active", "FrameSmallAllocated"),
    ("NotableFrame", "Normal", "FrameLargeNormal"),
    ("NotableFrame", "CanAllocate", "FrameLargeCanAllocate"),
    ("NotableFrame", "Active", "FrameLargeAllocated"),
];

const LEGION_ARTS: [&str; 13] = [
    "Art/2DArt/UIImages/InGame/Abyss/AbyssPassiveSkillScreenJewelCircle1",
    "Art/2DArt/UIImages/InGame/PassiveSkillScreenEternalEmpireJewelCircle1",
    "Art/2DArt/UIImages/InGame/PassiveSkillScreenEternalEmpireJewelCircle2",
    "Art/2DArt/UIImages/InGame/PassiveSkillScreenKalguuranJewelCircle1",
    "Art/2DArt/UIImages/InGame/PassiveSkillScreenKalguuranJewelCircle2",
    "Art/2DArt/UIImages/InGame/PassiveSkillScreenKaruiJewelCircle1",
    "Art/2DArt/UIImages/InGame/PassiveSkillScreenKaruiJewelCircle2",
    "Art/2DArt/UIImages/InGame/PassiveSkillScreenMarakethJewelCircle1",
    "Art/2DArt/UIImages/InGame/PassiveSkillScreenMarakethJewelCircle2",
    "Art/2DArt/UIImages/InGame/PassiveSkillScreenTemplarJewelCircle1",
    "Art/2DArt/UIImages/InGame/PassiveSkillScreenTemplarJewelCircle2",
    "Art/2DArt/UIImages/InGame/PassiveSkillScreenVaalJewelCircle1",
    "Art/2DArt/UIImages/InGame/PassiveSkillScreenVaalJewelCircle2",
];

/// Attribute nodes offered as choices on every attribute passive (str, dex, int).
const BASE_ATTRIBUTES: [f64; 3] = [26297.0, 14927.0, 57022.0];

pub fn run(ctx: &Ctx) -> Result<()> {
    ctx.load_stat_file("passive_skill_stat_descriptions.csd");
    eprintln!("Getting passives tree...");
    let Some(row_tree) = ctx.dat("passiveskilltrees").get_row_str("Id", TREE_ID) else {
        eprintln!("Passive tree not found");
        return Ok(());
    };
    let psg_file = format!("{}.psg", row_tree.str("PassiveSkillGraph"));
    eprintln!("Extracting required assets (psg + ui images)...");
    ctx.extract_list(&[psg_file.clone(), UI_IMAGES_FILE.to_string()], false)?;
    let ui = sheets::parse_ui_images(ctx, UI_IMAGES_FILE);
    let bytes = ctx.ws.game_file(&psg_file).with_context(|| format!("opening {psg_file}"))?;
    let Some(psg) = psg::parse(&bytes)? else {
        eprintln!("Version {VERSION} not supported");
        return Ok(());
    };

    let mut g = Gen::new(ctx, ui);
    let lines = lines::lines_files(&ctx.store);
    g.add_tree_art(row_tree)?;
    g.add_jewel_and_legion_art()?;
    g.generate_classes(&psg.passives)?;
    g.generate_attributes();
    eprintln!("Generating tree groups...");
    g.generate_groups(&psg)?;
    g.finish(&psg, &lines)
}

/// The script's working state: the tree under construction plus everything
/// collected on the way.
struct Gen<'a> {
    ctx: &'a Ctx,
    ui: UiImages,
    sheets: Vec<Sheet>,
    tree: Tree,
    /// `ascedancyReplacements`: replaced ascendancy name -> replacing one.
    replacements: Vec<(String, String)>,
    /// `base_attributes`, in `pairs` order; `None` when the node was skipped.
    attributes: Vec<(f64, Option<Attribute>)>,
    missing_stats: Vec<String>,
    ascendancy_groups: HashMap<String, AscendancyGroups>,
    /// `orbitsConstants`: highest orbit index seen per orbit (1-based).
    orbit_max: BTreeMap<i64, f64>,
}

struct Attribute {
    name: String,
    icon: String,
    stats: Vec<String>,
}

impl<'a> Gen<'a> {
    fn new(ctx: &'a Ctx, ui: UiImages) -> Self {
        Self {
            ctx,
            ui,
            sheets: SHEETS.iter().map(|n| sheets::new_sheet(n)).collect(),
            tree: Tree { id: TREE_ID.to_string(), ..Tree::default() },
            replacements: Vec::new(),
            attributes: Vec::new(),
            missing_stats: Vec::new(),
            ascendancy_groups: HashMap::new(),
            orbit_max: BTreeMap::new(),
        }
    }

    fn add(&mut self, sheet: &str, icon: Option<&str>, section: &str, meta: Meta) {
        let i = SHEETS.iter().position(|n| *n == sheet).expect("sheet");
        sheets::add_to_sheet(&mut self.sheets[i], &self.ui, icon, section, meta);
    }

    /// `uiImages[string.lower(name)].path`; a missing image is an index-nil error in Lua.
    fn ui_path(&self, name: &str) -> Result<Option<String>> {
        let Some(img) = self.ui.images.get(&name.to_ascii_lowercase()) else {
            return lua_error(format!("attempt to index a nil value (ui image {name:?})"));
        };
        Ok(img.path.clone())
    }

    fn add_tree_art(&mut self, row_tree: Row<'_>) -> Result<()> {
        let ui_art = row_tree.row("UIArt").expect("passive tree UIArt");
        for (col, state, section, alias) in TREE_FRAMES {
            let name = match state {
                Some(state) => ui_art.row(col).expect("frame art").str(state),
                None => ui_art.str(col),
            };
            let path = self.ui_path(&name)?;
            self.add("group-background", path.as_deref(), section, Meta::alias(alias));
        }
        let middle = self.ui_path("Art/2DArt/UIImages/InGame/PassiveSkillScreenAscendancyMiddle")?;
        self.add("group-background", middle.as_deref(), "frame", Meta::alias("AscendancyMiddle"));
        let start = self.ui_path("Art/2DArt/UIImages/InGame/PassiveSkillScreenStartNodeBackgroundInactive")?;
        self.add("group-background", start.as_deref(), "startNode", Meta::alias("PSStartNodeBackgroundInactive"));
        let circles = [("passivetreemaincircle.dds", "BGTree"), ("passivetreemaincircleactive2.dds", "BGTreeActive")];
        for (file, alias) in circles {
            let icon = format!("art/textures/interface/2d/2dart/uiimages/ingame/passivetree/{file}");
            self.add("ascendancy-background", Some(&icon), "AscendancyBackground", Meta::alias(alias));
        }
        Ok(())
    }

    fn add_jewel_and_legion_art(&mut self) -> Result<()> {
        let ctx = self.ctx;
        for jewel in ctx.dat("PassiveJewelArt").rows() {
            let name = jewel.row("Item").expect("jewel item").str("Name");
            if ignored(&name) {
                eprintln!("Ignoring jewel socket {name}");
                continue;
            }
            let path = self.ui_path(&jewel.str("JewelArt"))?;
            self.add("jewel-sockets", path.as_deref(), "jewelpassive", Meta::alias(name));
        }
        for jewel in ctx.dat("PassiveJewelUniqueArt").rows() {
            let name = jewel.row("WordsKey").expect("unique jewel words").str("Text");
            if ignored(&name) {
                eprintln!("Ignoring unique jewel socket {}", jewel.row("Item").expect("jewel item").str("Name"));
                continue;
            }
            let path = self.ui_path(&jewel.str("JewelArt"))?;
            self.add("jewel-sockets", path.as_deref(), "jewelpassive", Meta::alias(name));
        }
        for legion in ctx.dat("AlternatePassiveSkills").rows() {
            let icon = legion.str("DDSIcon");
            self.add("legion", Some(&icon), "legion", Meta::alias(&icon));
        }
        for art in LEGION_ARTS {
            let path = self.ui_path(art)?;
            let meta = Meta { alias: path.clone(), rect: None };
            self.add("legion", path.as_deref(), "legion", meta);
        }
        Ok(())
    }

    fn generate_classes(&mut self, class_ids: &[f64]) -> Result<()> {
        eprintln!("Generating classes...");
        let ctx = self.ctx;
        for &class_id in class_ids {
            let Some(row) = ctx.dat("passiveskills").get_row("PassiveSkillNodeId", &Value::Num(class_id)) else {
                return lua_error("attempt to index local 'passiveRow' (a nil value)");
            };
            if ignored(&row.str("Name")) {
                continue;
            }
            for character in row.rows("ClassStart") {
                let name = character.str("Name");
                if ignored(&name) {
                    continue;
                }
                let image = character.str("PassiveTreeImage");
                self.add("ascendancy-background", Some(&image), "AscendancyBackground", Meta::alias(format!("Classes{name}")));
                let ascendancies = self.class_ascendancies(character)?;
                if ascendancies.is_empty() {
                    continue;
                }
                let size = |w: f64| obj([("width", Lit::Num(w)), ("height", Lit::Num(w))]);
                let background = obj([
                    ("active", size(2000.0)),
                    ("bg", size(2000.0)),
                    ("image", s(format!("Classes{name}"))),
                    ("section", s("AscendancyBackground")),
                    ("x", Lit::Num(0.0)),
                    ("y", Lit::Num(0.0)),
                    ("width", Lit::Num(1500.0)),
                    ("height", Lit::Num(1500.0)),
                ]);
                let Lit::Table(fields) = obj([
                    ("name", s(&name)),
                    ("integerId", Lit::Num(character.num("IntegerId"))),
                    ("base_str", Lit::Num(character.num("BaseStrength"))),
                    ("base_dex", Lit::Num(character.num("BaseDexterity"))),
                    ("base_int", Lit::Num(character.num("BaseIntelligence"))),
                    ("background", background),
                ]) else {
                    unreachable!()
                };
                self.tree.classes.push(Class { name, fields, ascendancies });
            }
        }
        Ok(())
    }

    fn class_ascendancies(&mut self, character: Row<'_>) -> Result<Vec<Ascendancy>> {
        let mut out = Vec::new();
        for asc in self.ctx.dat("ascendancy").get_row_list("Class", &Value::Row(character)) {
            let name = asc.str("Name");
            if ignored(&name) || asc.bool("isDisabled") {
                continue;
            }
            let replace = asc.row("Replace").map(|r| r.str("Name"));
            if let Some(replaced) = &replace {
                set_pair(&mut self.replacements, replaced, &name);
            }
            let Lit::Table(background) = obj([
                ("image", s(format!("Classes{name}"))),
                ("section", s("AscendancyBackground")),
                ("width", Lit::Num(1500.0)),
                ("height", Lit::Num(1500.0)),
            ]) else {
                unreachable!()
            };
            let image = asc.str("PassiveTreeImage");
            self.add("ascendancy-background", Some(&image), "AscendancyBackground", Meta::alias(format!("Classes{name}")));
            let ui_art = asc.row("UIArt").expect("ascendancy UIArt");
            for (col, state, suffix) in ASCENDANCY_FRAMES {
                let path = self.ui_path(&ui_art.row(col).expect("frame art").str(state))?;
                self.add("group-background", path.as_deref(), "frame", Meta::alias(format!("{name}{suffix}")));
            }
            out.push(Ascendancy {
                id: name.clone(),
                internal_id: asc.str("Id"),
                name,
                replace,
                replace_by: None,
                background,
                x: Lit::Num(0.0),
                y: Lit::Num(0.0),
            });
        }
        Ok(out)
    }

    fn generate_attributes(&mut self) {
        let ctx = self.ctx;
        let mut order = LjTable::new();
        for id in BASE_ATTRIBUTES {
            order.set(id, Some(()));
        }
        let ids: Vec<f64> = order.iter().map(|(k, _)| k).collect();
        for id in ids {
            let Some(base) = ctx.dat("passiveskills").get_row("PassiveSkillNodeId", &Value::Num(id)) else {
                eprintln!("Base attribute {id} not found");
                self.attributes.push((id, None));
                continue;
            };
            let name = base.str("Name");
            if ignored(&name) {
                eprintln!("Ignoring base attribute {name}");
                self.attributes.push((id, None));
                continue;
            }
            let icon = base.str("Icon");
            let (stats, _) = self.describe(base);
            self.add("skills", Some(&icon), "normalActive", Meta::default());
            self.attributes.push((id, Some(Attribute { name, icon, stats })));
        }
    }

    /// `describeStats` over a passive's `Stats` / `StatN` columns: the lines and
    /// the stat ids without a description.
    fn describe(&self, row: Row<'_>) -> (Vec<String>, Vec<String>) {
        let mut stats = StatSet::new();
        for (k, stat) in row.rows("Stats").into_iter().enumerate() {
            let v = row.num(&format!("Stat{}", k + 1));
            stats.insert(stat.str("Id"), StatRange::new(v, v));
        }
        let described = self.ctx.stats.borrow().describe_stats(&mut stats);
        (described.lines, described.missing)
    }

    fn attribute_options(&self) -> Lit {
        arr(self.attributes.iter().map(|(id, a)| {
            obj([
                ("id", Lit::Num(*id)),
                ("name", a.as_ref().map_or(Lit::Nil, |a| s(&a.name))),
                ("icon", a.as_ref().map_or(Lit::Nil, |a| s(&a.icon))),
                ("stats", a.as_ref().map_or(Lit::Nil, |a| arr(a.stats.iter().map(s)))),
            ])
        }))
    }

    fn finish(mut self, psg: &psg::Psg, lines: &[lines::LinesFile]) -> Result<()> {
        let ctx = self.ctx;
        let rel_dir = format!("TreeData/{VERSION}/");
        if !self.missing_stats.is_empty() {
            let text: String = self.missing_stats.iter().map(|l| format!("{l}\n")).collect();
            ctx.ws.write_text(&format!("{rel_dir}missingStats.txt"), &text)?;
        }

        eprintln!("Generating jewel slots...");
        for slot in ctx.dat("passivejewelslots").rows() {
            let passive = slot.row("Passive").expect("jewel slot passive");
            self.tree.jewel_slots.push(Lit::Num(passive.num("PassiveSkillNodeId")));
        }
        tree::set_orbit_constants(&mut self.tree, &self.orbit_max);
        let start_ids: Vec<i64> = psg.passives.iter().map(|&id| id as i64).collect();
        tree::position_ascendancies(ctx, &mut self.tree, &start_ids, &self.ascendancy_groups);
        tree::fix_replacements(&mut self.tree, &self.replacements, false);

        let dds_list = lines::dds_list(lines);
        let sheet_refs: Vec<&Sheet> = self.sheets.iter().collect();
        sheets::extract_sheet_files(ctx, &sheet_refs, USE_4K, &dds_list)?;
        for sheet in &self.sheets {
            for (file, coords) in sheets::coords_to_lit(sheets::calculate_dds_pack(ctx, sheet, &rel_dir, USE_4K)?) {
                set(&mut self.tree.dds_coords, &file, Lit::Table(coords));
            }
        }

        let src = slash(&ctx.ws.src);
        let ooz_path = format!("{}\\", slash(&ctx.ws.data).replace('/', "\\"));
        let to_path = format!("{src}/Export/../TreeData/{VERSION}/");
        eprintln!("Convert DDS line files to PNG...");
        lines::export_dds_to_png(ctx, &ooz_path, &rel_dir, "lines", &dds_list)?;
        lines::convert_dds_to_png(&ctx.ws.data, &dds_list)?;
        let script = format!("{src}/Export/Tree/GimpBatch/extract_lines.scm");
        lines::extract_lines_from_image(ctx, "lines_extract", lines, &ooz_path, &to_path, &rel_dir, &script)?;
        lines::add_assets(&mut self.tree.assets, lines);

        tree::write(ctx, &self.tree, &format!("{rel_dir}tree.lua"), true)?;
        eprintln!("Skill tree generated");
        Ok(())
    }
}

fn ignored(name: &str) -> bool {
    pat::find(name, IGNORE_FILTER, 1, false).is_some()
}

/// `t[key] = value` on a string-keyed table kept in insertion order.
fn set_pair(pairs: &mut Vec<(String, String)>, key: &str, value: &str) {
    match pairs.iter_mut().find(|(k, _)| k == key) {
        Some(pair) => pair.1 = value.to_string(),
        None => pairs.push((key.to_string(), value.to_string())),
    }
}
