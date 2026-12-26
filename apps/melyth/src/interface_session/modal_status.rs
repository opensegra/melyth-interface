use super::*;
use melyth_engine_session::mesh_tool_hint_state::MeshToolHintState;
use melyth_interface::window_bars::modal_tool_status_hints::{
    bevel_status_bar_hints, knife_status_bar_hints, loop_cut_status_bar_hints, region_gesture_status_bar_hints,
};
use melyth_interface::window_bars::status_bar_snapshot::StatusHint;
use melyth_interface::window_bars::transform_status_bar_hints::transform_status_bar_hints;

impl InterfaceSession {
    pub fn modal_status_hints(&mut self) -> Option<Vec<StatusHint>> {
        if let Some(hints) =
            self.value_drag_hints().or_else(|| self.marker_drag_hints()).or_else(|| self.pose_blend_hints())
        {
            return Some(hints);
        }

        if let Some(hints) =
            self.stroke_eyedropper_hints().or_else(|| self.stroke_tool_hints()).or_else(|| self.annotation_hints())
        {
            return Some(hints);
        }

        if let Some(hints) = self.size_edit_hints() {
            return Some(hints);
        }

        if let Some(view_id) = self.modal_transform_view() {
            let MelythEngine { engine, views, .. } = &mut self.melyth;
            let items = views.get(&view_id)?.transform_modal_items(engine.session())?;

            return Some(transform_status_bar_hints(&items));
        }

        if let Some(gesture) = &self.region_gesture {
            return Some(region_gesture_status_bar_hints(gesture.shape));
        }

        let shown = self.melyth.engine.session().shown_mesh_tool_hint_state();

        match shown? {
            MeshToolHintState::Knife(state) => Some(knife_status_bar_hints(&state)),
            MeshToolHintState::LoopCut => Some(loop_cut_status_bar_hints()),
            MeshToolHintState::Bevel(state) => Some(bevel_status_bar_hints(&state)),
        }
    }
}
