use glam::Vec2;
use melyth_engine_session::engine_session_error::EngineSessionError;
use melyth_engine_session::ruler_values::{ActiveRuler, RulerDrawing, RulerKeys};

use crate::ffi_view::view::view_core::View;
use melyth_render::view_engine_session::ViewEngineSession;

impl View {
    pub fn begin_ruler(
        &mut self,
        session: &mut dyn ViewEngineSession,
        pixel: Vec2,
        keys: RulerKeys,
        adding: bool,
    ) -> bool {
        let projection = self.view_projection();
        let Some(active) =
            session.begin_view_ruler(self.view_id, &projection, (pixel, keys, adding), self.pixels_per_point)
        else {
            return false;
        };

        self.active_ruler = Some(active);

        true
    }

    pub fn drag_ruler(&mut self, session: &mut dyn ViewEngineSession, pixel: Vec2, keys: RulerKeys) -> bool {
        let projection = self.view_projection();

        session.drag_view_ruler(self.view_id, &projection, (pixel, keys), self.pixels_per_point)
    }

    pub fn constrain_ruler(&mut self, session: &mut dyn ViewEngineSession, axis: usize) -> bool {
        session.constrain_view_ruler(self.view_id, axis)
    }

    pub fn finish_ruler(&mut self, session: &mut dyn ViewEngineSession) -> Result<(), EngineSessionError> {
        session.finish_view_ruler(self.view_id)
    }

    pub fn cancel_ruler(&mut self, session: &mut dyn ViewEngineSession) {
        if session.cancel_view_ruler(self.view_id) == Some(true) {
            self.active_ruler = None;
        }
    }

    pub fn remove_active_ruler(&mut self, session: &mut dyn ViewEngineSession) -> Result<bool, EngineSessionError> {
        let Some(active) = self.active_ruler else { return Ok(false) };

        let removed = session.remove_ruler(active)?;

        self.active_ruler = match active {
            ActiveRuler { corner: true, .. } if removed => Some(ActiveRuler { corner: false, ..active }),
            _ => None,
        };

        Ok(removed)
    }

    pub fn ruler_drawings(&self, session: &dyn ViewEngineSession) -> Vec<RulerDrawing> {
        session.ruler_drawings(self.view_id, self.active_ruler, &self.view_projection(), self.pixels_per_point)
    }
}
