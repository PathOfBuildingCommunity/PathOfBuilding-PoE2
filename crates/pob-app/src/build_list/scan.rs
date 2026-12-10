//! Indexing, filtering and sorting the builds folder (`Modules/BuildListHelpers.lua`).

use std::cmp::Ordering;
use std::io::Read;
use std::path::Path;
use std::time::UNIX_EPOCH;

use pob_lua_pattern::{find, match_at, matches};

use crate::paths::join_sub_path;

/// `buildSortDropList`.
pub const SORT_MODES: [(&str, &str); 4] =
    [("NAME", "Sort by Name"), ("CLASS", "Sort by Class"), ("EDITED", "Sort by Last Edited"), ("LEVEL", "Sort by Level")];

/// A build file or a folder below the builds folder.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BuildEntry {
    /// Set for folders.
    pub folder_name: Option<String>,
    /// Set for builds (`Name.xml`).
    pub file_name: Option<String>,
    /// The file name without `.xml`.
    pub build_name: Option<String>,
    /// The folder holding the entry, relative to the builds folder, with a trailing `/`.
    pub sub_path: String,
    /// Seconds since the Unix epoch.
    pub modified: Option<f64>,
    pub level: Option<f64>,
    pub class_name: Option<String>,
    pub ascend_class_name: Option<String>,
}

impl BuildEntry {
    pub fn is_folder(&self) -> bool {
        self.folder_name.is_some()
    }

    pub fn full_path(&self, build_path: &Path) -> std::path::PathBuf {
        let dir = join_sub_path(build_path, &self.sub_path);
        match (&self.folder_name, &self.file_name) {
            (Some(folder), _) => dir.join(folder),
            (None, Some(file)) => dir.join(file),
            _ => dir,
        }
    }
}

/// `ScanFolder`: every build and folder at and below `sub_path`, recursively.
pub fn scan_folder(build_path: &Path, sub_path: &str) -> Vec<BuildEntry> {
    let mut list = Vec::new();
    scan_dir(build_path, sub_path, &mut list);
    list
}

fn scan_dir(build_path: &Path, sub_path: &str, list: &mut Vec<BuildEntry>) {
    let Ok(dir) = std::fs::read_dir(join_sub_path(build_path, sub_path)) else { return };
    let mut files = Vec::new();
    let mut folders = Vec::new();
    for entry in dir.flatten() {
        let Ok(meta) = entry.metadata() else { continue };
        let name = entry.file_name().to_string_lossy().into_owned();
        let modified = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs_f64());
        if meta.is_dir() {
            folders.push((name, modified));
        } else if name.to_ascii_lowercase().ends_with(".xml") {
            files.push((name, modified));
        }
    }
    for (file_name, modified) in files {
        list.extend(read_build(build_path, sub_path, &file_name, modified));
    }
    for (folder_name, modified) in folders {
        let next = format!("{sub_path}{folder_name}/");
        list.push(BuildEntry { folder_name: Some(folder_name), sub_path: sub_path.to_string(), modified, ..Default::default() });
        scan_dir(build_path, &next, list);
    }
}

/// `ReadBuild`: the entry for one build file, with the class and level from its header;
/// `None` for a file that opens but can't be read.
pub fn read_build(build_path: &Path, sub_path: &str, file_name: &str, modified: Option<f64>) -> Option<BuildEntry> {
    let header = read_header(&join_sub_path(build_path, sub_path).join(file_name))?;
    Some(BuildEntry {
        build_name: Some(strip_xml(file_name)),
        file_name: Some(file_name.to_string()),
        sub_path: sub_path.to_string(),
        modified,
        level: header.level,
        class_name: header.class_name,
        ascend_class_name: header.ascend_class_name,
        folder_name: None,
    })
}

#[derive(Default)]
struct Header {
    level: Option<f64>,
    class_name: Option<String>,
    ascend_class_name: Option<String>,
}

/// `ReadBuildHeader`: the `<Build>` tag within the first 2048 bytes. A file that opens but
/// reads nothing is reported through the cloud error popup and left out, as Lua's
/// `read(2048)` returning nil (which an empty file gives too).
fn read_header(path: &Path) -> Option<Header> {
    let Ok(file) = std::fs::File::open(path) else { return Some(Header::default()) };
    let mut buf = Vec::with_capacity(2048);
    if file.take(2048).read_to_end(&mut buf).is_err() || buf.is_empty() {
        crate::cloud::report(path);
        return None;
    }
    let text = String::from_utf8_lossy(&buf);
    let Some(tag) = matches(&text, "<Build%s+[^>]->").map(|c| c.str(0).into_owned()) else { return Some(Header::default()) };
    let attr = |name: &str| matches(&tag, &format!("{name}=\"([^\"]+)\"")).map(|c| c.str(0).into_owned());
    Some(Header {
        level: attr("level").and_then(|l| pob_build::lua::lua_tonumber(&l)),
        class_name: attr("className"),
        ascend_class_name: attr("ascendClassName"),
    })
}

fn strip_xml(file_name: &str) -> String {
    file_name.strip_suffix(".xml").unwrap_or(file_name).to_string()
}

/// `FilterList`: entries of `sub_path` when there is no filter, else every indexed entry
/// matching all whitespace-separated terms (`class:` terms match class names only).
pub fn filter_list<'a>(index: &'a [BuildEntry], sub_path: &str, filter: &str) -> Vec<&'a BuildEntry> {
    let terms: Vec<String> = filter.split_whitespace().map(str::to_lowercase).collect();
    index
        .iter()
        .filter(|e| if terms.is_empty() { e.sub_path == sub_path } else { matches_terms(e, &terms) })
        .collect()
}

fn matches_terms(entry: &BuildEntry, terms: &[String]) -> bool {
    let contains = |field: &Option<String>, term: &str| field.as_ref().is_some_and(|f| f.to_lowercase().contains(term));
    terms.iter().all(|term| match term.strip_prefix("class:") {
        Some("") => true,
        Some(val) => contains(&entry.class_name, val) || contains(&entry.ascend_class_name, val) || contains(&entry.folder_name, val),
        None => {
            contains(&entry.build_name, term)
                || contains(&entry.folder_name, term)
                || contains(&entry.class_name, term)
                || contains(&entry.ascend_class_name, term)
                || entry.sub_path.to_lowercase().contains(term.as_str())
        }
    })
}

/// `SortList`: folders first, then by the sort mode.
pub fn sort_list(list: &mut [&BuildEntry], sort_mode: &str) {
    list.sort_by(|a, b| {
        if less(a, b, sort_mode) {
            Ordering::Less
        } else if less(b, a, sort_mode) {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    });
}

fn less(a: &BuildEntry, b: &BuildEntry, sort_mode: &str) -> bool {
    match (a.is_folder(), b.is_folder()) {
        (true, false) => return true,
        (false, true) => return false,
        _ => {}
    }
    let name = |e: &BuildEntry| e.folder_name.clone().or_else(|| e.file_name.clone()).unwrap_or_default();
    if sort_mode == "EDITED" {
        let (ma, mb) = (a.modified.unwrap_or(0.0), b.modified.unwrap_or(0.0));
        if ma != mb {
            return ma > mb;
        }
        return natural_sort_less(&name(a), &name(b));
    }
    if a.is_folder() {
        return natural_sort_less(&name(a), &name(b));
    }
    match sort_mode {
        "CLASS" => {
            if let Some(ord) = optional_less(&a.class_name, &b.class_name).or_else(|| optional_less(&a.ascend_class_name, &b.ascend_class_name)) {
                return ord;
            }
        }
        "LEVEL" => match (a.level, b.level) {
            (Some(_), None) => return false,
            (None, Some(_)) => return true,
            (Some(x), Some(y)) if x != y => return x < y,
            _ => {}
        },
        _ => {}
    }
    natural_sort_less(&name(a), &name(b))
}

/// Missing values sort first; `None` when the values are equal.
fn optional_less(a: &Option<String>, b: &Option<String>) -> Option<bool> {
    match (a, b) {
        (None, Some(_)) => Some(true),
        (Some(_), None) => Some(false),
        (Some(x), Some(y)) if x != y => Some(x.as_bytes() < y.as_bytes()),
        _ => None,
    }
}

/// `naturalSortCompare`: case-insensitive text runs, numeric runs by value.
pub fn natural_sort_less(a: &str, b: &str) -> bool {
    let (mut ai, mut bi) = (1i64, 1i64);
    loop {
        let am = match_at(a, "(.-)(%d+)()", ai);
        let bm = match_at(b, "(.-)(%d+)()", bi);
        let (a_str, b_str, nums) = match (&am, &bm) {
            (Some(x), Some(y)) => (x.str(0).into_owned(), y.str(0).into_owned(), Some((x, y))),
            _ => (lua_sub(a, ai), lua_sub(b, bi), None),
        };
        let (au, bu) = (a_str.to_uppercase(), b_str.to_uppercase());
        if au != bu {
            return au.as_bytes() < bu.as_bytes();
        }
        if a_str != b_str {
            return a_str.as_bytes() < b_str.as_bytes();
        }
        let Some((x, y)) = nums else { return a.as_bytes() < b.as_bytes() };
        let (a_num, b_num) = (x.str(1), y.str(1));
        let (an, bn) = (a_num.parse::<f64>().unwrap_or(0.0), b_num.parse::<f64>().unwrap_or(0.0));
        if an != bn {
            return an < bn;
        }
        if a_num != b_num {
            return a_num.as_bytes() < b_num.as_bytes();
        }
        ai = x[2].position().unwrap_or(a.len() + 1) as i64;
        bi = y[2].position().unwrap_or(b.len() + 1) as i64;
    }
}

fn lua_sub(s: &str, from: i64) -> String {
    let start = (from.max(1) as usize - 1).min(s.len());
    String::from_utf8_lossy(&s.as_bytes()[start..]).into_owned()
}

/// Whether a name contains characters a file name cannot (`\/:*?"<>|` and controls).
pub fn has_invalid_name_chars(name: &str) -> bool {
    find(name, "[\\/:%*%?\"<>|%c]", 1, false).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_xml(level: u32, class: &str, ascend: &str) -> String {
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<PathOfBuilding2>\n\t<Build level=\"{level}\" targetVersion=\"0_1\" className=\"{class}\" ascendClassName=\"{ascend}\" mainSocketGroup=\"1\" viewMode=\"TREE\">\n\t</Build>\n</PathOfBuilding2>\n"
        )
    }

    fn fixture() -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("pob-app-scan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("Leveling/Old")).unwrap();
        std::fs::write(root.join("Build 10.xml"), build_xml(90, "Sorceress", "Stormweaver")).unwrap();
        std::fs::write(root.join("Build 9.xml"), build_xml(95, "Warrior", "None")).unwrap();
        std::fs::write(root.join("notes.txt"), "not a build").unwrap();
        std::fs::write(root.join("Leveling/Ranger start.xml"), build_xml(1, "Ranger", "Deadeye")).unwrap();
        std::fs::write(root.join("Leveling/Old/broken.xml"), "garbage").unwrap();
        root
    }

    #[test]
    fn scans_filters_and_sorts() {
        let root = fixture();
        let index = scan_folder(&root, "");
        assert_eq!(index.len(), 6);
        let spark = index.iter().find(|e| e.build_name.as_deref() == Some("Build 10")).unwrap();
        assert_eq!((spark.level, spark.class_name.as_deref(), spark.ascend_class_name.as_deref()), (Some(90.0), Some("Sorceress"), Some("Stormweaver")));
        let broken = index.iter().find(|e| e.build_name.as_deref() == Some("broken")).unwrap();
        assert_eq!((broken.sub_path.as_str(), broken.level), ("Leveling/Old/", None));
        assert_eq!(broken.full_path(&root), root.join("Leveling/Old/broken.xml"));

        let mut top = filter_list(&index, "", "");
        sort_list(&mut top, "NAME");
        let names: Vec<_> = top.iter().map(|e| e.folder_name.clone().or_else(|| e.build_name.clone()).unwrap()).collect();
        assert_eq!(names, ["Leveling", "Build 9", "Build 10"]);
        sort_list(&mut top, "LEVEL");
        assert_eq!(top[1].build_name.as_deref(), Some("Build 10"));

        let found = filter_list(&index, "", "class:ranger");
        assert_eq!(found.iter().filter_map(|e| e.build_name.as_deref()).collect::<Vec<_>>(), ["Ranger start"]);
        assert_eq!(filter_list(&index, "", "build sorceress").len(), 1);
        assert_eq!(filter_list(&index, "", "build 9").len(), 1);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn natural_sort_orders_digit_runs_numerically() {
        assert!(natural_sort_less("Build 9", "Build 10"));
        assert!(!natural_sort_less("Build 10", "Build 9"));
        assert!(natural_sort_less("alpha", "Beta"));
        assert!(!natural_sort_less("same", "same"));
    }

    #[test]
    fn rejects_invalid_names() {
        assert!(has_invalid_name_chars("a/b"));
        assert!(has_invalid_name_chars("what?"));
        assert!(!has_invalid_name_chars("Spark (Leveling) - v2"));
    }
}
