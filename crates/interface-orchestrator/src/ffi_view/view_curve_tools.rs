use glam::Vec2;
use melyth_actions::node_operations::curve_tools::{CurvePenOptions, CurvesPenOptions};
use melyth_actions::operator_ids::Action;
use melyth_actions::render_gpu_core_shading_pipelines::ShadingKind;
use melyth_engine_session::engine_session_error::EngineSessionError;
use melyth_foundation::names::serde_defaults::serde_defaults;

use crate::ffi_view::view::view_core::View;
use melyth_render::view_engine_session::ViewEngineSession;

impl View {
    pub fn begin_curve_draw(
        &mut self,
        session: &mut dyn ViewEngineSession,
        pointer: (Vec2, f32),
        hair_shape: (bool, bool),
    ) -> Result<(), EngineSessionError> {
        self.sync(session);

        let projection = self.view_projection();
        let shows_surfaces = self.shading.kind != ShadingKind::Wireframe;

        session.begin_curve_draw(
            self.view_id,
            &projection,
            pointer,
            (self.pixels_per_point, shows_surfaces),
            hair_shape,
        )
    }

    pub fn curve_draw_moved(&self, session: &mut dyn ViewEngineSession, pixel: Vec2, pressure: f32) {
        session.move_curve_draw(self.view_id, pixel, pressure);
    }

    pub fn finish_curve_draw(&self, session: &mut dyn ViewEngineSession, confirm: bool) -> Option<Action> {
        session.finish_curve_draw(self.view_id, confirm)
    }

    pub fn begin_curve_pen(
        &mut self,
        session: &mut dyn ViewEngineSession,
        options: CurvePenOptions,
        pixel: Vec2,
        (drag_points, gesture): (f32, u64),
    ) -> Result<(), EngineSessionError> {
        self.sync(session);

        let projection = self.view_projection();
        let display = self.scene_options.overlays.curve_handles;

        session.place_curve_pen(&projection, (options, display), (self.pixels_per_point, drag_points), (pixel, gesture))
    }

    pub fn begin_curves_pen(
        &mut self,
        session: &mut dyn ViewEngineSession,
        options: CurvesPenOptions,
        press: (Vec2, bool),
        gesture: u64,
    ) -> Result<(), EngineSessionError> {
        self.sync(session);

        let projection = self.view_projection();
        let display = self.scene_options.overlays.curve_handles;

        session.place_curves_pen(&projection, (options, display, self.pixels_per_point), press, gesture)
    }

    pub fn begin_curve_pen_default(&mut self, session: &mut dyn ViewEngineSession, pixel: Vec2, gesture: u64) -> bool {
        let Some(options) = serde_defaults::<CurvePenOptions>() else {
            return false;
        };

        self.begin_curve_pen(session, options, pixel, (3.0, gesture)).is_ok()
    }

    pub fn begin_curves_pen_default(&mut self, session: &mut dyn ViewEngineSession, pixel: Vec2, gesture: u64) -> bool {
        let Some(options) = serde_defaults::<CurvesPenOptions>() else {
            return false;
        };

        self.begin_curves_pen(session, options, (pixel, false), gesture).is_ok()
    }
}
