//! `main.uniqueDB` and `main.rareDB`, loaded once per process on a worker thread, and the
//! item context every item operation of the tab uses.

use std::sync::{Once, OnceLock};

use pob_core::Value;
use pob_items::{Item, ItemContext, ItemSettings, ModLine, ParsedMod, UniqueDb};

use crate::settings::Settings;

pub struct ItemDbs {
    pub uniques: UniqueDb,
    /// Uniques sorted by name, for the list.
    pub unique_list: Vec<String>,
    /// Rare templates sorted by name.
    pub rares: Vec<Item>,
}

static DBS: OnceLock<ItemDbs> = OnceLock::new();
static START: Once = Once::new();

/// The databases, or `None` while they load. The first call starts loading.
pub fn item_dbs() -> Option<&'static ItemDbs> {
    START.call_once(|| {
        std::thread::spawn(|| {
            let _ = DBS.set(load());
        });
    });
    DBS.get()
}

/// Loads the databases on the calling thread; for tests.
#[cfg(test)]
pub fn item_dbs_blocking() -> &'static ItemDbs {
    DBS.get_or_init(load)
}

fn load() -> ItemDbs {
    let base = ItemContext::new(&parse_line);
    let uniques = UniqueDb::load(&base);
    let ctx = base.with_db(Some(&uniques));
    let mut rares: Vec<Item> = pob_data::global()
        .rares
        .as_table()
        .map(|t| t.seq.iter().filter_map(|raw| rare_template(&ctx, &raw.to_lua_string())).collect())
        .unwrap_or_default();
    rares.sort_by(|a, b| a.name.cmp(&b.name));
    rares.dedup_by(|a, b| a.name == b.name);
    let mut unique_list: Vec<String> = uniques.list.keys().cloned().collect();
    unique_list.sort();
    ItemDbs { uniques, unique_list, rares }
}

/// A rare template as `Main.lua` loads it: crafted templates get the base implicits and
/// their affixes applied.
fn rare_template(ctx: &ItemContext, raw: &str) -> Option<Item> {
    let mut item = Item::new(ctx, raw, Some("RARE"), true);
    let base = item.base?;
    if item.crafted {
        if item.implicit_mod_lines.is_empty() {
            item.implicit_mod_lines = implicit_lines(base);
        }
        item.craft(ctx);
    }
    Some(item)
}

/// The base's implicit lines with their mod tags.
pub fn implicit_lines(base: &pob_data::ItemBase) -> Vec<ModLine> {
    let text = base.implicit.as_deref().unwrap_or("");
    text.split('\n')
        .filter(|l| !l.is_empty())
        .enumerate()
        .map(|(i, line)| {
            let mut mod_line = ModLine::new(line);
            mod_line.mod_tags = base.implicit_mod_types.idx(i + 1).as_table().map(|t| t.seq.iter().map(Value::to_lua_string).collect()).unwrap_or_default();
            mod_line
        })
        .collect()
}

/// `modLib.parseMod` for item lines.
pub fn parse_line(line: &str) -> ParsedMod {
    pob_engine::parse_item_line(line)
}

/// The item context with the user's settings and the unique database once it is loaded.
pub fn item_context(settings: &Settings) -> ItemContext<'static> {
    let mut ctx = ItemContext::new(&parse_line);
    ctx.unique_db = DBS.get().map(|d| &d.uniques);
    ctx.settings = ItemSettings {
        default_item_affix_quality: settings.default_item_affix_quality,
        default_item_quality: settings.default_item_quality,
        not_supported_mod_tooltips: settings.not_supported_mod_tooltips,
        ..ItemSettings::default()
    };
    ctx
}
