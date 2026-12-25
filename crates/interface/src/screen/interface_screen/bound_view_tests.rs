use super::*;

fn one_viewport(id: i64) -> ScreenAreaTree {
    ScreenAreaTree::Area { id, editor: ScreenEditor::Viewport }
}

fn shown_layout() -> (InterfaceScreen, i64) {
    let mut screen = InterfaceScreen::new(1280.0, 773.0, 2.0);

    assert!(screen.show("layout", Some(one_viewport(1))));

    let area = screen.shown_screen().and_then(|state| state.areas().first()).map(|area| area.id);

    (screen, area.expect("the shown layout holds the viewport area it was given"))
}

#[test]
fn rebinding_an_area_leaves_the_view_it_replaced_unreferenced() {
    let (mut screen, area) = shown_layout();

    assert!(screen.bind_view(area, 1));
    assert!(screen.bound_views().contains(&1));

    assert!(screen.bind_view(area, 2));

    let bound = screen.bound_views();

    assert!(!bound.contains(&1), "the replaced view is still referenced, so nothing would release it");
    assert!(bound.contains(&2));
}

#[test]
fn a_view_bound_in_a_workspace_that_is_not_shown_stays_referenced() {
    let (mut screen, area) = shown_layout();

    assert!(screen.bind_view(area, 7));

    assert!(screen.show("sculpting", Some(one_viewport(2))));

    assert!(screen.bound_views().contains(&7), "another workspace's view must not be released while it holds an area");
}
