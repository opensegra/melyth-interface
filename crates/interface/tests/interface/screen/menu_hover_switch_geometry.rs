use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::hit_path::hit_list::{HitAction, HitTarget, WidgetId, WidgetKind};
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::screen::menu_hover_switch::{MenuOpening, OpenMenu, switches_menu};
use melyth_interface_draw::draw_list::{DrawItem, IconMark, TextRun, TextStyle};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const WHITE: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0);

fn menu_target(rect: PointRect) -> HitTarget {
    HitTarget {
        rect,
        widget: WidgetId(1),
        kind: WidgetKind::Menu,
        control_id: "other".to_owned(),
        tooltip: None,
        action: HitAction::RunOperator { operation: PressedOperation::Menu { menu: "other".to_owned() } },
        enabled: true,
        ..HitTarget::default()
    }
}

fn label_in(rect: PointRect) -> DrawItem {
    DrawItem::Text(TextRun {
        baseline_origin: RegionPoint { x: rect.x + 4.0, y: rect.y + rect.height / 2.0 },
        text: "Object".to_owned(),
        size_points: 11.0,
        colour: WHITE,
        clip: None,
        style: TextStyle::Plain,
    })
}

fn icon_in(rect: PointRect) -> DrawItem {
    DrawItem::Icon(IconMark {
        rect: PointRect::new(rect.x + 1.0, rect.y + 1.0, 14.0, 14.0),
        icon: "OBJECT_DATA".to_owned(),
        tint: WHITE,
        is_idle_tool: false,
    })
}

fn open_menu(anchor: PointRect) -> OpenMenu {
    OpenMenu { anchor, width_points: 120.0, opening: MenuOpening::Downwards }
}

#[test]
fn the_safety_band_beside_the_open_menu_holds_the_switch_back() {
    let anchor = PointRect::new(40.0, 0.0, 60.0, 20.0);
    let neighbour = menu_target(PointRect::new(100.0, 0.0, 80.0, 20.0));
    let drawn = [label_in(neighbour.rect)];
    let open = open_menu(anchor);
    let at = |x: f32| RegionPoint { x, y: 10.0 };

    assert!(
        !switches_menu(&open, &neighbour, &drawn, at(104.0)),
        "a pointer still within the labelled control's eight point band keeps the open menu"
    );
    assert!(switches_menu(&open, &neighbour, &drawn, at(140.0)), "past the band the neighbouring menu takes over");
}

#[test]
fn an_icon_beside_the_label_widens_the_band_by_sixteen_points() {
    let anchor = PointRect::new(40.0, 0.0, 60.0, 20.0);
    let neighbour = menu_target(PointRect::new(100.0, 0.0, 80.0, 20.0));
    let labelled = [label_in(neighbour.rect)];
    let with_icon = [label_in(neighbour.rect), icon_in(neighbour.rect)];
    let open = open_menu(anchor);
    let just_past_the_label_band = RegionPoint { x: 112.0, y: 10.0 };

    assert!(switches_menu(&open, &neighbour, &labelled, just_past_the_label_band));
    assert!(
        !switches_menu(&open, &neighbour, &with_icon, just_past_the_label_band),
        "the icon's sixteen points keep the band over the drawn icon"
    );
}

#[test]
fn menus_far_enough_apart_switch_wherever_the_pointer_sits() {
    let anchor = PointRect::new(40.0, 0.0, 60.0, 20.0);
    let far = menu_target(PointRect::new(200.0, 0.0, 80.0, 20.0));
    let drawn = [label_in(far.rect)];

    assert!(switches_menu(&open_menu(anchor), &far, &drawn, RegionPoint { x: 201.0, y: 10.0 }));
}

#[test]
fn a_menu_opening_sideways_switches_wherever_the_two_controls_overlap() {
    let anchor = PointRect::new(40.0, 0.0, 60.0, 20.0);
    let below = menu_target(PointRect::new(40.0, 20.0, 60.0, 20.0));
    let beside = menu_target(PointRect::new(140.0, 60.0, 60.0, 20.0));
    let sideways = OpenMenu { anchor, width_points: 120.0, opening: MenuOpening::Sideways };

    assert!(switches_menu(&sideways, &below, &[], RegionPoint { x: 70.0, y: 30.0 }));
    assert!(
        !switches_menu(&sideways, &beside, &[], RegionPoint { x: 170.0, y: 70.0 }),
        "with no shared column there is nothing to switch along"
    );
}

#[test]
fn only_an_enabled_menu_control_takes_the_open_menu() {
    let anchor = PointRect::new(40.0, 0.0, 60.0, 20.0);
    let far = PointRect::new(200.0, 0.0, 80.0, 20.0);
    let open = open_menu(anchor);
    let pointer = RegionPoint { x: 240.0, y: 10.0 };
    let disabled = HitTarget { enabled: false, ..menu_target(far) };
    let button = HitTarget { kind: WidgetKind::Button, ..menu_target(far) };
    let itself = menu_target(anchor);

    assert!(!switches_menu(&open, &disabled, &[], pointer));
    assert!(!switches_menu(&open, &button, &[], pointer));
    assert!(!switches_menu(&open, &itself, &[], RegionPoint { x: 70.0, y: 10.0 }));
}

#[test]
fn a_menu_to_the_left_switches_once_the_pointer_leaves_the_arrow_band() {
    let anchor = PointRect::new(140.0, 0.0, 60.0, 20.0);
    let left = menu_target(PointRect::new(60.0, 0.0, 70.0, 20.0));
    let drawn = [label_in(left.rect)];
    let open = open_menu(anchor);

    assert!(
        !switches_menu(&open, &left, &drawn, RegionPoint { x: 125.0, y: 10.0 }),
        "the sixteen points over the control's arrow keep the open menu"
    );
    assert!(switches_menu(&open, &left, &drawn, RegionPoint { x: 100.0, y: 10.0 }));
}
