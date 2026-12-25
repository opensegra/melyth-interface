use glam::{Vec2, Vec3};
use melyth_action_values::rigging::object::kind::ObjectMode;
use melyth_actions::grease_pencil_paint_action::{BrushToggle, GreasePencilPaintAction, StrokeMode};
use melyth_actions::operator_ids::Action;
use melyth_engine_session::view_projection::ViewProjection;
use melyth_render::renderer_core_viewport_new::renderer::ToolOverlay;
use melyth_render_core::gpu_core::vertex_layouts::LineVertex;

use crate::ffi_view::stroke_capture::{StrokeCapture, StrokeCaptureKind, stroke_point};
use crate::ffi_view::view::view_core::View;
use melyth_render::view_engine_session::ViewEngineSession;

const CAPTURED_STROKE_COLOR: [f32; 4] = [1.0, 1.0, 1.0, 0.8];

impl View {
    pub fn begin_grease_pencil_stroke(
        &mut self,
        session: &mut dyn ViewEngineSession,
        kind: StrokeCaptureKind,
        (mode, brush_toggle): (StrokeMode, BrushToggle),
        pixel: Vec2,
    ) -> bool {
        if session.active_object_mode() != kind.mode() {
            return false;
        }

        self.sync(session);
        self.stroke_capture = Some(StrokeCapture { kind, mode, brush_toggle, points: vec![stroke_point(pixel)] });

        true
    }

    pub fn move_grease_pencil_stroke(&mut self, pixel: Vec2) -> bool {
        let Some(capture) = self.stroke_capture.as_mut() else { return false };

        capture.points.push(stroke_point(pixel));

        true
    }

    pub fn end_grease_pencil_stroke(&mut self, session: &mut dyn ViewEngineSession, pixel: Vec2) -> Option<bool> {
        let mut capture = self.stroke_capture.take()?;

        if capture.points.last().is_none_or(|last| Vec2::new(last.x, last.y) != pixel) {
            capture.points.push(stroke_point(pixel));
        }

        Some(session.apply_stroke_action(self.view_projection(), capture.finished_action()))
    }

    pub fn fill_grease_pencil_at(&mut self, session: &mut dyn ViewEngineSession, pixel: Vec2, invert: bool) -> bool {
        if session.active_object_mode() != ObjectMode::PaintGreasePencil {
            return false;
        }

        self.sync(session);

        let fill = GreasePencilPaintAction::Fill {
            x: pixel.x,
            y: pixel.y,
            invert: Some(invert),
            precision: None,
            width: None,
            height: None,
            look: None,
            orthographic: None,
            frame: None,
        };

        session.apply_stroke_action(self.view_projection(), Action::GreasePencilPaint(fill))
    }

    pub fn captured_stroke_overlay(
        &self,
        session: &dyn ViewEngineSession,
        view: &ViewProjection,
    ) -> Option<ToolOverlay> {
        let capture = self.stroke_capture.as_ref()?;
        let depth_point = Vec3::from_array(session.cursor_location_metres());
        let placed: Vec<Vec3> =
            capture.points.iter().map(|point| view.at_depth_of(Vec2::new(point.x, point.y), depth_point)).collect();
        let front_lines: Vec<LineVertex> = placed
            .windows(2)
            .flat_map(|segment| {
                [LineVertex::new(segment[0], CAPTURED_STROKE_COLOR), LineVertex::new(segment[1], CAPTURED_STROKE_COLOR)]
            })
            .collect();

        Some(ToolOverlay { front_lines, ..ToolOverlay::default() })
    }
}
