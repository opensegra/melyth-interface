use crate::ffi_view::view::view_core::View;
use melyth_render::view_engine_session::ViewEngineSession;

impl View {
    pub fn begin_point_normals(&mut self, session: &mut dyn ViewEngineSession, gesture: u64) -> bool {
        self.sync(session);

        session.begin_point_normals(self.view_id, gesture)
    }
}
