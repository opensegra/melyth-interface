use melyth_foundation::interface_theme::drawn_theme::drawn_theme;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::drag_payload::DragPayload;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor};
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::PointRect;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const WINDOW_WIDTH_POINTS: f32 = 1200.0;
const WINDOW_HEIGHT_POINTS: f32 = 800.0;
const PIXELS_PER_POINT: f32 = 2.0;
const OVER: PointRect = PointRect { x: 300.0, y: 200.0, width: 120.0, height: 20.0 };

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn opened_screen() -> Result<(InterfaceScreen, GlyphAtlas), Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;
    let atlas = GlyphAtlas::new(&font_bytes, PIXELS_PER_POINT)?;
    let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);

    screen.show("layout", Some(ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport }));

    Ok((screen, atlas))
}

fn accents(screen: &mut InterfaceScreen, atlas: &mut GlyphAtlas) -> usize {
    let outline = drawn_theme().regular.outline_selected;
    let items = screen.composed(atlas).map(|list| list.items.clone()).unwrap_or_default();

    screen.note_painted();

    items
        .iter()
        .filter(|drawn| match drawn {
            DrawItem::RoundBox(shape) => shape.rect == OVER && shape.outline == outline,
            _ => false,
        })
        .count()
}

#[test]
fn a_carried_drag_accents_the_target_under_the_pointer_and_forgets_it_on_release() -> TestOutcome {
    let (mut screen, mut atlas) = opened_screen()?;

    assert_eq!(accents(&mut screen, &mut atlas), 0, "nothing is accented before a drag starts");

    let Some(state) = screen.shown_screen_mut() else {
        return Err("no shown screen".into());
    };

    state.carry_drag(DragPayload::Named("node_group:Array".to_owned()), PointRect::new(10.0, 10.0, 40.0, 40.0));

    assert!(state.carry_drag_over(Some(OVER)), "the first target under the pointer is a change");
    assert!(!state.carry_drag_over(Some(OVER)), "the same target again is not");
    assert_eq!(accents(&mut screen, &mut atlas), 1, "the target under the pointer draws the accent");

    let Some(state) = screen.shown_screen_mut() else {
        return Err("no shown screen".into());
    };

    let carried = state.take_carried_drag();

    assert_eq!(carried.map(|carried| carried.payload), Some("node_group:Array".to_owned()));
    assert_eq!(accents(&mut screen, &mut atlas), 0, "the accent goes with the drag");

    Ok(())
}

#[test]
fn a_target_under_the_pointer_without_a_carried_drag_accents_nothing() -> TestOutcome {
    let (mut screen, mut atlas) = opened_screen()?;
    let Some(state) = screen.shown_screen_mut() else {
        return Err("no shown screen".into());
    };

    assert!(!state.carry_drag_over(Some(OVER)), "with nothing carried there is nothing to accent");
    assert_eq!(accents(&mut screen, &mut atlas), 0);

    Ok(())
}
