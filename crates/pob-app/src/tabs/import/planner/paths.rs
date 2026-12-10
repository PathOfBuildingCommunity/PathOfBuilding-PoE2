//! Where `.build` files go (`BuildExportPoE2.DefaultDir`, `BuildPath`, `DisplayPath`).

/// `DefaultDir`: the in-game build planner's folder, with a trailing separator.
pub fn default_dir() -> String {
    let home = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).unwrap_or_default();
    default_dir_in(&home)
}

fn default_dir_in(home: &str) -> String {
    let sep = separator(home);
    format!("{home}{sep}Documents{sep}My Games{sep}Path of Exile 2{sep}BuildPlanner{sep}")
}

/// `BuildPath`: the build's file in the folder of `path` (the default folder without one).
pub fn build_path(build_name: &str, tree_version: Option<&str>, path: Option<&str>) -> String {
    let dir = match path {
        Some(path) => directory(path).unwrap_or_default(),
        None => default_dir(),
    };
    format!("{dir}{}{}.build", safe_filename(build_name), version_suffix(tree_version))
}

/// `DisplayPath`: the path without the user's profile folder.
pub fn display_path(path: &str) -> String {
    display_path_in(path, &default_dir())
}

fn display_path_in(path: &str, default_dir: &str) -> String {
    let sep = separator(default_dir);
    let head = path.get(..default_dir.len());
    if head.is_some_and(|h| h.eq_ignore_ascii_case(default_dir)) {
        let file_name = &path[default_dir.len()..];
        let file = if file_name.is_empty() { String::new() } else { format!("{sep}{file_name}") };
        return format!("...{sep}Path of Exile 2{sep}BuildPlanner{file}");
    }
    let trimmed = path.trim_end_matches(['/', '\\']);
    let last = trimmed.rsplit(['/', '\\']).next().unwrap_or_default();
    format!("...{sep}{last}")
}

/// `LoadoutPath`: the loadout's name inserted before the extension, keeping a tree version
/// suffix last ("My Build [0.5].build" becomes "My Build - Leveling [0.5].build"). The
/// loadout's own tree version replaces the base path's.
pub fn loadout_path(base_path: &str, loadout_name: &str, tree_version: Option<&str>) -> String {
    let suffix = format!(" - {}", safe_filename(loadout_name));
    let (stem, ext) = match pob_lua_pattern::matches(base_path, r"^(.*)(%.[^%./\]*)$") {
        Some(caps) => (caps.str(0).into_owned(), caps.str(1).into_owned()),
        None => (base_path.to_string(), String::new()),
    };
    let version = match tree_version {
        Some(_) => version_suffix(tree_version),
        None => pob_lua_pattern::matches(&stem, r"( %[%d+%.%d+%])$").map(|c| c.str(0).into_owned()).unwrap_or_default(),
    };
    let stem = pob_lua_pattern::replace(&stem, r" %[%d+%.%d+%]$", "");
    format!("{stem}{suffix}{version}{ext}")
}

/// The file name part of a path.
pub fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// The folder part of a path, with its trailing separator.
pub fn directory(path: &str) -> Option<String> {
    path.rfind(['/', '\\']).map(|i| path[..=i].to_string())
}

/// `safeFilename`: characters Windows forbids in file names become `-`.
fn safe_filename(name: &str) -> String {
    let name = if name.is_empty() { "Unnamed" } else { name };
    name.chars().map(|c| if "\\/:*?\"<>|".contains(c) || c.is_control() { '-' } else { c }).collect()
}

/// `treeVersionSuffix`: " [0.5]" for tree version "0_5".
fn version_suffix(tree_version: Option<&str>) -> String {
    tree_version.map(|v| format!(" [{}]", v.replace('_', "."))).unwrap_or_default()
}

fn separator(path: &str) -> char {
    if path.contains('\\') { '\\' } else { '/' }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts_loadout_names_before_the_version() {
        assert_eq!(loadout_path("C:\\x\\My Build [0.4].build", "Lev: 1", Some("0_5")), "C:\\x\\My Build - Lev- 1 [0.5].build");
        assert_eq!(loadout_path("/a/My Build [0.4].build", "Boss", None), "/a/My Build - Boss [0.4].build");
        assert_eq!(loadout_path("/a.b/noext", "X", None), "/a.b/noext - X");
    }

    #[test]
    fn keeps_tree_version_last() {
        assert_eq!(build_path("Build", Some("0_5"), Some("Existing.build")), "Build [0.5].build");
    }

    #[test]
    fn builds_paths_in_folders() {
        assert_eq!(build_path("My: Build", None, Some("C:\\x\\Old.build")), "C:\\x\\My- Build.build");
        assert_eq!(build_path("", Some("0_4"), Some("/tmp/a.build")), "/tmp/Unnamed [0.4].build");
        assert!(build_path("B", None, None).ends_with("BuildPlanner\\B.build") || build_path("B", None, None).ends_with("BuildPlanner/B.build"));
    }

    /// TestBuildExportPoE2: "hides the user profile from displayed paths".
    #[test]
    fn hides_the_profile_folder() {
        let dir = default_dir_in("C:\\Users\\someone");
        assert_eq!(dir, "C:\\Users\\someone\\Documents\\My Games\\Path of Exile 2\\BuildPlanner\\");
        assert_eq!(display_path_in(&format!("{dir}Test.build"), &dir), "...\\Path of Exile 2\\BuildPlanner\\Test.build");
        assert_eq!(display_path_in(&dir, &dir), "...\\Path of Exile 2\\BuildPlanner");
        assert_eq!(display_path_in("D:\\other\\X.build", &dir), "...\\X.build");
        let path = format!("{}Test.build", default_dir());
        let sep = separator(&path);
        assert_eq!(display_path(&path), format!("...{sep}Path of Exile 2{sep}BuildPlanner{sep}Test.build"));
    }
}
