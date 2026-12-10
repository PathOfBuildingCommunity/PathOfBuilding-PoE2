//! The skill detail header of the Calcs view (`LayoutCalcsSkillControls` and
//! `DrawCalcsSkillHeader`): each build's CALCS skill selectors side by side, then their
//! buff, combat buff and curse lists.

use eframe::egui::{Color32, Rect, Ui, UiBuilder, pos2, vec2};
use pob_calc::model::{Env, TableExt};
use pob_core::Value;

use crate::build::state::BuildState;
use crate::format::{ColorCode, colored_job};
use crate::tabs::calcs::controls::{COMPARE_GROUP_LIST_MAX, EditBuffers, control_ui};
use crate::tabs::calcs::query::output_value;
use crate::tabs::calcs::sections::Control;
use crate::tabs::calcs::selectors::{Action, Selectors, selectors};
use crate::tabs::calcs::view::font;

const ROW_HEIGHT: f32 = 22.0;
const CONTROL_X: f32 = 120.0;
const SEPARATOR: Color32 = Color32::from_gray(102);

/// The rows of selectors: label, control and whether the row is kept when the control is
/// hidden. The skill part and mine count rows are not shown, as in the Lua.
const CONTROL_ROWS: [(&str, Control, bool); 9] = [
    ("Socket Group", Control::MainSocketGroup, true),
    ("Active Skill", Control::MainSkill, false),
    ("Stat Set", Control::StatSet, false),
    ("Stages", Control::StageCount, false),
    ("Show Minion Stats", Control::ShowMinion, false),
    ("Minion", Control::Minion, false),
    ("Minion Skill", Control::MinionSkill, false),
    ("Minion Skill Stat Set", Control::MinionSkillStatSet, false),
    ("Calc Mode", Control::Mode, true),
];

/// The info lines: label, output key and the breakdown shown on hover.
const INFO_LINES: [(&str, &str, Option<&str>); 3] =
    [("Aura/Buff Skills", "BuffList", Some("SkillBuffs")), ("Combat Buffs", "CombatList", None), ("Curses/Debuffs", "CurseList", Some("SkillDebuffs"))];

/// One build's column of the header.
pub struct HeaderSide<'a> {
    pub build: &'a BuildState,
    pub env: &'a Env,
    pub name: &'a str,
    pub colour: ColorCode,
}

/// A hovered info line with a breakdown: the side (0 primary, 1 compare), the breakdown
/// name and the line's rectangle.
pub type InfoHover = (usize, &'static str, Rect);

pub struct Header {
    pub height: f32,
    /// The selector changes of each side.
    pub actions: [Vec<Action>; 2],
    pub hover: Option<InfoHover>,
}

/// Draws the header at the top of `view`.
pub fn show(ui: &mut Ui, view: Rect, sides: [&HeaderSide; 2], edits: &mut [EditBuffers; 2]) -> Header {
    let col_width = ((view.width() - 20.0) / 2.0).floor();
    let left = view.min.x + 4.0;
    let xs = [left, left + col_width + 12.0];
    let top = view.min.y + 4.0;
    let mut actions: [Vec<Action>; 2] = Default::default();
    let mut bottom = top;
    for (i, (side, edits)) in sides.iter().zip(edits.iter_mut()).enumerate() {
        let column = Rect::from_min_size(pos2(xs[i], top), vec2(col_width, view.height()));
        let (end, side_actions) = selector_column(ui, column, side, edits, i);
        bottom = bottom.max(end);
        actions[i] = side_actions;
    }
    let (end, hover) = info_lines(ui, bottom + 2.0, xs, col_width, view.max.x, sides);
    let height = end + 4.0 - view.min.y;
    ui.painter().rect_filled(Rect::from_min_size(pos2(view.min.x + 2.0, view.min.y + height - 2.0), vec2(view.width() - 4.0, 2.0)), 0.0, SEPARATOR);
    Header { height, actions, hover }
}

/// The build name and its selectors; returns the bottom of the column and the changes made.
fn selector_column(ui: &mut Ui, column: Rect, side: &HeaderSide, edits: &mut EditBuffers, index: usize) -> (f32, Vec<Action>) {
    let show_minion = shows_minion(side.build);
    let mode = side.build.calc.calcs_input.borrow().opt_str("misc_buffMode").unwrap_or("").to_string();
    let sel = selectors(side.build, show_minion);
    let mut child = ui.new_child(UiBuilder::new().id_salt(("compare_calcs_selectors", index)).max_rect(column));
    child.set_clip_rect(column.intersect(ui.clip_rect()));
    let painter = child.painter().clone();
    let name = format!("{}{}", side.colour.escape(), side.name);
    painter.galley(pos2(column.min.x, column.min.y + 2.0), painter.layout_job(colored_job(&name, font(18.0), Color32::WHITE)), Color32::WHITE);
    let mut y = column.min.y + ROW_HEIGHT;
    let mut actions = Vec::new();
    for (label, control, always) in CONTROL_ROWS {
        let shown = control_shown(control, &sel);
        if shown {
            painter.galley(pos2(column.min.x, y + 2.0), painter.layout_job(colored_job(&format!("^7{label}:"), font(14.0), Color32::WHITE)), Color32::WHITE);
            let cell = Rect::from_min_size(pos2(column.min.x + CONTROL_X - 4.0, y + 1.0), vec2(column.width() - CONTROL_X, 20.0));
            actions.extend(control_ui(&mut child, control, cell, &sel, &mode, show_minion, edits, Some(COMPARE_GROUP_LIST_MAX)));
        }
        if shown || always {
            y += ROW_HEIGHT;
        }
    }
    (y, actions)
}

fn control_shown(control: Control, sel: &Selectors) -> bool {
    match control {
        Control::MainSocketGroup | Control::Mode => true,
        Control::MainSkill => sel.main_skill.is_some(),
        Control::StatSet => sel.stat_set.is_some(),
        Control::StageCount => sel.stage_count.is_some(),
        Control::ShowMinion | Control::Minion => sel.minion.is_some(),
        Control::MinionSkill => sel.minion_skill.is_some(),
        Control::MinionSkillStatSet => sel.minion_skill_stat_set.is_some(),
        _ => false,
    }
}

/// The wrapped buff and curse lists of both builds from `top`; returns their bottom and the
/// hovered line with a breakdown, which is highlighted.
fn info_lines(ui: &Ui, top: f32, xs: [f32; 2], col_width: f32, right: f32, sides: [&HeaderSide; 2]) -> (f32, Option<InfoHover>) {
    let painter = ui.painter();
    let pointer = ui.input(|i| i.pointer.hover_pos());
    let mut y = top;
    let mut hover = None;
    for (label, key, breakdown) in INFO_LINES {
        let galleys = sides.map(|side| match output_value(&side.env.player, key) {
            Value::Str(s) if !s.is_empty() => {
                let mut job = colored_job(&format!("^7{label}: {s}"), font(14.0), Color32::WHITE);
                job.wrap.max_width = col_width - 8.0;
                Some(painter.layout_job(job))
            }
            _ => None,
        });
        if galleys.iter().all(Option::is_none) {
            continue;
        }
        let heights = galleys.each_ref().map(|g| g.as_ref().map_or(0.0, |g| g.size().y));
        let row_height = heights[0].max(heights[1]).max(18.0);
        for (i, galley) in galleys.into_iter().enumerate() {
            let Some(galley) = galley else { continue };
            let end = if i == 0 { xs[1] } else { right };
            let area = Rect::from_min_max(pos2(xs[i], y), pos2(end, y + heights[i]));
            if let Some(name) = breakdown
                && pointer.is_some_and(|p| area.contains(p) && ui.clip_rect().contains(p))
            {
                let highlight = Rect::from_min_size(area.min, vec2(col_width, heights[i]));
                painter.rect_filled(highlight, 0.0, Color32::from_rgb(38, 64, 38));
                hover = Some((i, name, highlight));
            }
            painter.galley(pos2(xs[i], y + 1.0), galley, Color32::WHITE);
        }
        y += row_height;
    }
    (y, hover)
}

/// Whether `build` shows its minion (`calcsTab.input.showMinion`).
pub fn shows_minion(build: &BuildState) -> bool {
    build.calc.calcs_input.borrow().flag("showMinion")
}
