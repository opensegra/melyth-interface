use glam::{Mat4, Vec2, Vec3};
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::grease_pencil::view_stereo::StereoEye;
use melyth_actions::render_gpu_core::{DepthOfField, OrbitCamera};
use melyth_engine_session::camera_framing_values::{CameraFraming, CameraFramingRequest};
use melyth_engine_session::camera_view_state::{CAMERA_ZOOM_RANGE, CameraViewState};
use melyth_foundation::mesh::angle_between_rotations;
use melyth_render::render::FlightPose;
use melyth_render::view_draw_session::ShownStereoEyes;

use crate::ffi_view::through_camera_state::{LOCK_GESTURES_START, ShownFrame, zoom_from_factor};
use crate::ffi_view::view::view_core::View;
use melyth_render::view_engine_session::ViewEngineSession;

const FRAME_MARGIN_PIXELS: f32 = 4.0;

impl View {
    pub fn is_through_camera(&self) -> bool {
        self.through.state.is_some()
    }

    pub fn view_distance_metres(&self) -> f32 {
        match self.through.own_view {
            Some(own) if self.is_through_camera() => own.distance,
            _ => self.camera.distance,
        }
    }

    pub fn region_view_matrix(&self) -> Mat4 {
        if self.is_through_camera() || !self.camera.orthographic {
            return self.camera.view_matrix();
        }

        let forward = self.camera.rotation * Vec3::NEG_Z;
        let up = self.camera.rotation * Vec3::Y;

        glam::camera::rh::view::look_to_mat4(self.camera.target, forward, up)
    }

    pub fn shown_frame(&self) -> Option<&ShownFrame> {
        self.through.frame.as_ref().filter(|_| self.is_through_camera())
    }

    pub fn set_local_camera(&mut self, camera: Option<PartId>) {
        self.through.local_camera = camera;
    }

    pub fn set_camera_lock(&mut self, locks: bool) {
        self.through.locks_camera = locks;
    }

    pub fn moves_camera_object(&self) -> bool {
        self.through.locks_camera && self.is_through_camera()
    }

    pub fn next_lock_gesture(&mut self) {
        self.through.lock_gesture = self.through.lock_gesture.max(LOCK_GESTURES_START) + 1;
    }

    pub fn looked_through_camera(&self, session: &dyn ViewEngineSession) -> Option<PartId> {
        self.is_through_camera().then(|| self.scene_camera(session)).flatten()
    }

    fn scene_camera(&self, session: &dyn ViewEngineSession) -> Option<PartId> {
        self.through.local_camera.or_else(|| session.scene_camera())
    }

    pub fn camera_depth_of_field(&self, session: &mut dyn ViewEngineSession) -> Option<DepthOfField> {
        let frame = self.through.frame.as_ref().filter(|_| self.is_through_camera())?;
        let camera = self.scene_camera(session)?;

        session.camera_depth_of_field(camera, (frame.high.x - frame.low.x) / 2.0, self.size_pixels().x)
    }

    pub fn shown_eye(&self, session: &dyn ViewEngineSession) -> Option<String> {
        session.shown_eye_name(self.scene_options.overlays.stereo.stereo_3d_camera)
    }

    fn eye_framing(
        &self,
        session: &mut dyn ViewEngineSession,
        camera: PartId,
        (state, around): (CameraViewState, OrbitCamera),
    ) -> Option<CameraFraming> {
        session.camera_framing(CameraFramingRequest {
            camera,
            state,
            around,
            size_pixels: self.size_pixels(),
            eye: self.scene_options.overlays.stereo.stereo_3d_camera,
        })
    }

    pub fn shown_stereo_eyes(&self, session: &mut dyn ViewEngineSession) -> Option<ShownStereoEyes> {
        let combines = self.scene_options.overlays.stereo.stereo_3d_camera == StereoEye::Stereo3d;

        if !combines || session.view_accumulating(self.view_id) {
            return None;
        }

        let state = self.through.state?;
        let camera = self.scene_camera(session)?;
        let around = self.through.own_view.unwrap_or(self.camera);

        session.shown_stereo_eyes(CameraFramingRequest {
            camera,
            state,
            around,
            size_pixels: self.size_pixels(),
            eye: StereoEye::Stereo3d,
        })
    }

    pub fn frame_through_camera(&mut self, session: &mut dyn ViewEngineSession) {
        let Some(state) = self.through.state else { return };

        let around = self.through.own_view.unwrap_or(self.camera);
        let camera = self.scene_camera(session);
        let moved = self.through.framed_pose.filter(|_| self.through.locks_camera).is_some_and(|(eye, rotation)| {
            (self.camera.eye() - eye).length() > 1e-6 || angle_between_rotations(self.camera.rotation, rotation) > 1e-6
        });

        if moved && let Some(camera) = camera {
            if self.through.lock_gesture < LOCK_GESTURES_START {
                self.next_lock_gesture();
            }

            let gesture = self.through.lock_gesture;
            let pose = (self.camera.eye(), self.camera.rotation);

            session.hold_camera_to_view(camera, pose, self.through.framed_pose, gesture);

            if let Some(own) = self.through.own_view.as_mut() {
                own.target = self.camera.target;
            }
        }

        let framing = camera.and_then(|camera| self.eye_framing(session, camera, (state, around)));
        let Some(framing) = framing else {
            self.leave_camera_view_in_place();
            return;
        };

        self.camera = framing.camera;
        self.through.framed_pose = Some((self.camera.eye(), self.camera.rotation));
        self.through.frame = Some(ShownFrame {
            low: framing.frame_low,
            high: framing.frame_high,
            passepartout_alpha: framing.passepartout_alpha,
            name: framing.name,
            guides: framing.guides,
        });
    }

    pub fn toggle_camera_view(&mut self, session: &mut dyn ViewEngineSession, animated: bool) -> bool {
        if self.is_through_camera() {
            let own = self.through.own_view.unwrap_or(self.camera);

            self.leave_camera_view_in_place();
            self.camera.orthographic = own.orthographic;
            self.camera.axis_view = own.axis_view;
            self.fly_to_pose(FlightPose::of(&own), animated);

            return true;
        }

        let Some(camera) = self.scene_camera(session) else { return false };

        let own = self.settled_camera();
        let state = self.through.remembered;
        let Some(framing) = self.eye_framing(session, camera, (state, own)) else {
            return false;
        };

        self.through.own_view = Some(own);
        self.through.entering = true;
        self.camera = own;
        self.fly_to_pose(FlightPose::of(&framing.camera), animated);
        if self.flight.is_none() {
            self.finish_entering_camera();
        }

        true
    }

    pub fn finish_entering_camera(&mut self) {
        if !self.through.entering {
            return;
        }

        self.through.entering = false;
        self.through.state = Some(self.through.remembered);
        self.synced_revision = None;

        if let Some(own) = self.through.own_view {
            self.camera = own;
        }
    }

    pub fn leave_camera_view_to_navigate(&mut self) {
        if !self.moves_camera_object() {
            self.leave_camera_view_in_place();
        }
    }

    pub fn leave_camera_view_in_place(&mut self) {
        let Some(state) = self.through.state.take() else { return };

        let own = self.through.own_view.take().unwrap_or(self.camera);

        self.through.framed_pose = None;
        self.synced_revision = None;
        self.through.remembered = state;
        self.through.frame = None;
        self.camera = OrbitCamera {
            window: None,
            lens_mm: own.lens_mm,
            clip_start: own.clip_start,
            clip_end: own.clip_end,
            orthographic: own.orthographic && own.axis_view.is_none(),
            axis_view: None,
            ..self.camera
        };
    }

    pub fn camera_frame_proxy(&self) -> Option<OrbitCamera> {
        if self.through.locks_camera {
            return None;
        }

        let state = self.through.state?;

        Some(OrbitCamera { distance: 1.0 / state.zoom_factor(), clip_end: f32::MAX / 100.0, ..OrbitCamera::default() })
    }

    pub fn pan_camera_frame(&mut self, delta_points: Vec2) -> bool {
        if self.through.locks_camera {
            return false;
        }

        let size = self.size_pixels().max(Vec2::ONE);
        let pixels = delta_points * self.pixels_per_point;
        let Some(state) = self.through.state.as_mut() else { return false };

        let zoom_factor = state.zoom_factor() * 2.0;

        state.offset.x = (state.offset.x - pixels.x / (size.x * zoom_factor)).clamp(-1.0, 1.0);
        state.offset.y = (state.offset.y + pixels.y / (size.y * zoom_factor)).clamp(-1.0, 1.0);

        true
    }

    pub fn zoom_camera_frame(&mut self, factor: f32) -> bool {
        if self.through.locks_camera {
            return false;
        }

        let Some(state) = self.through.state.as_mut() else { return false };

        let zoomed = (state.zoom_factor() * factor).max(1e-6);

        state.zoom = zoom_from_factor(zoomed).clamp(*CAMERA_ZOOM_RANGE.start(), *CAMERA_ZOOM_RANGE.end());

        true
    }

    pub fn frame_camera_bounds(&mut self) -> bool {
        let Some(unit) = self.frame_pixels_at_unit_zoom() else { return false };

        let size = self.size_pixels();
        let fit = (size / (unit + FRAME_MARGIN_PIXELS)).min_element();
        let Some(state) = self.through.state.as_mut() else { return false };

        state.offset = Vec2::ZERO;
        state.zoom = zoom_from_factor(fit).clamp(*CAMERA_ZOOM_RANGE.start(), *CAMERA_ZOOM_RANGE.end());

        true
    }

    pub fn zoom_camera_one_to_one(&mut self, session: &dyn ViewEngineSession) -> bool {
        let Some(unit) = self.frame_pixels_at_unit_zoom() else { return false };

        let width = session.scene_resolution()[0] as f32;
        let Some(state) = self.through.state.as_mut() else { return false };

        state.zoom =
            zoom_from_factor(width / unit.x.max(1.0)).clamp(*CAMERA_ZOOM_RANGE.start(), *CAMERA_ZOOM_RANGE.end());

        true
    }

    fn frame_pixels_at_unit_zoom(&self) -> Option<Vec2> {
        let frame = self.shown_frame()?;
        let state = self.through.state?;
        let size = self.size_pixels();

        Some((frame.high - frame.low) / 2.0 * size / state.zoom_factor())
    }
}
