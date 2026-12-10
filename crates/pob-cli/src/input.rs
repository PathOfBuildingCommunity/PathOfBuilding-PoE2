//! Reading a build from a file, a build code or standard input.

use std::io::Read;
use std::path::Path;

use anyhow::{Context, Result};
use pob_build::BuildDocument;

/// Loads the build named by `source`: `-` reads standard input, an existing path reads that
/// file, anything else is taken as a build code.
pub fn load(source: &str) -> Result<BuildDocument> {
    let text = read_source(source)?;
    parse(&text)
}

/// A build from XML, a PoE API character JSON (`loadBuildFromJSON`) or a build code, told
/// apart by the leading `<` or `{`.
pub fn parse(text: &str) -> Result<BuildDocument> {
    let text = text.trim_start_matches('\u{feff}').trim();
    if text.starts_with('<') {
        return BuildDocument::load(text).context("parsing build XML");
    }
    if text.starts_with('{') {
        return pob_engine::import::load_build_from_json(text).context("importing character JSON");
    }
    BuildDocument::from_code(text).context("decoding build code")
}

fn read_source(source: &str) -> Result<String> {
    if source == "-" {
        let mut text = String::new();
        std::io::stdin().read_to_string(&mut text).context("reading standard input")?;
        return Ok(text);
    }
    let path = Path::new(source);
    if path.is_file() {
        return std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()));
    }
    Ok(source.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_xml_and_codes() {
        let mut doc = BuildDocument::new();
        doc.build.character_level = 42.0;
        let xml = doc.save();
        assert_eq!(parse(&xml).unwrap().build.character_level, 42.0);
        let code = doc.to_code().unwrap();
        assert_eq!(parse(&format!("  {code}\n")).unwrap().build.character_level, 42.0);
        assert_eq!(load(&code).unwrap().build.character_level, 42.0);
    }

    #[test]
    fn imports_character_json() {
        let character = r#"{ "level": 37, "class": "Witch", "equipment": [], "skills": [],
            "passives": { "hashes": [], "specialisations": {}, "skill_overrides": {}, "jewel_data": {}, "quest_stats": [] } }"#;
        let doc = parse(character).unwrap();
        assert_eq!(doc.build.character_level, 37.0);
        assert!(!doc.build.character_level_auto_mode);
        let wrapped = parse(&format!("{{ \"character\": {character} }}")).unwrap();
        assert_eq!(wrapped.build.character_level, 37.0);
        assert!(parse("{ \"level\": ").is_err());
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse("not a build").is_err());
    }
}
