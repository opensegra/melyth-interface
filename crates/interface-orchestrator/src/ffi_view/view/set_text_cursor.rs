use super::orbit_pivot::*;
use super::view_core::*;
use glam::Vec2;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::document::preferences::pick_region::PickRegion;
use melyth_action_values::rigging::collection::CollectionId;
use melyth_action_values::rigging::element::selection::MeshElement;
use melyth_actions::render_gpu_core::AxisView;
use melyth_actions::render_gpu_core::{
    DollyGesture, OrbitGesture, OrbitSettings, OrbitTurn, ScreenTurn, ZoomGesture, ZoomSettings, turned_to_nearest_axis,
};
use melyth_engine_session::local_view::LocalView;
use melyth_engine_session::view_projection::ViewProjection;
use melyth_render::region_pick::RegionPick;
use melyth_render::render::{CameraFlight, FlightPose};
use melyth_render::renderer_core_viewport_new::stereo_composer::StereoComposer;
use melyth_render::renderer_core_viewport_new::{Gpu, WindowSurface, renderer::FrameSettings};
use melyth_render::view_frame_look::ViewFrameLook;
use melyth_render_core::gpu_core::display_space::DisplaySpace;
use melyth_render_core::gpu_core::render_error::RenderError;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

use melyth_render::view_draw_session::ShownStereoEyes;
use melyth_render::view_engine_session::ViewEngineSession;

impl View {
    pub fn set_text_cursor(&mut self, session: &mut dyn ViewEngineSession, pixel: (u32, u32), starting: bool) -> bool {
        self.sync(session);

        let view = ViewProjection {
            camera: self.camera,
            width_pixels: self.size_pixels().x,
            height_pixels: self.size_pixels().y,
        };
        let centre = Vec2::new(pixel.0 as f32 + 0.5, pixel.1 as f32 + 0.5);

        session.set_text_cursor_in_view(&view, centre, starting)
    }

    pub fn pick_elements_in(
        &mut self,
        session: &mut dyn ViewEngineSession,
        region: &PickRegion,
    ) -> Vec<(PartId, MeshElement)> {
        self.sync(session);

        let view = ViewProjection {
            camera: self.camera,
            width_pixels: self.size_pixels().x,
            height_pixels: self.size_pixels().y,
        };

        session.elements_in_region(&view, region, self.scene_options.overlays.curve_handles)
    }

    pub fn pick_parts_in(
        &mut self,
        session: &mut dyn ViewEngineSession,
        region: &PickRegion,
    ) -> Result<Vec<PartId>, RenderError> {
        self.sync(session);

        let view = RegionPick {
            viewport: &self.viewport,
            gpu: &self.gpu,
            camera: &self.camera,
            size: self.window.size(),
            pixels_per_point: self.pixels_per_point,
            extras_shown: self.scene_options.overlays.shows_extras(),
        };

        session.parts_in_region(&view, region)
    }

    pub fn gpu(&self) -> &Gpu {
        &self.gpu
    }

    pub fn render(&mut self, session: &mut dyn ViewEngineSession) -> bool {
        let syncing = Instant::now();

        self.sync(session);

        if !self.tagged_redraw && !self.wants_frames(session) && !self.drawn_offscreen {
            return false;
        }

        let Some(frame) = self.window.next_frame(&self.gpu) else { return false };

        self.advance_accumulation(session);

        self.drawn_offscreen = false;

        self.show_gizmo(session);
        session.show_matcap(&mut self.viewport, &self.gpu, &self.shading);

        let submitting = Instant::now();

        let settings = self.frame_settings(session);
        let stereo = self.shown_stereo_eyes(session);

        match stereo {
            Some(ShownStereoEyes { left, right, display: shown }) => {
                let format = self.viewport.targets.format;
                let composer = self.stereo_composer.get_or_insert_with(|| StereoComposer::new(&self.gpu, format));

                composer.render(&self.gpu, &self.viewport, (&left, &right, &settings), (&frame.view, shown));
            }
            None => self.viewport.render_frame(&self.gpu, &self.camera, &settings, &frame),
        }

        WindowSurface::present(&self.gpu, frame);
        self.tagged_redraw = false;
        self.frame_timings = FrameTimings {
            evaluation_seconds: session.last_evaluation_seconds(),
            synchronization_seconds: submitting.duration_since(syncing).as_secs_f64(),
            submission_seconds: submitting.elapsed().as_secs_f64(),
        };

        true
    }

    pub fn grid_step_metres(&self, session: &dyn ViewEngineSession) -> f32 {
        let aligned = self.camera.orthographic && self.camera.axis_view.is_some();
        let twelve_pixels =
            aligned.then(|| GRID_SNAP_PIXELS * self.view_projection().world_per_pixel_at(self.camera.target));

        session.grid_step_metres(&self.scene_options.overlays, twelve_pixels)
    }

    pub fn grid_unit_name(&self, session: &dyn ViewEngineSession) -> Option<String> {
        let overlays = self.scene_options.overlays;
        let gridded = overlays.floor || overlays.axis_x || overlays.axis_y || overlays.axis_z;
        if !(overlays.shown && gridded && self.camera.orthographic && self.camera.axis_view.is_some()) {
            return None;
        }

        let shown_metres = GRID_UNIT_PIXELS * self.view_projection().world_per_pixel_at(self.camera.target);

        session.grid_unit_name(&overlays, shown_metres)
    }

    pub fn frame_timings(&self) -> FrameTimings {
        self.frame_timings
    }

    pub fn capture_frame(&mut self, session: &mut dyn ViewEngineSession) -> Result<CapturedFrame, RenderError> {
        self.sync(session);
        self.refine_for_capture(session);
        self.show_gizmo(session);
        session.show_matcap(&mut self.viewport, &self.gpu, &self.shading);

        let settings = self.frame_settings(session);

        self.viewport.render(&self.gpu, &self.camera, &settings);

        let (width, height) = self.viewport.size();
        let pixels = self.viewport.read_pixels(&self.gpu)?;

        Ok(CapturedFrame { width, height, pixels, display_p3: self.viewport.display() == DisplaySpace::DisplayP3 })
    }

    pub fn frame_settings(&self, session: &dyn ViewEngineSession) -> FrameSettings {
        let base = FrameSettings {
            pixels_per_point: self.pixels_per_point,
            transforming: self.scene_options.transforming,
            depth_of_field: self.depth_of_field,
            render_region: self.shown_render_region(session),
            ..super::viewport_shade::drawn_shade_frame_settings()
        };

        session.view_frame_settings(ViewFrameLook {
            base,
            overlays: &self.scene_options.overlays,
            shading: &self.shading,
            axis_aligned: self.camera.orthographic && self.camera.axis_view.is_some(),
        })
    }

    pub fn set_pixels_per_point(&mut self, pixels_per_point: f32) {
        if pixels_per_point.is_finite() && pixels_per_point > 0.0 {
            self.pixels_per_point = pixels_per_point;
        }
    }

    pub fn aspect(&self) -> f32 {
        self.size_pixels().x / self.size_pixels().y.max(1.0)
    }

    pub fn parts_before_change(&self, session: &dyn ViewEngineSession) -> Option<HashSet<PartId>> {
        self.local_view.as_ref().map(|_| session.part_ids())
    }

    pub fn adopt_parts_added_since(&mut self, before: Option<HashSet<PartId>>, session: &dyn ViewEngineSession) {
        let (Some(before), Some(local)) = (before, self.local_view.as_mut()) else { return };

        let added = session.part_ids_added_since(&before);

        if local.adopt(&added) {
            self.synced_revision = None;
        }
    }

    pub fn local_collections(&self) -> Option<Arc<HashSet<CollectionId>>> {
        self.local_collections.clone()
    }

    pub fn set_local_collections(&mut self, hidden_here: Option<HashSet<CollectionId>>) {
        let hidden_here = hidden_here.map(Arc::new);

        if self.local_collections != hidden_here {
            self.local_collections = hidden_here;
            self.synced_revision = None;
            self.settings_revision += 1;
        }
    }

    pub fn local_parts(&self) -> Option<Arc<HashSet<PartId>>> {
        self.local_view.as_ref().map(LocalView::shown)
    }

    pub fn is_local(&self) -> bool {
        self.local_view.is_some()
    }

    pub fn toggle_local_view(&mut self, session: &mut dyn ViewEngineSession, frame_selected: bool) -> bool {
        if let Some(local) = self.local_view.take() {
            self.camera = local.previous_camera();
            session.set_view_filter(None);
            self.synced_revision = None;

            return true;
        }

        let Some(local) = session.enter_local_view(self.camera) else { return false };

        if frame_selected && let Some((low, high)) = session.local_view_bounds(&local) {
            let aspect = self.aspect();

            self.camera.fit_view_to(low, high, aspect);
        }

        session.set_view_filter(Some(local.shown()));
        self.local_view = Some(local);
        self.synced_revision = None;

        true
    }

    pub fn remove_from_local_view(&mut self, session: &mut dyn ViewEngineSession) -> bool {
        let Some(local) = self.local_view.as_mut() else { return false };
        let Ok(true) = session.remove_selected_from_local_view(local) else { return false };

        if local.is_empty() {
            return self.toggle_local_view(session, false);
        }

        session.set_view_filter(Some(local.shown()));
        self.synced_revision = None;

        true
    }

    pub fn frame_all(&mut self, session: &mut dyn ViewEngineSession, animated: bool, including_origin: bool) {
        let Some((low, high)) = session.shown_bounds(including_origin) else { return };

        self.leave_camera_view_to_navigate();

        let mut framed = self.settled_camera();

        framed.fit_view_to(low, high, self.aspect());
        self.fly_to_pose(FlightPose::of(&framed), animated);
    }

    pub fn frame_selected(&mut self, session: &mut dyn ViewEngineSession, animated: bool) -> bool {
        self.leave_camera_view_to_navigate();

        let Some((low, high)) = session.selection_bounds() else { return false };

        let mut framed = self.settled_camera();

        framed.fit_view_to(low, high, self.aspect());
        self.fly_to_pose(FlightPose::of(&framed), animated);

        true
    }

    pub fn zoom_region(
        &mut self,
        session: &mut dyn ViewEngineSession,
        corners: [Vec2; 2],
        zoom_out: bool,
        animated: bool,
    ) -> bool {
        self.leave_camera_view_to_navigate();

        let settled = self.settled_camera();
        let view = ViewProjection { camera: settled, ..self.view_projection() };
        let size = Vec2::new(view.width_pixels, view.height_pixels).max(Vec2::ONE);
        let (low, high) = (corners[0].min(corners[1]), corners[0].max(corners[1]));
        let forward = settled.rotation * glam::Vec3::NEG_Z;
        let eye = settled.eye();
        let nearest_depth = (0..=ZOOM_REGION_SAMPLES)
            .flat_map(|column| (0..=ZOOM_REGION_SAMPLES).map(move |row| (column, row)))
            .filter_map(|(column, row)| {
                let along = Vec2::new(column as f32, row as f32) / ZOOM_REGION_SAMPLES as f32;

                session.surface_point_at(&view, low + (high - low) * along)
            })
            .map(|hit| (hit - eye).dot(forward))
            .reduce(f32::min);
        let region_aspect = size.x / size.y;
        let (mut half, centre) = ((high - low) / 2.0, (low + high) / 2.0);

        if half.x / half.y.max(1e-6) < region_aspect {
            half.x = half.y * region_aspect;
        } else {
            half.y = half.x / region_aspect;
        }

        let at_depth = |pixel: Vec2, depth: f32| {
            let (origin, direction) = view.pixel_ray(pixel);

            origin + direction * ((depth - (origin - eye).dot(forward)) / direction.dot(forward).max(1e-6))
        };
        let (target, distance) = if settled.orthographic {
            let target = nearest_depth.map_or_else(
                || settled.point_at_target_depth(centre / self.pixels_per_point.max(1e-3), self.size_points()),
                |depth| at_depth(centre, depth),
            );

            (target, settled.distance * (half.x * 2.0 / size.x).max(half.y * 2.0 / size.y))
        } else {
            let Some(depth) = nearest_depth else { return false };

            let middle = at_depth(centre, depth);
            let corner = at_depth(centre - half, depth);

            (middle, (middle - corner).length() * settled.lens_mm / VIEW_SENSOR_WIDTH_MM)
        };
        let distance = if zoom_out { settled.distance * settled.distance / distance.max(1e-6) } else { distance };
        let (nearest, farthest) = settled.distance_range(self.grid_scale());
        let pose = FlightPose { target, distance: distance.clamp(nearest, farthest), ..FlightPose::of(&settled) };

        self.fly_to_pose(pose, animated);

        true
    }

    pub fn set_lock(&mut self, object: Option<PartId>, to_cursor: bool, rotation: bool) {
        if self.lock.object != object || self.lock.cursor != to_cursor {
            self.lock.offset = Vec2::ZERO;
        }

        (self.lock.object, self.lock.cursor, self.lock.rotation) = (object, to_cursor, rotation);
        self.synced_revision = None;
        self.settings_revision += 1;
    }

    pub fn pan(&mut self, delta: Vec2, view_size_points: (f32, f32)) {
        if self.pan_camera_frame(delta) {
            return;
        }

        if self.lock_target_is_set() {
            let before = self.camera.target;

            self.camera.pan(delta, view_size_points);

            let moved = self.camera.rotation.inverse() * (self.camera.target - before);

            self.lock.offset += Vec2::new(moved.x, moved.y);

            return;
        }

        self.camera.pan(delta, view_size_points);
    }

    pub fn lock_target_is_set(&self) -> bool {
        self.lock.object.is_some() || self.lock.cursor
    }

    pub fn follow_lock(&mut self, session: &mut dyn ViewEngineSession) {
        let base = match self.lock.object {
            Some(object) => session.part_pivot(object),
            None if self.lock.cursor => Some(glam::Vec3::from(session.cursor_location_metres())),
            None => None,
        };
        let Some(base) = base else { return };

        let offset = self.camera.rotation * glam::Vec3::new(self.lock.offset.x, self.lock.offset.y, 0.0);

        self.camera.target = base + offset;
    }

    pub fn centre_lock(&mut self) -> bool {
        if self.lock.object.is_none() && !self.lock.cursor {
            return false;
        }

        self.lock.offset = Vec2::ZERO;

        true
    }

    pub fn centre_on_cursor(&mut self, session: &dyn ViewEngineSession, animated: bool) {
        self.leave_camera_view_to_navigate();

        let cursor = glam::Vec3::from(session.cursor_location_metres());
        let pose = FlightPose { target: cursor, ..FlightPose::of(&self.settled_camera()) };

        self.fly_to_pose(pose, animated);
    }

    pub fn align_to_active(
        &mut self,
        session: &mut dyn ViewEngineSession,
        axis: AxisView,
        auto_perspective: bool,
        animated: bool,
    ) {
        self.leave_camera_view_to_navigate();

        if self.lock.rotation {
            return;
        }

        let Some(turn) = session.active_turn() else { return };

        self.camera.enter_axis_view(axis, auto_perspective);
        self.fly_to((turn * axis.rotation()).normalize(), animated);
    }

    pub fn fly_to_pose(&mut self, pose: FlightPose, animated: bool) {
        let seconds = if animated { self.smooth_view_seconds } else { 0.0 };

        self.camera = self.settled_camera();
        self.flight = Some((CameraFlight::toward_pose(&self.camera, pose, seconds), Instant::now()));
        self.advance_flight();
    }

    pub fn look_from(&mut self, axis: AxisView, toggling_side: bool, auto_perspective: bool, animated: bool) {
        self.leave_camera_view_to_navigate();

        if self.lock.rotation {
            return;
        }

        let axis = if toggling_side && self.camera.axis_view == Some(axis) { axis.opposite() } else { axis };

        self.camera.enter_axis_view(axis, auto_perspective);
        self.fly_to(axis.rotation(), animated);
    }

    pub fn turn_to(&mut self, rotation: glam::Quat, auto_perspective: bool, animated: bool) {
        self.leave_camera_view_to_navigate();

        if self.lock.rotation {
            return;
        }

        self.camera.leave_axis_view(auto_perspective);
        self.fly_to(rotation, animated);
    }

    pub fn fly_to(&mut self, rotation: glam::Quat, animated: bool) {
        let seconds = if animated { self.smooth_view_seconds } else { 0.0 };

        self.flight = Some((CameraFlight::toward(&self.camera, rotation, seconds), Instant::now()));
        self.advance_flight();
    }

    pub fn orbit_step(&mut self, turn: OrbitTurn, angle_radians: f32, auto_perspective: bool, animated: bool) {
        self.next_lock_gesture();
        self.leave_camera_view_to_navigate();

        let opposite = (angle_radians.abs() - std::f32::consts::PI).abs() < 1e-4;
        if opposite && let Some(axis) = self.camera.axis_view {
            self.look_from(axis.opposite(), false, auto_perspective, animated);
            return;
        }

        if self.lock.rotation {
            return;
        }

        let mut turned = self.settled_camera();

        turned.orbit_step(turn, angle_radians, auto_perspective);
        self.camera.axis_view = turned.axis_view;
        self.camera.orthographic = turned.orthographic;
        self.fly_to(turned.rotation, animated);
    }

    pub fn roll(&mut self, angle_radians: f32, animated: bool) {
        self.next_lock_gesture();
        self.leave_camera_view_to_navigate();

        if self.lock.rotation {
            return;
        }

        let mut rolled = self.settled_camera();

        rolled.roll(angle_radians);
        self.camera.axis_view = None;
        self.fly_to(rolled.rotation, animated);
    }

    pub fn begin_orbit(
        &mut self,
        session: &mut dyn ViewEngineSession,
        pixel: Vec2,
        settings: OrbitSettings,
        pivot: OrbitPivot,
    ) {
        self.next_lock_gesture();
        self.leave_camera_view_to_navigate();

        if self.lock.rotation {
            return;
        }

        self.camera = self.settled_camera();
        self.flight = None;

        let projection = self.view_projection();
        let depth = pivot.auto_depth.then(|| session.surface_point_at(&projection, pixel)).flatten();

        if let Some(hit) = depth {
            self.camera.place_depth_pivot(hit);
        }

        let centre = depth.or_else(|| pivot.around_selection.then(|| session.orbit_centre()).flatten());
        let size = self.size_pixels();

        self.navigation_start = Some(self.camera);
        self.orbit_gesture =
            Some(OrbitGesture::begin(&self.camera, pixel, (size, self.pixels_per_point), settings, centre));
    }

    pub fn begin_dolly(&mut self, pixel: Vec2, settings: ZoomSettings) {
        self.next_lock_gesture();
        self.leave_camera_view_to_navigate();

        self.camera = self.settled_camera();
        self.flight = None;
        self.navigation_start = Some(self.camera);
        self.camera.axis_view = None;
        self.camera.orthographic = false;

        let pointer = pixel / self.pixels_per_point.max(1e-3);
        let gesture = DollyGesture::begin(&self.camera, pointer, self.size_points(), self.pixels_per_point, settings);

        self.dolly_gesture = Some(gesture);
    }

    pub fn dolly_to(&mut self, pixel: Vec2) {
        let pointer = pixel / self.pixels_per_point.max(1e-3);

        if let Some(gesture) = self.dolly_gesture {
            gesture.dolly_to(&mut self.camera, pointer);
        }
    }

    pub fn begin_pan(&mut self) {
        self.next_lock_gesture();
        self.camera = self.settled_camera();
        self.flight = None;
        self.navigation_start = Some(self.camera);
    }

    pub fn end_navigation(&mut self) {
        self.orbit_gesture = None;
        self.zoom_gesture = None;
        self.dolly_gesture = None;
        self.navigation_start = None;
    }

    pub fn turn_to_nearest_axis(&mut self, turn: ScreenTurn, trackball: bool, auto_perspective: bool, animated: bool) {
        self.leave_camera_view_to_navigate();

        if self.lock.rotation {
            return;
        }

        let settled = self.settled_camera();
        let (rotation, axis) = turned_to_nearest_axis(settled.rotation, turn, !trackball);

        self.camera.axis_view = axis;
        if auto_perspective && axis.is_some() {
            self.camera.orthographic = true;
        }

        self.fly_to(rotation, animated);
    }

    pub fn centre_on_pointer(&mut self, session: &mut dyn ViewEngineSession, pixel: Vec2, animated: bool) {
        self.leave_camera_view_to_navigate();

        let settled = self.settled_camera();
        let pointer = pixel / self.pixels_per_point.max(1e-3);
        let view = ViewProjection { camera: settled, ..self.view_projection() };
        let spot = session
            .surface_point_at(&view, pixel)
            .unwrap_or_else(|| settled.point_at_target_depth(pointer, self.size_points()));
        let pose = FlightPose { target: spot, ..FlightPose::of(&settled) };

        self.fly_to_pose(pose, animated);
    }

    pub fn orbit_to(&mut self, pixel: Vec2, auto_perspective: bool) {
        if let Some(gesture) = self.orbit_gesture.as_mut() {
            gesture.turn_to(&mut self.camera, pixel, auto_perspective);
        }
    }

    pub fn size_points(&self) -> Vec2 {
        self.size_pixels() / self.pixels_per_point.max(1e-3)
    }

    pub fn spot_under(&self, pixel: Option<Vec2>) -> Option<glam::Vec3> {
        pixel
            .map(|pixel| self.camera.point_at_target_depth(pixel / self.pixels_per_point.max(1e-3), self.size_points()))
    }

    pub fn zoom_step(&mut self, steps_in: i32, toward_pixel: Option<Vec2>) {
        self.next_lock_gesture();
        if self.zoom_camera_frame(CAMERA_ZOOM_STEP.powi(steps_in)) {
            return;
        }

        let toward = self.spot_under(toward_pixel);
        let grid_scale = self.grid_scale();

        self.camera.zoom_step_toward(steps_in, grid_scale, toward);
    }

    pub fn zoom_by(&mut self, factor: f32, toward_pixel: Option<Vec2>) {
        self.next_lock_gesture();
        if self.zoom_camera_frame(factor) {
            return;
        }

        let toward = self.spot_under(toward_pixel);
        let grid_scale = self.grid_scale();

        self.camera.scale_distance(1.0 / factor.max(1e-3), grid_scale, toward);
    }

    pub fn begin_zoom(&mut self, pixel: Vec2, settings: ZoomSettings) {
        self.next_lock_gesture();
        self.camera = self.settled_camera();
        self.flight = None;

        let zoomed = self.camera_frame_proxy().unwrap_or(self.camera);
        let gesture =
            ZoomGesture::begin(&zoomed, pixel / self.pixels_per_point.max(1e-3), self.size_points(), settings);

        self.navigation_start = Some(self.camera);

        self.zoom_gesture = Some((gesture, Instant::now()));
    }

    pub fn zoom_to(&mut self, pixel: Vec2) {
        let grid_scale = self.grid_scale();
        let pointer = pixel / self.pixels_per_point.max(1e-3);
        let proxy = self.camera_frame_proxy();
        let Some((gesture, last)) = self.zoom_gesture.as_mut() else { return };

        let seconds = last.elapsed().as_secs_f32();

        *last = Instant::now();
        if let Some(mut proxy) = proxy {
            let before = proxy.distance;

            gesture.zoom_to(&mut proxy, pointer, seconds, 1e-6);
            self.zoom_camera_frame(before / proxy.distance.max(1e-9));

            return;
        }

        gesture.zoom_to(&mut self.camera, pointer, seconds, grid_scale);
    }

    pub fn dolly_step(&mut self, steps_in: i32) {
        self.next_lock_gesture();
        self.leave_camera_view_to_navigate();
        self.camera.dolly_step(steps_in);
    }

    pub fn grid_scale(&self) -> f32 {
        self.scene_options.overlays.grid_scale
    }
}
