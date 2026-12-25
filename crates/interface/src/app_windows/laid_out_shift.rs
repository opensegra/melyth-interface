use crate::hit_path::region_event::{RegionCommand, RegionEvent};
use crate::layout::laid_out_region::LaidOutRegion;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

fn shifted_rect(rect: PointRect, offset_x: f32) -> PointRect {
    PointRect { x: rect.x + offset_x, ..rect }
}

fn shifted_point(point: RegionPoint, offset_x: f32) -> RegionPoint {
    RegionPoint { x: point.x + offset_x, y: point.y }
}

pub fn append_shifted(composed: &mut LaidOutRegion, part: &LaidOutRegion, offset_x: f32) {
    if composed.draw.background.is_none() {
        composed.draw.background = part.draw.background;
    }

    for draw_item in &part.draw.items {
        composed.draw.items.push(draw_item.moved_by(RegionPoint { x: offset_x, y: 0.0 }));
    }

    for target in &part.hits.targets {
        let mut shifted = target.clone();

        shifted.rect = shifted_rect(shifted.rect, offset_x);
        composed.hits.targets.push(shifted);
    }

    composed.content_height_points = composed.content_height_points.max(part.content_height_points);
}

pub fn shifted_event(event: &RegionEvent, offset_x: f32) -> RegionEvent {
    match event {
        RegionEvent::PointerMoved { point, modifiers } => {
            RegionEvent::PointerMoved { point: shifted_point(*point, offset_x), modifiers: *modifiers }
        }
        RegionEvent::PointerPressed { point, button, modifiers, clicks } => RegionEvent::PointerPressed {
            point: shifted_point(*point, offset_x),
            button: *button,
            modifiers: *modifiers,
            clicks: *clicks,
        },
        RegionEvent::PointerReleased { point, button, modifiers } => RegionEvent::PointerReleased {
            point: shifted_point(*point, offset_x),
            button: *button,
            modifiers: *modifiers,
        },
        RegionEvent::Scrolled { point, delta_x_points, delta_y_points } => RegionEvent::Scrolled {
            point: shifted_point(*point, offset_x),
            delta_x_points: *delta_x_points,
            delta_y_points: *delta_y_points,
        },
        RegionEvent::ModifiedScroll { point, delta_x_points, delta_y_points, modifiers } => {
            RegionEvent::ModifiedScroll {
                point: shifted_point(*point, offset_x),
                delta_x_points: *delta_x_points,
                delta_y_points: *delta_y_points,
                modifiers: *modifiers,
            }
        }
        RegionEvent::Magnified { point, scale_delta } => {
            RegionEvent::Magnified { point: shifted_point(*point, offset_x), scale_delta: *scale_delta }
        }
        other => other.clone(),
    }
}

pub fn shift_command(command: &mut RegionCommand, offset_x: f32) {
    match command {
        RegionCommand::OpenMenu { below, .. }
        | RegionCommand::OpenRecordedMenu { below, .. }
        | RegionCommand::OpenOperationMenu { below, .. }
        | RegionCommand::OpenButtonContextMenu { below, .. }
        | RegionCommand::OpenHostedPopover { below, .. }
        | RegionCommand::OpenIconGrid { below, .. }
        | RegionCommand::OpenColourPicker { below, .. } => {
            *below = shifted_rect(*below, offset_x);
        }
        _ => {}
    }
}

pub fn event_point(event: &RegionEvent) -> Option<RegionPoint> {
    match event {
        RegionEvent::PointerMoved { point, .. }
        | RegionEvent::PointerPressed { point, .. }
        | RegionEvent::PointerReleased { point, .. }
        | RegionEvent::Scrolled { point, .. }
        | RegionEvent::ModifiedScroll { point, .. }
        | RegionEvent::Magnified { point, .. } => Some(*point),
        _ => None,
    }
}
