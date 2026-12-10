//! Running the calculator in "MAIN" mode, as the Lua `build.calcsTab.mainOutput`.

use anyhow::{Context, Result, anyhow, bail};
use pob_build::BuildDocument;
use pob_build::skills::SocketGroup;
use pob_calc::calcs::{build_output, wipe_global_cache};
use pob_calc::model::Mode;
use pob_core::Value;
use serde_json::{Map, Value as Json};

/// The numeric and boolean entries of the player output; non-finite numbers are left out,
/// as JSON has no way to write them.
pub fn main_output(doc: &BuildDocument) -> Result<Map<String, Json>> {
    let build = pob_engine::load_build(&doc.save()).context("loading the build")?;
    pob_engine::party::install_from_doc(&build, &doc.party);
    wipe_global_cache();
    let env = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| build_output(&build, Mode::Main)))
        .map_err(|e| anyhow!("calculation failed: {}", panic_message(&e)))?;
    let output = env.player.output();
    let output = output.borrow();
    let mut out = Map::new();
    for (key, value) in output.values() {
        let json = match value {
            Value::Bool(b) => Json::Bool(*b),
            Value::Num(n) if n.is_finite() => serde_json::Number::from_f64(*n).map_or(Json::Null, Json::Number),
            _ => continue,
        };
        out.insert(key.clone(), json);
    }
    Ok(out)
}

/// Picks the main socket group, and optionally its active skill, from `GROUP[:SKILL]`. A group
/// is a 1-based index, or matched by label, then display label, then gem name (case-insensitive).
pub fn select_main_skill(doc: &mut BuildDocument, selector: &str) -> Result<()> {
    let (group_part, skill_part) = match selector.rsplit_once(':') {
        Some((g, s)) if s.trim().parse::<usize>().is_ok() => (g.trim(), Some(s.trim().parse::<usize>()?)),
        _ => (selector.trim(), None),
    };
    let groups = &mut doc.skills.active_mut().socket_groups;
    let index = match group_part.parse::<usize>() {
        Ok(n) if (1..=groups.len()).contains(&n) => n,
        Ok(n) => bail!("socket group {n} does not exist (the build has {})", groups.len()),
        Err(_) => find_group(groups, group_part).ok_or_else(|| anyhow!("no socket group matches `{group_part}`"))?,
    };
    if let Some(skill) = skill_part {
        let group = &mut groups[index - 1];
        if skill == 0 || skill > group.gem_list.len() {
            bail!("socket group {index} has no active skill {skill}");
        }
        group.main_active_skill = Some(skill as f64);
    }
    doc.build.main_socket_group = index as f64;
    Ok(())
}

fn find_group(groups: &[SocketGroup], name: &str) -> Option<usize> {
    let name = name.to_lowercase();
    let is = |text: &str| text.to_lowercase() == name;
    let by_label = groups.iter().position(|g| g.label.as_deref().is_some_and(is));
    let by_display = || groups.iter().position(|g| is(&g.compute_display_label()));
    let by_gem = || groups.iter().position(|g| g.gem_list.iter().any(|gem| is(&gem.name_spec)));
    by_label.or_else(by_display).or_else(by_gem).map(|i| i + 1)
}

fn panic_message(e: &Box<dyn std::any::Any + Send>) -> String {
    e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_else(|| "panic".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pob_build::skills::GemInstance;

    fn doc_with_groups() -> BuildDocument {
        let mut doc = BuildDocument::new();
        let groups = &mut doc.skills.active_mut().socket_groups;
        for (label, gem) in [("Main", "Fireball"), ("", "Spark")] {
            let mut group = SocketGroup { label: Some(label.into()), enabled: true, ..Default::default() };
            group.gem_list.push(GemInstance::new(gem, 20.0, 0.0));
            group.gem_list.push(GemInstance::new("Controlled Destruction", 1.0, 0.0));
            groups.push(group);
        }
        doc
    }

    #[test]
    fn selects_by_index_label_and_gem() {
        let mut doc = doc_with_groups();
        select_main_skill(&mut doc, "2").unwrap();
        assert_eq!(doc.build.main_socket_group, 2.0);
        select_main_skill(&mut doc, "main").unwrap();
        assert_eq!(doc.build.main_socket_group, 1.0);
        select_main_skill(&mut doc, "spark:2").unwrap();
        assert_eq!(doc.build.main_socket_group, 2.0);
        assert_eq!(doc.skills.active().socket_groups[1].main_active_skill, Some(2.0));
    }

    #[test]
    fn party_auras_reach_the_player() {
        let mut doc = BuildDocument::new();
        let without = main_output(&doc).unwrap();
        let aura = "Purity of Fire\n50\n10|Skill:PurityOfFire|FireResist|BASE|None|None|type=GlobalEffect/effectType=Aura\n---";
        doc.party.imported_buffs.insert("Aura".into(), aura.into());
        let with = main_output(&doc).unwrap();
        let fire = |out: &Map<String, Json>| out["FireResist"].as_f64().unwrap();
        assert!(fire(&with) > fire(&without), "{} vs {}", fire(&with), fire(&without));
    }

    #[test]
    fn rejects_unknown_groups() {
        let mut doc = doc_with_groups();
        assert!(select_main_skill(&mut doc, "3").is_err());
        assert!(select_main_skill(&mut doc, "Arc").is_err());
        assert!(select_main_skill(&mut doc, "1:5").is_err());
    }
}
