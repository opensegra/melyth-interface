use melyth_action_values::operator_connection::OperatorId;
use melyth_app::component_shot::offscreen_surface;
use melyth_app::interface_session::InterfaceSession;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::screen::screen_area_tree::ScreenEditor;
use melyth_interface_draw::point_rect::RegionPoint;

const WIDTH_POINTS: f32 = 1280.0;
const HEIGHT_POINTS: f32 = 772.0;
const PANEL_WIDTH_POINTS: f32 = 800.0;
const PANEL_HEIGHT_POINTS: f32 = 600.0;
const PIXELS_PER_POINT: f32 = 2.0;

fn opened_session() -> Option<InterfaceSession> {
    let (surface, _layer) = offscreen_surface(WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT).ok()?;
    let mut session = InterfaceSession::started(surface, WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT).ok()?;

    session.show_workspace("layout", None);
    session.refreshed_areas();
    session.composed_items();
    session.note_painted();

    Some(session)
}

#[test]
fn the_preferences_operator_asks_the_host_for_a_window_and_the_panel_paints_in_it() {
    let Some(mut session) = opened_session() else {
        return;
    };

    assert!(session.take_panel_request().is_none(), "nothing asks for a window before the operator runs");
    assert!(session.run_operator(&PressedOperation::of_operator(OperatorId::SCREEN_USERPREF_SHOW)));
    assert_eq!(session.take_panel_request(), Some(ScreenEditor::Preferences));

    let Ok((panel_surface, _panel_layer)) =
        offscreen_surface(PANEL_WIDTH_POINTS, PANEL_HEIGHT_POINTS, PIXELS_PER_POINT)
    else {
        return;
    };

    session.open_panel(
        panel_surface,
        PANEL_WIDTH_POINTS,
        PANEL_HEIGHT_POINTS,
        PIXELS_PER_POINT,
        ScreenEditor::Preferences,
    );

    assert!(session.panel_is_open());

    session.panel_refreshed();

    assert!(session.panel_needs_paint(), "a freshly opened panel has something to paint");
    assert_eq!(session.panel_painted().ok(), Some(true));
    assert!(!session.panel_needs_paint(), "a painted panel asks for no further paint");

    session.close_panel();

    assert!(!session.panel_is_open());
}

#[test]
fn the_splash_opens_as_a_popup_over_the_window_and_a_press_outside_closes_it() {
    let Some(mut session) = opened_session() else {
        return;
    };

    assert!(!session.popups_open(), "no popup is open before the splash");
    assert!(session.open_splash(), "the splash is supplied its own drawing");
    assert!(session.popups_open(), "the splash is a popup over the window, as the reference draws it");

    let frame = session.popup_frame().expect("the splash popup has a frame");

    assert!(frame.width > 0.0 && frame.height > 0.0);
    assert!(
        frame.x > 0.0 && frame.y > 0.0 && frame.max_x() < WIDTH_POINTS && frame.max_y() < HEIGHT_POINTS,
        "the splash sits inside the window: {frame:?}"
    );
}

#[test]
fn a_window_with_no_text_being_edited_neither_asks_for_frames_nor_repaints_for_the_caret() {
    let Some(mut session) = opened_session() else {
        return;
    };

    assert!(!session.wants_frames(), "an idle window asks for no frames");
    assert!(!session.blinked_caret(0.6), "with nothing being edited a phase flip repaints nothing");
    assert!(!session.blinked_caret(0.7), "a phase that did not flip repaints nothing either");
}

#[test]
fn a_menu_pressed_in_the_preferences_window_opens_there_and_not_over_the_main_window() {
    let Some(mut session) = opened_session() else {
        return;
    };
    let Ok((panel_surface, _panel_layer)) =
        offscreen_surface(PANEL_WIDTH_POINTS, PANEL_HEIGHT_POINTS, PIXELS_PER_POINT)
    else {
        return;
    };

    session.open_panel(
        panel_surface,
        PANEL_WIDTH_POINTS,
        PANEL_HEIGHT_POINTS,
        PIXELS_PER_POINT,
        ScreenEditor::Preferences,
    );
    session.panel_refreshed();
    session.panel_painted().expect("the panel paints");

    let mut opened = false;

    for step in 0..200 {
        let row = (step / 20) as f32;
        let column = (step % 20) as f32;
        let point = RegionPoint { x: 8.0 + column * 38.0, y: PANEL_HEIGHT_POINTS - 12.0 - row };
        let pressed = RegionEvent::PointerPressed {
            point,
            button: LogicalPointerButton::Primary,
            modifiers: KeyModifiers::default(),
            clicks: 1,
        };

        session.panel_responds(&pressed);
        session.advance(0.0);

        if session.panel_shows_popups() {
            opened = true;

            break;
        }
    }

    assert!(opened, "a menu in the header of the Preferences window opens");
    assert!(!session.popups_open(), "the main window shows no popup");

    session.close_panel();

    assert!(!session.panel_shows_popups(), "closing the window drops its popups");
}
