//! Option tooltips: the option's own text (static, or computed from the build), the
//! "already active" sources, the invalid-option warning and the stat differences of
//! changing the value.

use std::sync::OnceLock;

use eframe::egui::{Color32, FontId, Ui};
use pob_build::config::{ConfigOption, ConfigValue, Gate, OptionKind};
use pob_core::Value;
use pob_core::lua_fmt::num_to_string;

use super::visibility::RowState;
use crate::build::state::BuildState;
use crate::format::{ColorCode, colored_job};

pub enum Line {
    Text(String),
    Separator,
}

/// `control.tooltipText`: the joined tooltip functions of an option. `sources` is the
/// result of `GetConditionSources` for check options.
pub fn option_text(row: &ConfigOption, build: &BuildState, sources: Option<&str>) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if let Some(text) = dynamic_tooltip(row, build).or_else(|| row.tooltip.clone()) {
        parts.push(text);
    }
    if let Some(sources) = sources {
        parts.push(format!("{}Already active from: {sources}", ColorCode::Tip.escape()));
    }
    if let Some(nodes) = row.gate(Gate::Node) {
        let spec = build.spec();
        for id in nodes {
            let name = id.parse().ok().and_then(|id| spec.node(id)).map(|n| n.dn().to_string()).unwrap_or_default();
            parts.push(format!("This option is specific to '{name}'."));
        }
    }
    (!parts.is_empty()).then(|| parts.join("\n"))
}

/// The tooltip of an option row before any stat comparison. `value` is the list entry
/// the tooltip is for (the hovered entry of an open list, else the selected one).
pub fn option_lines(row: &ConfigOption, build: &BuildState, sources: Option<&str>, value: Option<&ConfigValue>) -> Vec<Line> {
    let mut lines = Vec::new();
    if row.var.as_deref() == Some("presetBossSkills") {
        lines.push(Line::Text(boss_skills_tooltip(value)));
    } else if let Some(text) = option_text(row, build, sources).filter(|t| !t.is_empty()) {
        lines.push(Line::Text(text));
    }
    lines
}

/// The warning shown instead of stat differences for an option kept only for its value.
pub fn invalid_line(state: RowState) -> Option<Line> {
    state.invalid.then(|| {
        Line::Text(format!("{}This config option is conditional with missing source and is invalid.", ColorCode::Negative.escape()))
    })
}

/// Whether changing this option's value shows stat differences (checks and lists only; a
/// number is applied as it is typed).
pub fn compares(row: &ConfigOption, state: RowState) -> bool {
    !row.hide_if_invalid && !state.invalid && matches!(row.kind, Some(OptionKind::Check | OptionKind::List))
}

/// Appends stat differences under a separator, when there are any.
pub fn push_compare(lines: &mut Vec<Line>, compare: Vec<String>) {
    if compare.is_empty() {
        return;
    }
    lines.push(Line::Separator);
    lines.extend(compare.into_iter().map(Line::Text));
}

pub fn show(ui: &mut Ui, lines: &[Line]) {
    ui.set_max_width(700.0);
    for line in lines {
        match line {
            Line::Separator => {
                ui.separator();
            }
            Line::Text(text) => {
                for part in text.split('\n') {
                    ui.label(colored_job(part, FontId::proportional(13.0), Color32::WHITE));
                }
            }
        }
    }
}

/// Tooltips computed from the build (`LowLifeTooltip`, `FullLifeTooltip`).
fn dynamic_tooltip(row: &ConfigOption, build: &BuildState) -> Option<String> {
    let output = &build.stats.player.output;
    let percent = |key: &str| output.get(key).and_then(Value::as_num).map(num_to_string).unwrap_or_else(|| "nil".into());
    match row.var.as_deref()? {
        "conditionLowLife" => {
            let reserved = output.get("LowLifePercentage").and_then(Value::as_num).map(|p| num_to_string(100.0 - p));
            Some(format!(
                "You will automatically be considered to be on Low ^xE05030Life ^7if you have at least {}% ^xE05030Life ^7reserved\nbut you can use this option to force it if necessary.",
                reserved.unwrap_or_else(|| "nil".into())
            ))
        }
        "conditionFullLife" => Some(format!(
            "You can be considered to be on Full ^xE05030Life ^7if you have at least {}% ^xE05030Life ^7left.\nYou will automatically be considered to be on Full ^xE05030Life ^7if you have Chaos Inoculation,\nbut you can use this option to force it if necessary.",
            percent("FullLifePercentage")
        )),
        _ => None,
    }
}

/// `bossSkillsTooltip`.
fn boss_skills_tooltip(value: Option<&ConfigValue>) -> String {
    let mut text = String::from(
        "^7Used to fill in defaults for specific boss skills if the boss config is not set\n\nBosses' damage is modified by roll range configuration, defaulted at a 70% roll, at the normal monster level for your character level (capped at 85)\nFill in the exact damage numbers if more precision is needed",
    );
    let name = value.map(ConfigValue::str).unwrap_or("None");
    if name != "None" {
        let tip = boss_skills().get(name).and_then(|s| s.get("tooltip")).and_then(|t| t.as_str()).unwrap_or_default();
        text.push_str(&format!("\n\n^7{name}: {tip}"));
    }
    text
}

/// `data.bossSkills`.
fn boss_skills() -> &'static serde_json::Value {
    static SKILLS: OnceLock<serde_json::Value> = OnceLock::new();
    SKILLS.get_or_init(|| {
        let path = pob_data::global().dir.join("boss_skills.json");
        let all: serde_json::Value = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        all.get("bossSkills").cloned().unwrap_or_default()
    })
}
