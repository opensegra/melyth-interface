use melyth_actions_core::uv::uv_action::UvAction;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::radial_control::{
    RadialControl, RadialControlKind, RadialControlTarget, center_offset,
};

use crate::hit_path::region_event::KeyModifiers;
use crate::image_editor::engine_request::ImageEditorCommand;
use crate::image_editor::image_editor_controls::{SCULPT_SIZE, SCULPT_STRENGTH};
use crate::image_editor::image_editor_shown::UvSculptShown;
use crate::image_editor::tool_settings_layout::LARGEST_SCULPT_SIZE;

fn pixel_of(point: RegionPoint, pixels_per_point: f64) -> [f64; 2] {
    [f64::from(point.x) * pixels_per_point, f64::from(point.y) * pixels_per_point]
}

pub fn sculpt_radial_target_of(key: &str, modifiers: KeyModifiers) -> Option<RadialControlTarget> {
    if key != "f" || modifiers.command || modifiers.control || modifiers.option {
        return None;
    }

    Some(if modifiers.shift { RadialControlTarget::Strength } else { RadialControlTarget::Size })
}

pub fn begin_sculpt_radial(
    sculpt: &UvSculptShown,
    target: RadialControlTarget,
    pointer: RegionPoint,
    pixels_per_point: f64,
    gesture: u64,
) -> Option<RadialControl> {
    let (path, kind, range, initial_value) = match target {
        RadialControlTarget::Size => {
            (SCULPT_SIZE, RadialControlKind::PixelDiameter, [1.0, LARGEST_SCULPT_SIZE], sculpt.size_pixels)
        }
        RadialControlTarget::Strength => (SCULPT_STRENGTH, RadialControlKind::Factor, [0.0, 1.0], sculpt.strength),
        _ => return None,
    };
    let start_pixel = pixel_of(pointer, pixels_per_point);
    let offset = center_offset(kind, initial_value, pixels_per_point);

    Some(RadialControl {
        path: path.to_owned(),
        kind,
        range,
        initial_value,
        center_pixel: [start_pixel[0] - offset[0], start_pixel[1] - offset[1]],
        pixels_per_point,
        gesture,
        target: Some(target),
        start_pixel,
        slow_anchor: None,
        current_value: initial_value,
    })
}

pub fn follow_sculpt_radial(radial: &mut RadialControl, point: RegionPoint, modifiers: KeyModifiers) {
    let pixel = pixel_of(point, radial.pixels_per_point);

    radial.slow_anchor = if modifiers.shift { radial.slow_anchor.or(Some(pixel)) } else { None };
    radial.current_value = radial.chosen_value(pixel, modifiers.shift, modifiers.control || modifiers.command);
}

pub fn confirm_sculpt_radial(radial: &RadialControl) -> Vec<ImageEditorCommand> {
    let (size, strength) = match radial.target {
        Some(RadialControlTarget::Size) => (Some(radial.current_value.round().max(1.0) as u32), None),
        Some(RadialControlTarget::Strength) => (None, Some(radial.current_value.clamp(0.0, 1.0) as f32)),
        _ => return Vec::new(),
    };

    vec![ImageEditorCommand::Apply(Box::new(Action::Uv(UvAction::SetSculptSettings {
        size,
        strength,
        falloff: None,
        lock_borders: None,
        all_islands: None,
        relax_method: None,
        laplacian: None,
        gesture: None,
    })))]
}

pub fn sculpt_radial_ring(radial: &RadialControl) -> (RegionPoint, f32) {
    let [x, y] = radial.center_point();
    let radius_points = radial.shown_radius_pixels() / radial.pixels_per_point;

    (RegionPoint { x: x as f32, y: y as f32 }, radius_points as f32)
}
