//! `spec/System/TestCalcSectionOverlay_spec.lua`: pinning and unpinning a cell breakdown.

use super::CalcsTab;
use super::sections::SECTIONS;
use super::view::CellId;
use crate::build::state::BuildState;

#[test]
fn unpins_a_stat_breakdown_when_its_cell_is_clicked_again() {
    let (build, mut tab) = calcs_tab();
    let env = tab.env.clone().expect("calculated");
    let cell = shown_cells(&mut tab, &build)[0];

    tab.set_display(cell, true, &build, &env);
    assert_eq!(tab.display, Some(cell));
    assert!(tab.pinned);

    tab.set_display(cell, true, &build, &env);
    assert_eq!(tab.display, None);
    assert!(!tab.pinned);
}

/// Hovering a popped-out pane's cell (`SetOverlayDisplayStat`) keeps another pane's pinned
/// breakdown, so the overlay anchors no popup of its own.
#[test]
fn does_not_attach_another_panes_pinned_breakdown_to_a_hovered_overlay() {
    let (build, mut tab) = calcs_tab();
    let env = tab.env.clone().expect("calculated");
    let cells = shown_cells(&mut tab, &build);
    let pinned = cells[0];
    let hovered = *cells.iter().find(|c| c.section != pinned.section).expect("a cell in another section");

    tab.set_display(pinned, true, &build, &env);
    tab.overlays.toggle(hovered.section, Default::default());
    tab.set_display(hovered, false, &build, &env);

    assert_eq!(tab.display, Some(pinned));
    assert!(tab.pinned);
}

fn calcs_tab() -> (BuildState, CalcsTab) {
    let build = BuildState::new_build(Some(90.0), 0.0).expect("new build");
    let mut tab = CalcsTab::new(&build);
    tab.refresh(&build);
    (build, tab)
}

/// Cells with a format whose breakdown popup has content, in section order.
fn shown_cells(tab: &mut CalcsTab, build: &BuildState) -> Vec<CellId> {
    let env = tab.env.clone().expect("calculated");
    let cells: Vec<CellId> = all_cells()
        .filter(|&cell| {
            if cell.cell().is_none_or(|c| c.format.is_none()) {
                return false;
            }
            tab.build_popup(cell, build, &env);
            let shown = tab.popup.is_some();
            tab.clear_display();
            shown
        })
        .collect();
    assert!(cells.len() > 1, "cells with a breakdown: {cells:?}");
    cells
}

fn all_cells() -> impl Iterator<Item = CellId> {
    SECTIONS.iter().enumerate().flat_map(|(section, s)| {
        s.subs.iter().enumerate().flat_map(move |(sub, sb)| {
            sb.rows.iter().enumerate().flat_map(move |(row, r)| (0..r.cells.len()).map(move |col| CellId { section, sub, row, col }))
        })
    })
}
