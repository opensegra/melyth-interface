use glam::Vec2;
use melyth_engine_session::engine_session_error::EngineSessionError;
use melyth_engine_session::view_projection::ViewProjection;
use melyth_render::renderer_core_viewport_new::renderer::{MarkerShape, ScreenMarker, ToolOverlay};
use melyth_render::view_engine_session::ViewEngineSession;
use melyth_render_core::gpu_core::vertex_layouts::LineVertex;

use crate::ffi_view::view::view_core::View;
use crate::interpolation_drag::InterpolationDrag;
use crate::shape_edit::{ControlRank, ShapeEdit, ShownControl, StrokeShape};

const OUTLINE_COLOR: [f32; 4] = [0.9, 0.9, 0.9, 1.0];
const JOIN_COLOR: [f32; 4] = [1.0, 0.6, 0.2, 1.0];
const HANDLE_COLOR: [f32; 4] = [0.4, 0.8, 1.0, 1.0];
const JOIN_RADIUS_POINTS: f32 = 4.0;
const HANDLE_RADIUS_POINTS: f32 = 2.5;
const ACTIVE_SCALE: f32 = 1.5;
const MARKER_DEPTH_METRES: f32 = 1.0;

fn control_marker(control: &ShownControl, view: &ViewProjection) -> ScreenMarker {
    let (origin, direction) = view.pixel_ray(control.pixel);
    let (radius_points, color) = match control.rank {
        ControlRank::Join => (JOIN_RADIUS_POINTS, JOIN_COLOR),
        ControlRank::Center => (JOIN_RADIUS_POINTS, HANDLE_COLOR),
        ControlRank::Handle => (HANDLE_RADIUS_POINTS, HANDLE_COLOR),
    };
    let scale = if control.is_active { ACTIVE_SCALE } else { 1.0 };

    ScreenMarker {
        center: origin + direction * MARKER_DEPTH_METRES,
        radius_points: radius_points * scale,
        shape: MarkerShape::Dot,
        color,
    }
}

impl View {
    pub fn begin_shape_edit(&mut self, session: &mut dyn ViewEngineSession, shape: StrokeShape, pixel: Vec2) -> bool {
        self.sync(session);

        let edit = ShapeEdit::started(shape, pixel);

        if session.stroke_shape_outline(self.view_projection(), &edit.action()).is_empty() {
            return false;
        }

        self.shape_edit = Some(edit);

        true
    }

    pub fn confirm_shape_edit(&mut self, session: &mut dyn ViewEngineSession) -> bool {
        let Some(edit) = self.shape_edit.take() else { return false };

        session.apply_stroke_action(self.view_projection(), edit.action())
    }

    pub fn shape_edit_overlay(
        &self,
        session: &mut dyn ViewEngineSession,
        view: &ViewProjection,
    ) -> Option<ToolOverlay> {
        let edit = self.shape_edit.as_ref()?;
        let outline = session.stroke_shape_outline(*view, &edit.action());
        let front_lines = outline.windows(2).flatten().map(|point| LineVertex::new(*point, OUTLINE_COLOR)).collect();
        let front_markers = edit.shown_controls().iter().map(|control| control_marker(control, view)).collect();

        Some(ToolOverlay { front_lines, front_markers, ..ToolOverlay::default() })
    }

    pub fn begin_interpolation_drag(
        &mut self,
        session: &mut dyn ViewEngineSession,
        use_selection: bool,
        gesture: u64,
    ) -> bool {
        let Some(starting_factor) = session.interpolation_factor(use_selection) else { return false };
        let drag = InterpolationDrag::started(starting_factor, use_selection, gesture);

        if session.interpolate_strokes(drag.shift(), use_selection, gesture).is_err() {
            return false;
        }

        self.interpolation_drag = Some(drag);

        true
    }

    pub fn show_interpolation(&mut self, session: &mut dyn ViewEngineSession) -> Result<(), EngineSessionError> {
        let Some(drag) = self.interpolation_drag.as_ref() else { return Ok(()) };

        session.interpolate_strokes(drag.shift(), drag.use_selection(), drag.gesture())
    }

    pub fn cancel_interpolation_drag(&mut self, session: &mut dyn ViewEngineSession) {
        if let Some(drag) = self.interpolation_drag.take() {
            session.cancel_gesture(drag.gesture());
        }
    }
}

#[cfg(test)]
mod tests {
    use melyth_actions::render_gpu_core::OrbitCamera;

    use super::*;

    #[test]
    fn a_control_is_drawn_under_its_pixel_and_grows_when_active() {
        let view = ViewProjection { camera: OrbitCamera::startup(), width_pixels: 1000.0, height_pixels: 800.0 };
        let pixel = Vec2::new(250.0, 600.0);
        let still = control_marker(&ShownControl { pixel, rank: ControlRank::Join, is_active: false }, &view);
        let active = control_marker(&ShownControl { pixel, rank: ControlRank::Join, is_active: true }, &view);
        let shown = view.screen_point_of(still.center).unwrap_or_else(|| panic!("the control is in view"));

        assert!(shown.distance(pixel) < 0.5, "{shown}");
        assert!(active.radius_points > still.radius_points);
    }
}
