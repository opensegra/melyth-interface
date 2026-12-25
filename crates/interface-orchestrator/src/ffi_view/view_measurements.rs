use melyth_engine_session::measurement_labels::{MeasurementRequest, MeshMeasurementLabel};

use crate::ffi_view::view::view_core::View;
use melyth_render::view_engine_session::ViewEngineSession;

impl View {
    pub fn mesh_measurements(
        &mut self,
        session: &mut dyn ViewEngineSession,
        global: bool,
    ) -> Vec<MeshMeasurementLabel> {
        let request = MeasurementRequest {
            overlays: self.scene_options.overlays,
            global,
            transforming: self.scene_options.transforming,
        };

        session.mesh_measurements(self.view_id, request, &self.view_projection(), self.pixels_per_point)
    }

    pub fn viewer_texts(&mut self, session: &mut dyn ViewEngineSession) -> Vec<MeshMeasurementLabel> {
        session.viewer_texts(&self.view_projection(), self.pixels_per_point)
    }
}
