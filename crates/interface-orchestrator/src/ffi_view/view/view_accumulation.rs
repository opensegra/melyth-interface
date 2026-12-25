use std::time::{Duration, Instant};

use melyth_engine_session::view_accumulation_inputs::ViewAccumulationInputs;

use crate::ffi_view::view::view_core::View;
use melyth_render::view_engine_session::ViewEngineSession;

const CAPTURE_REFINE_LIMIT: Duration = Duration::from_secs(10);

impl View {
    fn accumulation_inputs<'view>(&'view self, session: &dyn ViewEngineSession) -> ViewAccumulationInputs<'view> {
        ViewAccumulationInputs {
            revision: self.synced_revision,
            camera: self.camera,
            viewport_size: self.viewport.size(),
            shading: &self.shading,
            chosen_shading: &self.chosen_shading,
            pixels_per_point: self.pixels_per_point,
            through_camera: self.looked_through_camera(session),
            shown_frame: self.shown_frame().map(|frame| (frame.low.to_array(), frame.high.to_array())),
        }
    }

    pub fn advance_accumulation(&mut self, session: &mut dyn ViewEngineSession) {
        let through_camera = self.looked_through_camera(session);
        let shown_frame = self.shown_frame().map(|frame| (frame.low.to_array(), frame.high.to_array()));
        let View { view_id, synced_revision, camera, viewport, gpu, shading, chosen_shading, pixels_per_point, .. } =
            self;
        let inputs = ViewAccumulationInputs {
            revision: *synced_revision,
            camera: *camera,
            viewport_size: viewport.size(),
            shading,
            chosen_shading,
            pixels_per_point: *pixels_per_point,
            through_camera,
            shown_frame,
        };

        session.advance_view_accumulation(*view_id, (&mut **viewport, &*gpu), &inputs);
    }

    pub fn refine_for_capture(&mut self, session: &mut dyn ViewEngineSession) {
        let started = Instant::now();

        self.advance_accumulation(session);

        while self.refines(session) && started.elapsed() < CAPTURE_REFINE_LIMIT {
            self.advance_accumulation(session);
        }
    }

    pub fn refines(&self, session: &dyn ViewEngineSession) -> bool {
        session.view_refines(self.view_id, &self.accumulation_inputs(session))
    }

    pub fn wants_frames(&self, session: &dyn ViewEngineSession) -> bool {
        self.compiles_materials() || self.refines(session) || session.view_accumulation_posting(self.view_id)
    }
}
