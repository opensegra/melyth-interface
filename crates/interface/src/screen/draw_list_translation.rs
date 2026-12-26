use crate::hit_path::hit_list::HitTarget;
use crate::hit_path::region_event::{RegionCommand, RegionEvent};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::{DrawItem, DrawList, RoundBox, RoundedCorners};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

pub fn append_translated(target: &mut Vec<DrawItem>, source: &DrawList, frame: PointRect) {
    target.push(DrawItem::ClipPush(frame));
    if let Some(background) = source.background {
        target.push(DrawItem::RoundBox(filled_box(frame, background)));
    }

    target.extend(source.items.iter().map(|drawn| translated_item(drawn, frame.x, frame.y)));
    target.push(DrawItem::ClipPop);
}

pub fn translated_targets(targets: &[HitTarget], frame: PointRect) -> Vec<HitTarget> {
    targets
        .iter()
        .filter_map(|target| {
            let moved = translated_rect(target.rect, frame.x, frame.y);

            moved.clipped_to(frame).map(|rect| HitTarget { rect, ..target.clone() })
        })
        .collect()
}

pub fn filled_box(rect: PointRect, colour: Rgba) -> RoundBox {
    RoundBox {
        rect,
        radius_points: 0.0,
        corners: RoundedCorners::NONE,
        fill_top: colour,
        fill_bottom: colour,
        outline: Rgba::new(0.0, 0.0, 0.0, 0.0),
        emboss: None,
    }
}

pub fn translated_item(drawn: &DrawItem, x: f32, y: f32) -> DrawItem {
    drawn.moved_by(RegionPoint { x, y })
}

pub fn translated_rect(rect: PointRect, x: f32, y: f32) -> PointRect {
    PointRect::new(rect.x + x, rect.y + y, rect.width, rect.height)
}

pub fn translated_point(point: RegionPoint, x: f32, y: f32) -> RegionPoint {
    RegionPoint { x: point.x + x, y: point.y + y }
}

pub fn moved_event(event: &RegionEvent, by: RegionPoint) -> RegionEvent {
    let moved = |point: &RegionPoint| translated_point(*point, by.x, by.y);

    match event {
        RegionEvent::PointerMoved { point, modifiers } => {
            RegionEvent::PointerMoved { point: moved(point), modifiers: *modifiers }
        }
        RegionEvent::PointerPressed { point, button, modifiers, clicks } => {
            RegionEvent::PointerPressed { point: moved(point), button: *button, modifiers: *modifiers, clicks: *clicks }
        }
        RegionEvent::PointerReleased { point, button, modifiers } => {
            RegionEvent::PointerReleased { point: moved(point), button: *button, modifiers: *modifiers }
        }
        RegionEvent::Scrolled { point, delta_x_points, delta_y_points } => RegionEvent::Scrolled {
            point: moved(point),
            delta_x_points: *delta_x_points,
            delta_y_points: *delta_y_points,
        },
        RegionEvent::ModifiedScroll { point, delta_x_points, delta_y_points, modifiers } => {
            RegionEvent::ModifiedScroll {
                point: moved(point),
                delta_x_points: *delta_x_points,
                delta_y_points: *delta_y_points,
                modifiers: *modifiers,
            }
        }
        RegionEvent::Magnified { point, scale_delta } => {
            RegionEvent::Magnified { point: moved(point), scale_delta: *scale_delta }
        }
        other => other.clone(),
    }
}

pub fn pointer_point_of(event: &RegionEvent) -> Option<RegionPoint> {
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

pub fn command_in_screen(command: RegionCommand, content: PointRect) -> RegionCommand {
    match command {
        RegionCommand::OpenMenu { control_id, options, below } => {
            RegionCommand::OpenMenu { control_id, options, below: translated_rect(below, content.x, content.y) }
        }
        RegionCommand::OpenRecordedMenu { menu, below } => {
            RegionCommand::OpenRecordedMenu { menu, below: translated_rect(below, content.x, content.y) }
        }
        RegionCommand::OpenOperationMenu { control_id, choices, below } => RegionCommand::OpenOperationMenu {
            control_id,
            choices,
            below: translated_rect(below, content.x, content.y),
        },
        RegionCommand::OpenButtonContextMenu { choices, below } => {
            RegionCommand::OpenButtonContextMenu { choices, below: translated_rect(below, content.x, content.y) }
        }
        RegionCommand::OpenIconGrid { control_id, options, pictures, chosen, below } => RegionCommand::OpenIconGrid {
            control_id,
            options,
            pictures,
            chosen,
            below: translated_rect(below, content.x, content.y),
        },
        RegionCommand::OpenPopup { popup, anchor } => {
            RegionCommand::OpenPopup { popup, anchor: translated_rect(anchor, content.x, content.y) }
        }
        RegionCommand::OpenHostedPopover { popover, below } => {
            RegionCommand::OpenHostedPopover { popover, below: translated_rect(below, content.x, content.y) }
        }
        RegionCommand::OpenColourPicker { control_id, colour, has_alpha, below } => RegionCommand::OpenColourPicker {
            control_id,
            colour,
            has_alpha,
            below: translated_rect(below, content.x, content.y),
        },
        RegionCommand::StartDrag { payload, from } => {
            RegionCommand::StartDrag { payload, from: translated_rect(from, content.x, content.y) }
        }
        other => other,
    }
}
