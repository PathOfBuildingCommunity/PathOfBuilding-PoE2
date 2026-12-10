//! `main.uniqueDB`: every unique item, parsed as the unique list loader does.

use std::collections::HashMap;

use crate::context::ItemContext;
use crate::item::Item;
use crate::tools::add_runeforging_base_variants;

#[derive(Debug, Default)]
pub struct UniqueDb {
    /// Items by full name ("Title, Base").
    pub list: HashMap<String, Item>,
}

impl UniqueDb {
    /// Parses every unique (`data.uniques`) in game mode with high quality and adds
    /// runeforged base variants. Items parsed later see the entries added before them,
    /// and a later item replaces an earlier one with the same name.
    pub fn load(ctx: &ItemContext) -> Self {
        let mut db = UniqueDb::default();
        for list in pob_data::global().uniques.values() {
            for raw in list {
                let item = {
                    let ctx = ctx.with_db(Some(&db));
                    let mut item = Item::new(&ctx, raw, Some("UNIQUE"), true);
                    if item.base.is_some() {
                        add_runeforging_base_variants(&ctx, &mut item);
                    }
                    item
                };
                if item.base.is_none() {
                    continue;
                }
                db.list.insert(item.name.clone(), item);
            }
        }
        db
    }
}
