use melyth_action_values::screen_rect::ScreenPoint;
use melyth_screen_values::screen_layout::area_edge_snap::EdgeEditorSnaps;
use melyth_screen_values::screen_layout::area_geometry::LeafFrame;
use melyth_screen_values::screen_layout::area_node::{AreaEdge, AreaNode, SplitAxis};
use melyth_screen_values::screen_layout::area_regions::AreaRegions;
use melyth_screen_values::screen_layout::editor_kind::{EditorFamily, EditorKind, OutlinerDisplay, PropertiesTab};
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;
use melyth_screen_values::workspace::Workspace;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use melyth_screen_values::editor_area_state::workspace_layout_store::{
    SavedLayoutEntry, SavedLayoutReading, WorkspaceLayoutKeys, WorkspaceLayoutStore,
};

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct AreasBesideDivider {
    pub first: i64,
    pub second: i64,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct RootFramePoints {
    pub origin_x: f64,
    pub origin_y: f64,
    pub width: f64,
    pub height: f64,
}

impl RootFramePoints {
    pub fn lengths(self) -> (f64, f64) {
        (self.width, self.height)
    }

    fn origin(self) -> (f64, f64) {
        (self.origin_x, self.origin_y)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "request", rename_all = "snake_case")]
pub enum WorkspaceLayoutRequest {
    WorkspaceLayoutStoreKeys,
    WorkspaceLayoutStoreLoading {
        reading: SavedLayoutReading,
    },
    WorkspaceLayoutStoreAreaKey {
        area: i64,
        workspace_id: String,
    },
    WorkspaceLayoutStoreSavedEntries {
        workspace_layout_store: WorkspaceLayoutStore,
    },
    WorkspaceLayoutStoreCopiedIntoWindow {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
        area: i64,
        editor: EditorKind,
    },
    WorkspaceLayoutStoreWorkspace {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
    },
    WorkspaceLayoutStoreLayout {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
    },
    WorkspaceLayoutStoreShownLayout {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
    },
    WorkspaceLayoutStoreIsEdited {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
    },
    WorkspaceLayoutStoreMaximizedArea {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
    },
    WorkspaceLayoutStoreIsFocused {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
    },
    WorkspaceLayoutStoreIsFocusedArea {
        workspace_layout_store: WorkspaceLayoutStore,
        area_key: String,
    },
    WorkspaceLayoutStoreShowsSideColumns {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
    },
    WorkspaceLayoutStoreEditorOfArea {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
        area: i64,
    },
    WorkspaceLayoutStoreLargestArea {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
    },
    WorkspaceLayoutStoreUsesInspector {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
    },
    WorkspaceLayoutStoreShowsFamily {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
        family: EditorFamily,
    },
    WorkspaceLayoutStoreSecondOutliner {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
    },
    WorkspaceLayoutStoreMode {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
    },
    WorkspaceLayoutStoreObjectMode {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
    },
    WorkspaceLayoutStorePropertiesTab {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
    },
    WorkspaceLayoutStoreShowsStatusBar {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
    },
    WorkspaceLayoutStorePinsScene {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
    },
    WorkspaceLayoutStoreNeighbour {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
        step: i64,
    },
    WorkspaceLayoutStoreUniqueTitle {
        workspace_layout_store: WorkspaceLayoutStore,
        title: String,
    },
    WorkspaceLayoutStoreAreaRegions {
        workspace_layout_store: WorkspaceLayoutStore,
        area_key: String,
    },
    WorkspaceLayoutStoreCanJoin {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
        area: i64,
        edge: AreaEdge,
    },
    WorkspaceLayoutStoreHasMergeableEdges {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
        split_id: i64,
        root_frame: RootFramePoints,
    },
    WorkspaceLayoutStoreAreasBeside {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
        split_id: i64,
        unit_pointer: ScreenPoint,
        root_frame: RootFramePoints,
    },
    WorkspaceLayoutStoreAlignedDividerPositions {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
        split_id: i64,
        axis: SplitAxis,
        root_frame: RootFramePoints,
    },
    WorkspaceLayoutStoreEdgeEditorSnaps {
        workspace_layout_store: WorkspaceLayoutStore,
        workspace_id: String,
        split_id: i64,
        axis: SplitAxis,
        unit_pointer: ScreenPoint,
        root_frame: RootFramePoints,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "request", content = "reply", rename_all = "snake_case")]
pub enum WorkspaceLayoutReply {
    WorkspaceLayoutStoreKeys(WorkspaceLayoutKeys),
    WorkspaceLayoutStoreLoading(WorkspaceLayoutStore),
    WorkspaceLayoutStoreAreaKey(String),
    WorkspaceLayoutStoreSavedEntries(Vec<SavedLayoutEntry>),
    WorkspaceLayoutStoreCopiedIntoWindow(WorkspaceLayoutStore),
    WorkspaceLayoutStoreWorkspace(Option<Workspace>),
    WorkspaceLayoutStoreLayout(Option<AreaNode>),
    WorkspaceLayoutStoreShownLayout(Option<AreaNode>),
    WorkspaceLayoutStoreIsEdited(bool),
    WorkspaceLayoutStoreMaximizedArea(Option<i64>),
    WorkspaceLayoutStoreIsFocused(bool),
    WorkspaceLayoutStoreIsFocusedArea(bool),
    WorkspaceLayoutStoreShowsSideColumns(bool),
    WorkspaceLayoutStoreEditorOfArea(Option<EditorKind>),
    WorkspaceLayoutStoreLargestArea(Option<LeafFrame>),
    WorkspaceLayoutStoreUsesInspector(bool),
    WorkspaceLayoutStoreShowsFamily(bool),
    WorkspaceLayoutStoreSecondOutliner(Option<OutlinerDisplay>),
    WorkspaceLayoutStoreMode(ViewportMode),
    WorkspaceLayoutStoreObjectMode(ViewportMode),
    WorkspaceLayoutStorePropertiesTab(PropertiesTab),
    WorkspaceLayoutStoreShowsStatusBar(bool),
    WorkspaceLayoutStorePinsScene(bool),
    WorkspaceLayoutStoreNeighbour(Option<Workspace>),
    WorkspaceLayoutStoreUniqueTitle(String),
    WorkspaceLayoutStoreAreaRegions(AreaRegions),
    WorkspaceLayoutStoreCanJoin(bool),
    WorkspaceLayoutStoreHasMergeableEdges(bool),
    WorkspaceLayoutStoreAreasBeside(Option<AreasBesideDivider>),
    WorkspaceLayoutStoreAlignedDividerPositions(Vec<f64>),
    WorkspaceLayoutStoreEdgeEditorSnaps(EdgeEditorSnaps),
}

pub fn answer_workspace_layout_request(request: WorkspaceLayoutRequest) -> WorkspaceLayoutReply {
    match request {
        WorkspaceLayoutRequest::WorkspaceLayoutStoreKeys => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreKeys(WorkspaceLayoutStore::keys())
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreLoading { reading } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreLoading(WorkspaceLayoutStore::loading(&reading))
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreAreaKey { area, workspace_id } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreAreaKey(WorkspaceLayoutStore::area_key(area, &workspace_id))
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreSavedEntries { workspace_layout_store } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreSavedEntries(workspace_layout_store.saved_entries())
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreCopiedIntoWindow {
            workspace_layout_store,
            workspace_id,
            area,
            editor,
        } => WorkspaceLayoutReply::WorkspaceLayoutStoreCopiedIntoWindow(workspace_layout_store.copied_into_window(
            &workspace_id,
            area,
            editor,
        )),
        WorkspaceLayoutRequest::WorkspaceLayoutStoreWorkspace { workspace_layout_store, workspace_id } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreWorkspace(workspace_layout_store.workspace(&workspace_id))
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreLayout { workspace_layout_store, workspace_id } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreLayout(workspace_layout_store.layout_of(&workspace_id))
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreShownLayout { workspace_layout_store, workspace_id } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreShownLayout(workspace_layout_store.shown_layout_of(&workspace_id))
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreIsEdited { workspace_layout_store, workspace_id } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreIsEdited(workspace_layout_store.is_edited(&workspace_id))
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreMaximizedArea { workspace_layout_store, workspace_id } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreMaximizedArea(
                workspace_layout_store.maximized_area(&workspace_id),
            )
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreIsFocused { workspace_layout_store, workspace_id } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreIsFocused(workspace_layout_store.is_focused(&workspace_id))
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreIsFocusedArea { workspace_layout_store, area_key } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreIsFocusedArea(workspace_layout_store.is_focused_area(&area_key))
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreShowsSideColumns { workspace_layout_store, workspace_id } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreShowsSideColumns(
                workspace_layout_store.shows_side_columns(&workspace_id),
            )
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreEditorOfArea { workspace_layout_store, workspace_id, area } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreEditorOfArea(
                workspace_layout_store.editor_of_area(&workspace_id, area),
            )
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreLargestArea { workspace_layout_store, workspace_id } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreLargestArea(workspace_layout_store.largest_area(&workspace_id))
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreUsesInspector { workspace_layout_store, workspace_id } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreUsesInspector(
                workspace_layout_store.uses_inspector(&workspace_id),
            )
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreShowsFamily { workspace_layout_store, workspace_id, family } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreShowsFamily(
                workspace_layout_store.shows_family(&workspace_id, family),
            )
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreSecondOutliner { workspace_layout_store, workspace_id } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreSecondOutliner(
                workspace_layout_store.second_outliner_of(&workspace_id),
            )
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreMode { workspace_layout_store, workspace_id } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreMode(workspace_layout_store.mode_of(&workspace_id))
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreObjectMode { workspace_layout_store, workspace_id } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreObjectMode(workspace_layout_store.object_mode_of(&workspace_id))
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStorePropertiesTab { workspace_layout_store, workspace_id } => {
            WorkspaceLayoutReply::WorkspaceLayoutStorePropertiesTab(
                workspace_layout_store.properties_tab_of(&workspace_id),
            )
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreShowsStatusBar { workspace_layout_store, workspace_id } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreShowsStatusBar(
                workspace_layout_store.shows_status_bar(&workspace_id),
            )
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStorePinsScene { workspace_layout_store, workspace_id } => {
            WorkspaceLayoutReply::WorkspaceLayoutStorePinsScene(workspace_layout_store.pins_scene(&workspace_id))
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreNeighbour { workspace_layout_store, workspace_id, step } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreNeighbour(
                workspace_layout_store.neighbour_of(&workspace_id, step),
            )
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreUniqueTitle { workspace_layout_store, title } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreUniqueTitle(workspace_layout_store.unique_title(&title))
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreAreaRegions { workspace_layout_store, area_key } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreAreaRegions(workspace_layout_store.area_regions_of(&area_key))
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreCanJoin { workspace_layout_store, workspace_id, area, edge } => {
            WorkspaceLayoutReply::WorkspaceLayoutStoreCanJoin(workspace_layout_store.can_join(
                &workspace_id,
                area,
                edge,
            ))
        }
        WorkspaceLayoutRequest::WorkspaceLayoutStoreHasMergeableEdges {
            workspace_layout_store,
            workspace_id,
            split_id,
            root_frame,
        } => WorkspaceLayoutReply::WorkspaceLayoutStoreHasMergeableEdges(workspace_layout_store.has_mergeable_edges(
            &workspace_id,
            split_id,
            root_frame.lengths(),
        )),
        WorkspaceLayoutRequest::WorkspaceLayoutStoreAreasBeside {
            workspace_layout_store,
            workspace_id,
            split_id,
            unit_pointer,
            root_frame,
        } => WorkspaceLayoutReply::WorkspaceLayoutStoreAreasBeside(
            workspace_layout_store
                .areas_beside(&workspace_id, split_id, unit_pointer, root_frame.lengths())
                .map(|(first, second)| AreasBesideDivider { first, second }),
        ),
        WorkspaceLayoutRequest::WorkspaceLayoutStoreAlignedDividerPositions {
            workspace_layout_store,
            workspace_id,
            split_id,
            axis,
            root_frame,
        } => WorkspaceLayoutReply::WorkspaceLayoutStoreAlignedDividerPositions(
            workspace_layout_store.aligned_divider_positions(
                &workspace_id,
                split_id,
                axis,
                root_frame.origin(),
                root_frame.lengths(),
            ),
        ),
        WorkspaceLayoutRequest::WorkspaceLayoutStoreEdgeEditorSnaps {
            workspace_layout_store,
            workspace_id,
            split_id,
            axis,
            unit_pointer,
            root_frame,
        } => WorkspaceLayoutReply::WorkspaceLayoutStoreEdgeEditorSnaps(workspace_layout_store.edge_editor_snaps(
            &workspace_id,
            split_id,
            axis,
            unit_pointer,
            root_frame.lengths(),
        )),
    }
}
