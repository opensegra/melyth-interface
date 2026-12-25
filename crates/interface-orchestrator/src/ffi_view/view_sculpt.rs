use glam::Vec2;
use melyth_actions::grease_pencil_paint_action::BrushToggle;
use melyth_engine_session::engine_session_error::EngineSessionError;
use melyth_engine_session::paint_stroke_press::PaintStrokePress;

use crate::ffi_view::view::view_core::View;
use melyth_render::view_engine_session::ViewEngineSession;

impl View {
    pub fn begin_sculpt_stroke(
        &mut self,
        session: &mut dyn ViewEngineSession,
        (pixel, pressure): (Vec2, f32),
        (inverted, brush_toggle): (bool, BrushToggle),
        gesture: u64,
    ) -> Result<bool, EngineSessionError> {
        self.sync(session);

        let press = PaintStrokePress { pixel, pressure, inverted, brush_toggle, pixel_size: self.pixels_per_point };

        session.begin_paint_stroke(self.view_id, self.view_projection(), press, gesture)
    }

    pub fn move_sculpt_stroke(
        &mut self,
        session: &mut dyn ViewEngineSession,
        pointer: (Vec2, f32),
    ) -> Result<(), EngineSessionError> {
        if self.move_grease_pencil_stroke(pointer.0) {
            return Ok(());
        }

        session.move_paint_stroke(self.view_id, pointer)
    }

    pub fn end_sculpt_stroke(
        &mut self,
        session: &mut dyn ViewEngineSession,
        pixel: Vec2,
    ) -> Result<(), EngineSessionError> {
        if self.end_grease_pencil_stroke(session, pixel).is_some() {
            return Ok(());
        }

        session.end_paint_stroke(self.view_id, pixel)
    }
}
