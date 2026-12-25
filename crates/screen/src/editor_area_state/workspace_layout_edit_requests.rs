use std::collections::HashSet;

use melyth_screen_values::screen_layout::area_docking::CornerIntent;
use melyth_screen_values::screen_layout::area_flag::AreaFlag;
use melyth_screen_values::screen_layout::area_node::{AreaEdge, AreaNode, SplitAxis};
use melyth_screen_values::screen_layout::editor_kind::{EditorKind, OutlinerDisplay, PropertiesTab};
use melyth_screen_values::screen_layout::region_drag::RegionDragOutcome;
use melyth_screen_values::screen_layout::region_kind::RegionKind;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;
use melyth_screen_values::workspace::Workspace;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::editor_area_state::workspace_layout_requests::RootFramePoints;
use melyth_screen_values::editor_area_state::workspace_layout_edits::WorkspaceLayoutEdits;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "request", rename_all = "snake_case")]
pub enum WorkspaceLayoutEditRequest {
    WorkspaceLayoutEditsSplitArea {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        area: i64,
        axis: SplitAxis,
        fraction: f64,
        new_area_first: bool,
    },
    WorkspaceLayoutEditsJoinAcross {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        area: i64,
        edge: AreaEdge,
    },
    WorkspaceLayoutEditsJoinAreas {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        kept: i64,
        removed: i64,
    },
    WorkspaceLayoutEditsCloseArea {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        area: i64,
    },
    WorkspaceLayoutEditsApplyCorner {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        source: i64,
        intent: CornerIntent,
    },
    WorkspaceLayoutEditsSwapWithNeighbour {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        area: i64,
    },
    WorkspaceLayoutEditsSwapAreas {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        area: i64,
        other: i64,
    },
    WorkspaceLayoutEditsChangeEditor {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        area: i64,
        editor: EditorKind,
        header_starts_at_bottom: Option<bool>,
    },
    WorkspaceLayoutEditsSetLayout {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        root: AreaNode,
    },
    WorkspaceLayoutEditsReplaceEditor {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        area: i64,
        editor: EditorKind,
    },
    WorkspaceLayoutEditsBeginEdgeDrag {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
    },
    WorkspaceLayoutEditsCancelEdgeDrag {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
    },
    WorkspaceLayoutEditsFinishEdgeDrag {
        workspace_layout_edits: WorkspaceLayoutEdits,
    },
    WorkspaceLayoutEditsMoveDivider {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        split_id: i64,
        fraction: f64,
        extends: bool,
        root_frame: RootFramePoints,
    },
    WorkspaceLayoutEditsMergeEdges {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        split_id: i64,
        root_frame: RootFramePoints,
    },
    WorkspaceLayoutEditsResetWorkspace {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
    },
    WorkspaceLayoutEditsDuplicateWorkspace {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
    },
    WorkspaceLayoutEditsAddWorkspace {
        workspace_layout_edits: WorkspaceLayoutEdits,
        template: Workspace,
    },
    WorkspaceLayoutEditsRenameWorkspace {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        title: String,
    },
    WorkspaceLayoutEditsDeleteWorkspace {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
    },
    WorkspaceLayoutEditsDeleteOtherWorkspaces {
        workspace_layout_edits: WorkspaceLayoutEdits,
        kept: String,
    },
    WorkspaceLayoutEditsMoveWorkspaces {
        workspace_layout_edits: WorkspaceLayoutEdits,
        from: Vec<i64>,
        to: i64,
    },
    WorkspaceLayoutEditsReorderWorkspace {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        to_front: bool,
    },
    WorkspaceLayoutEditsSetObjectMode {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        mode: ViewportMode,
    },
    WorkspaceLayoutEditsSetMode {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        mode: ViewportMode,
    },
    WorkspaceLayoutEditsCarryMode {
        workspace_layout_edits: WorkspaceLayoutEdits,
        left: String,
        entered: String,
        has_active_object: bool,
    },
    WorkspaceLayoutEditsSetPropertiesTab {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        tab: PropertiesTab,
    },
    WorkspaceLayoutEditsSetSecondOutliner {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        display: OutlinerDisplay,
    },
    WorkspaceLayoutEditsSetPinsScene {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        pins: bool,
    },
    WorkspaceLayoutEditsSceneOnSwitching {
        workspace_layout_edits: WorkspaceLayoutEdits,
        left: String,
        entered: String,
        active_scene: u64,
        scenes: HashSet<u64>,
    },
    WorkspaceLayoutEditsToggleMaximized {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        area: i64,
    },
    WorkspaceLayoutEditsToggleFocus {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
        area: i64,
    },
    WorkspaceLayoutEditsToggleStatusBar {
        workspace_layout_edits: WorkspaceLayoutEdits,
        workspace_id: String,
    },
    WorkspaceLayoutEditsToggleRegion {
        workspace_layout_edits: WorkspaceLayoutEdits,
        region: RegionKind,
        area_key: String,
        editor: EditorKind,
    },
    WorkspaceLayoutEditsShowRegion {
        workspace_layout_edits: WorkspaceLayoutEdits,
        region: RegionKind,
        area_key: String,
    },
    WorkspaceLayoutEditsChooseRegionTab {
        workspace_layout_edits: WorkspaceLayoutEdits,
        tab: String,
        region: RegionKind,
        area_key: String,
    },
    WorkspaceLayoutEditsToggleFlag {
        workspace_layout_edits: WorkspaceLayoutEdits,
        flag: AreaFlag,
        area_key: String,
    },
    WorkspaceLayoutEditsSetRegionScale {
        workspace_layout_edits: WorkspaceLayoutEdits,
        scale: f64,
        region_key: String,
    },
    WorkspaceLayoutEditsZoomRegion {
        workspace_layout_edits: WorkspaceLayoutEdits,
        region: RegionKind,
        area_key: String,
        to_scale: f64,
    },
    WorkspaceLayoutEditsCollapseOrExpandRegion {
        workspace_layout_edits: WorkspaceLayoutEdits,
        region: RegionKind,
        area_key: String,
        collapsed_size: f64,
    },
    WorkspaceLayoutEditsFinishRegionDrag {
        workspace_layout_edits: WorkspaceLayoutEdits,
        region: RegionKind,
        area_key: String,
        editor: EditorKind,
        outcome: RegionDragOutcome,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "request", content = "reply", rename_all = "snake_case")]
pub enum WorkspaceLayoutEditReply {
    WorkspaceLayoutEditsSplitArea { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsJoinAcross { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsJoinAreas { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsCloseArea { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsApplyCorner { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsSwapWithNeighbour { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsSwapAreas { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsChangeEditor { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsSetLayout { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsReplaceEditor { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsBeginEdgeDrag { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsCancelEdgeDrag { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsFinishEdgeDrag { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsMoveDivider { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsMergeEdges { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsResetWorkspace { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsDuplicateWorkspace { updated: WorkspaceLayoutEdits, returned: Option<Workspace> },
    WorkspaceLayoutEditsAddWorkspace { updated: WorkspaceLayoutEdits, returned: Workspace },
    WorkspaceLayoutEditsRenameWorkspace { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsDeleteWorkspace { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsDeleteOtherWorkspaces { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsMoveWorkspaces { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsReorderWorkspace { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsSetObjectMode { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsSetMode { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsCarryMode { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsSetPropertiesTab { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsSetSecondOutliner { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsSetPinsScene { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsSceneOnSwitching { updated: WorkspaceLayoutEdits, returned: Option<u64> },
    WorkspaceLayoutEditsToggleMaximized { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsToggleFocus { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsToggleStatusBar { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsToggleRegion { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsShowRegion { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsChooseRegionTab { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsToggleFlag { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsSetRegionScale { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsZoomRegion { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsCollapseOrExpandRegion { updated: WorkspaceLayoutEdits },
    WorkspaceLayoutEditsFinishRegionDrag { updated: WorkspaceLayoutEdits },
}

pub fn answer_workspace_layout_edit_request(request: WorkspaceLayoutEditRequest) -> WorkspaceLayoutEditReply {
    match request {
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsSplitArea {
            mut workspace_layout_edits,
            workspace_id,
            area,
            axis,
            fraction,
            new_area_first,
        } => {
            workspace_layout_edits.split_area(&workspace_id, area, axis, fraction, new_area_first);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsSplitArea { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsJoinAcross {
            mut workspace_layout_edits,
            workspace_id,
            area,
            edge,
        } => {
            workspace_layout_edits.join_across(&workspace_id, area, edge);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsJoinAcross { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsJoinAreas {
            mut workspace_layout_edits,
            workspace_id,
            kept,
            removed,
        } => {
            workspace_layout_edits.join_areas(&workspace_id, kept, removed);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsJoinAreas { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsCloseArea {
            mut workspace_layout_edits,
            workspace_id,
            area,
        } => {
            workspace_layout_edits.close_area(&workspace_id, area);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsCloseArea { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsApplyCorner {
            mut workspace_layout_edits,
            workspace_id,
            source,
            intent,
        } => {
            workspace_layout_edits.apply_corner(&workspace_id, source, intent);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsApplyCorner { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsSwapWithNeighbour {
            mut workspace_layout_edits,
            workspace_id,
            area,
        } => {
            workspace_layout_edits.swap_with_neighbour(&workspace_id, area);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsSwapWithNeighbour { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsSwapAreas {
            mut workspace_layout_edits,
            workspace_id,
            area,
            other,
        } => {
            workspace_layout_edits.swap_areas(&workspace_id, area, other);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsSwapAreas { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsChangeEditor {
            mut workspace_layout_edits,
            workspace_id,
            area,
            editor,
            header_starts_at_bottom,
        } => {
            workspace_layout_edits.change_editor(&workspace_id, area, editor, header_starts_at_bottom);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsChangeEditor { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsSetLayout {
            mut workspace_layout_edits,
            workspace_id,
            root,
        } => {
            workspace_layout_edits.set_layout(&workspace_id, root);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsSetLayout { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsReplaceEditor {
            mut workspace_layout_edits,
            workspace_id,
            area,
            editor,
        } => {
            workspace_layout_edits.replace_editor(&workspace_id, area, editor);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsReplaceEditor { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsBeginEdgeDrag { mut workspace_layout_edits, workspace_id } => {
            workspace_layout_edits.begin_edge_drag(&workspace_id);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsBeginEdgeDrag { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsCancelEdgeDrag { mut workspace_layout_edits, workspace_id } => {
            workspace_layout_edits.cancel_edge_drag(&workspace_id);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsCancelEdgeDrag { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsFinishEdgeDrag { mut workspace_layout_edits } => {
            workspace_layout_edits.finish_edge_drag();

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsFinishEdgeDrag { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsMoveDivider {
            mut workspace_layout_edits,
            workspace_id,
            split_id,
            fraction,
            extends,
            root_frame,
        } => {
            workspace_layout_edits.move_divider(&workspace_id, split_id, fraction, extends, root_frame.lengths());

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsMoveDivider { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsMergeEdges {
            mut workspace_layout_edits,
            workspace_id,
            split_id,
            root_frame,
        } => {
            workspace_layout_edits.merge_edges(&workspace_id, split_id, root_frame.lengths());

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsMergeEdges { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsResetWorkspace { mut workspace_layout_edits, workspace_id } => {
            workspace_layout_edits.reset_workspace(&workspace_id);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsResetWorkspace { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsDuplicateWorkspace {
            mut workspace_layout_edits,
            workspace_id,
        } => {
            let duplicated = workspace_layout_edits.duplicate_workspace(&workspace_id);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsDuplicateWorkspace {
                updated: workspace_layout_edits,
                returned: duplicated,
            }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsAddWorkspace { mut workspace_layout_edits, template } => {
            let added = workspace_layout_edits.add_workspace(template);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsAddWorkspace {
                updated: workspace_layout_edits,
                returned: added,
            }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsRenameWorkspace {
            mut workspace_layout_edits,
            workspace_id,
            title,
        } => {
            workspace_layout_edits.rename_workspace(&workspace_id, &title);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsRenameWorkspace { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsDeleteWorkspace {
            mut workspace_layout_edits,
            workspace_id,
        } => {
            workspace_layout_edits.delete_workspace(&workspace_id);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsDeleteWorkspace { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsDeleteOtherWorkspaces { mut workspace_layout_edits, kept } => {
            workspace_layout_edits.delete_other_workspaces(&kept);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsDeleteOtherWorkspaces { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsMoveWorkspaces { mut workspace_layout_edits, from, to } => {
            let indices: Vec<usize> = from.iter().filter(|index| **index >= 0).map(|index| *index as usize).collect();

            workspace_layout_edits.move_workspaces(&indices, to.max(0) as usize);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsMoveWorkspaces { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsReorderWorkspace {
            mut workspace_layout_edits,
            workspace_id,
            to_front,
        } => {
            workspace_layout_edits.reorder_workspace(&workspace_id, to_front);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsReorderWorkspace { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsSetObjectMode {
            mut workspace_layout_edits,
            workspace_id,
            mode,
        } => {
            workspace_layout_edits.set_object_mode(&workspace_id, mode);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsSetObjectMode { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsSetMode { mut workspace_layout_edits, workspace_id, mode } => {
            workspace_layout_edits.set_mode(&workspace_id, mode);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsSetMode { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsCarryMode {
            mut workspace_layout_edits,
            left,
            entered,
            has_active_object,
        } => {
            workspace_layout_edits.carry_mode(&left, &entered, has_active_object);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsCarryMode { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsSetPropertiesTab {
            mut workspace_layout_edits,
            workspace_id,
            tab,
        } => {
            workspace_layout_edits.set_properties_tab(&workspace_id, tab);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsSetPropertiesTab { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsSetSecondOutliner {
            mut workspace_layout_edits,
            workspace_id,
            display,
        } => {
            workspace_layout_edits.set_second_outliner(&workspace_id, display);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsSetSecondOutliner { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsSetPinsScene {
            mut workspace_layout_edits,
            workspace_id,
            pins,
        } => {
            workspace_layout_edits.set_pins_scene(&workspace_id, pins);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsSetPinsScene { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsSceneOnSwitching {
            mut workspace_layout_edits,
            left,
            entered,
            active_scene,
            scenes,
        } => {
            let shown = workspace_layout_edits.scene_on_switching(&left, &entered, active_scene, &scenes);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsSceneOnSwitching {
                updated: workspace_layout_edits,
                returned: shown,
            }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsToggleMaximized {
            mut workspace_layout_edits,
            workspace_id,
            area,
        } => {
            workspace_layout_edits.toggle_maximized(&workspace_id, area);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsToggleMaximized { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsToggleFocus {
            mut workspace_layout_edits,
            workspace_id,
            area,
        } => {
            workspace_layout_edits.toggle_focus(&workspace_id, area);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsToggleFocus { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsToggleStatusBar {
            mut workspace_layout_edits,
            workspace_id,
        } => {
            workspace_layout_edits.toggle_status_bar(&workspace_id);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsToggleStatusBar { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsToggleRegion {
            mut workspace_layout_edits,
            region,
            area_key,
            editor,
        } => {
            workspace_layout_edits.toggle_region(region, &area_key, editor);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsToggleRegion { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsShowRegion { mut workspace_layout_edits, region, area_key } => {
            workspace_layout_edits.show_region(region, &area_key);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsShowRegion { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsChooseRegionTab {
            mut workspace_layout_edits,
            tab,
            region,
            area_key,
        } => {
            workspace_layout_edits.choose_region_tab(&tab, region, &area_key);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsChooseRegionTab { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsToggleFlag { mut workspace_layout_edits, flag, area_key } => {
            workspace_layout_edits.toggle_flag(flag, &area_key);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsToggleFlag { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsSetRegionScale {
            mut workspace_layout_edits,
            scale,
            region_key,
        } => {
            workspace_layout_edits.set_region_scale(scale, &region_key);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsSetRegionScale { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsZoomRegion {
            mut workspace_layout_edits,
            region,
            area_key,
            to_scale,
        } => {
            workspace_layout_edits.zoom_region(region, &area_key, to_scale);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsZoomRegion { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsCollapseOrExpandRegion {
            mut workspace_layout_edits,
            region,
            area_key,
            collapsed_size,
        } => {
            workspace_layout_edits.collapse_or_expand_region(region, &area_key, collapsed_size);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsCollapseOrExpandRegion { updated: workspace_layout_edits }
        }
        WorkspaceLayoutEditRequest::WorkspaceLayoutEditsFinishRegionDrag {
            mut workspace_layout_edits,
            region,
            area_key,
            editor,
            outcome,
        } => {
            workspace_layout_edits.finish_region_drag(region, &area_key, editor, outcome);

            WorkspaceLayoutEditReply::WorkspaceLayoutEditsFinishRegionDrag { updated: workspace_layout_edits }
        }
    }
}
