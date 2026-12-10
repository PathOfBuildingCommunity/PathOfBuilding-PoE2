//! Moving and copying builds and folders between folders: Ctrl+X/Ctrl+C then Ctrl+V
//! (`listMode:OnFrame`), and dropping an entry on a folder row or a breadcrumb folder
//! (`BuildListClass:ReceiveDrag`, `PathControl` drop).

use std::path::{Path, PathBuf};

use super::scan::BuildEntry;
use crate::paths::join_sub_path;

/// `BuildListHelpers.CanMoveToSubPath`: not into its own folder, and a folder not into
/// itself or below itself.
pub fn can_move_to_sub_path(entry: &BuildEntry, target_sub_path: &str) -> bool {
    if entry.sub_path == target_sub_path {
        return false;
    }
    match &entry.folder_name {
        Some(folder) => !target_sub_path.starts_with(&format!("{}{folder}/", entry.sub_path)),
        None => true,
    }
}

/// `listMode:GetDestName`: `Name.xml` in the target folder, or `Name[2].xml`, `Name[3].xml`...
/// when taken.
pub fn dest_name(build_path: &Path, sub_path: &str, file_name: &str) -> PathBuf {
    let dir = join_sub_path(build_path, sub_path);
    let base = file_name.strip_suffix(".xml").unwrap_or(file_name);
    let mut dest = dir.join(file_name);
    let mut i = 2;
    while dest.exists() {
        dest = dir.join(format!("{base}[{i}].xml"));
        i += 1;
    }
    dest
}

/// Moves `entry` into `target_sub_path` (`main:MoveFolder` for folders, a rename to
/// [`dest_name`] for builds). Errors are the Lua message popup text.
pub fn move_entry(entry: &BuildEntry, build_path: &Path, target_sub_path: &str) -> Result<(), String> {
    let source = entry.full_path(build_path);
    let target = match (&entry.folder_name, &entry.file_name) {
        (Some(folder), _) => join_sub_path(build_path, target_sub_path).join(folder),
        (None, Some(file)) => dest_name(build_path, target_sub_path, file),
        (None, None) => return Ok(()),
    };
    if entry.is_folder() && target.exists() {
        return Err(format!("Couldn't move '{}' to '{}' : the folder exists", entry.folder_name.as_deref().unwrap_or(""), target.display()));
    }
    std::fs::rename(&source, &target).map_err(|e| format!("Couldn't move '{}' to '{}': {e}", source.display(), target.display()))
}

/// Copies `entry` into `target_sub_path` (`main:CopyFolder`, or `copyFile` to
/// [`dest_name`]).
pub fn copy_entry(entry: &BuildEntry, build_path: &Path, target_sub_path: &str) -> Result<(), String> {
    let source = entry.full_path(build_path);
    let result = match (&entry.folder_name, &entry.file_name) {
        (Some(folder), _) => copy_dir(&source, &join_sub_path(build_path, target_sub_path).join(folder)),
        (None, Some(file)) => std::fs::copy(&source, dest_name(build_path, target_sub_path, file)).map(|_| ()),
        (None, None) => Ok(()),
    };
    result.map_err(|e| format!("Couldn't copy '{}': {e}", source.display()))
}

/// What Ctrl+V does with the cut or copied entry in the current folder.
#[derive(Debug, PartialEq, Eq)]
pub enum Paste {
    /// Moved or copied; the list needs a rescan.
    Done,
    /// A copy pasted into its own folder opens the Copy name prompt.
    CopyPrompt,
    /// Cut and pasted into its own folder: nothing happens.
    Nothing,
    Error(String),
}

/// `listMode:OnFrame` Ctrl+V.
pub fn paste(entry: &BuildEntry, cut: bool, build_path: &Path, sub_path: &str) -> Paste {
    if entry.sub_path == sub_path {
        return if cut { Paste::Nothing } else { Paste::CopyPrompt };
    }
    if !can_move_to_sub_path(entry, sub_path) {
        return Paste::Error(format!("A folder cannot be {} into itself.", if cut { "moved" } else { "copied" }));
    }
    let result = if cut { move_entry(entry, build_path, sub_path) } else { copy_entry(entry, build_path, sub_path) };
    match result {
        Ok(()) => Paste::Done,
        Err(e) => Paste::Error(e),
    }
}

/// Whether a folder holds any file or folder (`DeleteBuild` asks before deleting those).
pub fn folder_is_empty(path: &Path) -> bool {
    std::fs::read_dir(path).map_or(true, |mut entries| entries.next().is_none())
}

pub fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pob_transfer_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("A/B")).unwrap();
        std::fs::create_dir_all(dir.join("C")).unwrap();
        std::fs::write(dir.join("Build.xml"), "<PathOfBuilding2/>").unwrap();
        std::fs::write(dir.join("C/Build.xml"), "<PathOfBuilding2/>").unwrap();
        std::fs::write(dir.join("A/B/Deep.xml"), "<PathOfBuilding2/>").unwrap();
        dir
    }

    fn build(sub_path: &str, name: &str) -> BuildEntry {
        BuildEntry { file_name: Some(format!("{name}.xml")), build_name: Some(name.into()), sub_path: sub_path.into(), ..BuildEntry::default() }
    }

    fn folder(sub_path: &str, name: &str) -> BuildEntry {
        BuildEntry { folder_name: Some(name.into()), sub_path: sub_path.into(), ..BuildEntry::default() }
    }

    #[test]
    fn folders_cannot_move_into_themselves() {
        let a = folder("", "A");
        assert!(!can_move_to_sub_path(&a, ""));
        assert!(!can_move_to_sub_path(&a, "A/"));
        assert!(!can_move_to_sub_path(&a, "A/B/"));
        assert!(can_move_to_sub_path(&a, "C/"));
        // A sibling whose name starts with the folder's isn't inside it.
        assert!(can_move_to_sub_path(&a, "AB/"));
        assert!(can_move_to_sub_path(&build("A/", "X"), ""));
    }

    #[test]
    fn can_move_matches_lua() {
        let oracle = pob_oracle::Oracle::boot(&pob_oracle::Oracle::repo_root()).expect("boot oracle");
        let entries = [folder("", "A"), folder("A/", "B"), folder("", "AB"), build("", "X"), build("A/", "Y")];
        let targets = ["", "A/", "A/B/", "A/B/C/", "AB/", "C/", "AB/A/"];
        for entry in &entries {
            for target in targets {
                let folder = entry.folder_name.as_deref().map_or("nil".to_string(), |f| format!("{f:?}"));
                let code = format!("return LoadModule('Modules/BuildListHelpers').CanMoveToSubPath({{ subPath = {:?}, folderName = {folder} }}, {target:?})", entry.sub_path);
                let lua = oracle.eval_json(&code).expect("Lua CanMoveToSubPath");
                assert_eq!(serde_json::Value::Bool(can_move_to_sub_path(entry, target)), lua, "{entry:?} -> {target}");
            }
        }
    }

    #[test]
    fn dest_names_count_up() {
        let dir = fixture("dest");
        assert_eq!(dest_name(&dir, "", "New.xml"), dir.join("New.xml"));
        assert_eq!(dest_name(&dir, "C/", "Build.xml"), dir.join("C").join("Build[2].xml"));
        std::fs::write(dir.join("C/Build[2].xml"), "").unwrap();
        assert_eq!(dest_name(&dir, "C/", "Build.xml"), dir.join("C").join("Build[3].xml"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn paste_moves_copies_and_refuses() {
        let dir = fixture("paste");
        assert_eq!(paste(&build("", "Build"), false, &dir, "C/"), Paste::Done);
        assert!(dir.join("C/Build[2].xml").exists() && dir.join("Build.xml").exists());
        assert_eq!(paste(&build("", "Build"), true, &dir, "A/"), Paste::Done);
        assert!(dir.join("A/Build.xml").exists() && !dir.join("Build.xml").exists());
        assert_eq!(paste(&folder("A/", "B"), true, &dir, "C/"), Paste::Done);
        assert!(dir.join("C/B/Deep.xml").exists() && !dir.join("A/B").exists());
        assert_eq!(paste(&folder("", "C"), false, &dir, "A/"), Paste::Done);
        assert!(dir.join("A/C/B/Deep.xml").exists() && dir.join("C/B/Deep.xml").exists());
        assert_eq!(paste(&folder("", "A"), true, &dir, "A/C/"), Paste::Error("A folder cannot be moved into itself.".into()));
        assert_eq!(paste(&folder("", "A"), false, &dir, "A/"), Paste::Error("A folder cannot be copied into itself.".into()));
        assert_eq!(paste(&build("C/", "Build"), false, &dir, "C/"), Paste::CopyPrompt);
        assert_eq!(paste(&build("C/", "Build"), true, &dir, "C/"), Paste::Nothing);
        assert!(!folder_is_empty(&dir.join("A")));
        std::fs::create_dir_all(dir.join("Empty")).unwrap();
        assert!(folder_is_empty(&dir.join("Empty")));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
