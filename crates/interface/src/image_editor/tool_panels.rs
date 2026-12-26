use crate::hit_path::region_event::{RegionCommand, RegionEvent};
use crate::image_editor_drawing::image_editor_painter::ImageEditorPainter;
use crate::region::draw_translation::{moved_item, moved_rect, moved_target};
use crate::region::interface_region::InterfaceRegion;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

pub const TOOL_PANELS_TAB: &str = "tool";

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

pub fn moved_command(command: RegionCommand, by: RegionPoint) -> RegionCommand {
    match command {
        RegionCommand::OpenMenu { control_id, options, below } => {
            RegionCommand::OpenMenu { control_id, options, below: moved_rect(below, by) }
        }
        RegionCommand::OpenOperationMenu { control_id, choices, below } => {
            RegionCommand::OpenOperationMenu { control_id, choices, below: moved_rect(below, by) }
        }
        RegionCommand::OpenRecordedMenu { menu, below } => {
            RegionCommand::OpenRecordedMenu { menu, below: moved_rect(below, by) }
        }
        RegionCommand::OpenIconGrid { control_id, options, pictures, chosen, below } => {
            RegionCommand::OpenIconGrid { control_id, options, pictures, chosen, below: moved_rect(below, by) }
        }
        RegionCommand::OpenPopup { popup, anchor } => {
            RegionCommand::OpenPopup { popup, anchor: moved_rect(anchor, by) }
        }
        RegionCommand::OpenHostedPopover { popover, below } => {
            RegionCommand::OpenHostedPopover { popover, below: moved_rect(below, by) }
        }
        RegionCommand::OpenColourPicker { control_id, colour, has_alpha, below } => {
            RegionCommand::OpenColourPicker { control_id, colour, has_alpha, below: moved_rect(below, by) }
        }
        other => other,
    }
}

pub fn lay_out_tool_panels(
    painter: &mut ImageEditorPainter<'_>,
    panels: &mut InterfaceRegion,
    rect: PointRect,
    pixels_per_point: f32,
) {
    if panels.size_points() != (rect.width, rect.height) {
        panels.respond(&RegionEvent::Resized {
            width_points: rect.width,
            height_points: rect.height,
            pixels_per_point,
        });
    }

    let offset = RegionPoint { x: rect.x, y: rect.y };
    let laid = panels.laid_out(painter.atlas);

    painter.push_clip(rect);
    painter.draw.items.extend(laid.draw.items.iter().map(|drawn| moved_item(drawn, offset)));
    painter.pop_clip();
    painter.hits.targets.extend(laid.hits.targets.iter().map(|target| moved_target(target, offset)));
    panels.note_painted();
}

pub fn new_tool_panels() -> InterfaceRegion {
    let mut panels = InterfaceRegion::new(0.0, 0.0);

    panels.show_tab(TOOL_PANELS_TAB);

    panels
}
