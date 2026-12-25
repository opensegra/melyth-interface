use crate::hit_path::hit_list::HitTarget;
use crate::hit_path::region_event::RegionEvent;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

pub fn moved_rect(rect: PointRect, by: RegionPoint) -> PointRect {
    PointRect::new(rect.x + by.x, rect.y + by.y, rect.width, rect.height)
}

pub fn moved_point(point: RegionPoint, by: RegionPoint) -> RegionPoint {
    RegionPoint { x: point.x + by.x, y: point.y + by.y }
}

pub fn moved_item(drawn: &DrawItem, by: RegionPoint) -> DrawItem {
    drawn.moved_by(by)
}

pub fn moved_target(target: &HitTarget, by: RegionPoint) -> HitTarget {
    let mut moved = target.clone();

    moved.rect = moved_rect(target.rect, by);

    moved
}

pub fn moved_event(event: &RegionEvent, by: RegionPoint) -> RegionEvent {
    match event {
        RegionEvent::PointerMoved { point, modifiers } => {
            RegionEvent::PointerMoved { point: moved_point(*point, by), modifiers: *modifiers }
        }
        RegionEvent::PointerPressed { point, button, modifiers, clicks } => RegionEvent::PointerPressed {
            point: moved_point(*point, by),
            button: *button,
            modifiers: *modifiers,
            clicks: *clicks,
        },
        RegionEvent::PointerReleased { point, button, modifiers } => {
            RegionEvent::PointerReleased { point: moved_point(*point, by), button: *button, modifiers: *modifiers }
        }
        RegionEvent::Scrolled { point, delta_x_points, delta_y_points } => RegionEvent::Scrolled {
            point: moved_point(*point, by),
            delta_x_points: *delta_x_points,
            delta_y_points: *delta_y_points,
        },
        other => other.clone(),
    }
}
