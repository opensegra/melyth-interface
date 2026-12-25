use glam::Vec2;
use melyth_engine_session::tool_gizmo_values::{EditToolGizmoKind, ToolGizmoHandle};
use melyth_engine_session::transform_session::TransformStart;
use melyth_render_core::gpu_core::vertex_layouts::LineVertex;

use crate::ffi_view::view::view_core::View;
use melyth_engine_session::view_projection::ViewProjection;
use melyth_render::view_engine_session::ViewEngineSession;

impl View {
    pub fn set_edit_tool_gizmo_kind(&mut self, tool: EditToolGizmoKind) {
        self.edit_tool_gizmos.tool = tool;
    }

    pub fn tool_gizmo_strokes(
        &mut self,
        session: &mut dyn ViewEngineSession,
        view: &ViewProjection,
    ) -> (Vec<LineVertex>, Vec<LineVertex>) {
        if !self.shows_tool_gizmos(session) {
            return (Vec::new(), Vec::new());
        }

        let gizmos = self.edit_tool_gizmos;
        let unit_pixels = self.gizmo_unit_pixels(session);

        session.edit_tool_gizmo_strokes(&gizmos, view, unit_pixels, self.hovered_tool_handle())
    }

    pub fn tool_gizmo_at(
        &mut self,
        session: &mut dyn ViewEngineSession,
        pixel: Vec2,
        reach_pixels: f32,
    ) -> Option<ToolGizmoHandle> {
        if !self.shows_tool_gizmos(session) {
            return None;
        }

        self.sync(session);

        let gizmos = self.edit_tool_gizmos;
        let view = self.view_projection();
        let unit_pixels = self.gizmo_unit_pixels(session);

        session.edit_tool_gizmo_at(&gizmos, &view, unit_pixels, (pixel, reach_pixels))
    }

    pub fn begin_tool_gizmo(
        &mut self,
        session: &mut dyn ViewEngineSession,
        handle: ToolGizmoHandle,
        pixel: Vec2,
        gesture: u64,
    ) -> bool {
        let start = TransformStart::ToolGizmo { gizmos: self.edit_tool_gizmos, handle };

        self.begin_view_transform(session, start, pixel, gesture)
    }
}
