use crate::annotation_gesture::AnnotationGesture;
use crate::ffi_view::stroke_capture::StrokeCapture;
use crate::ffi_view::view::capture_review::XrCaptureReview;
use crate::ffi_view::view_gizmo_control::GizmoControl;
use crate::ffi_view::view_size_edit::OpenSizeEdit;
use crate::interpolation_drag::InterpolationDrag;
use crate::shape_edit::ShapeEdit;
use glam::Vec2;
use melyth_action_values::area_view_settings::LocalCameraSettings;
use melyth_action_values::area_view_settings::QuadViewSettings;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::collection::CollectionId;
use melyth_action_values::rigging::render_region::RenderRegion;
use melyth_actions::render_gpu_core::DepthOfField;
use melyth_actions::render_gpu_core::{DollyGesture, OrbitCamera, OrbitGesture, ZoomGesture};
use melyth_actions::render_gpu_core_shading_pipelines::ViewShading;
use melyth_actions::render_viewport_tools::NdofOrbit;
use melyth_engine_session::local_view::LocalView;
use melyth_engine_session::object_type_filter::ObjectTypeFilter;
use melyth_engine_session::ruler_values::ActiveRuler;
use melyth_engine_session::tool_gizmo_values::EditToolGizmos;
use melyth_engine_session::view_gizmo_part::ViewGizmoPart;
use melyth_engine_session::view_scene_options::SceneOptions;
use melyth_engine_session::view_session_ids::ViewId;
use melyth_render::realtime_core::light_shadow_faces::LightShadowSource;
use melyth_render::realtime_core::light_shadow_faces::ShadowPlan;
use melyth_render::render::CameraFlight;
use melyth_render::renderer_core_viewport_new::stereo_composer::StereoComposer;
use melyth_render::renderer_core_viewport_new::{Gpu, Submission, WindowSurface, renderer_format::Viewport};
use melyth_render_core::gpu_core::vertex_layouts::LineVertex;
use std::collections::{HashSet, VecDeque};
use std::sync::Arc;
use std::time::Instant;

pub const GRID_SNAP_PIXELS: f32 = 12.0;

pub const WIRE_REACH_POINTS: f32 = 6.0;

pub struct CapturedFrame {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    pub display_p3: bool,
}

pub struct View {
    pub view_id: ViewId,
    pub offscreen_in_flight: VecDeque<Submission>,
    pub drawn_offscreen: bool,
    pub window: WindowSurface,
    pub gpu: Gpu,
    pub viewport: Box<Viewport>,
    pub camera: OrbitCamera,
    pub flight: Option<(CameraFlight, Instant)>,
    pub orbit_gesture: Option<OrbitGesture>,
    pub zoom_gesture: Option<(ZoomGesture, Instant)>,
    pub dolly_gesture: Option<DollyGesture>,
    pub navigation_start: Option<OrbitCamera>,
    pub lock: ViewLock,
    pub through: crate::ffi_view::through_camera_state::ThroughCamera,
    pub first_person: Option<crate::ffi_view::first_person_state::FirstPerson>,
    pub ndof_centre: Option<glam::Vec3>,
    pub ndof_orbit: Option<NdofOrbit>,
    pub smooth_view_seconds: f32,
    pub uploaded: HashSet<u64>,
    pub synced_revision: Option<(u64, u64)>,
    pub synced_theme: u64,
    pub synced_epoch: u64,
    pub gizmo: GizmoControl,
    pub hovered_handle: Option<ViewGizmoPart>,
    pub edit_tool_gizmos: EditToolGizmos,
    pub scene_options: SceneOptions,
    pub selected_joint: Option<String>,
    pub skeleton: Vec<LineVertex>,
    pub pixels_per_point: f32,
    pub local_view: Option<LocalView>,
    pub capture_review: Option<XrCaptureReview>,
    pub local_collections: Option<Arc<HashSet<CollectionId>>>,
    pub object_types: ObjectTypeFilter,
    pub shading: ViewShading,
    pub chosen_shading: ViewShading,
    pub light_shadows: Option<(Vec<LightShadowSource>, ShadowPlan)>,
    pub depth_of_field: Option<DepthOfField>,
    pub frame_timings: FrameTimings,
    pub shows_statistics: bool,
    pub median_global: bool,
    pub local_camera_settings: LocalCameraSettings,
    pub quad_view: QuadViewSettings,
    pub settings_revision: u64,
    pub quad_links: super::quad_views::QuadLinks,
    pub chrome_preferences: super::chrome_preferences::ChromePreferences,
    pub ndof_guide_request: Option<(u32, u32)>,
    pub navigation_anchor: Option<Vec2>,
    pub render_region: RenderRegion,
    pub active_ruler: Option<ActiveRuler>,
    pub tagged_redraw: bool,
    pub redraw_tags: u64,
    pub stereo_composer: Option<StereoComposer>,
    pub stroke_capture: Option<StrokeCapture>,
    pub size_edit: Option<OpenSizeEdit>,
    pub shape_edit: Option<ShapeEdit>,
    pub interpolation_drag: Option<InterpolationDrag>,
    pub annotation: Option<AnnotationGesture>,
}

pub const GRID_UNIT_PIXELS: f32 = 6.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameTimings {
    pub evaluation_seconds: Option<f64>,
    pub synchronization_seconds: f64,
    pub submission_seconds: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewLock {
    pub object: Option<PartId>,
    pub cursor: bool,
    pub rotation: bool,
    pub offset: Vec2,
}
