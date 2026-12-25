use super::view_core::*;
use melyth_actions::render_gpu_core::OrbitCamera;
use melyth_engine_session::local_view::LocalView;

impl View {
    pub fn advance_flight(&mut self) -> bool {
        let Some((flight, started)) = self.flight else { return false };

        let elapsed_seconds = started.elapsed().as_secs_f32();

        let pose = flight.pose_at(elapsed_seconds);

        (self.camera.rotation, self.camera.target, self.camera.distance) = (pose.rotation, pose.target, pose.distance);
        if flight.is_over_at(elapsed_seconds) {
            self.flight = None;
            self.finish_entering_camera();
        }

        self.flight.is_some()
    }

    pub fn local_view(&self) -> Option<&LocalView> {
        self.local_view.as_ref()
    }

    pub fn settled_camera(&self) -> OrbitCamera {
        let Some((flight, _)) = self.flight else { return self.camera };

        let pose = flight.pose_at(flight.duration_seconds());

        OrbitCamera { rotation: pose.rotation, target: pose.target, distance: pose.distance, ..self.camera }
    }
}
