use melyth_interface_draw::area_drag::{AreaDrag, AreaDragStep};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface::hit_path::hit_list::{HitAction, HitList, HitTarget, WidgetId, WidgetKind};
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::interface_widgets::widget_behaviour::WidgetBehaviour;

const FRACTION_TOLERANCE: f32 = 1.0e-6;

fn area_hits(control_id: &str, rect: PointRect) -> HitList {
    HitList {
        targets: vec![HitTarget {
            rect,
            widget: WidgetId(7),
            kind: WidgetKind::Button,
            control_id: control_id.to_owned(),
            tooltip: None,
            action: HitAction::DragArea { control_id: control_id.to_owned() },
            enabled: true,
            ..HitTarget::default()
        }]
        .into(),
    }
}

fn drags_of(commands: &[RegionCommand]) -> Vec<AreaDrag> {
    commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation } => AreaDrag::parse(&operation.control_id()),
            _ => None,
        })
        .collect()
}

fn pointer(x: f32, y: f32) -> RegionPoint {
    RegionPoint { x, y }
}

fn drag_through(hits: &HitList, points: &[(f32, f32)]) -> Vec<AreaDrag> {
    let mut behaviour = WidgetBehaviour::new();
    let mut drags = Vec::new();
    let Some((first, rest)) = points.split_first() else { return drags };

    let modifiers = KeyModifiers::default();

    let pressed = RegionEvent::PointerPressed {
        point: pointer(first.0, first.1),
        button: LogicalPointerButton::Primary,
        modifiers,
        clicks: 1,
    };

    drags.extend(drags_of(&behaviour.respond(&pressed, hits).commands));
    for (x, y) in rest {
        let moved = RegionEvent::PointerMoved { point: pointer(*x, *y), modifiers };
        drags.extend(drags_of(&behaviour.respond(&moved, hits).commands));
    }

    let (last_x, last_y) = rest.last().copied().unwrap_or(*first);
    let released = RegionEvent::PointerReleased {
        point: pointer(last_x, last_y),
        button: LogicalPointerButton::Primary,
        modifiers,
    };

    drags.extend(drags_of(&behaviour.respond(&released, hits).commands));

    drags
}

#[test]
fn dragging_a_ramp_stop_reports_press_drags_and_release_in_ramp_fractions() {
    let hits = area_hits("colour_ramp.paint_brush", PointRect::new(10.0, 0.0, 200.0, 24.0));
    let drags = drag_through(&hits, &[(60.0, 12.0), (110.0, 12.0), (160.0, 12.0)]);
    let steps: Vec<AreaDragStep> = drags.iter().map(|drag| drag.step).collect();

    assert_eq!(steps, [AreaDragStep::Press, AreaDragStep::Drag, AreaDragStep::Drag, AreaDragStep::Release]);
    assert!((drags[0].x - 0.25).abs() < FRACTION_TOLERANCE);
    assert!((drags[1].x - 0.5).abs() < FRACTION_TOLERANCE && (drags[1].from_x - 0.25).abs() < FRACTION_TOLERANCE);
    assert!((drags[2].x - 0.75).abs() < FRACTION_TOLERANCE && (drags[2].from_x - 0.5).abs() < FRACTION_TOLERANCE);
    assert!(drags.iter().all(|drag| drag.gesture == drags[0].gesture && drag.width_points == 200.0));
}

#[test]
fn dragging_a_curve_point_reports_both_axes_and_stays_inside_the_widget() {
    let hits = area_hits("curve_mapping.paint_brush.jitter", PointRect::new(0.0, 0.0, 100.0, 100.0));
    let drags = drag_through(&hits, &[(20.0, 80.0), (40.0, 60.0), (140.0, -20.0)]);

    assert_eq!(drags.len(), 4);
    assert!((drags[1].x - 0.4).abs() < FRACTION_TOLERANCE && (drags[1].y - 0.6).abs() < FRACTION_TOLERANCE);
    assert!((drags[1].from_y - 0.8).abs() < FRACTION_TOLERANCE);
    assert!((drags[2].x - 1.0).abs() < FRACTION_TOLERANCE && drags[2].y.abs() < FRACTION_TOLERANCE);
    assert!(drags.iter().all(|drag| drag.control_id == "curve_mapping.paint_brush.jitter"));
}
