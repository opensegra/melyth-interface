use melyth_action_values::document::part::id::PartId;
use melyth_action_values::document::running_work_ids::JobId;
use melyth_action_values::rigging::geometric_constraint_kind::GeometricConstraintKind;
use std::time::Instant;

use melyth_screen_values::l16_ui_tools::L16ViewportToolsViewState;

use melyth_engine_session::l16_tool_reads::{SimilarMatchMarker, SurfaceFindingMarker};
use melyth_screen_values::pattern_editor_view::PatternPointGrab;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PoseJointGrab {
    pub joint: usize,
    pub was_new: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct L16ToolsHostState {
    pub view: L16ViewportToolsViewState,
    pub grab: Option<PoseJointGrab>,
    pub surface_markers: Vec<SurfaceFindingMarker>,
    pub similar_template: Option<PartId>,
    pub similar_replacement: Option<PartId>,
    pub similar_world_markers: Vec<SimilarMatchMarker>,
    pub pattern_edited: bool,
    pub pattern_grab: Option<PatternPointGrab>,
    pub stroke_began_at: Option<Instant>,
    pub pending_view_turn: Option<JobId>,
    pub lasting_constraint_pairs: Vec<(GeometricConstraintKind, PartId, PartId)>,
    pub bound_view: Option<u32>,
    pub prop_drag: Option<PropDragGrab>,
    pub version_change_regions: Vec<([f32; 3], [f32; 3])>,
    pub cut_away_segments: Vec<[[f32; 3]; 2]>,
    pub cut_away_source: Option<CutAwaySource>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CutAwaySource {
    pub part: PartId,
    pub surface_key: u64,
    pub tetrahedra: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PropDragGrab {
    pub subject: PartId,
    pub height_metres: f32,
    pub start_world: [f32; 3],
    pub now_world: [f32; 3],
    pub carried: Vec<PartId>,
    pub bypass_carry: bool,
}
