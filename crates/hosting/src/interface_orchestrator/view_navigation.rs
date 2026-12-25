use crate::ffi_host::melyth_engine::MelythEngine;
use crate::operator_connector::record_view_operation;
use glam::Vec2;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_interface_orchestrator::ffi_view::view_operator_variants::{
    axis_named, chosen_object_gizmos, orbit_turn_named, pan_delta_points_named, screen_turn_named, shading_kind_named,
};

use crate::interface_orchestrator::view_operators::{ViewOperator, ViewOperatorPlace};

const ANIMATED: bool = true;
const AUTO_PERSPECTIVE: bool = true;
const ROTATION_ANGLE_RADIANS: f32 = std::f32::consts::PI / 12.0;
const ZOOM_STEP_FACTOR: f32 = 1.2;

pub const ROWS: &[ViewOperator] = &[
    ViewOperator { id: OperatorId::VIEW3D_VIEW_ALL, choice: "", run: framed_all },
    ViewOperator { id: OperatorId::VIEW3D_VIEW_SELECTED, choice: "", run: framed_selected },
    ViewOperator { id: OperatorId::VIEW3D_VIEW_CENTER_CAMERA, choice: "", run: framed_camera_bounds },
    ViewOperator { id: OperatorId::VIEW3D_VIEW_CENTER_CURSOR, choice: "", run: centred_on_cursor },
    ViewOperator { id: OperatorId::VIEW3D_VIEW_CENTER_PICK, choice: "", run: centred_on_pointer },
    ViewOperator { id: OperatorId::VIEW3D_VIEW_CENTER_LOCK, choice: "", run: centred_lock },
    ViewOperator { id: OperatorId::VIEW3D_VIEW_ORBIT, choice: "", run: orbited_step },
    ViewOperator { id: OperatorId::VIEW3D_DOLLY, choice: "", run: dollied_step },
    ViewOperator { id: OperatorId::VIEW3D_ZOOM, choice: "", run: zoomed_step },
    ViewOperator { id: OperatorId::VIEW3D_ZOOM_BORDER, choice: "", run: zoomed_region },
    ViewOperator { id: OperatorId::VIEW3D_ZOOM_CAMERA_1_TO_1, choice: "", run: zoomed_camera_one_to_one },
    ViewOperator { id: OperatorId::VIEW3D_VIEW_AXIS, choice: "align_active", run: turned_to_active_axis },
    ViewOperator { id: OperatorId::VIEW3D_VIEW_AXIS, choice: "relative", run: turned_to_nearest_axis },
    ViewOperator { id: OperatorId::VIEW3D_VIEW_AXIS, choice: "", run: looked_from_axis },
    ViewOperator { id: OperatorId::VIEW3D_VIEW_PAN, choice: "", run: panned_view },
    ViewOperator { id: OperatorId::VIEW3D_VIEW_ROLL, choice: "", run: rolled_view },
    ViewOperator { id: OperatorId::VIEW3D_VIEW_CAMERA, choice: "", run: toggled_camera_view },
    ViewOperator { id: OperatorId::VIEW3D_LOCALVIEW, choice: "", run: toggled_local_view },
    ViewOperator { id: OperatorId::VIEW3D_LOCALVIEW_REMOVE_FROM, choice: "", run: removed_from_local_view },
    ViewOperator { id: OperatorId::VIEW3D_CLIP_BORDER, choice: "", run: clipped_border },
    ViewOperator { id: OperatorId::VIEW3D_RENDER_BORDER, choice: "", run: bordered_render },
    ViewOperator { id: OperatorId::VIEW3D_CLEAR_RENDER_BORDER, choice: "", run: cleared_render_border },
    ViewOperator { id: OperatorId::VIEW3D_TOGGLE_SHADING, choice: "", run: toggled_shading },
    ViewOperator { id: OperatorId::VIEW3D_TRANSFORM_GIZMO_SET, choice: "", run: set_object_gizmos },
    ViewOperator { id: OperatorId::VIEW3D_VIEW_PERSPORTHO, choice: "", run: toggled_projection },
];

fn angle_radians_of(variant: &OperatorChoice, fallback: f32) -> f32 {
    variant.number_of(ChoiceWord::Angle).map_or(fallback, |angle| angle as f32)
}

fn steps_of(variant: &OperatorChoice, fallback: i32) -> i32 {
    variant.number_of(ChoiceWord::Delta).map_or(fallback, |steps| steps as i32)
}

fn framed_all(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    let including_origin = variant.names(ChoiceWord::UseAllRegions);

    melyth.with_session(place.view, |view, session| view.frame_all(session, ANIMATED, including_origin));

    true
}

fn framed_selected(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let mut framed = false;

    melyth.with_session(place.view, |view, session| framed = view.frame_selected(session, ANIMATED));

    framed
}

fn framed_camera_bounds(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let mut framed = false;

    melyth.with_session(place.view, |view, _| framed = view.frame_camera_bounds());

    framed
}

fn centred_on_cursor(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    melyth.with_session(place.view, |view, session| view.centre_on_cursor(session, ANIMATED));

    true
}

fn centred_on_pointer(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let pixel = Vec2::new(place.pixel.0, place.pixel.1);

    melyth.with_session(place.view, |view, session| view.centre_on_pointer(session, pixel, ANIMATED));

    true
}

fn centred_lock(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let mut centred = false;

    melyth.with_session(place.view, |view, _| centred = view.centre_lock());

    centred
}

fn orbited_step(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    let turn = orbit_turn_named(variant);

    let angle_radians = angle_radians_of(variant, ROTATION_ANGLE_RADIANS);

    melyth.with_session(place.view, |view, _| view.orbit_step(turn, angle_radians, AUTO_PERSPECTIVE, ANIMATED));

    true
}

fn dollied_step(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    let steps_in = steps_of(variant, 1);

    melyth.with_session(place.view, |view, _| view.dolly_step(steps_in));

    true
}

fn zoomed_step(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    let steps = steps_of(variant, 1);
    let factor = ZOOM_STEP_FACTOR.powi(steps);
    let toward_pixel = Some(Vec2::new(place.pixel.0, place.pixel.1));

    melyth.with_session(place.view, |view, _| view.zoom_by(factor, toward_pixel));

    true
}

fn zoomed_region(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    let corner = Vec2::new(place.pixel.0, place.pixel.1);
    let zoom_out = variant.names(ChoiceWord::ZoomOut);
    let mut zoomed = false;

    melyth.with_session(place.view, |view, session| {
        zoomed = view.zoom_region(session, [corner, corner], zoom_out, ANIMATED)
    });

    zoomed
}

fn zoomed_camera_one_to_one(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let mut zoomed = false;

    melyth.with_session(place.view, |view, session| zoomed = view.zoom_camera_one_to_one(session));

    zoomed
}

fn turned_to_active_axis(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    let Some(axis) = axis_named(variant) else {
        return false;
    };

    melyth.with_session(place.view, |view, session| view.align_to_active(session, axis, AUTO_PERSPECTIVE, ANIMATED));

    true
}

fn looked_from_axis(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    let Some(axis) = axis_named(variant) else {
        return false;
    };

    melyth.with_session(place.view, |view, _| view.look_from(axis, false, AUTO_PERSPECTIVE, ANIMATED));

    true
}

fn turned_to_nearest_axis(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    let turn = screen_turn_named(variant);

    melyth.with_session(place.view, |view, _| view.turn_to_nearest_axis(turn, false, AUTO_PERSPECTIVE, ANIMATED));

    true
}

fn panned_view(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    melyth.with_session(place.view, |view, _| {
        let size_pixels = view.size_pixels();
        let scale = view.pixels_per_point.max(1.0);
        let delta = pan_delta_points_named(variant, scale);

        view.pan(delta, (size_pixels.x / scale, size_pixels.y / scale));
    });

    true
}

fn rolled_view(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    let turning_left = variant.names(ChoiceWord::Left);
    let angle_radians = match turning_left {
        true => -angle_radians_of(variant, ROTATION_ANGLE_RADIANS),
        false => angle_radians_of(variant, ROTATION_ANGLE_RADIANS),
    };

    melyth.with_session(place.view, |view, _| view.roll(angle_radians, ANIMATED));

    true
}

fn toggled_camera_view(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let mut toggled = false;

    melyth.with_session(place.view, |view, session| toggled = view.toggle_camera_view(session, ANIMATED));

    toggled
}

fn toggled_local_view(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    let frame_selected = !variant.names(ChoiceWord::NoFrameSelected);
    let mut toggled = false;

    melyth.with_session(place.view, |view, session| toggled = view.toggle_local_view(session, frame_selected));

    if toggled {
        record_view_operation(melyth, OperatorId::VIEW3D_LOCALVIEW, variant);
    }

    toggled
}

fn removed_from_local_view(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let mut removed = false;

    melyth.with_session(place.view, |view, session| removed = view.remove_from_local_view(session));

    removed
}

fn clipped_border(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let corner = Vec2::new(place.pixel.0, place.pixel.1);
    let mut clipped = false;

    melyth.with_session(place.view, |view, _| clipped = view.clip_border(corner, corner));

    clipped
}

fn bordered_render(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let corner = Vec2::new(place.pixel.0, place.pixel.1);
    let mut bordered = false;

    melyth.with_session(place.view, |view, _| bordered = view.render_border(corner, corner).is_some());

    bordered
}

fn cleared_render_border(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let mut clears_scene_region = true;

    melyth.with_session(place.view, |view, _| clears_scene_region = view.clear_render_border());

    if !clears_scene_region {
        record_view_operation(melyth, OperatorId::VIEW3D_CLEAR_RENDER_BORDER, &OperatorChoice::default());
    }

    !clears_scene_region
}

fn set_object_gizmos(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    melyth.with_session(place.view, |view, _| {
        view.set_gizmos(chosen_object_gizmos(variant, view.gizmo_settings(), place.modifiers.shift));
    });

    true
}

fn toggled_shading(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    let Some(kind) = shading_kind_named(variant) else {
        return false;
    };

    melyth.with_session(place.view, |view, _| {
        let mut shading = view.chosen_shading.clone();

        shading.toggle_kind(kind);
        view.set_shading(shading);
    });

    true
}

fn toggled_projection(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    melyth.with_session(place.view, |view, _| {
        let leaves_camera = view.is_through_camera();

        view.camera = view.settled_camera();
        view.flight = None;

        if leaves_camera {
            view.leave_camera_view_in_place();
            view.camera.orthographic = true;

            return;
        }

        view.camera.orthographic = !view.camera.orthographic;
    });

    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::operator_connection::choice::OperatorChoice;

    #[test]
    fn an_orbit_variant_carries_its_angle() {
        assert!(
            (angle_radians_of(&OperatorChoice::parse_choice("angle_3.1415927.orbitright"), 0.0) - std::f32::consts::PI)
                .abs()
                < 1e-5
        );
        assert_eq!(
            angle_radians_of(&OperatorChoice::parse_choice("orbitup"), ROTATION_ANGLE_RADIANS),
            ROTATION_ANGLE_RADIANS
        );
    }

    #[test]
    fn a_numpad_orbit_or_roll_without_an_angle_turns_by_the_reference_s_fifteen_degrees() {
        assert!(
            (ROTATION_ANGLE_RADIANS.to_degrees() - 15.0).abs() < 1e-4,
            "view_orbit and view_roll fall back to U.pad_rot_angle, 15 degrees by default \
             (melyth/source/melyth/editors/space_view3d/view3d_navigate_view_orbit.cc:53, \
             melyth/source/melyth/blenloader/intern/versioning_userdef.cc:845)"
        );
    }

    #[test]
    fn a_delta_variant_carries_its_step_count() {
        assert_eq!(steps_of(&OperatorChoice::parse_choice("delta_1"), 0), 1);
        assert_eq!(steps_of(&OperatorChoice::parse_choice(""), 7), 7);
    }
}
