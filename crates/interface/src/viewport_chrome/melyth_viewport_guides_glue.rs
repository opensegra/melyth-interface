use crate::viewport_chrome::viewport_guides_snapshot::{
    CameraFrameFacts, FirstPersonFacts, HelplineFacts, HelplineShape, NdofAxisFacts, NdofGuideFacts, ScreenAxisFacts,
};
use glam::Vec2;
use melyth_action_values::area_view_settings::QuadViewSettings;
use melyth_actions::render_gpu_core::axis_color_encoded;
use melyth_actions::render_viewport_tools::first_person_navigation::FirstPersonMode;
use melyth_engine_session::transform_shown::{HelplineKind, TransformHelpline};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface_orchestrator::ffi_view::first_person_state::FirstPersonViewStatus;
use melyth_interface_orchestrator::ffi_view::ndof_view::ndof_settings_from;
use melyth_interface_orchestrator::ffi_view::view::view_core::View;
use melyth_screen_values::navigation_axes::screen_axes;

pub const SHOWS_AXIS_BIT: u32 = 13;

pub const SHOWS_CENTRE_BIT: u32 = 14;

pub const FRACTION_STEPS: f64 = 100.0;

pub const BEHIND_MARGIN_FPS: f64 = 0.5;

pub fn point_of([x, y]: [f32; 2], pixels_per_point: f32) -> RegionPoint {
    RegionPoint { x: x / pixels_per_point, y: y / pixels_per_point }
}

pub fn shape_of(kind: HelplineKind) -> HelplineShape {
    match kind {
        HelplineKind::Move => HelplineShape::Move,
        HelplineKind::Angle => HelplineShape::Angle,
        HelplineKind::Spring => HelplineShape::Spring,
        HelplineKind::AxisArrows => HelplineShape::AxisArrows,
        HelplineKind::Trackball => HelplineShape::Trackball,
        HelplineKind::ErrorDash => HelplineShape::ErrorDash,
        HelplineKind::Error => HelplineShape::Error,
    }
}

pub fn helpline_of(
    helpline: Option<TransformHelpline>,
    pointer_pixel: Option<Vec2>,
    pixels_per_point: f32,
) -> Option<HelplineFacts> {
    let helpline = helpline?;
    let pointer = pointer_pixel? / pixels_per_point;
    let [centre_x, centre_y] = helpline.centre_pixel;

    Some(HelplineFacts {
        shape: shape_of(helpline.kind),
        centre: RegionPoint { x: centre_x / pixels_per_point, y: centre_y / pixels_per_point },
        pointer: RegionPoint { x: pointer.x, y: pointer.y },
        axis_direction: (helpline.axis_direction[0], helpline.axis_direction[1]),
        arrow_colours: helpline
            .arrow_colors
            .map(|colours| colours.map(|[red, green, blue]| Rgba::new(red, green, blue, 1.0))),
    })
}

pub fn first_person_of(status: &FirstPersonViewStatus, pixels_per_point: f32) -> Option<FirstPersonFacts> {
    let [low_x, low_y, high_x, high_y] = status.frame();
    let mode = if status.flies() { FirstPersonMode::Fly } else { FirstPersonMode::Walk };

    Some(FirstPersonFacts {
        mode,
        low: RegionPoint { x: low_x / pixels_per_point, y: low_y / pixels_per_point },
        high: RegionPoint { x: high_x / pixels_per_point, y: high_y / pixels_per_point },
    })
}

pub fn ndof_of(shown: &View, pixels_per_point: f32) -> Option<NdofGuideFacts> {
    let (mode, flags) = shown.ndof_guide_request?;
    let settings = ndof_settings_from(mode, flags);
    let guide =
        shown.ndof_guide(&settings, flags & (1 << SHOWS_AXIS_BIT) != 0, flags & (1 << SHOWS_CENTRE_BIT) != 0)?;
    let axis = guide.axis.as_ref().and_then(|axis| {
        Some(NdofAxisFacts {
            centre: point_of(axis.centre?, pixels_per_point),
            ends: axis.ends.iter().flatten().map(|pixel| point_of(*pixel, pixels_per_point)).collect(),
            ring: axis.ring.iter().map(|pixel| point_of(*pixel, pixels_per_point)).collect(),
        })
    });

    Some(NdofGuideFacts { axis, centre: guide.centre.map(|centre| point_of(centre, pixels_per_point)) })
}

pub fn camera_frame_of(shown: &View, pixels_per_point: f32) -> Option<CameraFrameFacts> {
    let frame = shown.shown_frame()?;
    let overlays = &shown.scene_options.overlays;
    let size = shown.size_pixels() / pixels_per_point;
    let low = (frame.low + Vec2::ONE) * 0.5 * size;
    let high = (frame.high + Vec2::ONE) * 0.5 * size;
    let shows_guides = overlays.shown && overlays.camera_guides;

    Some(CameraFrameFacts {
        frame: PointRect::new(low.x, size.y - high.y, high.x - low.x, high.y - low.y),
        passepartout_alpha: frame.passepartout_alpha.filter(|alpha| *alpha > 0.0 && overlays.camera_passepartout),
        guides: shows_guides.then(|| frame.guides.clone()),
        name: frame.name.clone().filter(|_| shows_guides && overlays.text),
        locks_camera: shown.moves_camera_object(),
    })
}

pub fn axes_of(shown: &View) -> Vec<ScreenAxisFacts> {
    let rotation = shown.camera.rotation;
    let basis: Vec<Vec<f64>> = [glam::Vec3::X, glam::Vec3::Y, glam::Vec3::Z]
        .into_iter()
        .map(|direction| (rotation * direction).to_array().into_iter().map(f64::from).collect())
        .collect();

    screen_axes(&basis)
        .into_iter()
        .map(|axis| {
            let index = axis.axis.axis_index();
            let [red, green, blue] = axis_color_encoded(index);

            ScreenAxisFacts {
                axis_index: index,
                positive: axis.axis.is_positive(),
                right: axis.right as f32,
                up: axis.up as f32,
                colour: Rgba::new(red, green, blue, 1.0),
            }
        })
        .collect()
}

pub fn apply_quad_centre(shown: &mut View, shown_value: &ShownValue) -> bool {
    let ShownValue::Reals(reals) = shown_value else { return false };
    let [width_share, height_share_from_bottom, snaps] = reals.as_slice() else { return false };

    let mut quad: QuadViewSettings = shown.quad_view;

    quad.move_centre(*width_share, *height_share_from_bottom, *snaps > 0.5);
    shown.set_quad_view(quad);

    true
}
