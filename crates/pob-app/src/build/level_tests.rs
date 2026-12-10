use super::BuildScreen;
use super::state::BuildState;

fn screen() -> BuildScreen {
    BuildScreen::new(BuildState::new_build(None, 0.0).expect("new build"))
}

#[test]
fn level_box_follows_a_level_set_outside_it() {
    let mut screen = screen();
    screen.state.doc.build.character_level = 91.0;
    screen.state.doc.build.character_level_auto_mode = false;
    screen.state.rebuild();

    screen.refresh();

    assert_eq!(screen.level_text, "91");
}

#[test]
fn level_box_keeps_text_being_typed() {
    let mut screen = screen();
    screen.state.doc.build.character_level_auto_mode = false;
    screen.level_text.clear();

    screen.refresh();

    assert_eq!(screen.level_text, "");
}
