use glam::{Mat3, Vec3};
use melyth_action_values::document::part::transform_reference_axes::{melyth_vector, reference_euler_matrix};
use melyth_action_values::grease_pencil::cursor::Cursor3d;
use melyth_action_values::grease_pencil::object_rotation::{RotationMode, quaternion_from_scalar_first};
use melyth_actions::render_gpu_core::axis_color_encoded;
use melyth_engine_session::view_projection::ViewProjection;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::viewport_chrome::chrome_colours::overlay_colour;
use crate::viewport_chrome::chrome_mode::ChromeMode;
use crate::viewport_chrome::viewport_guides_snapshot::{CursorFacts, CursorStroke};

const WIDGET_UNIT_POINTS: f32 = 20.0;
const LINE_START: f32 = 0.25;
const COLOUR_START: f32 = 0.85;
const LINE_END: f32 = 1.0;
const NEGATIVE_WHITE_SHARE: f32 = 0.25;
const NEGATIVE_SHADE: f32 = 60.0 / 255.0;

pub fn hides_cursor(mode: ChromeMode) -> bool {
    matches!(mode, ChromeMode::Sculpt | ChromeMode::VertexPaint | ChromeMode::WeightPaint | ChromeMode::TexturePaint)
}

fn reference_rotation(cursor: &Cursor3d) -> Mat3 {
    let rotation = &cursor.rotation;

    match rotation.mode {
        RotationMode::Xyz => reference_euler_matrix(cursor.reference_euler_radians),
        RotationMode::Quaternion => Mat3::from_quat(quaternion_from_scalar_first(rotation.quaternion)),
        RotationMode::AxisAngle => {
            let [angle, x, y, z] = rotation.axis_angle;

            Vec3::new(x, y, z).try_normalize().map_or(Mat3::IDENTITY, |axis| Mat3::from_axis_angle(axis, angle))
        }
        euler => euler.euler_matrix(rotation.euler_radians),
    }
}

fn axis_colour(axis: usize, positive: bool) -> Rgba {
    let shown = axis_color_encoded(axis).map(|channel| {
        if positive {
            channel
        } else {
            (channel + (1.0 - channel) * NEGATIVE_WHITE_SHARE - NEGATIVE_SHADE).clamp(0.0, 1.0)
        }
    });

    Rgba::new(shown[0], shown[1], shown[2], 1.0)
}

pub fn cursor_facts(cursor: &Cursor3d, projection: &ViewProjection, pixels_per_point: f32) -> Option<CursorFacts> {
    let location = Vec3::from(cursor.location_metres);
    let point_at = |world_point: Vec3| {
        projection
            .screen_point_of(world_point)
            .map(|pixel| RegionPoint { x: pixel.x / pixels_per_point, y: pixel.y / pixels_per_point })
    };
    let centre = point_at(location)?;
    let unit_metres = projection.world_per_pixel_at(location) * WIDGET_UNIT_POINTS * pixels_per_point;
    let rotation = reference_rotation(cursor);
    let mut strokes = Vec::with_capacity(12);

    for axis in 0..3 {
        for (positive, sign) in [(true, 1.0), (false, -1.0)] {
            let along = melyth_vector(rotation.col(axis)) * sign * unit_metres;
            let reached = |share: f32| point_at(location + along * share);
            let parts =
                [(LINE_START, COLOUR_START, overlay_colour()), (COLOUR_START, LINE_END, axis_colour(axis, positive))];

            strokes.extend(parts.into_iter().filter_map(|(from, to, colour)| {
                Some(CursorStroke { from: reached(from)?, to: reached(to)?, colour })
            }));
        }
    }

    Some(CursorFacts { centre, strokes })
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_actions::render_gpu_core::OrbitCamera;

    fn projection() -> ViewProjection {
        ViewProjection { camera: OrbitCamera::startup(), width_pixels: 800.0, height_pixels: 600.0 }
    }

    fn facts_of(cursor: &Cursor3d, pixels_per_point: f32) -> CursorFacts {
        cursor_facts(cursor, &projection(), pixels_per_point)
            .unwrap_or_else(|| panic!("the cursor is in front of the start-up camera"))
    }

    #[test]
    fn six_arms_carry_a_dark_and_a_coloured_part_each() {
        let facts = facts_of(&Cursor3d::default(), 1.0);

        assert_eq!(facts.strokes.len(), 12);
        assert_eq!(facts.strokes.iter().filter(|stroke| stroke.colour == overlay_colour()).count(), 6);
    }

    #[test]
    fn a_denser_screen_keeps_the_arms_the_same_length_in_points() {
        let length = |facts: &CursorFacts| {
            let tip = facts.strokes[1].to;

            (tip.x - facts.centre.x).hypot(tip.y - facts.centre.y)
        };
        let single = length(&facts_of(&Cursor3d::default(), 1.0));
        let double = length(&facts_of(&Cursor3d::default(), 2.0));

        assert!((single - double).abs() < 1.0, "{single} and {double} points");
    }

    #[test]
    fn a_turned_cursor_turns_its_arms() {
        let turned =
            Cursor3d { reference_euler_radians: [0.0, 0.0, std::f32::consts::FRAC_PI_4], ..Cursor3d::default() };

        assert_ne!(facts_of(&Cursor3d::default(), 1.0).strokes, facts_of(&turned, 1.0).strokes);
    }
}
