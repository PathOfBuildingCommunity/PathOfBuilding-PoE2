//! The Skills view of the Compare tab (`CompareTab:DrawSkills`): socket groups of both
//! builds paired by gem overlap, their gems aligned so shared gems line up, and the gems a
//! hovered gem supports (or is supported by) highlighted.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::rc::Rc;

use eframe::egui::{self, Color32, FontId, Rect, Sense, Ui, pos2, vec2};
use pob_calc::model::{GemInstance, GemRef, GroupRef};
use pob_core::Value;

use super::ViewContext;
use crate::format::{ColorCode, colored_job};

const LINE_HEIGHT: f32 = 18.0;
const GEM_FONT: f32 = 16.0;
const HEADER_FONT: f32 = 18.0;
const HEADER_HEIGHT: f32 = 24.0;
const COL_GAP: f32 = 48.0;
const TEXT_X: f32 = 10.0;
const HIGHLIGHT: Color32 = Color32::from_rgba_unmultiplied_const(84, 255, 84, 64);

#[derive(Default)]
pub struct SkillsView {}

/// Where a gem line sits in the aligned lists of a group pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Common,
    /// Only in this side's group: "+ name".
    Additional,
    /// Only in the other side's group: "- name".
    Missing,
}

/// One line of an aligned gem list; `gem` indexes the group's gem list (none for missing).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlignedGem {
    pub gem: Option<usize>,
    pub name: String,
    pub status: Status,
}

/// A drawn gem, for hover hit-testing: its side, group, gem and screen rectangle.
struct GemHit {
    side: usize,
    group: usize,
    gem: GemRef,
    rect: Rect,
}

/// One side of a group pair, ready to draw.
struct Column {
    group: Option<usize>,
    header: Option<String>,
    lines: Vec<(String, Option<GemRef>)>,
}

impl SkillsView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut ViewContext) {
        let rect = ui.max_rect();
        let groups = [cx.primary.calc.socket_groups(), cx.entry.state.calc.socket_groups()];
        let names: Vec<Vec<Vec<String>>> = groups.iter().map(|list| list.iter().map(group_names).collect()).collect();
        let rows: Vec<[Column; 2]> = match_groups(&names[0], &names[1])
            .into_iter()
            .map(|(p, c)| {
                let empty = Vec::new();
                let (pn, cn) = (p.map_or(&empty, |i| &names[0][i]), c.map_or(&empty, |i| &names[1][i]));
                let (pa, ca) = align_gems(p.map(|_| pn.as_slice()), c.map(|_| cn.as_slice()));
                [column(&groups[0], p, &pa), column(&groups[1], c, &ca)]
            })
            .collect();
        let primary_header = format!("{}{}", ColorCode::Positive.escape(), cx.primary_name);
        let compare_header = format!("{}{}", ColorCode::Warning.escape(), cx.entry.label);
        let width = |text: &str, size: f32| ui.fonts_mut(|f| f.layout_job(colored_job(text, FontId::proportional(size), Color32::WHITE)).size().x);
        let mut max_primary = 10.0 + width(&primary_header, HEADER_FONT);
        for [p, _] in &rows {
            if let Some(h) = &p.header {
                max_primary = f32::max(max_primary, TEXT_X + width(&format!("^7{h}"), HEADER_FONT));
            }
            for (line, _) in &p.lines {
                max_primary = f32::max(max_primary, TEXT_X + width(line, GEM_FONT));
            }
        }
        let col_width = max_primary + COL_GAP;
        let gem_width = col_width - (TEXT_X + 10.0);

        let header = Rect::from_min_size(rect.min, vec2(rect.width(), HEADER_HEIGHT));
        let painter = ui.painter_at(header);
        let draw = |painter: &egui::Painter, pos: egui::Pos2, text: &str, size: f32| {
            let galley = painter.layout_job(colored_job(text, FontId::proportional(size), Color32::WHITE));
            painter.galley(pos, galley, Color32::WHITE);
        };
        draw(&painter, header.min + vec2(10.0, 4.0), &primary_header, HEADER_FONT);
        draw(&painter, header.min + vec2(col_width + 10.0, 4.0), &compare_header, HEADER_FONT);
        ui.painter().rect_filled(Rect::from_min_size(pos2(rect.min.x + 4.0, header.max.y), vec2(rect.width() - 8.0, 2.0)), 0.0, Color32::from_gray(128));

        let body = Rect::from_min_max(pos2(rect.min.x, header.max.y + 2.0), rect.max);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body));
        egui::ScrollArea::both().id_salt("compare_skills").auto_shrink([false, false]).show(&mut child, |ui| {
            let height: f32 = rows.iter().enumerate().map(|(i, [p, c])| row_height(p, c) + if i > 0 { 2.0 } else { 0.0 }).sum::<f32>() + 8.0;
            let (area, _) = ui.allocate_exact_size(vec2((col_width * 2.0).max(ui.available_width()), height), Sense::hover());
            let painter = ui.painter_at(area);
            let hits = layout_hits(&rows, area, col_width, gem_width);
            let pointer = ui.input(|i| i.pointer.hover_pos()).filter(|p| ui.clip_rect().contains(*p));
            let highlight = pointer.map(|p| highlighted(&hits, p)).unwrap_or_default();
            let mut y = area.min.y + 4.0;
            for (i, [p, c]) in rows.iter().enumerate() {
                if i > 0 {
                    painter.rect_filled(Rect::from_min_size(pos2(ui.clip_rect().min.x, y), vec2(ui.clip_rect().width(), 1.0)), 0.0, Color32::from_gray(77));
                    y += 2.0;
                }
                for (side, col) in [p, c].into_iter().enumerate() {
                    let x = area.min.x + side as f32 * col_width + TEXT_X;
                    if let Some(h) = &col.header {
                        draw(&painter, pos2(x, y), &format!("^7{h}"), HEADER_FONT);
                    }
                    for (n, (line, gem)) in col.lines.iter().enumerate() {
                        let line_y = y + LINE_HEIGHT * (n + 1) as f32;
                        if gem.as_ref().is_some_and(|g| highlight.iter().any(|h| Rc::ptr_eq(h, g))) {
                            painter.rect_filled(Rect::from_min_size(pos2(x, line_y), vec2(gem_width, LINE_HEIGHT)), 0.0, HIGHLIGHT);
                        }
                        draw(&painter, pos2(x, line_y + 1.0), line, GEM_FONT);
                    }
                }
                y += row_height(p, c);
            }
        });
        ui.allocate_rect(rect, Sense::hover());
    }
}

/// The groups paired greedily by Jaccard similarity of their gem names, best pairs first,
/// then the unpaired groups of each side.
pub fn match_groups(primary: &[Vec<String>], compare: &[Vec<String>]) -> Vec<(Option<usize>, Option<usize>)> {
    let sets: [Vec<BTreeSet<&str>>; 2] = [primary, compare].map(|groups| groups.iter().map(|g| g.iter().map(String::as_str).collect()).collect());
    let mut scores = Vec::new();
    for (p, pset) in sets[0].iter().enumerate() {
        for (c, cset) in sets[1].iter().enumerate() {
            let score = similarity(pset, cset);
            if score > 0.0 {
                scores.push((p, c, score));
            }
        }
    }
    scores.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(Ordering::Equal));
    let mut used = [vec![false; primary.len()], vec![false; compare.len()]];
    let mut pairs = Vec::new();
    for (p, c, _) in scores {
        if used[0][p] || used[1][c] {
            continue;
        }
        used[0][p] = true;
        used[1][c] = true;
        pairs.push((Some(p), Some(c)));
    }
    pairs.extend((0..primary.len()).filter(|i| !used[0][*i]).map(|i| (Some(i), None)));
    pairs.extend((0..compare.len()).filter(|i| !used[1][*i]).map(|i| (None, Some(i))));
    pairs
}

fn similarity(a: &BTreeSet<&str>, b: &BTreeSet<&str>) -> f64 {
    let union = a.union(b).count();
    if union == 0 {
        return 0.0;
    }
    a.intersection(b).count() as f64 / union as f64
}

/// `buildAlignedGemLists`: shared gems first in the primary group's order, then each side's
/// own gems in order, then (when both groups exist) the other side's gems as missing, sorted.
pub fn align_gems(primary: Option<&[String]>, compare: Option<&[String]>) -> (Vec<AlignedGem>, Vec<AlignedGem>) {
    let pset: BTreeSet<&str> = primary.into_iter().flatten().map(String::as_str).collect();
    let cset: BTreeSet<&str> = compare.into_iter().flatten().map(String::as_str).collect();
    let (mut pout, mut cout) = (Vec::new(), Vec::new());
    let mut emitted = BTreeSet::new();
    for (i, name) in primary.into_iter().flatten().enumerate() {
        if !cset.contains(name.as_str()) || !emitted.insert(name.as_str()) {
            continue;
        }
        let compare_gem = compare.into_iter().flatten().position(|n| n == name);
        pout.push(AlignedGem { gem: Some(i), name: name.clone(), status: Status::Common });
        cout.push(AlignedGem { gem: compare_gem, name: name.clone(), status: Status::Common });
    }
    let own = |names: Option<&[String]>, other: &BTreeSet<&str>| -> Vec<AlignedGem> {
        names
            .into_iter()
            .flatten()
            .enumerate()
            .filter(|(_, n)| !other.contains(n.as_str()))
            .map(|(i, n)| AlignedGem { gem: Some(i), name: n.clone(), status: Status::Additional })
            .collect()
    };
    pout.extend(own(primary, &cset));
    cout.extend(own(compare, &pset));
    if primary.is_some() && compare.is_some() {
        let missing = |from: &BTreeSet<&str>, other: &BTreeSet<&str>| -> Vec<AlignedGem> {
            from.difference(other).map(|n| AlignedGem { gem: None, name: n.to_string(), status: Status::Missing }).collect()
        };
        pout.extend(missing(&cset, &pset));
        cout.extend(missing(&pset, &cset));
    }
    (pout, cout)
}

/// `gem.grantedEffect.name or gem.nameSpec` for each gem of the group.
fn group_names(group: &GroupRef) -> Vec<String> {
    group.borrow().gem_list.iter().map(|g| gem_name(&g.borrow())).collect()
}

fn gem_name(gem: &GemInstance) -> String {
    gem.granted_effect.map_or_else(|| gem.name_spec.clone(), |e| e.name.clone())
}

fn column(groups: &[GroupRef], index: Option<usize>, aligned: &[AlignedGem]) -> Column {
    let Some(group) = index.and_then(|i| groups.get(i)) else { return Column { group: None, header: None, lines: Vec::new() } };
    let g = group.borrow();
    let mut header = g.display_label.clone().or_else(|| g.label.clone()).unwrap_or_else(|| format!("Group {}", index.unwrap_or(0) + 1));
    if let Some(slot) = &g.slot {
        header = format!("{header} ({slot})");
    }
    let lines = aligned
        .iter()
        .map(|a| {
            let gem = a.gem.and_then(|i| g.gem_list.get(i)).cloned();
            let text = match (&a.status, &gem) {
                (Status::Missing, _) => format!("{}- {}^7", ColorCode::Negative.escape(), a.name),
                (_, Some(gem)) => gem_line(&gem.borrow(), a.status == Status::Additional),
                (_, None) => String::new(),
            };
            (text, gem)
        })
        .collect();
    Column { group: index, header: Some(header), lines }
}

/// `buildGemDisplayString`: the gem in its colour with level and quality.
fn gem_line(gem: &GemInstance, additional: bool) -> String {
    let prefix = if additional { format!("{}+ ", ColorCode::Positive.escape()) } else { String::new() };
    let color = if gem.color.is_empty() { ColorCode::Gem.escape() } else { gem.color.as_str() };
    let name = gem.granted_effect.map_or_else(|| if gem.name_spec.is_empty() { "?".into() } else { gem.name_spec.clone() }, |e| e.name.clone());
    format!("{prefix}{color}{name}^7{}", level_quality(gem))
}

/// `getGemLevelQualityString`: " level/quality", or " quality" for supports.
fn level_quality(gem: &GemInstance) -> String {
    let support = gem.effect().is_some_and(|e| e.support);
    let num = |v: f64| Value::Num(v).to_lua_string();
    let level = if support { String::new() } else { format!(" {}", num(gem.level)) };
    format!("{level}{}{}", if support { " " } else { "/" }, num(gem.quality))
}

fn row_height(p: &Column, c: &Column) -> f32 {
    LINE_HEIGHT * (1 + p.lines.len().max(c.lines.len())) as f32 + 6.0
}

/// Every drawn gem with its rectangle, for hit-testing before the draw pass.
fn layout_hits(rows: &[[Column; 2]], area: Rect, col_width: f32, gem_width: f32) -> Vec<GemHit> {
    let mut hits = Vec::new();
    let mut y = area.min.y + 4.0;
    for (i, [p, c]) in rows.iter().enumerate() {
        if i > 0 {
            y += 2.0;
        }
        for (side, col) in [p, c].into_iter().enumerate() {
            let x = area.min.x + side as f32 * col_width + TEXT_X;
            for (n, (_, gem)) in col.lines.iter().enumerate() {
                let (Some(gem), Some(group)) = (gem, col.group) else { continue };
                let rect = Rect::from_min_size(pos2(x, y + LINE_HEIGHT * (n + 1) as f32), vec2(gem_width, LINE_HEIGHT));
                hits.push(GemHit { side, group, gem: gem.clone(), rect });
            }
        }
        y += row_height(p, c);
    }
    hits
}

/// The hovered gem and the gems of its group it supports or is supported by; nothing when
/// it links to no other gem.
fn highlighted(hits: &[GemHit], pointer: egui::Pos2) -> Vec<GemRef> {
    let Some(hover) = hits.iter().find(|h| h.rect.contains(pointer)) else { return Vec::new() };
    let mut set = vec![hover.gem.clone()];
    for hit in hits.iter().filter(|h| h.side == hover.side && h.group == hover.group && !Rc::ptr_eq(&h.gem, &hover.gem)) {
        if supports(&hover.gem, &hit.gem) || supports(&hit.gem, &hover.gem) {
            set.push(hit.gem.clone());
        }
    }
    if set.len() <= 1 { Vec::new() } else { set }
}

/// `checkSupporting`: `a` is a support gem (or has a support secondary effect) and its
/// support effect lists the active gem `b`.
fn supports(a: &GemRef, b: &GemRef) -> bool {
    let (ga, gb) = (a.borrow(), b.borrow());
    let (Some(da), Some(db)) = (ga.gem_data, gb.gem_data) else { return false };
    let data = pob_data::global();
    let b_active = data.gem_effect(db).is_some_and(|e| !e.support);
    let a_support = data.gem_effect(da).is_some_and(|e| e.support) || da.secondary_granted_effect_id.as_deref().and_then(|id| data.skill(id)).is_some_and(|e| e.support);
    a_support && b_active && ga.support_effect().is_some_and(|s| s.is_supporting(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn groups_pair_by_overlap_then_unmatched() {
        let primary = vec![names(&["Spark", "Lightning Penetration"]), names(&["Raise Shield"]), names(&["Frost Bomb"])];
        let compare = vec![names(&["Raise Shield", "Fortify"]), names(&["Spark", "Lightning Penetration", "Pierce"]), names(&["Arc"])];
        let pairs = match_groups(&primary, &compare);
        assert_eq!(pairs, vec![(Some(0), Some(1)), (Some(1), Some(0)), (Some(2), None), (None, Some(2))]);
    }

    #[test]
    fn gems_align_common_additional_missing() {
        let p = names(&["Spark", "Ignite", "Pierce"]);
        let c = names(&["Arc", "Pierce", "Spark", "Chain"]);
        let (pa, ca) = align_gems(Some(&p), Some(&c));
        let view = |list: &[AlignedGem]| list.iter().map(|a| (a.name.clone(), a.status, a.gem)).collect::<Vec<_>>();
        assert_eq!(
            view(&pa),
            vec![
                ("Spark".into(), Status::Common, Some(0)),
                ("Pierce".into(), Status::Common, Some(2)),
                ("Ignite".into(), Status::Additional, Some(1)),
                ("Arc".into(), Status::Missing, None),
                ("Chain".into(), Status::Missing, None),
            ]
        );
        assert_eq!(
            view(&ca),
            vec![
                ("Spark".into(), Status::Common, Some(2)),
                ("Pierce".into(), Status::Common, Some(1)),
                ("Arc".into(), Status::Additional, Some(0)),
                ("Chain".into(), Status::Additional, Some(3)),
                ("Ignite".into(), Status::Missing, None),
            ]
        );
    }

    #[test]
    fn unmatched_group_lists_only_its_gems() {
        let p = names(&["Spark"]);
        let (pa, ca) = align_gems(Some(&p), None);
        assert_eq!(pa, vec![AlignedGem { gem: Some(0), name: "Spark".into(), status: Status::Additional }]);
        assert!(ca.is_empty());
    }
}
