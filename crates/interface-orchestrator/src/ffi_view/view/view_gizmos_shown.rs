use super::view_core::View;
use glam::Vec2;
use melyth_engine_session::tool_gizmo_values::ToolGizmoHandle;
use melyth_engine_session::transform_session::{TransformRunning, TransformStart};
use melyth_engine_session::view_gizmo_handles::{GizmoMode, GizmoModes, GizmoPart};
use melyth_engine_session::view_gizmo_inputs::ViewGizmoInputs;
use melyth_engine_session::view_gizmo_part::ViewGizmoPart;
use melyth_engine_session::view_gizmo_settings::ViewGizmos;
use melyth_render::view_engine_session::ViewEngineSession;
use melyth_render_core::gpu_core::vertex_layouts::LineVertex;
use melyth_screen_values::gizmo_tool::GizmoTool;

pub fn gizmo_modes_of(tool: GizmoTool) -> Option<GizmoModes> {
    match tool {
        GizmoTool::None | GizmoTool::ScaleCage => None,
        GizmoTool::Transform => Some(
            GizmoModes::default()
                .with(GizmoMode::Move, true)
                .with(GizmoMode::Rotate, true)
                .with(GizmoMode::Scale, true),
        ),
        other => GizmoMode::from_code(other.code()).map(GizmoModes::from),
    }
}

impl View {
    pub fn set_gizmo_tool(&mut self, tool: GizmoTool) {
        match tool {
            GizmoTool::ScaleCage => self.set_scale_cage(),
            named => self.set_gizmo(gizmo_modes_of(named)),
        }
    }

    pub fn set_gizmo(&mut self, modes: Option<GizmoModes>) {
        self.gizmo.set_tool(modes);
    }

    pub fn set_scale_cage(&mut self) {
        self.gizmo.set_cage();
    }

    pub fn set_gizmos(&mut self, gizmos: ViewGizmos) {
        self.gizmo.set_settings(gizmos);
        self.settings_revision += 1;
    }

    pub fn gizmo_settings(&self) -> ViewGizmos {
        self.gizmo.settings()
    }

    pub fn gizmo_inputs(&self) -> ViewGizmoInputs {
        ViewGizmoInputs {
            projection: self.view_projection(),
            settings: self.gizmo.settings(),
            shown: self.gizmo.shown(),
            shows_cage: self.gizmo.shows_cage(),
            shows_viewer: self.scene_options.overlays.viewer,
            pixels_per_point: self.pixels_per_point,
        }
    }

    pub fn gizmo_unit_pixels(&self, session: &dyn ViewEngineSession) -> f32 {
        session.viewport_preferences().gizmo_size as f32 * self.pixels_per_point
    }

    pub fn show_gizmo(&mut self, session: &mut dyn ViewEngineSession) {
        let view = self.view_projection();
        let inputs = self.gizmo_inputs();
        let (gizmo_lines, gizmo_fills) = session.view_gizmo_strokes(self.view_id, &inputs, self.hovered_handle);
        let (tool_lines, tool_fills) = self.tool_gizmo_strokes(session, &view);
        let lines: Vec<LineVertex> = self.skeleton.iter().copied().chain(gizmo_lines).chain(tool_lines).collect();
        let fills: Vec<LineVertex> = gizmo_fills.into_iter().chain(tool_fills).collect();

        self.viewport.set_overlay_lines(&self.gpu, &lines);
        self.viewport.set_overlay_fills(&self.gpu, &fills);

        let tool_overlay = session
            .mesh_tool_overlay(self.view_id, &view)
            .or_else(|| session.transform_slide_overlay(self.view_id, &view))
            .or_else(|| self.brush_radial_overlay(session, &view))
            .or_else(|| self.captured_stroke_overlay(session, &view))
            .or_else(|| self.size_edit_overlay(&view))
            .or_else(|| self.shape_edit_overlay(session, &view))
            .or_else(|| self.annotation_overlay(session, &view))
            .unwrap_or_default();

        self.viewport.set_tool_overlay(&self.gpu, &tool_overlay);
    }

    pub fn hovered_tool_handle(&self) -> Option<ToolGizmoHandle> {
        match self.hovered_handle {
            Some(ViewGizmoPart::Tool(handle)) => Some(handle),
            _ => None,
        }
    }

    pub fn shows_tool_gizmos(&self, session: &dyn ViewEngineSession) -> bool {
        let settings = self.gizmo.settings();
        let transforming = matches!(session.transform_running(self.view_id), Some(TransformRunning::Transform(_)));

        settings.shown && settings.tool && !transforming
    }

    pub fn hovered_transform_part(&self) -> Option<GizmoPart> {
        match self.hovered_handle {
            Some(ViewGizmoPart::Transform(part)) => Some(part),
            _ => None,
        }
    }

    pub fn gizmo_handle_at(
        &mut self,
        session: &mut dyn ViewEngineSession,
        pixel: Vec2,
        reach_pixels: f32,
    ) -> Option<ViewGizmoPart> {
        if let Some(handle) = self.tool_gizmo_at(session, pixel, reach_pixels) {
            return Some(ViewGizmoPart::Tool(handle));
        }

        if self.gizmo.shown().is_some() || self.gizmo.shows_cage() {
            self.sync(session);
        }

        let inputs = self.gizmo_inputs();

        session.view_gizmo_at(self.view_id, &inputs, pixel, reach_pixels)
    }

    pub fn begin_gizmo_drag(
        &mut self,
        session: &mut dyn ViewEngineSession,
        pixel: Vec2,
        reach_pixels: f32,
        gesture: u64,
    ) -> bool {
        let Some(part) = self.gizmo_handle_at(session, pixel, reach_pixels) else {
            return false;
        };

        self.begin_gizmo_transform(session, part, pixel, gesture)
    }

    pub fn hover_gizmo(
        &mut self,
        session: &mut dyn ViewEngineSession,
        pixel: Option<Vec2>,
        reach_pixels: f32,
    ) -> Option<ViewGizmoPart> {
        self.hovered_handle = match (session.transform_running(self.view_id), pixel) {
            (Some(TransformRunning::ToolGizmo(handle)), _) => Some(ViewGizmoPart::Tool(handle)),
            (Some(TransformRunning::NodeGizmo), _) => self.hovered_handle,
            (None, Some(pixel)) => self.gizmo_handle_at(session, pixel, reach_pixels),
            _ => None,
        };

        self.hovered_handle
    }

    pub fn begin_gizmo_transform(
        &mut self,
        session: &mut dyn ViewEngineSession,
        part: ViewGizmoPart,
        pixel: Vec2,
        gesture: u64,
    ) -> bool {
        self.sync(session);

        let start = match part {
            ViewGizmoPart::Transform(part) => {
                let Some(shown) = self.gizmo.shown() else { return false };

                TransformStart::Gizmo { part, shown }
            }
            ViewGizmoPart::Camera(handle) => return self.begin_camera_gizmo_drag(session, handle, pixel, gesture),
            ViewGizmoPart::Light(handle) => return self.begin_light_gizmo_drag(session, handle, pixel, gesture),
            ViewGizmoPart::Tool(handle) => return self.begin_tool_gizmo(session, handle, pixel, gesture),
            ViewGizmoPart::ImageEmpty(part) => TransformStart::ImageEmptyCage(part),
            ViewGizmoPart::Cage(handle) => TransformStart::ScaleCage(handle),
            ViewGizmoPart::Node(part) => {
                TransformStart::NodeGizmo { part, shows_viewer: self.scene_options.overlays.viewer }
            }
        };

        self.begin_view_transform(session, start, pixel, gesture)
    }
}
