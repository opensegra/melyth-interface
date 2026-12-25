use melyth_action_values::document::preferences::pick_region::PickRegion;

use super::view_core::View;
use melyth_render::view_engine_session::ViewEngineSession;

impl View {
    pub fn meshes_drawn_in(
        &mut self,
        session: &mut dyn ViewEngineSession,
        regions: &[PickRegion],
    ) -> Option<Vec<usize>> {
        self.sync(session);

        let mut meshes: Vec<usize> = Vec::new();

        for region in regions {
            for mesh in session.meshes_in_region((&self.viewport, &self.gpu), &self.camera, region).ok()? {
                if !meshes.contains(&mesh) {
                    meshes.push(mesh);
                }
            }
        }

        Some(meshes)
    }
}
