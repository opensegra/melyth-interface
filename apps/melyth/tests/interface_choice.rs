use melyth_app::component_shot::offscreen_surface;
use melyth_app::interface_session::InterfaceSession;
use melyth_app::interface_style::{ICON_SET_ARGUMENT, INTERFACE_STYLE_ARGUMENT, InterfaceStyle};
use melyth_render_core::interface_icons::icon_set::{MELYTH_ICON_SET, drawn_icon_set};

const WIDTH_POINTS: f32 = 1280.0;
const HEIGHT_POINTS: f32 = 772.0;
const PIXELS_PER_POINT: f32 = 1.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn arguments(named: &[&str]) -> Vec<String> {
    named.iter().map(|argument| (*argument).to_owned()).collect()
}

#[test]
fn a_launch_flag_shows_the_asked_interface_and_the_window_paints_again_with_its_icons() -> TestOutcome {
    assert_eq!(InterfaceStyle::default(), InterfaceStyle::Melyth);

    let Ok((surface, _layer)) = offscreen_surface(WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT) else {
        return Ok(());
    };
    let mut session = InterfaceSession::started(surface, WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT)?;

    session.open_with_chosen_interface(&arguments(&["melyth", INTERFACE_STYLE_ARGUMENT, "MELYTH"]))?;
    session.show_workspace("layout", None);
    session.refreshed_areas();
    session.composed_items();
    session.painted()?;

    let (own, _, _) = session.painted_shot()?;

    assert_eq!(session.interface_style(), InterfaceStyle::Melyth);
    assert_eq!(drawn_icon_set()?.id, MELYTH_ICON_SET);

    session.open_with_chosen_interface(&arguments(&["melyth", INTERFACE_STYLE_ARGUMENT, "classic"]))?;

    assert_eq!(session.interface_style(), InterfaceStyle::Classic);
    assert_eq!(drawn_icon_set()?.id, InterfaceStyle::Classic.icon_set_id());
    assert!(session.needs_paint(), "a changed interface is painted again");

    session.painted()?;

    let (classic, _, _) = session.painted_shot()?;

    assert_eq!(own != classic, cfg!(debug_assertions), "only a debug build carries the classic icons");

    session.open_with_chosen_interface(&arguments(&[
        "melyth",
        INTERFACE_STYLE_ARGUMENT,
        "CLASSIC",
        ICON_SET_ARGUMENT,
        MELYTH_ICON_SET,
    ]))?;

    assert_eq!(session.interface_style(), InterfaceStyle::Classic);
    assert_eq!(drawn_icon_set()?.id, MELYTH_ICON_SET, "the icons can be chosen apart from the interface");

    Ok(())
}
