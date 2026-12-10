//! What every generator gets: the loaded tables, the stat describer, extracted
//! game files and the output workspace (the `main`/`dat`/`getFile` globals of
//! the Lua tool).

use std::cell::RefCell;
use std::collections::HashMap;

use anyhow::Result;

use crate::dat::{DatStore, Table};
use crate::extract::Extractor;
use crate::paths::Workspace;
use crate::statdesc::StatDescriber;

pub struct Ctx {
    pub ws: Workspace,
    pub store: DatStore,
    pub stats: RefCell<StatDescriber>,
    pub extractor: Option<Extractor>,
    files: RefCell<HashMap<String, Option<Vec<u8>>>>,
    /// Per-script caches shared between runs in one session (`main.*CacheExtract`, `main.ggpk.ot`).
    pub session: RefCell<HashMap<String, Box<dyn std::any::Any>>>,
}

impl Ctx {
    pub fn new(ws: Workspace, store: DatStore, extractor: Option<Extractor>) -> Self {
        Self {
            ws,
            store,
            stats: RefCell::default(),
            extractor,
            files: RefCell::default(),
            session: RefCell::default(),
        }
    }

    /// `dat(name)`.
    pub fn dat(&self, name: &str) -> Table<'_> {
        self.store.dat(name)
    }

    /// `getFile(name)`: raw bytes of an extracted game file, cached; `None` (and a
    /// console note on every attempt, as misses are not cached) when it was not extracted.
    pub fn get_file(&self, name: &str) -> Option<Vec<u8>> {
        let key = name.to_lowercase();
        if let Some(cached) = self.files.borrow().get(&key) {
            return cached.clone();
        }
        let Some(bytes) = self.ws.game_file(&key) else {
            let ooz_path = std::path::absolute(&self.ws.data).unwrap_or_else(|_| self.ws.data.clone());
            let ooz_path = ooz_path.to_string_lossy().replace('/', "\\");
            eprintln!("Cannot Find File: {}\\{key}", ooz_path.trim_end_matches('\\'));
            return None;
        };
        self.files.borrow_mut().insert(key, Some(bytes.clone()));
        bytes.into()
    }

    /// `loadStatFile(name)`.
    pub fn load_stat_file(&self, name: &str) {
        let read = |p: &str| self.get_file(p);
        self.stats.borrow_mut().load(name, &read, &mut |msg| eprintln!("{msg}"));
    }

    /// `getStatDescriptors(name)` for its side effect of loading the file.
    pub fn ensure_stat_file(&self, name: &str) {
        let read = |p: &str| self.get_file(p);
        self.stats.borrow_mut().file(name, &read, &mut |msg| eprintln!("{msg}"));
    }

    /// `main.ggpk:ExtractList(list, cache, useRegex)`: extracts files not yet extracted this session.
    pub fn extract_list(&self, list: &[String], regex: bool) -> Result<()> {
        let Some(ex) = &self.extractor else {
            eprintln!("extraction skipped (no game directory): {} files", list.len());
            return Ok(());
        };
        ex.extract(list, regex)?;
        Ok(())
    }
}
