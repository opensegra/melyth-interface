use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface::hit_path::hit_list::{HitAction, HitList, HitTarget, WidgetId, WidgetKind};
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::panel_column_drag::{PanelColumnDrag, PanelDragAnswer};

fn grip(id: &str, y: f32, widget: u32) -> HitTarget {
    HitTarget {
        rect: PointRect::new(100.0, y, 20.0, 24.0),
        widget: WidgetId(widget),
        kind: WidgetKind::Button,
        control_id: format!("{id}.reorder"),
        tooltip: None,
        action: HitAction::DragArea { control_id: id.to_owned() },
        enabled: true,
        ..HitTarget::default()
    }
}

fn column() -> HitList {
    HitList {
        targets: vec![grip("transform", 0.0, 1), grip("relations", 40.0, 2), grip("collections", 80.0, 3)].into(),
    }
}

fn at(x: f32, y: f32) -> RegionPoint {
    RegionPoint { x, y }
}

fn pressed(x: f32, y: f32) -> RegionEvent {
    RegionEvent::PointerPressed {
        point: at(x, y),
        button: LogicalPointerButton::Primary,
        clicks: 1,
        modifiers: KeyModifiers::default(),
    }
}

fn moved(x: f32, y: f32) -> RegionEvent {
    RegionEvent::PointerMoved { point: at(x, y), modifiers: KeyModifiers::default() }
}

fn released(x: f32, y: f32) -> RegionEvent {
    RegionEvent::PointerReleased {
        point: at(x, y),
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    }
}

#[test]
fn a_panel_dragged_above_the_first_one_leads_the_column() {
    let hits = column();
    let mut drag = PanelColumnDrag::default();

    assert_eq!(drag.respond(&pressed(110.0, 90.0), &hits), Some(PanelDragAnswer::Took));
    assert_eq!(drag.respond(&moved(110.0, 2.0), &hits), Some(PanelDragAnswer::Moved));
    assert_eq!(drag.respond(&released(110.0, 2.0), &hits), Some(PanelDragAnswer::Dropped));
    assert_eq!(drag.order().first().map(String::as_str), Some("collections"));
}

#[test]
fn a_press_that_does_not_travel_moves_nothing() {
    let hits = column();
    let mut drag = PanelColumnDrag::default();

    drag.respond(&pressed(110.0, 90.0), &hits);

    assert_eq!(drag.respond(&moved(110.0, 92.0), &hits), None);
    assert_eq!(drag.respond(&released(110.0, 92.0), &hits), None);
    assert!(drag.order().is_empty());
}

#[test]
fn the_pointer_over_a_grip_is_told_to_show_a_hand() {
    let hits = column();
    let mut drag = PanelColumnDrag::default();

    assert_eq!(drag.respond(&moved(110.0, 10.0), &hits), Some(PanelDragAnswer::Hovering));
    assert_eq!(drag.respond(&moved(10.0, 10.0), &hits), None);
}

#[test]
fn a_kept_order_arranges_the_panels_a_tab_generates() {
    let mut drag = PanelColumnDrag::default();

    drag.restore(vec!["collections".to_owned(), "transform".to_owned(), "relations".to_owned()]);

    let generated = vec!["transform".to_owned(), "relations".to_owned(), "collections".to_owned()];

    assert_eq!(drag.sorted_ids(&generated), vec!["collections", "transform", "relations"]);
}
