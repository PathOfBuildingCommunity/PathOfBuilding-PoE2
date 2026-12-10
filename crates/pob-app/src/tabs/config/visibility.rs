//! Which config options the tab shows (the `shown` functions `ConfigTab` builds per option):
//! the `if*` gates against the main calculation environment, the search filter, "Show All
//! Configurations", and the options kept visible because they hold a non-default value.

use pob_build::config::{ConfigOption, ConfigTab, ConfigValue, Gate};
use pob_calc::model::Env;
use pob_calc::calc_tools::is_gem_id_same;
use pob_lua_pattern::replace;
use pob_tree::{NodeType, PassiveSpec};

use crate::format::plain_text;
use crate::tabs::tree::search::match_or_pattern;

/// The build state the gates read: `build.calcsTab.mainEnv`, the spec and the config sets.
pub struct GateContext<'a> {
    pub config: &'a ConfigTab,
    /// `None` when the last calculation failed; every gated option is then ineligible.
    pub env: Option<&'a Env>,
    pub spec: &'a PassiveSpec,
}

/// The search box and the "Show All Configurations" toggle.
#[derive(Clone, Debug, Default)]
pub struct Filter {
    /// Lowercased, with Lua pattern characters other than `(`, `)` and `|` escaped.
    pattern: Option<String>,
    pub show_all: bool,
}

impl Filter {
    pub fn new(search: &str, show_all: bool) -> Self {
        let lowered = search.to_lowercase();
        let pattern = lowered.chars().any(|c| !c.is_whitespace()).then(|| replace(&lowered, "[%-%.%+%[%]%$%^%%%?%*]", "%%%0"));
        Self { pattern, show_all }
    }

    pub fn is_searching(&self) -> bool {
        self.pattern.is_some()
    }

    fn matches(&self, row: &ConfigOption) -> bool {
        let Some(pattern) = &self.pattern else { return true };
        let label = plain_text(row.label.as_deref().unwrap_or_default()).to_lowercase();
        match_or_pattern(&label, pattern).unwrap_or(false)
    }

    /// `isShowAllConfig`: build-gated options are shown on request, but not those that
    /// depend on another option or are legacy.
    fn shows_all(&self, row: &ConfigOption) -> bool {
        self.show_all && row.gate(Gate::Option).is_none() && !row.legacy
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowState {
    pub shown: bool,
    /// Kept visible only because it holds a value while its source is missing: the label
    /// turns red and the tooltip says the option is invalid.
    pub invalid: bool,
    /// The input differs from the default (the highlighted border).
    pub changed: bool,
}

/// The visibility of one option row, ignoring section collapse.
pub fn row_state(row: &ConfigOption, ctx: &GateContext, filter: &Filter) -> RowState {
    let matched = filter.matches(row);
    let inner = matched && (filter.shows_all(row) || eligible(row, ctx));
    let changed = row.var.as_deref().is_some_and(|var| is_changed(ctx.config, var));
    if row.hide_if_invalid {
        return RowState { shown: inner, invalid: false, changed };
    }
    let invalid = !inner && changed;
    RowState { shown: matched && (inner || changed), invalid, changed }
}

/// `cur ~= nil and cur ~= GetDefaultState(var, type(cur))`.
pub fn is_changed(config: &ConfigTab, var: &str) -> bool {
    let Some(cur) = config.input(var) else { return false };
    config.default_state(var, Some(cur.lua_type())).as_ref() != Some(cur)
}

/// Every gate of the option passes (each gate passes when one of its names does).
pub fn eligible(row: &ConfigOption, ctx: &GateContext) -> bool {
    let flag_gate = row.gate(Gate::PlayerFlag).map(|n| (n, true)).or_else(|| row.gate(Gate::Flag).map(|n| (n, false)));
    if let Some((names, player_only)) = flag_gate
        && !names.iter().any(|n| main_skill_flag(ctx, n, player_only))
    {
        return false;
    }
    for (gate, names) in &row.gates {
        if matches!(gate, Gate::Flag | Gate::PlayerFlag) {
            continue;
        }
        if !names.iter().any(|name| gate_passes(row, *gate, name, ctx)) {
            return false;
        }
    }
    if !row.if_skill_type.is_empty() {
        let Some(env) = ctx.env else { return false };
        let skills = env.player.active_skills();
        if !row.if_skill_type.iter().any(|t| skills.iter().any(|s| s.has_type(*t))) {
            return false;
        }
    }
    true
}

fn gate_passes(row: &ConfigOption, gate: Gate, name: &str, ctx: &GateContext) -> bool {
    match gate {
        Gate::Option => ctx.config.input(name).is_some_and(lua_truthy),
        Gate::Node => node_gate(ctx, name),
        Gate::MinionFlag => minion_flag(ctx, name),
        Gate::Skill => skill_used(row, ctx, name),
        Gate::SkillFlag | Gate::SkillData | Gate::GemFamily => active_skill_gate(gate, ctx, name),
        _ => implied(row, ctx) || used_by(gate, ctx, name),
    }
}

/// `implyCond`: a set option stays shown while the condition it implies is used.
fn implied(row: &ConfigOption, ctx: &GateContext) -> bool {
    let Some(var) = &row.var else { return false };
    if !ctx.config.input(var).is_some_and(lua_truthy) {
        return false;
    }
    let Some(env) = ctx.env else { return false };
    let used = env.used.borrow();
    let Some(used) = used.as_ref() else { return false };
    row.imply_cond_list.iter().chain(&row.imply_cond).any(|c| used.conditions_used.contains_key(c))
}

fn used_by(gate: Gate, ctx: &GateContext, name: &str) -> bool {
    let Some(env) = ctx.env else { return false };
    let used = env.used.borrow();
    let Some(used) = used.as_ref() else { return false };
    let map = match gate {
        Gate::Cond => &used.conditions_used,
        Gate::MinionCond => &used.minion_conditions_used,
        Gate::EnemyCond => &used.enemy_conditions_used,
        Gate::Mult => &used.multipliers_used,
        Gate::EnemyMult => &used.enemy_multipliers_used,
        Gate::Stat => return used.per_stats_used.contains_key(name) || used.enemy_multipliers_used.contains_key(name),
        Gate::EnemyStat => &used.enemy_per_stats_used,
        Gate::TagType => &used.tag_types_used,
        Gate::Mod => &used.mods_used,
        _ => return false,
    };
    map.contains_key(name)
}

/// `ifNode`: the node is allocated, or it is a keystone added by another source.
fn node_gate(ctx: &GateContext, name: &str) -> bool {
    let Ok(id) = name.parse() else { return false };
    if ctx.spec.alloc_nodes.contains(&id) {
        return true;
    }
    let Some(node) = ctx.spec.node(id).filter(|n| n.node_type() == NodeType::Keystone) else { return false };
    ctx.env.is_some_and(|env| env.perform.borrow().keystones_added.contains(node.dn()))
}

/// `ifFlag` / `ifPlayerFlag`: a flag of the main skill (its skill flags or a flag mod), or
/// of the main minion skill; `ifPlayerFlag` options are hidden while a minion is active.
fn main_skill_flag(ctx: &GateContext, flag: &str, player_only: bool) -> bool {
    let Some(env) = ctx.env else { return false };
    let minion = env.minion();
    if player_only && minion.is_some() {
        return false;
    }
    let has_flag = |skill: Option<pob_calc::model::SkillRef>| {
        skill.is_some_and(|s| s.has_flag(false, flag) || s.skill_mod_list.borrow().as_ref().is_some_and(|l| l.flag(None, &[flag])))
    };
    has_flag(env.player.main_skill()) || minion.is_some_and(|m| has_flag(m.main_skill()))
}

fn minion_flag(ctx: &GateContext, flag: &str) -> bool {
    ctx.env.and_then(Env::minion).is_some_and(|m| m.mod_db().flag(None, &[flag]))
}

/// `ifSkill`: the skill is used by the build; with `includeTransfigured`, any skill sharing
/// its game id counts.
fn skill_used(row: &ConfigOption, ctx: &GateContext, name: &str) -> bool {
    let Some(env) = ctx.env else { return false };
    let used = env.used.borrow();
    let Some(used) = used.as_ref() else { return false };
    if !row.include_transfigured {
        return used.skills_used.contains(name);
    }
    if pob_data::global().game_id_from_gem_name(name).is_none() {
        return false;
    }
    used.skills_used.iter().any(|skill| is_gem_id_same(skill, name))
}

/// `ifSkillFlag`, `ifSkillData` and `ifGemFamily`, checked over the player's active skills.
fn active_skill_gate(gate: Gate, ctx: &GateContext, name: &str) -> bool {
    let Some(env) = ctx.env else { return false };
    env.player.active_skills().iter().any(|skill| match gate {
        Gate::SkillFlag => skill.has_flag(false, name),
        Gate::SkillData => skill.data_flag(name),
        _ => skill.support_list.iter().any(|s| s.gem_data.and_then(|g| g.gem_family.as_deref()) == Some(name)),
    })
}

/// Lua truthiness of an input (only `false` is falsy; absent inputs are `nil`).
fn lua_truthy(v: &ConfigValue) -> bool {
    v.as_bool() != Some(false)
}
