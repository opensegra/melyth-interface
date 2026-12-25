use glam::{Vec2, Vec3};
use melyth_actions::annotation_action::AnnotateMode;
use melyth_engine_session::view_projection::ViewProjection;
use melyth_render::renderer_core_viewport_new::renderer::{MarkerShape, ScreenMarker, ToolOverlay};
use melyth_render::view_engine_session::ViewEngineSession;
use melyth_render_core::gpu_core::vertex_layouts::LineVertex;

use crate::annotation_gesture::{AnnotateOptions, AnnotateTarget, AnnotationGesture};
use crate::ffi_view::view::view_core::View;

const PATH_COLOR: [f32; 4] = [1.0, 1.0, 1.0, 0.8];
const ERASER_COLOR: [f32; 4] = [1.0, 0.39, 0.39, 0.8];
const ERASER_DEPTH_METRES: f32 = 1.0;

impl View {
    pub fn begin_annotation(
        &mut self,
        session: &mut dyn ViewEngineSession,
        mode: AnnotateMode,
        options: AnnotateOptions,
        pixel: Vec2,
    ) {
        self.sync(session);
        self.annotation = Some(AnnotationGesture::started(mode, options, pixel));
    }

    pub fn finish_annotation(&mut self, session: &mut dyn ViewEngineSession) -> bool {
        let Some(gesture) = self.annotation.take() else { return false };
        let finished = gesture.finished_action(
            AnnotateTarget::default(),
            gesture.eraser_radius_pixels() * self.pixels_per_point,
            |pixel| pixel.to_array(),
        );

        finished.is_some_and(|action| session.apply_stroke_action(self.view_projection(), action))
    }

    pub fn annotation_overlay(&self, session: &dyn ViewEngineSession, view: &ViewProjection) -> Option<ToolOverlay> {
        let gesture = self.annotation.as_ref()?;

        if gesture.erases() {
            let (origin, direction) = view.pixel_ray(gesture.pointer());
            let ring = ScreenMarker {
                center: origin + direction * ERASER_DEPTH_METRES,
                radius_points: gesture.eraser_radius_pixels(),
                shape: MarkerShape::Ring { dashes: 0 },
                color: ERASER_COLOR,
            };

            return Some(ToolOverlay { front_markers: vec![ring], ..ToolOverlay::default() });
        }

        let depth_point = Vec3::from_array(session.cursor_location_metres());
        let placed: Vec<Vec3> =
            gesture.shown_points().into_iter().map(|pixel| view.at_depth_of(pixel, depth_point)).collect();
        let front_lines =
            placed.windows(2).flatten().map(|point| LineVertex::new(*point, PATH_COLOR)).collect::<Vec<LineVertex>>();

        Some(ToolOverlay { front_lines, ..ToolOverlay::default() })
    }
}
