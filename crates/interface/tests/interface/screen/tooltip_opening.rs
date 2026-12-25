use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::popup::popup_event::PopupEvent;
use melyth_interface::popup::popup_region::PopupRegion;
use melyth_interface::popup::popup_spec::PopupContent;
use melyth_interface::popup::popup_stack::PopupStack;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};
use melyth_interface::screen::screen_reply::TooltipPopupRequest;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const WINDOW_WIDTH_POINTS: f32 = 1512.0;
const WINDOW_HEIGHT_POINTS: f32 = 900.0;
const PIXELS_PER_POINT: f32 = 2.0;
const BEFORE_THE_DELAY_SECONDS: f32 = 0.4;
const PAST_THE_DELAY_SECONDS: f32 = 0.2;
const LONGER_THAN_ANY_DELAY_SECONDS: f32 = 2.0;
const AWAY_FROM_THE_CONTROL_POINTS: f32 = 10.0;
const AWAY_FROM_THE_RESTING_POINT_POINTS: f32 = 40.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, PIXELS_PER_POINT)?)
}

fn workspace_tree() -> ScreenAreaTree {
    ScreenAreaTree::Split {
        id: 7,
        direction: SplitDirection::SideBySide,
        fraction: 0.7,
        first: Box::new(ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport }),
        second: Box::new(ScreenAreaTree::Area { id: 4, editor: ScreenEditor::Properties { tab: "render".to_owned() } }),
    }
}

fn shown_screen(atlas: &mut GlyphAtlas) -> InterfaceScreen {
    let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);

    screen.show("full", Some(workspace_tree()));
    screen.composed(atlas);

    screen
}

fn controls_with_help(screen: &InterfaceScreen) -> Vec<(RegionPoint, String)> {
    let mut candidates = Vec::new();

    for area in screen.every_shown_area() {
        for target in area.targets() {
            if target.tooltip.as_deref().is_none_or(|text| text.trim().is_empty()) {
                continue;
            }

            let rect = target.rect;
            let centre = RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height };

            candidates.push((centre, target.control_id.clone()));
        }
    }

    candidates
}

fn hover(screen: &mut InterfaceScreen, point: RegionPoint) {
    screen.respond(&RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() });
}

fn hovered_control_that_opens_a_tooltip(screen: &mut InterfaceScreen) -> Option<(RegionPoint, TooltipPopupRequest)> {
    let candidates = controls_with_help(screen);

    for (point, _) in &candidates {
        hover(screen, *point);

        if let Some(request) = screen.advance_time(LONGER_THAN_ANY_DELAY_SECONDS).tooltip_popup {
            return Some((*point, request));
        }

        screen.respond(&RegionEvent::PointerLeft);
    }

    println!("{} controls carry help text, none of them opened a tooltip", candidates.len());

    None
}

#[test]
fn a_settled_hover_opens_a_tooltip_region_and_leaving_the_control_closes_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = shown_screen(&mut atlas);
    let (point, _) = hovered_control_that_opens_a_tooltip(&mut screen).ok_or("no control opens a tooltip")?;

    screen.respond(&RegionEvent::PointerLeft);
    hover(&mut screen, point);

    assert!(screen.wants_frames(), "the pending tooltip has to be timed, so the host must keep ticking");
    assert!(screen.advance_time(BEFORE_THE_DELAY_SECONDS).tooltip_popup.is_none(), "half a second has not passed yet");

    let request =
        screen.advance_time(PAST_THE_DELAY_SECONDS).tooltip_popup.ok_or("the delay passed with no tooltip")?;
    let PopupContent::Tooltip(tooltip) = &request.spec.content else { return Err("not a tooltip popup".into()) };

    assert_eq!(tooltip.control_id, request.control_id, "the hovered control is the one the tooltip speaks for");
    assert!(request.spec.anchor.width > 0.0, "the tooltip is anchored to the hovered control's rect");

    let mut stack = PopupStack::new();
    let (opened, reply) = stack.open(request.spec.clone(), &mut atlas)?;

    assert_eq!(reply.opened, vec![opened], "the stack opened the tooltip the screen asked for");
    assert!(
        matches!(stack.popup(opened).map(|popup| &popup.region), Some(PopupRegion::Tooltip(_))),
        "and the open region is a tooltip region"
    );
    assert!(stack.composed(&mut atlas).is_some_and(|drawn| !drawn.items.is_empty()), "which draws something");
    assert!(
        screen.advance_time(PAST_THE_DELAY_SECONDS).tooltip_popup.is_none(),
        "resting on the same control asks for no second tooltip"
    );

    let control = request.spec.anchor;
    let left = RegionPoint {
        x: control.x + control.width + AWAY_FROM_THE_CONTROL_POINTS,
        y: control.y + control.height + AWAY_FROM_THE_CONTROL_POINTS,
    };
    let moved_away = PopupEvent::Region(RegionEvent::PointerMoved { point: left, modifiers: KeyModifiers::default() });
    let closed = stack.respond(&moved_away, 1.0, &mut atlas);

    assert_eq!(closed.closed, vec![opened], "leaving the control's rect closes the tooltip region");
    assert!(stack.is_empty(), "and the stack holds nothing afterwards");

    screen.respond(&RegionEvent::PointerLeft);

    assert!(!screen.wants_frames(), "the screen stops timing once the pointer has left the control");

    Ok(())
}

#[test]
fn the_tooltips_preference_being_off_opens_nothing() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = shown_screen(&mut atlas);
    let (point, _) = hovered_control_that_opens_a_tooltip(&mut screen).ok_or("no control opens a tooltip")?;

    screen.respond(&RegionEvent::PointerLeft);
    screen.note_showing_tooltips(false);
    hover(&mut screen, point);

    assert!(
        screen.advance_time(LONGER_THAN_ANY_DELAY_SECONDS).tooltip_popup.is_none(),
        "and no tooltip is ever asked for"
    );

    Ok(())
}

#[test]
fn a_press_holds_tooltips_back_until_the_pointer_moves_again() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = shown_screen(&mut atlas);
    let (point, _) = hovered_control_that_opens_a_tooltip(&mut screen).ok_or("no control opens a tooltip")?;

    screen.respond(&RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    });
    screen.respond(&RegionEvent::PointerReleased {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    });
    hover(&mut screen, point);

    assert!(
        screen.advance_time(LONGER_THAN_ANY_DELAY_SECONDS).tooltip_popup.is_none(),
        "the pointer has not moved since the press, so no tooltip comes back"
    );

    let elsewhere = RegionPoint { x: point.x + AWAY_FROM_THE_RESTING_POINT_POINTS, y: point.y };

    hover(&mut screen, elsewhere);
    hover(&mut screen, point);

    assert!(
        screen.advance_time(LONGER_THAN_ANY_DELAY_SECONDS).tooltip_popup.is_some(),
        "once the pointer moves again the tooltip is armed as before"
    );

    Ok(())
}

#[test]
fn the_pointer_leaving_the_window_asks_the_host_to_close_a_shown_tooltip() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = shown_screen(&mut atlas);
    let (point, _) = hovered_control_that_opens_a_tooltip(&mut screen).ok_or("no control opens a tooltip")?;

    screen.respond(&RegionEvent::PointerLeft);
    hover(&mut screen, point);

    let settled = screen.advance_time(LONGER_THAN_ANY_DELAY_SECONDS);

    assert!(settled.tooltip_popup.is_some(), "the tooltip is open before the pointer leaves");
    assert!(!settled.closes_tooltip, "and opening one is not a request to close it");

    let left = screen.respond(&RegionEvent::PointerLeft);

    assert!(left.closes_tooltip, "no pointer point arrives once the pointer leaves, so the leaving itself closes it");
    assert!(!screen.wants_frames(), "and nothing is being timed any more");

    Ok(())
}

#[test]
fn a_key_press_closes_a_shown_tooltip_as_the_reference_does() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = shown_screen(&mut atlas);
    let (point, _) = hovered_control_that_opens_a_tooltip(&mut screen).ok_or("no control opens a tooltip")?;

    screen.respond(&RegionEvent::PointerLeft);
    hover(&mut screen, point);

    assert!(screen.advance_time(LONGER_THAN_ANY_DELAY_SECONDS).tooltip_popup.is_some(), "the tooltip is shown");

    let pressed = screen.respond(&RegionEvent::KeyPressed { key: "t".to_owned(), modifiers: KeyModifiers::default() });

    assert!(pressed.closes_tooltip, "a handled key binding clears the tooltip");
    assert!(!screen.wants_frames(), "and nothing is being timed any more");

    Ok(())
}

#[test]
fn scrolling_closes_a_shown_tooltip_as_the_reference_does() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut screen = shown_screen(&mut atlas);
    let (point, _) = hovered_control_that_opens_a_tooltip(&mut screen).ok_or("no control opens a tooltip")?;

    screen.respond(&RegionEvent::PointerLeft);
    hover(&mut screen, point);

    assert!(screen.advance_time(LONGER_THAN_ANY_DELAY_SECONDS).tooltip_popup.is_some(), "the tooltip is shown");

    let scrolled = screen.respond(&RegionEvent::Scrolled { point, delta_x_points: 0.0, delta_y_points: 4.0 });

    assert!(scrolled.closes_tooltip, "a view change clears the tooltip");

    Ok(())
}
