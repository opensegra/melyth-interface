use std::collections::BTreeSet;

use melyth_screen_values::screen_geometry::area_frame::AreaFrame;
use melyth_action_values::screen_rect::{ScreenPoint, ScreenRect};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::screen_layout::active_item_rename::ActiveItemKind;
use crate::screen_layout::area_corner::{CornerPreview, CornerTip};
use crate::screen_layout::area_splitting::AreaSplitPreview;
use crate::screen_layout::asset_shelf_rows::AssetShelfRows;
use crate::screen_layout::redraw_timer_kind::RedrawTimerKind;
use melyth_screen_values::screen_layout::area_docking::{CornerGesture, CornerIntent, CornerModifier};
use melyth_screen_values::screen_layout::area_edge_snap::{AreaEdgeSnap, EdgeEditorSnaps, EdgeWindow};
use melyth_screen_values::screen_layout::area_flag::AreaFlag;
use melyth_screen_values::screen_layout::area_geometry::{LeafFrame, SplitFrame};
use melyth_screen_values::screen_layout::area_node::{AreaEdge, AreaNode, SplitAxis};
use melyth_screen_values::screen_layout::area_region_store::AreaRegionStore;
use melyth_screen_values::screen_layout::area_regions::AreaRegions;
use melyth_screen_values::screen_layout::asset_shelf_content::{AssetShelfContent, AssetShelfEntry};
use melyth_screen_values::screen_layout::editor_kind::EditorKind;
use melyth_screen_values::screen_layout::editor_kind::OutlinerDisplay;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;
use melyth_screen_values::screen_layout::region_drag::{RegionDrag, RegionDragOutcome, RegionSide};
use melyth_screen_values::screen_layout::region_kind::RegionKind;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "request", rename_all = "snake_case")]
pub enum ScreenLayoutRequest {
    ActiveItemKindInit {
        over: Option<EditorKind>,
    },
    ActiveItemKindRenamed {
        typed: String,
        from: String,
    },
    CornerPreviewOf {
        intent: CornerIntent,
        source: i64,
        frames: Vec<AreaFrame>,
    },
    CornerGestureConstants,
    CornerGestureIntent {
        corner_gesture: CornerGesture,
        at: ScreenPoint,
        modifier: CornerModifier,
        snaps: bool,
        precise: bool,
    },
    CornerGestureLeavesItsStart {
        press: ScreenPoint,
        at: ScreenPoint,
        modifier: CornerModifier,
    },
    CornerGestureDockedShare {
        distance: f64,
        snaps: bool,
        precise: bool,
        smallest: f64,
    },
    AreaNodeDocking {
        area_node: AreaNode,
        source: i64,
        into: i64,
        side: Option<AreaEdge>,
        fraction: f64,
    },
    AreaNodeSwapping {
        area_node: AreaNode,
        source: i64,
        with: i64,
    },
    AreaEdgeSnapPosition {
        proposed: f64,
        window: EdgeWindow,
        minimum: f64,
        maximum: f64,
        snaps_to_fractions: bool,
        aligned_positions: Vec<f64>,
        editor_snaps: EdgeEditorSnaps,
    },
    EdgeEditorSnapsOffsets {
        scrubs: bool,
        playback_footer: bool,
        console: bool,
    },
    AreaFlagFlipped {
        region: RegionKind,
    },
    SplitAxisFlipped {
        split_axis: SplitAxis,
    },
    AreaRegionsIsChosen {
        area_regions: AreaRegions,
        region: RegionKind,
        editor: EditorKind,
        area_key: String,
    },
    AreaRegionsIsRegionShown {
        area_regions: AreaRegions,
        region: RegionKind,
        editor: EditorKind,
        area_key: String,
        is_focused_area: bool,
    },
    AreaRegionsSizePoints {
        area_regions: AreaRegions,
        region: RegionKind,
    },
    AreaRegionsRegionScale {
        area_regions: AreaRegions,
        region: RegionKind,
    },
    AreaRegionsRegionTab {
        area_regions: AreaRegions,
        region: RegionKind,
    },
    AreaRegionsIsRegionFlipped {
        area_regions: AreaRegions,
        region: RegionKind,
    },
    AreaRegionsIsFlagged {
        area_regions: AreaRegions,
        flag: AreaFlag,
    },
    SplitAxisBoundedFraction {
        split_axis: SplitAxis,
        fraction: f64,
        length_points: f64,
    },
    SplitFrameLength {
        split_frame: SplitFrame,
    },
    SplitFramePosition {
        split_frame: SplitFrame,
    },
    AreaNodeSplitFrames {
        area_node: AreaNode,
        rect: Option<ScreenRect>,
    },
    AreaNodeLeafFrames {
        area_node: AreaNode,
        rect: Option<ScreenRect>,
    },
    AreaNodeDividerLine {
        area_node: AreaNode,
        of: i64,
        extending_within: Option<f64>,
    },
    AreaNodeAlignedPositions {
        area_node: AreaNode,
        of: i64,
    },
    AreaNodeMergeableEdges {
        area_node: AreaNode,
        of: i64,
        within: f64,
    },
    AreaNodeAreasBeside {
        area_node: AreaNode,
        split_id: i64,
        at: ScreenPoint,
        reach: f64,
    },
    AreaNodeJoiningAreas {
        area_node: AreaNode,
        kept: i64,
        removed: i64,
    },
    AreaNodeSharesBorder {
        area_node: AreaNode,
        first_area: i64,
        second_area: i64,
    },
    AreaNodeBordersTrailingEdge {
        area_node: AreaNode,
        area: i64,
    },
    AreaNodeReplacingEditor {
        area_node: AreaNode,
        in_area: i64,
        with: EditorKind,
    },
    AreaNodeSettingFraction {
        area_node: AreaNode,
        of_split: i64,
        to: f64,
    },
    AreaNodeEditors {
        area_node: AreaNode,
    },
    AreaNodeAreaCount {
        area_node: AreaNode,
    },
    AreaNodeEditor {
        area_node: AreaNode,
        of_area: i64,
    },
    AreaNodeSplitting {
        area_node: AreaNode,
        area: i64,
        along: SplitAxis,
        at: f64,
        new_area_first: bool,
    },
    AreaNodeJoining {
        area_node: AreaNode,
        area: i64,
        across: AreaEdge,
    },
    AreaNodeClosing {
        area_node: AreaNode,
        area: i64,
    },
    AreaNodeSwappingWithNeighbour {
        area_node: AreaNode,
        area: i64,
    },
    AreaNodeSwappingAreas {
        area_node: AreaNode,
        first_id: i64,
        second_id: i64,
    },
    AreaRegionStoreConstants,
    AreaRegionStoreAreaRegions {
        area_region_store: AreaRegionStore,
        area_key: String,
    },
    AreaRegionStoreSetScale {
        area_region_store: AreaRegionStore,
        scale: f64,
        region_key: String,
    },
    AreaRegionStoreSetFlag {
        area_region_store: AreaRegionStore,
        is_on: bool,
        flag: AreaFlag,
        area_key: String,
    },
    AreaRegionStoreSetTab {
        area_region_store: AreaRegionStore,
        tab: String,
        region: RegionKind,
        area_key: String,
    },
    AreaRegionStoreSetShown {
        area_region_store: AreaRegionStore,
        is_shown: bool,
        region: RegionKind,
        area_key: String,
    },
    AreaRegionStoreSetSize {
        area_region_store: AreaRegionStore,
        size: f64,
        region: RegionKind,
        area_key: String,
    },
    AreaRegionStoreCopyArea {
        area_region_store: AreaRegionStore,
        from: String,
        to: String,
    },
    AreaSplitPreviewHalves {
        area_split_preview: AreaSplitPreview,
        of: ScreenRect,
    },
    AreaSplitPreviewAt {
        point: ScreenPoint,
        frame: ScreenRect,
        area: i64,
        axis: SplitAxis,
        snaps: bool,
    },
    AssetShelfEntryIcon {
        asset_shelf_entry: AssetShelfEntry,
    },
    AssetShelfEntryTopCatalog {
        asset_shelf_entry: AssetShelfEntry,
    },
    AssetShelfContentCatalogs {
        asset_shelf_content: AssetShelfContent,
    },
    AssetShelfRowsHeight {
        asset_shelf_rows: AssetShelfRows,
        rows: i64,
    },
    AssetShelfRowsRows {
        asset_shelf_rows: AssetShelfRows,
        fitting_height: f64,
    },
    AssetShelfRowsDrag {
        asset_shelf_rows: AssetShelfRows,
        start_rows: i64,
        starts_hidden: bool,
        maximum_height: f64,
    },
    RegionDragInit {
        region: RegionKind,
        start_size: f64,
        starts_hidden: bool,
        maximum: f64,
        scale: f64,
    },
    RegionDragOutcome {
        region_drag: RegionDrag,
        after_travel: f64,
    },
    RegionKindConstants,
    RegionKindAll,
    RegionKindSide {
        region_kind: RegionKind,
    },
    RegionKindDefaultSize {
        region_kind: RegionKind,
    },
    RegionKindSnapSizes {
        region_kind: RegionKind,
    },
    RegionKindIsSideways {
        region_kind: RegionKind,
    },
    RegionKindIsShownAtFirst {
        region_kind: RegionKind,
        editor: EditorKind,
        workspace_id: String,
    },
    ActiveItemKindTitle {
        active_item_kind: ActiveItemKind,
    },
    ActiveItemKindIcon {
        active_item_kind: ActiveItemKind,
    },
    CornerTipTitle {
        corner_tip: CornerTip,
    },
    RegionKindKeyTitle {
        region_kind: RegionKind,
    },
    ViewportModeTitle {
        viewport_mode: ViewportMode,
    },
    ViewportModeIcon {
        viewport_mode: ViewportMode,
    },
    OtherEditorTitle {
        other_editor: OtherEditor,
    },
    OtherEditorIcon {
        other_editor: OtherEditor,
    },
    OutlinerDisplayTitle {
        outliner_display: OutlinerDisplay,
    },
    OutlinerDisplayIcon {
        outliner_display: OutlinerDisplay,
    },
    RedrawTimerKindTitle {
        redraw_timer_kind: RedrawTimerKind,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "request", content = "reply", rename_all = "snake_case")]
pub enum ScreenLayoutReply {
    ActiveItemKindInit(ActiveItemKind),
    ActiveItemKindRenamed(Option<String>),
    CornerPreviewOf(Option<CornerPreview>),
    CornerGestureConstants(CornerGestureConstants),
    CornerGestureIntent(Option<CornerIntent>),
    CornerGestureLeavesItsStart(bool),
    CornerGestureDockedShare(f64),
    AreaNodeDocking(Option<AreaNode>),
    AreaNodeSwapping(Option<AreaNode>),
    AreaEdgeSnapPosition(f64),
    EdgeEditorSnapsOffsets(Vec<f64>),
    AreaFlagFlipped(Option<AreaFlag>),
    SplitAxisFlipped(SplitAxis),
    AreaRegionsIsChosen(bool),
    AreaRegionsIsRegionShown(bool),
    AreaRegionsSizePoints(f64),
    AreaRegionsRegionScale(f64),
    AreaRegionsRegionTab(Option<String>),
    AreaRegionsIsRegionFlipped(bool),
    AreaRegionsIsFlagged(bool),
    SplitAxisBoundedFraction(f64),
    SplitFrameLength(f64),
    SplitFramePosition(f64),
    AreaNodeSplitFrames(Vec<SplitFrame>),
    AreaNodeLeafFrames(Vec<LeafFrame>),
    AreaNodeDividerLine(BTreeSet<i64>),
    AreaNodeAlignedPositions(Vec<f64>),
    AreaNodeMergeableEdges(BTreeSet<i64>),
    AreaNodeAreasBeside(Option<(i64, i64)>),
    AreaNodeJoiningAreas(Option<AreaNode>),
    AreaNodeSharesBorder(bool),
    AreaNodeBordersTrailingEdge(bool),
    AreaNodeReplacingEditor(AreaNode),
    AreaNodeSettingFraction(AreaNode),
    AreaNodeEditors(Vec<(i64, EditorKind)>),
    AreaNodeAreaCount(usize),
    AreaNodeEditor(Option<EditorKind>),
    AreaNodeSplitting(AreaNode),
    AreaNodeJoining(Option<AreaNode>),
    AreaNodeClosing(Option<AreaNode>),
    AreaNodeSwappingWithNeighbour(AreaNode),
    AreaNodeSwappingAreas(AreaNode),
    AreaRegionStoreConstants(AreaRegionStoreConstants),
    AreaRegionStoreAreaRegions(AreaRegions),
    AreaRegionStoreSetScale { updated: AreaRegionStore },
    AreaRegionStoreSetFlag { updated: AreaRegionStore },
    AreaRegionStoreSetTab { updated: AreaRegionStore },
    AreaRegionStoreSetShown { updated: AreaRegionStore },
    AreaRegionStoreSetSize { updated: AreaRegionStore },
    AreaRegionStoreCopyArea { updated: AreaRegionStore },
    AreaSplitPreviewHalves([ScreenRect; 2]),
    AreaSplitPreviewAt(AreaSplitPreview),
    AssetShelfEntryIcon(String),
    AssetShelfEntryTopCatalog(String),
    AssetShelfContentCatalogs(Vec<String>),
    AssetShelfRowsHeight(f64),
    AssetShelfRowsRows(i64),
    AssetShelfRowsDrag(RegionDrag),
    RegionDragInit(RegionDrag),
    RegionDragOutcome(RegionDragOutcome),
    RegionKindConstants(RegionKindConstants),
    RegionKindAll(Vec<RegionKind>),
    RegionKindSide(RegionSide),
    RegionKindDefaultSize(f64),
    RegionKindSnapSizes(Vec<f64>),
    RegionKindIsSideways(bool),
    RegionKindIsShownAtFirst(bool),
    ActiveItemKindTitle(String),
    ActiveItemKindIcon(String),
    CornerTipTitle(String),
    RegionKindKeyTitle(String),
    ViewportModeTitle(String),
    ViewportModeIcon(String),
    OtherEditorTitle(String),
    OtherEditorIcon(String),
    OutlinerDisplayTitle(String),
    OutlinerDisplayIcon(String),
    RedrawTimerKindTitle(String),
}

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct AreaRegionStoreConstants {
    pub shown_key: String,
    pub sizes_key: String,
    pub tabs_key: String,
    pub flags_key: String,
    pub scales_key: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct CornerGestureConstants {
    pub duplicate_travel: f64,
    pub area_minimum: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct RegionKindConstants {
    pub preferred_size_floor: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct ScreenLayoutMirroredTypes {
    pub area_node: AreaNode,
    pub area_region_store: AreaRegionStore,
    pub area_split_preview: AreaSplitPreview,
    pub corner_gesture: CornerGesture,
    pub corner_modifier: CornerModifier,
    pub corner_preview: CornerPreview,
    pub corner_tip: CornerTip,
    pub edge_editor_snaps: EdgeEditorSnaps,
    pub split_frame: SplitFrame,
    pub leaf_frame: LeafFrame,
    pub asset_shelf_content: AssetShelfContent,
    pub asset_shelf_rows: AssetShelfRows,
    pub region_drag: RegionDrag,
    pub region_drag_outcome: RegionDragOutcome,
}

pub fn answer_screen_layout_request(request: ScreenLayoutRequest) -> ScreenLayoutReply {
    match request {
        ScreenLayoutRequest::ActiveItemKindInit { over } => {
            ScreenLayoutReply::ActiveItemKindInit(ActiveItemKind::over(over))
        }
        ScreenLayoutRequest::ActiveItemKindRenamed { typed, from } => {
            ScreenLayoutReply::ActiveItemKindRenamed(ActiveItemKind::renamed(&typed, &from))
        }
        ScreenLayoutRequest::CornerPreviewOf { intent, source, frames } => {
            ScreenLayoutReply::CornerPreviewOf(CornerPreview::of(intent, source, &frames))
        }
        ScreenLayoutRequest::CornerGestureConstants => {
            ScreenLayoutReply::CornerGestureConstants(CornerGestureConstants {
                duplicate_travel: CornerGesture::DUPLICATE_TRAVEL,
                area_minimum: CornerGesture::AREA_MINIMUM,
            })
        }
        ScreenLayoutRequest::CornerGestureIntent { corner_gesture, at, modifier, snaps, precise } => {
            ScreenLayoutReply::CornerGestureIntent(corner_gesture.intent(at, modifier, snaps, precise))
        }
        ScreenLayoutRequest::CornerGestureLeavesItsStart { press, at, modifier } => {
            ScreenLayoutReply::CornerGestureLeavesItsStart(CornerGesture::leaves_its_start(press, at, modifier))
        }
        ScreenLayoutRequest::CornerGestureDockedShare { distance, snaps, precise, smallest } => {
            ScreenLayoutReply::CornerGestureDockedShare(CornerGesture::docked_share(distance, snaps, precise, smallest))
        }
        ScreenLayoutRequest::AreaNodeDocking { area_node, source, into, side, fraction } => {
            ScreenLayoutReply::AreaNodeDocking(area_node.docking(source, into, side, fraction))
        }
        ScreenLayoutRequest::AreaNodeSwapping { area_node, source, with } => {
            ScreenLayoutReply::AreaNodeSwapping(area_node.swapping(source, with))
        }
        ScreenLayoutRequest::AreaEdgeSnapPosition {
            proposed,
            window,
            minimum,
            maximum,
            snaps_to_fractions,
            aligned_positions,
            editor_snaps,
        } => ScreenLayoutReply::AreaEdgeSnapPosition(AreaEdgeSnap::position(
            proposed,
            window,
            minimum,
            maximum,
            snaps_to_fractions,
            &aligned_positions,
            &editor_snaps,
        )),
        ScreenLayoutRequest::EdgeEditorSnapsOffsets { scrubs, playback_footer, console } => {
            ScreenLayoutReply::EdgeEditorSnapsOffsets(EdgeEditorSnaps::offsets(scrubs, playback_footer, console))
        }
        ScreenLayoutRequest::AreaFlagFlipped { region } => {
            ScreenLayoutReply::AreaFlagFlipped(AreaFlag::flipped(region))
        }
        ScreenLayoutRequest::SplitAxisFlipped { split_axis } => {
            ScreenLayoutReply::SplitAxisFlipped(split_axis.flipped())
        }
        ScreenLayoutRequest::AreaRegionsIsChosen { area_regions, region, editor, area_key } => {
            ScreenLayoutReply::AreaRegionsIsChosen(area_regions.is_chosen(region, editor, &area_key))
        }
        ScreenLayoutRequest::AreaRegionsIsRegionShown { area_regions, region, editor, area_key, is_focused_area } => {
            ScreenLayoutReply::AreaRegionsIsRegionShown(area_regions.is_region_shown(
                region,
                editor,
                &area_key,
                is_focused_area,
            ))
        }
        ScreenLayoutRequest::AreaRegionsSizePoints { area_regions, region } => {
            ScreenLayoutReply::AreaRegionsSizePoints(area_regions.size_points(region))
        }
        ScreenLayoutRequest::AreaRegionsRegionScale { area_regions, region } => {
            ScreenLayoutReply::AreaRegionsRegionScale(area_regions.region_scale(region))
        }
        ScreenLayoutRequest::AreaRegionsRegionTab { area_regions, region } => {
            ScreenLayoutReply::AreaRegionsRegionTab(area_regions.region_tab(region))
        }
        ScreenLayoutRequest::AreaRegionsIsRegionFlipped { area_regions, region } => {
            ScreenLayoutReply::AreaRegionsIsRegionFlipped(area_regions.is_region_flipped(region))
        }
        ScreenLayoutRequest::AreaRegionsIsFlagged { area_regions, flag } => {
            ScreenLayoutReply::AreaRegionsIsFlagged(area_regions.is_flagged(flag))
        }
        ScreenLayoutRequest::SplitAxisBoundedFraction { split_axis, fraction, length_points } => {
            ScreenLayoutReply::SplitAxisBoundedFraction(split_axis.bounded_fraction(fraction, length_points))
        }
        ScreenLayoutRequest::SplitFrameLength { split_frame } => {
            ScreenLayoutReply::SplitFrameLength(split_frame.length())
        }
        ScreenLayoutRequest::SplitFramePosition { split_frame } => {
            ScreenLayoutReply::SplitFramePosition(split_frame.position())
        }
        ScreenLayoutRequest::AreaNodeSplitFrames { area_node, rect } => {
            ScreenLayoutReply::AreaNodeSplitFrames(match rect {
                Some(rect) => area_node.split_frames_in(rect),
                None => area_node.split_frames().into_vec(),
            })
        }
        ScreenLayoutRequest::AreaNodeLeafFrames { area_node, rect } => {
            ScreenLayoutReply::AreaNodeLeafFrames(match rect {
                Some(rect) => area_node.leaf_frames_in(rect),
                None => area_node.leaf_frames().into_vec(),
            })
        }
        ScreenLayoutRequest::AreaNodeDividerLine { area_node, of, extending_within } => {
            ScreenLayoutReply::AreaNodeDividerLine(area_node.divider_line(of, extending_within))
        }
        ScreenLayoutRequest::AreaNodeAlignedPositions { area_node, of } => {
            ScreenLayoutReply::AreaNodeAlignedPositions(area_node.aligned_positions(of))
        }
        ScreenLayoutRequest::AreaNodeMergeableEdges { area_node, of, within } => {
            ScreenLayoutReply::AreaNodeMergeableEdges(area_node.mergeable_edges(of, within))
        }
        ScreenLayoutRequest::AreaNodeAreasBeside { area_node, split_id, at, reach } => {
            ScreenLayoutReply::AreaNodeAreasBeside(area_node.areas_beside(split_id, at, reach))
        }
        ScreenLayoutRequest::AreaNodeJoiningAreas { area_node, kept, removed } => {
            ScreenLayoutReply::AreaNodeJoiningAreas(area_node.joining_areas(kept, removed))
        }
        ScreenLayoutRequest::AreaNodeSharesBorder { area_node, first_area, second_area } => {
            ScreenLayoutReply::AreaNodeSharesBorder(area_node.shares_border(first_area, second_area))
        }
        ScreenLayoutRequest::AreaNodeBordersTrailingEdge { area_node, area } => {
            ScreenLayoutReply::AreaNodeBordersTrailingEdge(area_node.borders_trailing_edge(area))
        }
        ScreenLayoutRequest::AreaNodeReplacingEditor { area_node, in_area, with } => {
            ScreenLayoutReply::AreaNodeReplacingEditor(area_node.replacing_editor(in_area, with))
        }
        ScreenLayoutRequest::AreaNodeSettingFraction { area_node, of_split, to } => {
            ScreenLayoutReply::AreaNodeSettingFraction(area_node.setting_fraction(of_split, to))
        }
        ScreenLayoutRequest::AreaNodeEditors { area_node } => ScreenLayoutReply::AreaNodeEditors(area_node.editors()),
        ScreenLayoutRequest::AreaNodeAreaCount { area_node } => {
            ScreenLayoutReply::AreaNodeAreaCount(area_node.area_count())
        }
        ScreenLayoutRequest::AreaNodeEditor { area_node, of_area } => {
            ScreenLayoutReply::AreaNodeEditor(area_node.editor_of_area(of_area))
        }
        ScreenLayoutRequest::AreaNodeSplitting { area_node, area, along, at, new_area_first } => {
            ScreenLayoutReply::AreaNodeSplitting(area_node.splitting(area, along, at, new_area_first))
        }
        ScreenLayoutRequest::AreaNodeJoining { area_node, area, across } => {
            ScreenLayoutReply::AreaNodeJoining(area_node.joining(area, across))
        }
        ScreenLayoutRequest::AreaNodeClosing { area_node, area } => {
            ScreenLayoutReply::AreaNodeClosing(area_node.closing(area))
        }
        ScreenLayoutRequest::AreaNodeSwappingWithNeighbour { area_node, area } => {
            ScreenLayoutReply::AreaNodeSwappingWithNeighbour(area_node.swapping_with_neighbour(area))
        }
        ScreenLayoutRequest::AreaNodeSwappingAreas { area_node, first_id, second_id } => {
            ScreenLayoutReply::AreaNodeSwappingAreas(area_node.swapping_areas(first_id, second_id))
        }
        ScreenLayoutRequest::AreaRegionStoreConstants => {
            ScreenLayoutReply::AreaRegionStoreConstants(AreaRegionStoreConstants {
                shown_key: AreaRegionStore::SHOWN_KEY.to_owned(),
                sizes_key: AreaRegionStore::SIZES_KEY.to_owned(),
                tabs_key: AreaRegionStore::TABS_KEY.to_owned(),
                flags_key: AreaRegionStore::FLAGS_KEY.to_owned(),
                scales_key: AreaRegionStore::SCALES_KEY.to_owned(),
            })
        }
        ScreenLayoutRequest::AreaRegionStoreAreaRegions { area_region_store, area_key } => {
            ScreenLayoutReply::AreaRegionStoreAreaRegions(area_region_store.area_regions(&area_key))
        }
        ScreenLayoutRequest::AreaRegionStoreSetScale { mut area_region_store, scale, region_key } => {
            area_region_store.set_scale(scale, &region_key);

            ScreenLayoutReply::AreaRegionStoreSetScale { updated: area_region_store }
        }
        ScreenLayoutRequest::AreaRegionStoreSetFlag { mut area_region_store, is_on, flag, area_key } => {
            area_region_store.set_flag(is_on, flag, &area_key);

            ScreenLayoutReply::AreaRegionStoreSetFlag { updated: area_region_store }
        }
        ScreenLayoutRequest::AreaRegionStoreSetTab { mut area_region_store, tab, region, area_key } => {
            area_region_store.set_tab(&tab, region, &area_key);

            ScreenLayoutReply::AreaRegionStoreSetTab { updated: area_region_store }
        }
        ScreenLayoutRequest::AreaRegionStoreSetShown { mut area_region_store, is_shown, region, area_key } => {
            area_region_store.set_shown(is_shown, region, &area_key);

            ScreenLayoutReply::AreaRegionStoreSetShown { updated: area_region_store }
        }
        ScreenLayoutRequest::AreaRegionStoreSetSize { mut area_region_store, size, region, area_key } => {
            area_region_store.set_size(size, region, &area_key);

            ScreenLayoutReply::AreaRegionStoreSetSize { updated: area_region_store }
        }
        ScreenLayoutRequest::AreaRegionStoreCopyArea { mut area_region_store, from, to } => {
            area_region_store.copy_area(&from, &to);

            ScreenLayoutReply::AreaRegionStoreCopyArea { updated: area_region_store }
        }
        ScreenLayoutRequest::AreaSplitPreviewHalves { area_split_preview, of } => {
            ScreenLayoutReply::AreaSplitPreviewHalves(area_split_preview.halves(of))
        }
        ScreenLayoutRequest::AreaSplitPreviewAt { point, frame, area, axis, snaps } => {
            ScreenLayoutReply::AreaSplitPreviewAt(AreaSplitPreview::at(point, frame, area, axis, snaps))
        }
        ScreenLayoutRequest::AssetShelfEntryIcon { asset_shelf_entry } => {
            ScreenLayoutReply::AssetShelfEntryIcon(asset_shelf_entry.icon().to_owned())
        }
        ScreenLayoutRequest::AssetShelfEntryTopCatalog { asset_shelf_entry } => {
            ScreenLayoutReply::AssetShelfEntryTopCatalog(asset_shelf_entry.top_catalog())
        }
        ScreenLayoutRequest::AssetShelfContentCatalogs { asset_shelf_content } => {
            ScreenLayoutReply::AssetShelfContentCatalogs(asset_shelf_content.catalogs())
        }
        ScreenLayoutRequest::AssetShelfRowsHeight { asset_shelf_rows, rows } => {
            ScreenLayoutReply::AssetShelfRowsHeight(asset_shelf_rows.height(rows))
        }
        ScreenLayoutRequest::AssetShelfRowsRows { asset_shelf_rows, fitting_height } => {
            ScreenLayoutReply::AssetShelfRowsRows(asset_shelf_rows.rows_fitting_height(fitting_height))
        }
        ScreenLayoutRequest::AssetShelfRowsDrag { asset_shelf_rows, start_rows, starts_hidden, maximum_height } => {
            ScreenLayoutReply::AssetShelfRowsDrag(asset_shelf_rows.drag(start_rows, starts_hidden, maximum_height))
        }
        ScreenLayoutRequest::RegionDragInit { region, start_size, starts_hidden, maximum, scale } => {
            ScreenLayoutReply::RegionDragInit(RegionDrag::of_region(region, start_size, starts_hidden, maximum, scale))
        }
        ScreenLayoutRequest::RegionDragOutcome { region_drag, after_travel } => {
            ScreenLayoutReply::RegionDragOutcome(region_drag.outcome_after_travel(after_travel))
        }
        ScreenLayoutRequest::RegionKindConstants => ScreenLayoutReply::RegionKindConstants(RegionKindConstants {
            preferred_size_floor: RegionKind::PREFERRED_SIZE_FLOOR,
        }),
        ScreenLayoutRequest::RegionKindAll => ScreenLayoutReply::RegionKindAll(RegionKind::ALL_CASES.to_vec()),
        ScreenLayoutRequest::RegionKindSide { region_kind } => ScreenLayoutReply::RegionKindSide(region_kind.side()),
        ScreenLayoutRequest::RegionKindDefaultSize { region_kind } => {
            ScreenLayoutReply::RegionKindDefaultSize(region_kind.default_size())
        }
        ScreenLayoutRequest::RegionKindSnapSizes { region_kind } => {
            ScreenLayoutReply::RegionKindSnapSizes(region_kind.snap_sizes())
        }
        ScreenLayoutRequest::RegionKindIsSideways { region_kind } => {
            ScreenLayoutReply::RegionKindIsSideways(region_kind.is_sideways())
        }
        ScreenLayoutRequest::RegionKindIsShownAtFirst { region_kind, editor, workspace_id } => {
            ScreenLayoutReply::RegionKindIsShownAtFirst(region_kind.is_shown_at_first(&editor, &workspace_id))
        }
        ScreenLayoutRequest::ActiveItemKindTitle { active_item_kind } => {
            ScreenLayoutReply::ActiveItemKindTitle(active_item_kind.title().to_owned())
        }
        ScreenLayoutRequest::ActiveItemKindIcon { active_item_kind } => {
            ScreenLayoutReply::ActiveItemKindIcon(active_item_kind.icon().to_owned())
        }
        ScreenLayoutRequest::CornerTipTitle { corner_tip } => {
            ScreenLayoutReply::CornerTipTitle(corner_tip.title().to_owned())
        }
        ScreenLayoutRequest::RegionKindKeyTitle { region_kind } => {
            ScreenLayoutReply::RegionKindKeyTitle(region_kind.key_title().to_owned())
        }
        ScreenLayoutRequest::ViewportModeTitle { viewport_mode } => {
            ScreenLayoutReply::ViewportModeTitle(viewport_mode.title().to_owned())
        }
        ScreenLayoutRequest::ViewportModeIcon { viewport_mode } => {
            ScreenLayoutReply::ViewportModeIcon(viewport_mode.icon().to_owned())
        }
        ScreenLayoutRequest::OtherEditorTitle { other_editor } => {
            ScreenLayoutReply::OtherEditorTitle(other_editor.title().to_owned())
        }
        ScreenLayoutRequest::OtherEditorIcon { other_editor } => {
            ScreenLayoutReply::OtherEditorIcon(other_editor.icon().to_owned())
        }
        ScreenLayoutRequest::OutlinerDisplayTitle { outliner_display } => {
            ScreenLayoutReply::OutlinerDisplayTitle(outliner_display.title().to_owned())
        }
        ScreenLayoutRequest::OutlinerDisplayIcon { outliner_display } => {
            ScreenLayoutReply::OutlinerDisplayIcon(outliner_display.icon().to_owned())
        }
        ScreenLayoutRequest::RedrawTimerKindTitle { redraw_timer_kind } => {
            ScreenLayoutReply::RedrawTimerKindTitle(redraw_timer_kind.title().to_owned())
        }
    }
}
