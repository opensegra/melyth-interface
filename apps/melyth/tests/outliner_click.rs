use melyth_app::component_shot::offscreen_surface;
use melyth_app::interface_session::InterfaceSession;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor};

const WIDTH_POINTS: f32 = 1280.0;
const HEIGHT_POINTS: f32 = 772.0;
const PIXELS_PER_POINT: f32 = 2.0;

fn outliner_only() -> ScreenAreaTree {
    ScreenAreaTree::Area { id: 3, editor: ScreenEditor::Outliner { display: "view_layer".to_owned() } }
}

#[test]
fn clicking_an_outliner_row_makes_that_object_active() {
    let Ok((surface, _layer)) = offscreen_surface(WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT) else {
        return;
    };

    let mut session = InterfaceSession::started(surface, WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT)
        .expect("the interface font reads");

    session.show_workspace("layout", Some(outliner_only()));
    session.refreshed_areas();
    session.composed_items();
    session.note_painted();

    let rows = session.control_places();

    println!("{} places", rows.len());
    for (control_id, rect) in rows.iter().take(14) {
        println!("  {control_id} at {rect:?}");
    }

    let light = rows
        .iter()
        .find(|(control_id, _)| control_id == "outliner.item_activate:scene/collection.2/object.6")
        .map(|(_, rect)| *rect)
        .expect("the outliner lists a third object row");
    let point = RegionPoint { x: light.x + light.width * 0.5, y: light.y + light.height * 0.5 };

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
    session.refreshed_areas();

    let active = session.active_part_name();

    println!("active after the click: {active:?}");
    assert_eq!(active.as_deref(), Some("Light"));
}
