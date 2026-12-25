use glam::Vec2;

use crate::ffi_view::view::view_core::View;
use melyth_render::view_engine_session::ViewEngineSession;

impl View {
    pub fn begin_bevel(
        &mut self,
        session: &mut dyn ViewEngineSession,
        pixel: Vec2,
        gesture: u64,
        affects_vertices: bool,
    ) -> bool {
        self.sync(session);

        let projection = self.view_projection();

        session.begin_bevel(self.view_id, &projection, (pixel, gesture), affects_vertices)
    }

    pub fn hold_bevel_keys(&self, session: &mut dyn ViewEngineSession, pixel: Vec2, snaps: bool, precise: bool) {
        session.hold_bevel_keys(self.view_id, pixel, snaps, precise);
    }

    pub fn pan_bevel(&self, session: &mut dyn ViewEngineSession, pixels: f32) {
        let _ = session.pan_bevel(self.view_id, pixels);
    }

    pub fn type_into_bevel(&self, session: &mut dyn ViewEngineSession, character: Option<char>) {
        let _ = session.type_into_bevel(self.view_id, character);
    }
}
