//! Port of `Export/statdesc.lua`: loads `.csd` stat description files and turns
//! stat values into display lines (`describeStats`, `describeMod`,
//! `describeScalability`).

mod describe;
pub mod parse;

use std::collections::HashMap;

use pob_lua_pattern as pat;

use crate::dat::table::utf16_to_utf8;
use crate::lua_util::{escape_ggg_string, non_empty_lines};
pub use describe::{StatRange, StatSet};
use parse::{Desc, parse_desc_line};

/// One `description` block: the stats it covers and its English wordings.
#[derive(Debug, Default)]
pub struct Descriptor {
    pub order: f64,
    pub name: Option<String>,
    pub stats: Option<Vec<String>>,
    pub lang: Vec<Desc>,
}

#[derive(Default)]
pub struct StatFile {
    pub descriptors: Vec<Descriptor>,
    pub by_stat: HashMap<String, usize>,
}

impl StatFile {
    pub fn get(&self, stat: &str) -> Option<&Descriptor> {
        self.by_stat.get(stat).map(|&i| &self.descriptors[i])
    }
}

/// The module state: every file loaded so far and the "current" one that
/// `describeStats` uses (the last `loadStatFile`).
#[derive(Default)]
pub struct StatDescriber {
    files: HashMap<String, StatFile>,
    current: Option<String>,
}

impl StatDescriber {
    /// `loadStatFile(fileName)`; `read` returns a game file's raw bytes by path.
    pub fn load(&mut self, file_name: &str, read: &dyn Fn(&str) -> Option<Vec<u8>>, log: &mut dyn FnMut(&str)) {
        self.current = Some(file_name.to_string());
        if self.files.contains_key(file_name) {
            return;
        }
        let mut file = StatFile::default();
        let mut state = LoadState { order: 1, cur: None, english: false };
        let text = read_csd(read, &format!("Data/StatDescriptions/{file_name}"));
        for line in non_empty_lines(&text) {
            process_line(line, &mut file, &mut state, read);
        }
        log(&format!("{file_name} loaded. ({} stats)", state.order));
        self.files.insert(file_name.to_string(), file);
    }

    /// `getStatDescriptors(fileName)`: loads on first use without changing the current file otherwise.
    pub fn file(&mut self, file_name: &str, read: &dyn Fn(&str) -> Option<Vec<u8>>, log: &mut dyn FnMut(&str)) -> &StatFile {
        if !self.files.contains_key(file_name) {
            self.load(file_name, read, log);
        }
        &self.files[file_name]
    }

    pub fn loaded(&self, file_name: &str) -> Option<&StatFile> {
        self.files.get(file_name)
    }

    pub fn current(&self) -> &StatFile {
        let name = self.current.as_deref().expect("no stat description file loaded");
        &self.files[name]
    }
}

struct LoadState {
    order: i64,
    /// Index of the current descriptor; `None` before the first `description`.
    cur: Option<usize>,
    /// Whether description lines still go to the English wordings (false after a `lang` line).
    english: bool,
}

fn read_csd(read: &dyn Fn(&str) -> Option<Vec<u8>>, path: &str) -> String {
    let bytes = read(path).unwrap_or_else(|| panic!("attempt to index a nil value (missing {path})"));
    utf16_to_utf8(&bytes, 0)
}

fn process_line(line: &str, file: &mut StatFile, st: &mut LoadState, read: &dyn Fn(&str) -> Option<Vec<u8>>) {
    if let Some(c) = pat::matches(line, "include \"Data/StatDescriptions/(.+)\"$") {
        let text = read_csd(read, &format!("Data/StatDescriptions/{}", c.str(0)));
        for l in non_empty_lines(&text) {
            process_line(l, file, st, read);
        }
        return;
    }
    if let Some(c) = pat::matches(line, "no_description ([%w_%+%-%%]+)") {
        file.descriptors.push(Descriptor::default());
        file.by_stat.insert(c.str(0).into_owned(), file.descriptors.len() - 1);
        return;
    }
    let has = |p: &str| pat::find(line, p, 1, false).is_some();
    if has("handed_description") || (has("description") && !has("_description")) {
        let name = pat::matches(line, "description ([%w_]+)").map(|c| c.str(0).into_owned());
        file.descriptors.push(Descriptor { order: st.order as f64, name, stats: None, lang: Vec::new() });
        st.cur = Some(file.descriptors.len() - 1);
        st.english = true;
        st.order += 1;
        return;
    }
    let cur_has_stats = st.cur.is_some_and(|i| file.descriptors[i].stats.is_some());
    if !cur_has_stats {
        let Some(c) = pat::matches(line, "%d+%s+([%w_%+%-%% ]+)") else { return };
        let stats: Vec<String> = pat::gmatch(&c.str(0), "[%w_%+%-%%]+").map(|m| m.str(0).into_owned()).collect();
        // Stats before the first `description` attach to a throwaway descriptor, as in the original.
        let idx = st.cur.unwrap_or_else(|| {
            file.descriptors.push(Descriptor::default());
            st.cur = Some(file.descriptors.len() - 1);
            file.descriptors.len() - 1
        });
        for s in &stats {
            file.by_stat.insert(s.clone(), idx);
        }
        file.descriptors[idx].stats = Some(stats);
        return;
    }
    if pat::matches(line, "lang \"(.+)\"").is_some() {
        st.english = false;
        return;
    }
    if has("table_only") {
        return;
    }
    let Some(desc) = parse_desc_line(line, escape_ggg_string) else { return };
    if st.english {
        file.descriptors[st.cur.unwrap()].lang.push(desc);
    }
}
