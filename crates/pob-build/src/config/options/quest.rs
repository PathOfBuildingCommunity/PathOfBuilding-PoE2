//! Config options: quest rewards, one per entry of `data.questRewards`.

use pob_core::Value;

use super::*;
use crate::config::mod_list::add_parsed_mods;

pub(super) fn rows(r: &mut Vec<ConfigOption>) {
    r.push(section("Quest Rewards", 3));
    let rewards = quest_rewards();
    let Some(rewards) = rewards.as_table() else { return };
    for quest in &rewards.seq {
        if quest.get("useConfig") == &Value::Bool(false) {
            continue;
        }
        let field = |k: &str| quest.get(k).to_lua_string();
        let (description, area, info) = (field("Description"), field("Area"), field("Info"));
        let var = format!("quest{description}{area}{info}");
        let label = format!("{description}: {area}");
        let source = format!("Quest:{description}: {area}");
        if quest.get("Stat").truthy() {
            let stat = field("Stat");
            r.push(
                check(&var, &label)
                    .default_state(true)
                    .tooltip(format!("^x88FFFF{info}^7\n{stat}"))
                    .apply(move |_, a| apply_mods_from_string(&source, &stat, a)),
            );
            continue;
        }
        let Some(options) = quest.get("Options").as_table() else { continue };
        let options: Vec<String> = options.seq.iter().map(Value::to_lua_string).collect();
        let mut choices = vec![ch("None", "^1Nothing^7")];
        choices.extend(options.iter().map(|o| ch(o.as_str(), o)));
        r.push(
            list(&var, &label, choices)
                .default_index(1)
                .tooltip(format!("^x88FFFF{info}^7\nOne of the following:\n{}", options.join("\n")))
                .apply(move |v, a| {
                    let val = v.to_lua_string();
                    if val == "None" {
                        return;
                    }
                    apply_mods_from_string(&source, &val, a);
                }),
        );
    }
}

/// Adds the mods of every non-empty line, ignoring lines that do not fully parse.
fn apply_mods_from_string(source: &str, text: &str, a: &ApplyCtx<'_>) {
    for line in pob_lua_pattern::gmatch(text, "[^\r\n]+") {
        let line = line.str(0);
        let stripped = crate::config::mod_list::strip_escapes(&line);
        let stripped = pob_lua_pattern::replace(&stripped, "^[%s?]+", "");
        let stripped = pob_lua_pattern::replace(&stripped, "[%s?]+$", "");
        add_parsed_mods(a.mod_list, a.env, &stripped, source);
    }
}

/// `data.questRewards`.
fn quest_rewards() -> Value {
    let path = pob_data::global().dir.join("quest_rewards.json");
    std::fs::read(&path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_else(|| panic!("reading {}", path.display()))
}
