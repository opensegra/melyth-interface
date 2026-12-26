use super::view_core::*;
use crate::ffi_view::view_gizmo_control::GizmoControl;
use glam::Vec2;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::render_region::RenderRegion;
use melyth_action_values::rigging::scene_display::AntiAliasing;
use melyth_actions::render_gpu_core::ImageQuality;
use melyth_actions::render_gpu_core::OrbitCamera;
use melyth_actions::render_gpu_core::view_clipping::border_clip_planes;
use melyth_actions::render_gpu_core_shading_pipelines::ShadingKind;
use melyth_actions::render_gpu_core_shading_pipelines::ViewShading;
use melyth_engine_session::engine_session::EngineSession;
use melyth_engine_session::measurement_labels::MeshMeasurementLabel;
use melyth_engine_session::object_type_filter::ObjectTypeFilter;
use melyth_engine_session::shown_motion_path::ShownMotionPath;
use melyth_engine_session::solid_image_options::SolidImageOptions;
use melyth_engine_session::tool_gizmo_values::EditToolGizmos;
use melyth_engine_session::view_colour_management::ViewColourManagement;
use melyth_engine_session::view_overlays::ViewOverlays;
use melyth_engine_session::view_projection::{ViewProjection, project};
use melyth_engine_session::view_scene_options::{SceneOptions, shows_attribute_colors, sliced_view_axis};
use melyth_engine_session::view_session_ids::ViewId;
use melyth_foundation::interface_theme::drawn_theme::drawn_revision;
use melyth_foundation::own_frame::in_own_frame;
use melyth_render::render::SMOOTH_VIEW_SECONDS;
use melyth_render::renderer_core_viewport_new::renderer::DEFAULT_SAMPLES;
use melyth_render::renderer_core_viewport_new::{Gpu, WindowSurface, renderer_format::Viewport};
use melyth_render::view_draw_session::ViewSceneDraw;
use melyth_render::view_engine_session::ViewEngineSession;
use melyth_render_core::gpu_core::display_space::DisplaySpace;
use std::collections::{HashSet, VecDeque};

impl View {
    pub fn new(window: WindowSurface, gpu: Gpu, view_id: ViewId) -> Option<Self> {
        let viewport = in_own_frame(|| Box::new(Viewport::for_window(&gpu, &window)));

        Some(Self {
            view_id,
            offscreen_in_flight: VecDeque::new(),
            drawn_offscreen: false,
            window,
            gpu,
            viewport,
            camera: OrbitCamera::startup(),
            flight: None,
            orbit_gesture: None,
            zoom_gesture: None,
            dolly_gesture: None,
            navigation_start: None,
            lock: ViewLock::default(),
            through: crate::ffi_view::through_camera_state::ThroughCamera::default(),
            render_region: RenderRegion::EMPTY,
            active_ruler: None,
            tagged_redraw: true,
            redraw_tags: 0,
            stereo_composer: None,
            stroke_capture: None,
            size_edit: None,
            shape_edit: None,
            annotation: None,
            interpolation_drag: None,
            first_person: None,
            ndof_centre: None,
            ndof_orbit: None,
            smooth_view_seconds: SMOOTH_VIEW_SECONDS,
            uploaded: HashSet::new(),
            synced_revision: None,
            synced_theme: 0,
            synced_epoch: 0,
            gizmo: GizmoControl::default(),
            hovered_handle: None,
            edit_tool_gizmos: EditToolGizmos::default(),
            scene_options: SceneOptions::default(),
            selected_joint: None,
            skeleton: Vec::new(),
            pixels_per_point: 1.0,
            local_view: None,
            capture_review: None,
            local_collections: None,
            object_types: ObjectTypeFilter::default(),
            shading: ViewShading::default(),
            chosen_shading: ViewShading::default(),
            light_shadows: None,
            depth_of_field: None,
            frame_timings: FrameTimings::default(),
            shows_statistics: false,
            median_global: false,
            local_camera_settings: Default::default(),
            quad_view: Default::default(),
            settings_revision: 0,
            quad_links: Default::default(),
            chrome_preferences: Default::default(),
            ndof_guide_request: None,
            navigation_anchor: None,
        })
    }

    pub fn locks_rotation(&self) -> bool {
        self.lock.rotation
    }

    pub fn set_clip_planes(&mut self, planes: Option<[glam::Vec4; 6]>) {
        self.viewport.set_clip_planes(planes);
    }

    pub fn is_clipped(&self) -> bool {
        self.viewport.clip_planes().is_some()
    }

    pub fn clip_planes(&self) -> Option<[glam::Vec4; 6]> {
        self.viewport.clip_planes()
    }

    pub fn clip_border(&mut self, low_pixel: Vec2, high_pixel: Vec2) -> bool {
        let size = self.size_pixels();
        if size.x < 1.0 || size.y < 1.0 || (high_pixel - low_pixel).abs().min_element() < 1.0 {
            return false;
        }

        let to_ndc = |pixel: Vec2| Vec2::new(pixel.x / size.x * 2.0 - 1.0, 1.0 - pixel.y / size.y * 2.0);
        let (first, second) = (to_ndc(low_pixel), to_ndc(high_pixel));
        let planes = border_clip_planes(&self.camera, size.x / size.y, first.min(second), first.max(second));

        self.viewport.set_clip_planes(Some(planes));

        true
    }

    pub fn size_pixels(&self) -> Vec2 {
        let (width, height) = self.window.size();

        Vec2::new(width as f32, height as f32)
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if self.window.resize(&self.gpu, width, height) {
            let (width, height) = self.window.size();

            self.viewport.resize(&self.gpu, width, height);
        }
    }

    pub fn apply_viewport_preferences(&mut self, session: &dyn EngineSession) {
        let preferences = session.viewport_preferences();
        let anti_aliasing = session.view_anti_aliasing(self.shading.kind);
        let samples = anti_aliasing.view_samples();

        if self.viewport.samples() != samples.min(DEFAULT_SAMPLES) {
            let planes = self.viewport.clip_planes();

            self.viewport = in_own_frame(|| Box::new(Viewport::for_window_sampled(&self.gpu, &self.window, samples)));
            self.viewport.set_clip_planes(planes);
            self.uploaded.clear();
            self.synced_revision = None;
        }

        self.viewport.set_single_pass_filter(&self.gpu, anti_aliasing == AntiAliasing::SinglePass);

        let quality =
            ImageQuality { largest_side: preferences.texture_limit_pixels(), anisotropy: preferences.anisotropy() };

        if self.viewport.set_image_quality(&self.gpu, quality) {
            self.uploaded.clear();
            self.synced_revision = None;
        }
    }

    pub fn sync(&mut self, session: &mut dyn ViewEngineSession) {
        self.follow_rendered_shading(session);
        self.apply_viewport_preferences(session);
        self.follow_lock(session);
        self.frame_through_camera(session);
        self.depth_of_field = if self.shading.use_dof { self.camera_depth_of_field(session) } else { None };

        let transforming = session.view_scene_transforming(self.view_id);

        if self.scene_options.transforming != transforming {
            self.scene_options.transforming = transforming;
            self.synced_revision = None;
        }

        let looked_through_camera = self.looked_through_camera(session);

        if self.scene_options.looked_through_camera != looked_through_camera {
            self.scene_options.looked_through_camera = looked_through_camera;
            self.synced_revision = None;
        }

        let drawn_slice_axis = sliced_view_axis(self.camera.rotation());

        if self.scene_options.dominant_view_axis != drawn_slice_axis {
            self.scene_options.dominant_view_axis = drawn_slice_axis;
            self.synced_revision = None;
        }

        let epoch = session.document_epoch();

        if self.synced_epoch != epoch {
            self.viewport.retain_images(&[]);
            self.uploaded.clear();
            self.synced_epoch = epoch;
            self.synced_revision = None;
        }

        let wants_extended = session.shows_hdr_display() && self.window.offers_extended_range();

        if wants_extended != (self.viewport.display() == DisplaySpace::ExtendedLinearSrgb) {
            self.configure_surface(wants_extended);
        }

        let revision = session.display_revision();
        let theme_revision = drawn_revision();

        if self.synced_revision == Some(revision) && self.synced_theme == theme_revision {
            return;
        }

        self.follow_capture_review(session);

        let eye = self.shown_eye(session);
        let drawn = session.draw_view_scene(ViewSceneDraw {
            viewport: &mut self.viewport,
            gpu: &self.gpu,
            uploaded: &mut self.uploaded,
            options: self.scene_options,
            shading: &self.shading,
            chosen_shading: &self.chosen_shading,
            camera: &self.camera,
            eye,
            selected_joint: self.selected_joint.as_deref(),
        });

        self.light_shadows = drawn.light_shadows;
        self.skeleton = drawn.skeleton;
        self.synced_revision = Some(revision);
        self.synced_theme = theme_revision;
    }

    pub fn configure_surface(&mut self, extended: bool) {
        if self.window.use_extended_range(&self.gpu, extended) {
            self.viewport = in_own_frame(|| Box::new(Viewport::for_window(&self.gpu, &self.window)));
            self.uploaded.clear();
            self.synced_revision = None;
        }
    }

    pub fn set_object_types(&mut self, filter: ObjectTypeFilter) {
        if self.object_types != filter {
            self.object_types = filter;
            self.synced_revision = None;
            self.settings_revision += 1;
        }
    }

    pub fn object_types(&self) -> ObjectTypeFilter {
        self.object_types
    }

    pub fn shows_wireframes(&self) -> bool {
        (self.scene_options.overlays.shown && self.scene_options.overlays.wireframes)
            || self.scene_options.wireframe_shading
    }

    pub fn object_names(&self, session: &mut dyn EngineSession) -> Vec<MeshMeasurementLabel> {
        if !self.scene_options.overlays.shown {
            return Vec::new();
        }

        let size = self.size_pixels();
        let aspect = self.aspect();
        let named_label = |name: String, pixel: glam::Vec2, [red, green, blue, _]: [f32; 4]| MeshMeasurementLabel {
            text: name,
            x: f64::from(pixel.x),
            y: f64::from(pixel.y),
            color: [f64::from(red), f64::from(green), f64::from(blue)],
            centred: false,
            outlined: false,
        };
        let names: Vec<MeshMeasurementLabel> = session
            .shown_object_names(self.scene_options.transforming)
            .into_iter()
            .filter(|shown| self.local_view.as_ref().is_none_or(|local| local.shown().contains(&shown.part)))
            .filter_map(|shown| {
                let pixel = project(&self.camera, aspect, (size.x, size.y), shown.world)?;
                Some(named_label(shown.name, pixel, shown.color))
            })
            .collect();
        let overlays = &self.scene_options.overlays;
        let bone_names = if overlays.shows(overlays.bones) { session.shown_bone_names() } else { Vec::new() };
        let overlay_names = session.shown_overlay_names(overlays, self.scene_options.transforming);
        let named_in_scene = bone_names
            .into_iter()
            .chain(overlay_names)
            .filter(|shown| self.local_view.as_ref().is_none_or(|local| local.shown().contains(&shown.part)))
            .filter_map(|shown| {
                let pixel = project(&self.camera, aspect, (size.x, size.y), shown.world)?;
                Some(named_label(shown.name, pixel, shown.color))
            });

        names.into_iter().chain(named_in_scene).collect()
    }

    pub fn motion_paths(&self, session: &dyn EngineSession) -> Vec<(ShownMotionPath, Vec<Option<[f32; 2]>>)> {
        if !self.scene_options.overlays.shows_motion_paths() {
            return Vec::new();
        }

        let size = self.size_pixels();
        let aspect = self.aspect();
        let pixel_of =
            |world: glam::Vec3| project(&self.camera, aspect, (size.x, size.y), world).map(|pixel| [pixel.x, pixel.y]);

        session
            .shown_motion_paths()
            .into_iter()
            .filter(|shown| self.local_view.as_ref().is_none_or(|local| local.shown().contains(&shown.part)))
            .map(|shown| {
                let pixels: Vec<Option<[f32; 2]>> = shown.world_points.iter().map(|world| pixel_of(*world)).collect();

                (shown, pixels)
            })
            .collect()
    }

    pub fn compiles_materials(&self) -> bool {
        self.viewport.materials_compiling()
    }

    pub fn set_shading(&mut self, shading: ViewShading) {
        let rendered = shading.kind == ShadingKind::Rendered;

        self.chosen_shading = shading.clone();
        self.settings_revision += 1;

        if rendered {
            self.synced_revision = None;

            return;
        }

        self.show_shading(shading);
    }

    fn follow_rendered_shading(&mut self, session: &dyn EngineSession) {
        if self.chosen_shading.kind != ShadingKind::Rendered {
            return;
        }

        let Some(resolved) = session.rendered_view_shading(&self.chosen_shading) else { return };

        if resolved != self.shading {
            self.show_shading(resolved);
        }
    }

    fn show_shading(&mut self, shading: ViewShading) {
        let wireframe_shading = shading.kind == ShadingKind::Wireframe;
        let material_preview = shading.kind == ShadingKind::Material;
        let colour_management = ViewColourManagement::of(&shading);
        let attribute_colors = shows_attribute_colors(&shading);
        let solid_images = SolidImageOptions::of(&shading, false);
        let studio_of = |held: &ViewShading| {
            (
                held.lookdev_light.clone(),
                [
                    held.studiolight_intensity,
                    held.studiolight_rotate_z,
                    held.studiolight_background_alpha,
                    held.studiolight_background_blur,
                ],
                held.use_studiolight_view_rotation,
                (held.use_scene_lights, held.use_scene_world),
            )
        };
        let studio_changed = studio_of(&shading) != studio_of(&self.shading);

        if self.scene_options.wireframe_shading != wireframe_shading
            || self.scene_options.xray_flag != shading.xray_flag_now()
            || self.scene_options.material_preview != material_preview
            || self.scene_options.colour_management != colour_management
            || self.scene_options.attribute_colors != attribute_colors
            || self.scene_options.solid_images != solid_images
            || (material_preview && studio_changed)
        {
            self.scene_options.wireframe_shading = wireframe_shading;
            self.scene_options.xray_flag = shading.xray_flag_now();
            self.scene_options.material_preview = material_preview;
            self.scene_options.colour_management = colour_management;
            self.scene_options.attribute_colors = attribute_colors;
            self.scene_options.solid_images = solid_images;
            self.synced_revision = None;
        }

        self.shading = shading;
    }

    pub fn set_overlays(&mut self, overlays: ViewOverlays) {
        if self.scene_options.overlays != overlays {
            self.scene_options.overlays = overlays;
            self.synced_revision = None;
            self.settings_revision += 1;
        }
    }

    pub fn lock_settings(&self) -> (Option<PartId>, bool, bool) {
        (self.lock.object, self.lock.cursor, self.lock.rotation)
    }

    pub fn view_projection(&self) -> ViewProjection {
        ViewProjection { camera: self.camera, width_pixels: self.size_pixels().x, height_pixels: self.size_pixels().y }
    }
}
