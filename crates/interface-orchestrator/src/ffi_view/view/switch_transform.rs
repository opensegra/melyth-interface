use super::cycled_after::*;
use super::view_core::*;
use glam::Vec2;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::grease_pencil::tool::TransformOrientation;
use melyth_action_values::modeling::mesh::loop_cut::LoopCutChoices;
use melyth_engine_session::cursor_placement::CursorPlacementOptions;
use melyth_engine_session::mesh_tool_kind::MeshToolKind;
use melyth_engine_session::numeric_key::NumericKey;
use melyth_engine_session::transform_kind::{ExtrudeMove, RipMove, SlideKey, TransformKind};
use melyth_engine_session::transform_session::{
    TransformChange, TransformPress, TransformRunning, TransformStart, TransformTrack, TransformViewInputs,
};
use melyth_engine_session::transform_shown::{ConstraintLine, ShownModalItem, TransformHelpline};
use melyth_engine_session::view_gizmo_handles::{CameraGizmoHandle, ImageEmptyCagePart, LightGizmoHandle};
use melyth_foundation::names::variant_names::named_variant;

use melyth_render::view_engine_session::ViewEngineSession;

impl View {
    pub fn has_modal_transform(&self, session: &dyn ViewEngineSession) -> bool {
        matches!(session.transform_running(self.view_id), Some(TransformRunning::Transform(_)))
    }

    pub fn has_modal_bevel(&self, session: &dyn ViewEngineSession) -> bool {
        session.running_mesh_tool(self.view_id) == Some(MeshToolKind::Bevel)
    }

    pub fn has_modal_point_normals(&self, session: &dyn ViewEngineSession) -> bool {
        session.running_mesh_tool(self.view_id) == Some(MeshToolKind::PointNormals)
    }

    pub fn has_modal_knife(&self, session: &dyn ViewEngineSession) -> bool {
        session.running_mesh_tool(self.view_id) == Some(MeshToolKind::Knife)
    }

    pub fn has_modal_loop_cut(&self, session: &dyn ViewEngineSession) -> bool {
        session.running_mesh_tool(self.view_id) == Some(MeshToolKind::LoopCut)
    }

    pub fn has_modal_curve_draw(&self, session: &dyn ViewEngineSession) -> bool {
        session.running_mesh_tool(self.view_id) == Some(MeshToolKind::CurveDraw)
    }

    pub fn has_modal_inset(&self, session: &dyn ViewEngineSession) -> bool {
        session.transform_running(self.view_id) == Some(TransformRunning::Inset)
    }

    pub fn begin_inset(&mut self, session: &mut dyn ViewEngineSession, pixel: Vec2, gesture: u64) -> bool {
        self.begin_view_transform(session, TransformStart::Inset, pixel, gesture)
    }

    pub fn hold_inset_keys(&mut self, session: &mut dyn ViewEngineSession, pixel: Vec2, depth: bool, precise: bool) {
        self.change_transform(session, TransformChange::InsetKeys { pixel, depth, precise });
    }

    pub fn has_modal_ruler(&self, session: &dyn ViewEngineSession) -> bool {
        session.ruler_drags(self.view_id)
    }

    pub fn transform_view_inputs(&mut self, session: &mut dyn ViewEngineSession) -> TransformViewInputs {
        self.sync(session);

        TransformViewInputs {
            projection: self.view_projection(),
            grid_metres: self.grid_step_metres(session),
            sees_through: self.shading.xray_active(),
            curve_handles_hidden: self.scene_options.overlays.hides_curve_handles(),
            gizmos: self.gizmo.settings(),
        }
    }

    pub fn begin_view_transform(
        &mut self,
        session: &mut dyn ViewEngineSession,
        start: TransformStart,
        pixel: Vec2,
        gesture: u64,
    ) -> bool {
        let inputs = self.transform_view_inputs(session);
        let press = TransformPress { start, pixel, gesture, inputs };

        session.begin_view_transform(self.view_id, press).unwrap_or(false)
    }

    pub fn begin_transform_named(
        &mut self,
        session: &mut dyn ViewEngineSession,
        name: &str,
        pixel: Vec2,
        gesture: u64,
    ) -> bool {
        let Some(kind) = named_variant::<TransformKind>(name) else {
            return false;
        };

        self.begin_view_transform(session, TransformStart::Kind(kind), pixel, gesture)
    }

    pub fn begin_texture_space_transform_named(
        &mut self,
        session: &mut dyn ViewEngineSession,
        name: &str,
        pixel: Vec2,
        gesture: u64,
    ) -> bool {
        let Some(kind) = named_variant::<TransformKind>(name) else {
            return false;
        };

        self.begin_view_transform(session, TransformStart::TextureSpace(kind), pixel, gesture)
    }

    pub fn switch_transform_named(&mut self, session: &mut dyn ViewEngineSession, name: &str) -> bool {
        let Some(kind) = named_variant::<TransformKind>(name) else {
            return false;
        };

        self.switch_transform(session, kind)
    }

    pub fn press_transform_numeric_key_named(&mut self, session: &mut dyn ViewEngineSession, name: &str) -> bool {
        let key = match name {
            "nextComponent" => NumericKey::NextComponent,
            "previousComponent" => NumericKey::PreviousComponent,
            "eraseWordBefore" => NumericKey::EraseWordBefore,
            "eraseAfter" => NumericKey::EraseAfter,
            "clearComponent" => NumericKey::ClearComponent,
            "cursorLeft" => NumericKey::CursorLeft,
            "cursorRight" => NumericKey::CursorRight,
            "cursorHome" => NumericKey::CursorHome,
            "cursorEnd" => NumericKey::CursorEnd,
            "leaveExpression" => NumericKey::LeaveExpression,
            _ => return false,
        };

        self.press_transform_numeric_key(session, key);

        true
    }

    pub fn switch_transform(&mut self, session: &mut dyn ViewEngineSession, kind: TransformKind) -> bool {
        let projection = self.view_projection();

        session.switch_view_transform(self.view_id, &projection, kind)
    }

    pub fn begin_transform(
        &mut self,
        session: &mut dyn ViewEngineSession,
        kind: TransformKind,
        pixel: Vec2,
        gesture: u64,
    ) -> bool {
        self.begin_view_transform(session, TransformStart::Kind(kind), pixel, gesture)
    }

    pub fn begin_oriented_transform(
        &mut self,
        session: &mut dyn ViewEngineSession,
        (kind, pixel): (TransformKind, Vec2),
        (orientation, custom_orientation): (TransformOrientation, u32),
        gesture: u64,
    ) -> bool {
        let start = TransformStart::Oriented { kind, orientation, custom_orientation };

        self.begin_view_transform(session, start, pixel, gesture)
    }

    pub fn begin_cursor_transform(&mut self, session: &mut dyn ViewEngineSession, pixel: Vec2, gesture: u64) -> bool {
        self.begin_view_transform(session, TransformStart::Cursor, pixel, gesture)
    }

    pub fn begin_duplicating(
        &mut self,
        session: &mut dyn ViewEngineSession,
        linked: bool,
        pixel: Vec2,
        gesture: u64,
    ) -> bool {
        self.begin_view_transform(session, TransformStart::Duplicate { linked }, pixel, gesture)
    }

    pub fn begin_ripping(
        &mut self,
        session: &mut dyn ViewEngineSession,
        ripping: RipMove,
        pixel: Vec2,
        gesture: u64,
    ) -> bool {
        self.begin_view_transform(session, TransformStart::Rip(ripping), pixel, gesture)
    }

    pub fn begin_offset_edge_slide(
        &mut self,
        session: &mut dyn ViewEngineSession,
        pixel: Vec2,
        caps_endpoint: bool,
        gesture: u64,
    ) -> bool {
        self.begin_view_transform(session, TransformStart::OffsetEdgeSlide { caps_endpoint }, pixel, gesture)
    }

    pub fn begin_loop_cut_slide(
        &mut self,
        session: &mut dyn ViewEngineSession,
        pixel: Vec2,
        picked: (PartId, u32),
        choices: LoopCutChoices,
        gesture: u64,
    ) -> bool {
        self.begin_view_transform(session, TransformStart::LoopCutSlide { picked, choices }, pixel, gesture)
    }

    pub fn begin_extruding(
        &mut self,
        session: &mut dyn ViewEngineSession,
        extrusion: ExtrudeMove,
        pixel: Vec2,
        gesture: u64,
    ) -> bool {
        self.begin_view_transform(session, TransformStart::Extrude(extrusion), pixel, gesture)
    }

    pub fn begin_light_gizmo_drag(
        &mut self,
        session: &mut dyn ViewEngineSession,
        handle: LightGizmoHandle,
        pixel: Vec2,
        gesture: u64,
    ) -> bool {
        self.begin_view_transform(session, TransformStart::LightGizmo(handle), pixel, gesture)
    }

    pub fn begin_image_empty_cage_drag(
        &mut self,
        session: &mut dyn ViewEngineSession,
        part: ImageEmptyCagePart,
        pixel: Vec2,
        gesture: u64,
    ) -> bool {
        self.begin_view_transform(session, TransformStart::ImageEmptyCage(part), pixel, gesture)
    }

    pub fn begin_camera_gizmo_drag(
        &mut self,
        session: &mut dyn ViewEngineSession,
        handle: CameraGizmoHandle,
        pixel: Vec2,
        gesture: u64,
    ) -> bool {
        self.begin_view_transform(session, TransformStart::CameraGizmo(handle), pixel, gesture)
    }

    pub fn change_transform(&mut self, session: &mut dyn ViewEngineSession, change: TransformChange) -> bool {
        let projection = self.view_projection();

        session.change_view_transform(self.view_id, &projection, change)
    }

    pub fn toggle_transform_snap(&mut self, session: &mut dyn ViewEngineSession) -> bool {
        self.change_transform(session, TransformChange::ToggleSnap)
    }

    pub fn press_slide_key(&mut self, session: &mut dyn ViewEngineSession, key: SlideKey) -> bool {
        self.change_transform(session, TransformChange::Slide(key))
    }

    pub fn update_transform(
        &mut self,
        session: &mut dyn ViewEngineSession,
        pixel: Option<Vec2>,
        snap: bool,
        precise: bool,
    ) -> bool {
        let view = self.view_projection();

        if let Some(tracked) = session.track_mesh_tool(self.view_id, &view, pixel) {
            return tracked;
        }

        session.track_view_transform(self.view_id, &view, TransformTrack { pixel, snaps: snap, precise })
    }

    pub fn clear_transform_constraint(&mut self, session: &mut dyn ViewEngineSession) {
        self.change_transform(session, TransformChange::ClearConstraint);
    }

    pub fn constrain_transform(&mut self, session: &mut dyn ViewEngineSession, axis: usize, plane: bool) {
        self.change_transform(session, TransformChange::Constrain { axis, plane });
    }

    pub fn type_into_transform(&mut self, session: &mut dyn ViewEngineSession, character: Option<char>) {
        let change = match character {
            Some(character) => TransformChange::TypeCharacter(character),
            None => TransformChange::EraseCharacter,
        };

        self.change_transform(session, change);
    }

    pub fn press_transform_numeric_key(&mut self, session: &mut dyn ViewEngineSession, key: NumericKey) {
        self.change_transform(session, TransformChange::Numeric(key));
    }

    pub fn set_transform_snap_base(&mut self, session: &mut dyn ViewEngineSession) -> bool {
        self.change_transform(session, TransformChange::SetSnapBase)
    }

    pub fn transform_picks_snap_base(&self, session: &dyn ViewEngineSession) -> bool {
        session.transform_picks_snap_base(self.view_id)
    }

    pub fn add_transform_snap_point(&mut self, session: &mut dyn ViewEngineSession) -> bool {
        self.change_transform(session, TransformChange::AddSnapPoint)
    }

    pub fn remove_transform_snap_point(&mut self, session: &mut dyn ViewEngineSession) -> bool {
        self.change_transform(session, TransformChange::RemoveSnapPoint)
    }

    pub fn resize_transform_proportional(
        &mut self,
        session: &mut dyn ViewEngineSession,
        steps: i32,
        precise: bool,
    ) -> Option<f32> {
        session.resize_transform_proportional(self.view_id, steps, precise)
    }

    pub fn transform_proportional_circle(&self, session: &dyn ViewEngineSession) -> Option<(Vec2, f32)> {
        session.transform_proportional_circle(self.view_id, &self.view_projection())
    }

    pub fn transform_status(&self, session: &dyn ViewEngineSession) -> Option<String> {
        session
            .mesh_tool_status(self.view_id)
            .or_else(|| session.transform_status(self.view_id, &self.view_projection()))
    }

    pub fn transform_helpline(&self, session: &dyn ViewEngineSession) -> Option<TransformHelpline> {
        session.transform_helpline(self.view_id, &self.view_projection())
    }

    pub fn transform_pointer_pixel(&self, session: &dyn ViewEngineSession) -> Option<Vec2> {
        session.transform_pointer_pixel(self.view_id)
    }

    pub fn transform_constraint_lines(&self, session: &dyn ViewEngineSession) -> Option<Vec<ConstraintLine>> {
        session.transform_constraint_lines(self.view_id, &self.view_projection())
    }

    pub fn transform_modal_items(&self, session: &dyn ViewEngineSession) -> Option<Vec<ShownModalItem>> {
        session.transform_modal_items(self.view_id)
    }

    pub fn end_transform(&mut self, session: &mut dyn ViewEngineSession, confirm: bool) {
        let projection = self.view_projection();

        if session.end_view_transform(self.view_id, &projection, confirm) {
            return;
        }

        session.finish_mesh_tool(self.view_id, confirm);
    }

    pub fn place_cursor(
        &mut self,
        session: &mut dyn ViewEngineSession,
        pixel: Vec2,
        placement: CursorPlacementOptions,
    ) -> bool {
        self.sync(session);

        let Some(placed) = session.place_view_cursor(&self.view_projection(), pixel, placement) else {
            return false;
        };

        if self.lock.cursor && self.lock.object.is_none() {
            self.lock.offset =
                adjusted_lock_offset(self.lock.offset, self.camera.rotation, placed.moved_metres, placed.lock_adjusts);
        }

        true
    }
}
