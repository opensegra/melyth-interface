use super::viewport_navigates::session_with_a_bound_viewport_in;
use melyth_app::detached_layer::DetachedLayer;
use melyth_app::interface_session::InterfaceSession;
use melyth_interface::data_browsers::file_browser_commands::GO_UP;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};

const VIEWPORT_AREA: i64 = 1;
const PROPERTIES_AREA: i64 = 2;
const FILE_BROWSER_AREA: i64 = 3;

fn beside(id: i64, first: ScreenAreaTree, second: ScreenAreaTree) -> ScreenAreaTree {
    ScreenAreaTree::Split { id, direction: SplitDirection::SideBySide, fraction: 0.5, first: Box::new(first), second: Box::new(second) }
}

fn viewport_properties_and_files() -> ScreenAreaTree {
    let viewport = ScreenAreaTree::Area { id: VIEWPORT_AREA, editor: ScreenEditor::Viewport };
    let properties =
        ScreenAreaTree::Area { id: PROPERTIES_AREA, editor: ScreenEditor::Properties { tab: "object".to_owned() } };
    let files = ScreenAreaTree::Area { id: FILE_BROWSER_AREA, editor: ScreenEditor::FileBrowser { assets: false } };

    beside(10, viewport, beside(11, properties, files))
}

fn session_with_a_bound_viewport() -> Option<(InterfaceSession, DetachedLayer)> {
    let (mut session, layer, _) = session_with_a_bound_viewport_in(viewport_properties_and_files())?;

    session.refreshed_reached_areas();

    Some((session, layer))
}

#[test]
fn a_turn_with_no_change_visits_no_area_though_a_file_browser_is_shown() {
    let Some((mut session, _layer)) = session_with_a_bound_viewport() else { return };

    session.refreshed_reached_areas();

    assert!(!session.refreshed_reached_areas(), "a turn with no change and no event refreshed the areas");
}

#[test]
fn a_pointer_move_over_a_panel_redraws_no_viewport() {
    let Some((mut session, _layer)) = session_with_a_bound_viewport() else { return };

    let viewport = session
        .shown_area_frames()
        .into_iter()
        .find(|area| area.id == VIEWPORT_AREA)
        .unwrap_or_else(|| panic!("the viewport area is shown"));
    let (_, place) = session
        .control_places()
        .into_iter()
        .find(|(_, rect)| rect.width > 0.0 && rect.x >= viewport.outer.x + viewport.outer.width)
        .unwrap_or_else(|| panic!("an area beside the viewport shows a control"));
    let before = session.engine_revision();
    let point = place.centre();

    session.respond(&RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() });
    session.refreshed_reached_areas();

    assert_eq!(session.viewports_reading_changes_since(before), Vec::<i64>::new(), "hovering a panel reached the viewport");
}

#[test]
fn a_file_browser_command_still_lists_its_new_directory() {
    let Some((mut session, _layer)) = session_with_a_bound_viewport() else { return };

    let files = session
        .shown_area_frames()
        .into_iter()
        .find(|area| area.id == FILE_BROWSER_AREA)
        .unwrap_or_else(|| panic!("the file browser area is shown"));
    let (_, parent) = session
        .control_places()
        .into_iter()
        .find(|(control, rect)| control == GO_UP && rect.x >= files.outer.x && rect.width > 0.0)
        .unwrap_or_else(|| panic!("the file browser header shows its parent directory button"));
    let shown_before: Vec<String> = session.control_places().into_iter().map(|(control, _)| control).collect();
    let point = parent.centre();

    session.respond(&RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    });
    session.respond(&RegionEvent::PointerReleased {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    });

    assert!(session.refreshed_reached_areas(), "going up a directory refreshed no area");
    session.composed_items();

    let shown_after: Vec<String> = session.control_places().into_iter().map(|(control, _)| control).collect();

    assert_ne!(shown_after, shown_before, "the file browser kept the listing of the directory it left");
    assert!(!session.refreshed_reached_areas(), "the turn after the command refreshed the areas again");
}
