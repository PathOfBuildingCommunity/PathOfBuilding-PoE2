//! `TestBuildExportPoE2_spec`: the export section's fields and buttons, and what reaches the
//! written files.

use eframe::egui::{Context, Pos2, RawInput, Rect, Shape, vec2};
use pob_build::sections::{ItemEntry, ItemSetEntry, ItemSlot};

use super::*;

fn new_build() -> BuildState {
    BuildState::new_build(None, 0.0).expect("new build")
}

/// The texts the section draws.
fn shown_texts(export: &mut PlannerExport, build: &mut BuildState) -> Vec<String> {
    let ctx = Context::default();
    let mut texts = Vec::new();
    for _ in 0..2 {
        let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 900.0))), ..Default::default() };
        let output = ctx.run_ui(input, |ui| export.ui(ui, build));
        texts.clear();
        for clipped in &output.shapes {
            collect_texts(&clipped.shape, &mut texts);
        }
        output.drop_without_applying_deltas();
    }
    texts
}

fn collect_texts(shape: &Shape, texts: &mut Vec<String>) {
    match shape {
        Shape::Text(text) => texts.push(text.galley.text().to_string()),
        Shape::Vec(shapes) => shapes.iter().for_each(|s| collect_texts(s, texts)),
        _ => {}
    }
}

/// A ring without a note in Ring 1: only generated item text exports it.
fn equip_ring(build: &mut BuildState) {
    let raw = "Rarity: RARE\nExport Ring\nGold Ring\nImplicits: 0\n+10 to maximum Life";
    build.doc.items.items.push(ItemEntry { id: Some(1.0), raw: raw.into(), ..Default::default() });
    let set_id = build.doc.items.active_item_set_id;
    let set = build.doc.items.item_sets.get_mut(&set_id).unwrap();
    set.entries.retain(|e| !matches!(e, ItemSetEntry::Slot(s) if s.name == "Ring 1"));
    set.entries.push(ItemSetEntry::Slot(ItemSlot { name: "Ring 1".into(), item_id: Some(1.0), ..Default::default() }));
}

/// A written file: whether it exports the ring and whether it serialises the option.
fn exported(path: &str) -> (bool, bool) {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("reading {path}: {e}"));
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    (json["inventory_slots"].as_array().is_some_and(|s| !s.is_empty()), text.contains("useGeneratedItemText"))
}

fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("pob-planner-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn path_in(dir: &std::path::Path, file: &str) -> String {
    dir.join(file).to_string_lossy().into_owned()
}

/// "uses placeholder values for empty build metadata fields".
#[test]
fn empty_metadata_fields_use_their_placeholders() {
    let mut build = new_build();
    let mut export = PlannerExport::new(&build);
    assert_eq!((export.name.as_str(), export.author.as_str()), ("", ""));
    let texts = shown_texts(&mut export, &mut build);
    for text in ["Build name:", NAME_PLACEHOLDER, "Author name:", AUTHOR_PLACEHOLDER] {
        assert!(texts.iter().any(|t| t == text), "{text:?} not in {texts:?}");
    }
    let metadata = |name: &str, author: &str| Metadata { name: name.into(), author: author.into(), description: String::new(), use_generated_item_text: true };
    assert_eq!(export.metadata(&build), metadata("Unnamed Build", "Author"));

    export.name = "My Build".into();
    let folder = export.path.clone();
    export.update_path(&build, Some(&folder));
    export.author = "My Author".into();
    assert_eq!(export.metadata(&build), metadata("My Build", "My Author"));
    let version = build.spec().tree.tree_version.replace('_', ".");
    assert_eq!(export.path, format!("{}My Build [{version}].build", paths::default_dir()));
}

/// "passes export options through the selected export button without serialising them".
#[test]
fn the_export_button_passes_the_option_without_serialising_it() {
    let mut build = new_build();
    equip_ring(&mut build);
    let dir = temp_dir("selected");
    let mut export = PlannerExport::new(&build);
    export.path = path_in(&dir, "build-export-test.build");
    set_generated_item_text(&mut build, false);
    assert!(!export.metadata(&build).use_generated_item_text);
    export.export(&mut build);
    assert_eq!(export.message.as_ref().map(|m| m.0.as_str()), Some("Success"));
    assert_eq!(exported(&export.path), (false, false));
    set_generated_item_text(&mut build, true);
    export.export(&mut build);
    assert_eq!(exported(&export.path), (true, false), "the option decides the ring's text");
    let _ = std::fs::remove_dir_all(dir);
}

/// "passes export options through the all-loadout export button" and "forwards the export
/// option to every loadout".
#[test]
fn export_all_forwards_the_option_to_every_loadout() {
    let mut build = new_build();
    equip_ring(&mut build);
    let dir = temp_dir("all");
    let mut export = PlannerExport::new(&build);
    export.path = path_in(&dir, "build-export-test.build");
    set_generated_item_text(&mut build, false);
    let selection = export.selection(&build);
    let list: Vec<LoadoutExport> =
        ["First", "Second"].iter().map(|name| LoadoutExport { name: (*name).into(), file_name: (*name).into(), selection }).collect();
    export.export_all(&mut build, &list);
    let written: Vec<String> = list.iter().map(|l| loadouts::export_path(&build.doc, &export.path, l)).collect();
    assert_eq!(written.len(), 2);
    for path in &written {
        assert_eq!(exported(path), (false, false), "{path}");
    }
    assert!(export.message.as_ref().is_some_and(|m| m.1.starts_with("Wrote 2 file(s)")));
    let _ = std::fs::remove_dir_all(dir);
}

/// "rejects filename collisions before writing".
#[test]
fn colliding_loadout_files_are_rejected_before_writing() {
    let build = new_build();
    let dir = temp_dir("collide");
    let export = PlannerExport::new(&build);
    let selection = export.selection(&build);
    let list: Vec<LoadoutExport> = ["Boss/A", "Boss:A"].iter().map(|name| LoadoutExport { name: (*name).into(), file_name: (*name).into(), selection }).collect();
    let metadata = export.metadata(&build);
    let (written, errors) = loadouts::write_all(&build.doc, &build.spec().tree.clone(), &path_in(&dir, "Build.build"), &metadata, &list);
    assert!(written.is_empty());
    let [error] = &errors[..] else { panic!("one error: {errors:?}") };
    assert!(error.contains("export to the same file"), "{error}");
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0, "nothing is written");
    let _ = std::fs::remove_dir_all(dir);
}

/// "hides the full path by default".
#[test]
fn the_full_path_is_hidden_by_default() {
    let mut build = new_build();
    let mut export = PlannerExport::new(&build);
    assert!(!export.show_path);
    let shown = format!("Save location: {}", paths::display_path(&export.path));
    let texts = shown_texts(&mut export, &mut build);
    assert!(texts.contains(&shown), "{texts:?}");
    assert!(!texts.contains(&export.path));
    export.show_path = true;
    let texts = shown_texts(&mut export, &mut build);
    assert!(!texts.contains(&shown));
    assert!(texts.contains(&export.path), "{texts:?}");
}
