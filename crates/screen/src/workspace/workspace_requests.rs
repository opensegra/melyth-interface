use std::collections::{BTreeMap, HashSet};
use std::ops::Range;

use melyth_actions::keymap::shortcut::ModifierFlags;
use melyth_actions::node_operations::mesh_spreadsheet::RowFilter;
use melyth_screen_values::screen_geometry::pie_menu::{PieDirection, PieOffset, PiePlacement};
use melyth_action_values::screen_rect::{ScreenPoint, ScreenRect, ScreenSize};
use melyth_screen_values::screen_layout::area_node::AreaNode;
use melyth_screen_values::screen_layout::editor_kind::{EditorFamily, EditorKind, OutlinerDisplay, PropertiesTab};
use melyth_screen_values::screen_layout::viewport_mode::{EditedData, ViewportMode};
use melyth_screen_values::spreadsheet_columns::SpreadsheetColumn as MeshSpreadsheetColumn;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::workspace::animation_canvas::{
    CanvasBox, CanvasClick, CanvasView, CanvasViewRequest, HorizontalAxis, LassoPhase,
};
use crate::workspace::frame_view::ScreenFrameView;
use crate::workspace::grid_step::GridStep;
use crate::workspace::header_menu_row::HeaderMenuRow;
use crate::workspace::header_strip::{StripOverflow, StripVisibility};
use crate::workspace::held_menu_choice::HeldMenuChoice;
use crate::workspace::menu_accelerators::{MenuAccelerator, MenuAcceleratorRow, MenuAccelerators};
use crate::workspace::menu_editor::MenuEditor;
use crate::workspace::operator_request_answer::OperatorRequestAnswer;
use crate::workspace::properties_tab_visibility::{PropertiesTabVisibilityLabel, PropertiesTabVisibilityRow};
use crate::workspace::quick_favorites::QuickFavorites;
use crate::workspace::scripted_input::ScriptedEvent;
use crate::workspace::scripted_keys::{ScriptedKey, ScriptedKeys};
use crate::workspace::shown_panel::ShownPanel;
use crate::workspace::sidebar_tab_press::SidebarTabPress;
use crate::workspace::text_draft::TextDraft;
use crate::workspace::tool_press::ToolPress;
use crate::workspace::toolbar_layout::ToolbarLayout;
use crate::workspace::unexplained_menu_rows::UnexplainedMenuRows;
use crate::workspace::value_view::ValueView;
use crate::workspace::window_request::WindowRequest;
use melyth_screen_values::panel_order::PanelStatesSnapshot;
use melyth_screen_values::workspace::Workspace;
use melyth_screen_values::workspace::editor_type_choices::{EditorTypeChoice, EditorTypeChoices};
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;
use melyth_screen_values::workspace::panel_list::{PanelListEntry, PanelListFilter};
use melyth_screen_values::workspace::pointer_keymaps::{PointerKeymaps, PointerRegion, VIEWPORT_KEYMAP};
use melyth_screen_values::workspace::scene_pinning::{ScenePinning, WorkspaceScenePin, WorkspaceSceneSwitch};
use melyth_screen_values::workspace::space_type_cycling::SpaceTypeCycling;
use melyth_screen_values::workspace::spreadsheet_column_layout::{
    SpreadsheetColumn, SpreadsheetColumnChange, SpreadsheetColumnLayout, SpreadsheetColumnPlacement,
};
use melyth_screen_values::workspace::spreadsheet_filter_rule::SpreadsheetFilterRule;
use melyth_screen_values::workspace::spreadsheet_view::{SpreadsheetScroll, fitted_filters};
use melyth_screen_values::workspace::workspace_templates::WorkspaceTemplate;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "request", rename_all = "snake_case")]
pub enum WorkspaceRequest {
    GridStepSmallest {
        points_per_unit: f64,
        minimum_spacing: f64,
    },
    GridStepLabel {
        grid_value: f64,
        step: f64,
    },
    CanvasViewPoint {
        canvas_view: CanvasView,
        frame: f64,
        graph_value: f64,
    },
    CanvasViewRequestInit,
    FrameViewFitted {
        start: i64,
        end: i64,
        width: f64,
    },
    FrameViewX {
        frame_view: ScreenFrameView,
        of: f64,
    },
    FrameViewFrame {
        frame_view: ScreenFrameView,
        at_x: f64,
    },
    FrameViewPan {
        frame_view: ScreenFrameView,
        by_points: f64,
    },
    FrameViewZoom {
        frame_view: ScreenFrameView,
        by: f64,
        around_x: f64,
    },
    FrameViewLabelStep {
        frame_view: ScreenFrameView,
        frames_per_second: i64,
        minimum_spacing: f64,
    },
    ValueViewFitted {
        low: f64,
        high: f64,
        height: f64,
    },
    ValueViewY {
        value_view: ValueView,
        of: f64,
        height: f64,
    },
    ValueViewValue {
        value_view: ValueView,
        at_y: f64,
        height: f64,
    },
    ValueViewPan {
        value_view: ValueView,
        by_points: f64,
    },
    ValueViewZoom {
        value_view: ValueView,
        by: f64,
        around_y: f64,
        height: f64,
    },
    StripVisibilityScrolled {
        from: f64,
        by: f64,
        content_width: f64,
        container_width: f64,
    },
    StripOverflowInit {
        visible: StripVisibility,
    },
    ImageEditorModeShown {
        chosen: Option<ImageEditorMode>,
        in_mode: ViewportMode,
    },
    ImageEditorModeViewportMode {
        image_editor_mode: ImageEditorMode,
    },
    ImageEditorModeAll,
    HeaderMenuRowShares {
        frame: ScreenRect,
        other: ScreenRect,
    },
    MenuAcceleratorsKeys {
        for_titles: Vec<Option<String>>,
    },
    MenuAcceleratorsKeysForRows {
        for_rows: Vec<Option<MenuAcceleratorRow>>,
    },
    MenuEditorEditor {
        drawing: String,
    },
    MenuEditorServingKey {
        key: String,
        editor: String,
    },
    PanelListFilterShownIndices {
        panel_list_filter: PanelListFilter,
        of: Vec<PanelListEntry>,
    },
    PanelListFilterVisibleRows {
        shown: i64,
        minimum_rows: i64,
    },
    PanelListFilterResized {
        from: i64,
        dragged_by: f64,
    },
    PieDirectionAll,
    PieDirectionConstants,
    PieDirectionTapSeconds {
        tap_hundredths: f64,
    },
    PieDirectionRecentreSeconds {
        recentre_hundredths: f64,
    },
    PieDirectionUnfoldSeconds {
        animation_hundredths: f64,
        reduces_motion: bool,
    },
    PieDirectionUnit {
        pie_direction: PieDirection,
    },
    PieDirectionDigit {
        pie_direction: PieDirection,
    },
    PieDirectionLeansLeft {
        pie_direction: PieDirection,
    },
    PieDirectionLeansRight {
        pie_direction: PieDirection,
    },
    PieDirectionPointed {
        by: PieOffset,
        threshold_points: f64,
    },
    PieDirectionTyped {
        character: char,
    },
    PiePlacementConstants,
    PiePlacementBounds {
        item_sizes: BTreeMap<PieDirection, ScreenSize>,
        title_size: ScreenSize,
        radius_points: f64,
    },
    PiePlacementCentre {
        pointer: ScreenPoint,
        bounds: ScreenRect,
        inside: ScreenRect,
    },
    PointerRegionKeepsPointerHints {
        pointer_region: PointerRegion,
    },
    PointerKeymapsViewportKeymap,
    PointerKeymapsToolKeymap {
        of: String,
    },
    PointerKeymapsKeymaps {
        of: EditorFamily,
        in_region: Option<PointerRegion>,
        mode: ViewportMode,
        tool: Option<String>,
        editing: EditedData,
    },
    PropertiesTabVisibilityRowAll,
    PropertiesTabVisibilityRowLabel {
        properties_tab_visibility_row: PropertiesTabVisibilityRow,
    },
    PropertiesTabVisibilityRowId {
        properties_tab_visibility_row: PropertiesTabVisibilityRow,
    },
    QuickFavoritesConstants,
    QuickFavoritesInit {
        saved_json: Option<String>,
    },
    QuickFavoritesContexts {
        editor: String,
        mode: String,
    },
    QuickFavoritesContains {
        quick_favorites: QuickFavorites,
        key: String,
        in_contexts: Vec<String>,
    },
    QuickFavoritesToggle {
        quick_favorites: QuickFavorites,
        key: String,
        in_contexts: Vec<String>,
    },
    WorkspaceScenePinConstants,
    ScenePinningSwitchWorkspace {
        left: WorkspaceScenePin,
        entered: WorkspaceScenePin,
        active_scene: u64,
        unpinned_scene: Option<u64>,
        scenes: HashSet<u64>,
    },
    ScriptedEventHeldWith {
        scripted_event: ScriptedEvent,
    },
    ScriptedEventClicks {
        scripted_event: ScriptedEvent,
    },
    ScriptedKeysConstants,
    ScriptedKeysTyped {
        name: String,
    },
    SidebarTabPressTab {
        at: ScreenPoint,
        among: BTreeMap<String, ScreenRect>,
    },
    SidebarTabPressAbbreviation {
        of: String,
    },
    SidebarTabPressClampedOffset {
        offset: f64,
        content: f64,
        visible: f64,
    },
    SidebarTabPressOffset {
        showing: ScreenRect,
        from: f64,
        visible: f64,
    },
    EditorTypeChoicesAll,
    SpaceTypeCyclingSpaces,
    SpaceTypeCyclingNext {
        after: Option<EditorKind>,
        in_kinds: Vec<EditorKind>,
    },
    SpreadsheetColumnLayoutResolved {
        columns: Vec<SpreadsheetColumn>,
        stored_widths: BTreeMap<String, f64>,
        stored_order: Vec<String>,
    },
    SpreadsheetColumnLayoutApplying {
        change: Option<SpreadsheetColumnChange>,
        to: Vec<SpreadsheetColumnPlacement>,
    },
    SpreadsheetColumnLayoutMoved {
        name: String,
        to: usize,
        in_order: Vec<String>,
    },
    SpreadsheetColumnLayoutTarget {
        at_point_x: f64,
        among: Vec<SpreadsheetColumnPlacement>,
    },
    SpreadsheetColumnLayoutResizedWidth {
        from: f64,
        travel: f64,
        narrowest_width: f64,
    },
    SpreadsheetColumnLayoutFittedWidth {
        heading_width: f64,
        widest_cell_width: f64,
        components: i64,
        narrowest_width: f64,
        regular_spacing: f64,
    },
    SpreadsheetFilterRuleInit {
        id: String,
    },
    SpreadsheetRowFilterFitted {
        row_filters: Vec<RowFilter>,
        to: Vec<MeshSpreadsheetColumn>,
    },
    SpreadsheetScrollVisibleRows {
        spreadsheet_scroll: SpreadsheetScroll,
        of: i64,
    },
    TextDraftShown {
        text_draft: TextDraft,
        over: String,
    },
    TextDraftType {
        text_draft: TextDraft,
        text: String,
    },
    TextDraftCommit {
        text_draft: TextDraft,
        over: String,
    },
    TextDraftCancel {
        text_draft: TextDraft,
    },
    ToolPressConstants,
    ToolbarLayoutInit {
        width: f64,
    },
    UnexplainedMenuRowsConstants,
    UnexplainedMenuRowsNamesArrival {
        arrives: Option<String>,
    },
    WindowRequestWorkspaceId {
        window_request: WindowRequest,
    },
    WindowRequestIsSingleArea {
        window_request: WindowRequest,
    },
    WorkspaceConstants,
    WorkspaceReference,
    WorkspaceMelyth,
    WorkspaceAll,
    WorkspaceNamed {
        id: String,
    },
    WorkspaceShown {
        including_melyth_tools: bool,
    },
    WorkspaceStartPropertiesTab {
        workspace: Workspace,
    },
    WorkspaceStartMode {
        workspace: Workspace,
    },
    WorkspaceOpeningMode {
        workspace: Workspace,
    },
    WorkspaceIsMelythTool {
        workspace: Workspace,
    },
    WorkspaceWaitsForReferences {
        workspace: Workspace,
        shows_melyth_tools: bool,
        has_references: bool,
    },
    WorkspaceCopy {
        workspace: Workspace,
        titled: String,
        layout: AreaNode,
        id: String,
    },
    WorkspaceFromLaunchArguments {
        arguments: Vec<String>,
    },
    WorkspaceStartingSecondOutliners,
    WorkspaceTemplates,
    WorkspaceRefreshedFromItsTemplate {
        workspace: Workspace,
    },
    ImageEditorModeTitle {
        image_editor_mode: ImageEditorMode,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "request", content = "reply", rename_all = "snake_case")]
pub enum WorkspaceReply {
    PointerKeymapsViewportKeymap(String),
    GridStepSmallest(f64),
    GridStepLabel(String),
    CanvasViewPoint(ScreenPoint),
    CanvasViewRequestInit(CanvasViewRequest),
    FrameViewFitted(ScreenFrameView),
    FrameViewX(f64),
    FrameViewFrame(f64),
    FrameViewPan { updated: ScreenFrameView },
    FrameViewZoom { updated: ScreenFrameView },
    FrameViewLabelStep(i64),
    ValueViewFitted(ValueView),
    ValueViewY(f64),
    ValueViewValue(f64),
    ValueViewPan { updated: ValueView },
    ValueViewZoom { updated: ValueView },
    StripVisibilityScrolled(f64),
    StripOverflowInit(StripOverflow),
    ImageEditorModeShown(ImageEditorMode),
    ImageEditorModeViewportMode(ViewportMode),
    ImageEditorModeAll(Vec<ImageEditorMode>),
    HeaderMenuRowShares(bool),
    MenuAcceleratorsKeys(Vec<Option<MenuAccelerator>>),
    MenuAcceleratorsKeysForRows(Vec<Option<MenuAccelerator>>),
    MenuEditorEditor(Option<String>),
    MenuEditorServingKey(String),
    PanelListFilterShownIndices(Vec<usize>),
    PanelListFilterVisibleRows(i64),
    PanelListFilterResized(i64),
    PieDirectionAll(Vec<PieDirection>),
    PieDirectionConstants(PieDirectionConstants),
    PieDirectionTapSeconds(f64),
    PieDirectionRecentreSeconds(f64),
    PieDirectionUnfoldSeconds(f64),
    PieDirectionUnit(PieOffset),
    PieDirectionDigit(char),
    PieDirectionLeansLeft(bool),
    PieDirectionLeansRight(bool),
    PieDirectionPointed(Option<PieDirection>),
    PieDirectionTyped(Option<PieDirection>),
    PiePlacementConstants(PiePlacementConstants),
    PiePlacementBounds(ScreenRect),
    PiePlacementCentre(ScreenPoint),
    PointerRegionKeepsPointerHints(bool),
    PointerKeymapsToolKeymap(String),
    PointerKeymapsKeymaps(Option<Vec<String>>),
    PropertiesTabVisibilityRowAll(Vec<PropertiesTabVisibilityRow>),
    PropertiesTabVisibilityRowLabel(PropertiesTabVisibilityLabel),
    PropertiesTabVisibilityRowId(String),
    QuickFavoritesConstants(QuickFavoritesConstants),
    QuickFavoritesInit(QuickFavorites),
    QuickFavoritesContexts(Vec<String>),
    QuickFavoritesContains(bool),
    QuickFavoritesToggle { updated: QuickFavorites },
    WorkspaceScenePinConstants(WorkspaceScenePinConstants),
    ScenePinningSwitchWorkspace(WorkspaceSceneSwitch),
    ScriptedEventHeldWith(ModifierFlags),
    ScriptedEventClicks(Option<i64>),
    ScriptedKeysConstants(ScriptedKeysConstants),
    ScriptedKeysTyped(Option<ScriptedKey>),
    SidebarTabPressTab(Option<String>),
    SidebarTabPressAbbreviation(String),
    SidebarTabPressClampedOffset(f64),
    SidebarTabPressOffset(f64),
    EditorTypeChoicesAll(Vec<EditorTypeChoice>),
    SpaceTypeCyclingSpaces(Vec<(String, Vec<EditorKind>)>),
    SpaceTypeCyclingNext(Option<EditorKind>),
    SpreadsheetColumnLayoutResolved(Vec<SpreadsheetColumnPlacement>),
    SpreadsheetColumnLayoutApplying(Vec<SpreadsheetColumnPlacement>),
    SpreadsheetColumnLayoutMoved(Vec<String>),
    SpreadsheetColumnLayoutTarget(usize),
    SpreadsheetColumnLayoutResizedWidth(f64),
    SpreadsheetColumnLayoutFittedWidth(f64),
    SpreadsheetFilterRuleInit(SpreadsheetFilterRule),
    SpreadsheetRowFilterFitted(Vec<RowFilter>),
    SpreadsheetScrollVisibleRows(Range<i64>),
    TextDraftShown(String),
    TextDraftType { updated: TextDraft },
    TextDraftCommit { updated: TextDraft, returned: Option<String> },
    TextDraftCancel { updated: TextDraft },
    ToolPressConstants(ToolPressConstants),
    ToolbarLayoutInit(ToolbarLayout),
    UnexplainedMenuRowsConstants(UnexplainedMenuRowsConstants),
    UnexplainedMenuRowsNamesArrival(bool),
    WindowRequestWorkspaceId(String),
    WindowRequestIsSingleArea(bool),
    WorkspaceConstants(WorkspaceConstants),
    WorkspaceReference(Vec<Workspace>),
    WorkspaceMelyth(Vec<Workspace>),
    WorkspaceAll(Vec<Workspace>),
    WorkspaceNamed(Option<Workspace>),
    WorkspaceShown(Vec<Workspace>),
    WorkspaceStartPropertiesTab(PropertiesTab),
    WorkspaceStartMode(ViewportMode),
    WorkspaceOpeningMode(ViewportMode),
    WorkspaceIsMelythTool(bool),
    WorkspaceWaitsForReferences(bool),
    WorkspaceCopy(Workspace),
    WorkspaceFromLaunchArguments(Option<Workspace>),
    WorkspaceStartingSecondOutliners(BTreeMap<String, OutlinerDisplay>),
    WorkspaceTemplates(Vec<WorkspaceTemplate>),
    WorkspaceRefreshedFromItsTemplate(Workspace),
    ImageEditorModeTitle(String),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct PieDirectionConstants {
    pub hundredths_of_second: f64,
    pub item_half_height_points: f64,
    pub title_rise_points: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct PiePlacementConstants {
    pub window_margin_points: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct QuickFavoritesConstants {
    pub menu_id: String,
    pub defaults_key: String,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct WorkspaceScenePinConstants {
    pub unpinned: WorkspaceScenePin,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct ScriptedKeysConstants {
    pub keypad_key_codes: Vec<u16>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct ToolPressConstants {
    pub hold_seconds: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct UnexplainedMenuRowsConstants {
    pub deepest_submenu: i64,
    pub arrival_separator: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct WorkspaceConstants {
    pub canvas_share: f64,
    pub stage_argument: String,
    pub viewports_without_overlays: Vec<String>,
    pub viewports_through_camera: Vec<String>,
    pub viewports_in_material_preview: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct WorkspaceMirroredTypes {
    pub horizontal_axis: HorizontalAxis,
    pub canvas_click: CanvasClick,
    pub canvas_box: CanvasBox,
    pub lasso_phase: LassoPhase,
    pub canvas_view_request: CanvasViewRequest,
    pub held_menu_choice: HeldMenuChoice,
    pub operator_request_answer: OperatorRequestAnswer,
    pub panel_states_snapshot: PanelStatesSnapshot,
    pub shown_panel: ShownPanel,
    pub strip_visibility: StripVisibility,
    pub menu_accelerator_row: MenuAcceleratorRow,
    pub panel_list_entry: PanelListEntry,
    pub panel_list_filter: PanelListFilter,
    pub spreadsheet_scroll: SpreadsheetScroll,
    pub tool_press: ToolPress,
    pub text_draft: TextDraft,
    pub window_request: WindowRequest,
    pub workspace: Workspace,
}

fn owned_texts(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| (*text).to_owned()).collect()
}

pub fn answer_workspace_request(request: WorkspaceRequest) -> WorkspaceReply {
    match request {
        WorkspaceRequest::PointerKeymapsViewportKeymap => {
            WorkspaceReply::PointerKeymapsViewportKeymap(VIEWPORT_KEYMAP.to_owned())
        }
        WorkspaceRequest::GridStepSmallest { points_per_unit, minimum_spacing } => {
            WorkspaceReply::GridStepSmallest(GridStep::smallest(points_per_unit, minimum_spacing))
        }
        WorkspaceRequest::GridStepLabel { grid_value, step } => {
            WorkspaceReply::GridStepLabel(GridStep::label(grid_value, step))
        }
        WorkspaceRequest::CanvasViewPoint { canvas_view, frame, graph_value } => {
            WorkspaceReply::CanvasViewPoint(canvas_view.point(frame, graph_value))
        }
        WorkspaceRequest::CanvasViewRequestInit => WorkspaceReply::CanvasViewRequestInit(CanvasViewRequest::default()),
        WorkspaceRequest::FrameViewFitted { start, end, width } => {
            WorkspaceReply::FrameViewFitted(ScreenFrameView::fitted(start, end, width))
        }
        WorkspaceRequest::FrameViewX { frame_view, of } => WorkspaceReply::FrameViewX(frame_view.x_of(of)),
        WorkspaceRequest::FrameViewFrame { frame_view, at_x } => {
            WorkspaceReply::FrameViewFrame(frame_view.frame_at_x(at_x))
        }
        WorkspaceRequest::FrameViewPan { mut frame_view, by_points } => {
            frame_view.pan_by_points(by_points);

            WorkspaceReply::FrameViewPan { updated: frame_view }
        }
        WorkspaceRequest::FrameViewZoom { mut frame_view, by, around_x } => {
            frame_view.zoom_by(by, around_x);

            WorkspaceReply::FrameViewZoom { updated: frame_view }
        }
        WorkspaceRequest::FrameViewLabelStep { frame_view, frames_per_second, minimum_spacing } => {
            WorkspaceReply::FrameViewLabelStep(frame_view.label_step(frames_per_second, minimum_spacing))
        }
        WorkspaceRequest::ValueViewFitted { low, high, height } => {
            WorkspaceReply::ValueViewFitted(ValueView::fitted(low, high, height))
        }
        WorkspaceRequest::ValueViewY { value_view, of, height } => {
            WorkspaceReply::ValueViewY(value_view.y_of(of, height))
        }
        WorkspaceRequest::ValueViewValue { value_view, at_y, height } => {
            WorkspaceReply::ValueViewValue(value_view.value_at_y(at_y, height))
        }
        WorkspaceRequest::ValueViewPan { mut value_view, by_points } => {
            value_view.pan_by_points(by_points);

            WorkspaceReply::ValueViewPan { updated: value_view }
        }
        WorkspaceRequest::ValueViewZoom { mut value_view, by, around_y, height } => {
            value_view.zoom_by(by, around_y, height);

            WorkspaceReply::ValueViewZoom { updated: value_view }
        }
        WorkspaceRequest::StripVisibilityScrolled { from, by, content_width, container_width } => {
            WorkspaceReply::StripVisibilityScrolled(StripVisibility::scrolled(from, by, content_width, container_width))
        }
        WorkspaceRequest::StripOverflowInit { visible } => {
            WorkspaceReply::StripOverflowInit(StripOverflow::new(&visible))
        }
        WorkspaceRequest::ImageEditorModeShown { chosen, in_mode } => {
            WorkspaceReply::ImageEditorModeShown(ImageEditorMode::shown(chosen, in_mode))
        }
        WorkspaceRequest::ImageEditorModeViewportMode { image_editor_mode } => {
            WorkspaceReply::ImageEditorModeViewportMode(image_editor_mode.viewport_mode())
        }
        WorkspaceRequest::ImageEditorModeAll => WorkspaceReply::ImageEditorModeAll(ImageEditorMode::ALL_CASES.to_vec()),
        WorkspaceRequest::HeaderMenuRowShares { frame, other } => {
            WorkspaceReply::HeaderMenuRowShares(HeaderMenuRow::shares(frame, other))
        }
        WorkspaceRequest::MenuAcceleratorsKeys { for_titles } => {
            WorkspaceReply::MenuAcceleratorsKeys(MenuAccelerators::keys_for(&for_titles))
        }
        WorkspaceRequest::MenuAcceleratorsKeysForRows { for_rows } => {
            WorkspaceReply::MenuAcceleratorsKeysForRows(MenuAccelerators::keys_for_rows(&for_rows))
        }
        WorkspaceRequest::MenuEditorEditor { drawing } => {
            WorkspaceReply::MenuEditorEditor(MenuEditor::editor_drawing(&drawing))
        }
        WorkspaceRequest::MenuEditorServingKey { key, editor } => {
            WorkspaceReply::MenuEditorServingKey(MenuEditor::serving_key(&key, &editor))
        }
        WorkspaceRequest::PanelListFilterShownIndices { panel_list_filter, of } => {
            WorkspaceReply::PanelListFilterShownIndices(panel_list_filter.shown_indices(&of))
        }
        WorkspaceRequest::PanelListFilterVisibleRows { shown, minimum_rows } => {
            WorkspaceReply::PanelListFilterVisibleRows(PanelListFilter::visible_rows(shown, minimum_rows))
        }
        WorkspaceRequest::PanelListFilterResized { from, dragged_by } => {
            WorkspaceReply::PanelListFilterResized(PanelListFilter::resized(from, dragged_by))
        }
        WorkspaceRequest::PieDirectionAll => WorkspaceReply::PieDirectionAll(PieDirection::ALL_CASES.to_vec()),
        WorkspaceRequest::PieDirectionConstants => WorkspaceReply::PieDirectionConstants(PieDirectionConstants {
            hundredths_of_second: PieDirection::HUNDREDTHS_OF_SECOND,
            item_half_height_points: PieDirection::ITEM_HALF_HEIGHT_POINTS,
            title_rise_points: PieDirection::TITLE_RISE_POINTS,
        }),
        WorkspaceRequest::PieDirectionTapSeconds { tap_hundredths } => {
            WorkspaceReply::PieDirectionTapSeconds(PieDirection::tap_seconds(tap_hundredths))
        }
        WorkspaceRequest::PieDirectionRecentreSeconds { recentre_hundredths } => {
            WorkspaceReply::PieDirectionRecentreSeconds(PieDirection::recentre_seconds(recentre_hundredths))
        }
        WorkspaceRequest::PieDirectionUnfoldSeconds { animation_hundredths, reduces_motion } => {
            WorkspaceReply::PieDirectionUnfoldSeconds(PieDirection::unfold_seconds(
                animation_hundredths,
                reduces_motion,
            ))
        }
        WorkspaceRequest::PieDirectionUnit { pie_direction } => WorkspaceReply::PieDirectionUnit(pie_direction.unit()),
        WorkspaceRequest::PieDirectionDigit { pie_direction } => {
            WorkspaceReply::PieDirectionDigit(pie_direction.digit())
        }
        WorkspaceRequest::PieDirectionLeansLeft { pie_direction } => {
            WorkspaceReply::PieDirectionLeansLeft(pie_direction.leans_left())
        }
        WorkspaceRequest::PieDirectionLeansRight { pie_direction } => {
            WorkspaceReply::PieDirectionLeansRight(pie_direction.leans_right())
        }
        WorkspaceRequest::PieDirectionPointed { by, threshold_points } => {
            WorkspaceReply::PieDirectionPointed(PieDirection::pointed_by(by, threshold_points))
        }
        WorkspaceRequest::PieDirectionTyped { character } => {
            WorkspaceReply::PieDirectionTyped(PieDirection::typed(character))
        }
        WorkspaceRequest::PiePlacementConstants => WorkspaceReply::PiePlacementConstants(PiePlacementConstants {
            window_margin_points: PiePlacement::WINDOW_MARGIN_POINTS,
        }),
        WorkspaceRequest::PiePlacementBounds { item_sizes, title_size, radius_points } => {
            WorkspaceReply::PiePlacementBounds(PiePlacement::bounds(&item_sizes, title_size, radius_points))
        }
        WorkspaceRequest::PiePlacementCentre { pointer, bounds, inside } => {
            WorkspaceReply::PiePlacementCentre(PiePlacement::centre(pointer, bounds, inside))
        }
        WorkspaceRequest::PointerRegionKeepsPointerHints { pointer_region } => {
            WorkspaceReply::PointerRegionKeepsPointerHints(pointer_region.keeps_pointer_hints())
        }
        WorkspaceRequest::PointerKeymapsToolKeymap { of } => {
            WorkspaceReply::PointerKeymapsToolKeymap(PointerKeymaps::tool_keymap(&of))
        }
        WorkspaceRequest::PointerKeymapsKeymaps { of, in_region, mode, tool, editing } => {
            WorkspaceReply::PointerKeymapsKeymaps(PointerKeymaps::keymaps(
                &of,
                in_region,
                mode,
                tool.as_deref(),
                editing,
            ))
        }
        WorkspaceRequest::PropertiesTabVisibilityRowAll => {
            WorkspaceReply::PropertiesTabVisibilityRowAll(PropertiesTabVisibilityRow::all())
        }
        WorkspaceRequest::PropertiesTabVisibilityRowLabel { properties_tab_visibility_row } => {
            WorkspaceReply::PropertiesTabVisibilityRowLabel(properties_tab_visibility_row.label())
        }
        WorkspaceRequest::PropertiesTabVisibilityRowId { properties_tab_visibility_row } => {
            WorkspaceReply::PropertiesTabVisibilityRowId(properties_tab_visibility_row.id().to_owned())
        }
        WorkspaceRequest::QuickFavoritesConstants => WorkspaceReply::QuickFavoritesConstants(QuickFavoritesConstants {
            menu_id: QuickFavorites::MENU_ID.to_owned(),
            defaults_key: QuickFavorites::DEFAULTS_KEY.to_owned(),
            title: QuickFavorites::TITLE.to_owned(),
        }),
        WorkspaceRequest::QuickFavoritesInit { saved_json } => {
            WorkspaceReply::QuickFavoritesInit(QuickFavorites::loaded(saved_json.as_deref()))
        }
        WorkspaceRequest::QuickFavoritesContexts { editor, mode } => {
            WorkspaceReply::QuickFavoritesContexts(QuickFavorites::contexts(&editor, &mode))
        }
        WorkspaceRequest::QuickFavoritesContains { quick_favorites, key, in_contexts } => {
            WorkspaceReply::QuickFavoritesContains(quick_favorites.contains(&key, &in_contexts))
        }
        WorkspaceRequest::QuickFavoritesToggle { mut quick_favorites, key, in_contexts } => {
            quick_favorites.toggle(&key, &in_contexts);

            WorkspaceReply::QuickFavoritesToggle { updated: quick_favorites }
        }
        WorkspaceRequest::WorkspaceScenePinConstants => {
            WorkspaceReply::WorkspaceScenePinConstants(WorkspaceScenePinConstants {
                unpinned: WorkspaceScenePin::UNPINNED,
            })
        }
        WorkspaceRequest::ScenePinningSwitchWorkspace { left, entered, active_scene, unpinned_scene, scenes } => {
            WorkspaceReply::ScenePinningSwitchWorkspace(ScenePinning::switch_workspace(
                left,
                entered,
                active_scene,
                unpinned_scene,
                &scenes,
            ))
        }
        WorkspaceRequest::ScriptedEventHeldWith { scripted_event } => {
            WorkspaceReply::ScriptedEventHeldWith(scripted_event.held_with())
        }
        WorkspaceRequest::ScriptedEventClicks { scripted_event } => {
            WorkspaceReply::ScriptedEventClicks(scripted_event.clicks())
        }
        WorkspaceRequest::ScriptedKeysConstants => WorkspaceReply::ScriptedKeysConstants(ScriptedKeysConstants {
            keypad_key_codes: ScriptedKeys::KEYPAD_KEY_CODES.to_vec(),
        }),
        WorkspaceRequest::ScriptedKeysTyped { name } => WorkspaceReply::ScriptedKeysTyped(ScriptedKeys::typed(&name)),
        WorkspaceRequest::SidebarTabPressTab { at, among } => {
            WorkspaceReply::SidebarTabPressTab(SidebarTabPress::tab_at(at, &among))
        }
        WorkspaceRequest::SidebarTabPressAbbreviation { of } => {
            WorkspaceReply::SidebarTabPressAbbreviation(SidebarTabPress::abbreviation_of(&of))
        }
        WorkspaceRequest::SidebarTabPressClampedOffset { offset, content, visible } => {
            WorkspaceReply::SidebarTabPressClampedOffset(SidebarTabPress::clamped_offset(offset, content, visible))
        }
        WorkspaceRequest::SidebarTabPressOffset { showing, from, visible } => {
            WorkspaceReply::SidebarTabPressOffset(SidebarTabPress::offset_showing(showing, from, visible))
        }
        WorkspaceRequest::EditorTypeChoicesAll => WorkspaceReply::EditorTypeChoicesAll(EditorTypeChoices::all()),
        WorkspaceRequest::SpaceTypeCyclingSpaces => WorkspaceReply::SpaceTypeCyclingSpaces(
            SpaceTypeCycling::spaces().into_iter().map(|(id, kinds)| (id.to_owned(), kinds)).collect(),
        ),
        WorkspaceRequest::SpaceTypeCyclingNext { after, in_kinds } => {
            WorkspaceReply::SpaceTypeCyclingNext(SpaceTypeCycling::next_after(after.as_ref(), &in_kinds))
        }
        WorkspaceRequest::SpreadsheetColumnLayoutResolved { columns, stored_widths, stored_order } => {
            WorkspaceReply::SpreadsheetColumnLayoutResolved(SpreadsheetColumnLayout::resolved(
                &columns,
                &stored_widths,
                &stored_order,
            ))
        }
        WorkspaceRequest::SpreadsheetColumnLayoutApplying { change, to } => {
            WorkspaceReply::SpreadsheetColumnLayoutApplying(SpreadsheetColumnLayout::applying(change.as_ref(), &to))
        }
        WorkspaceRequest::SpreadsheetColumnLayoutMoved { name, to, in_order } => {
            WorkspaceReply::SpreadsheetColumnLayoutMoved(SpreadsheetColumnLayout::moved(&name, to, &in_order))
        }
        WorkspaceRequest::SpreadsheetColumnLayoutTarget { at_point_x, among } => {
            WorkspaceReply::SpreadsheetColumnLayoutTarget(SpreadsheetColumnLayout::target_at_point_x(
                at_point_x, &among,
            ))
        }
        WorkspaceRequest::SpreadsheetColumnLayoutResizedWidth { from, travel, narrowest_width } => {
            WorkspaceReply::SpreadsheetColumnLayoutResizedWidth(SpreadsheetColumnLayout::resized_width(
                from,
                travel,
                narrowest_width,
            ))
        }
        WorkspaceRequest::SpreadsheetColumnLayoutFittedWidth {
            heading_width,
            widest_cell_width,
            components,
            narrowest_width,
            regular_spacing,
        } => WorkspaceReply::SpreadsheetColumnLayoutFittedWidth(SpreadsheetColumnLayout::fitted_width(
            heading_width,
            widest_cell_width,
            components,
            narrowest_width,
            regular_spacing,
        )),
        WorkspaceRequest::SpreadsheetFilterRuleInit { id } => {
            WorkspaceReply::SpreadsheetFilterRuleInit(SpreadsheetFilterRule::new(&id))
        }
        WorkspaceRequest::SpreadsheetRowFilterFitted { row_filters, to } => {
            WorkspaceReply::SpreadsheetRowFilterFitted(fitted_filters(&row_filters, &to))
        }
        WorkspaceRequest::SpreadsheetScrollVisibleRows { spreadsheet_scroll, of } => {
            WorkspaceReply::SpreadsheetScrollVisibleRows(spreadsheet_scroll.visible_rows(of))
        }
        WorkspaceRequest::TextDraftShown { text_draft, over } => {
            WorkspaceReply::TextDraftShown(text_draft.shown_over(&over))
        }
        WorkspaceRequest::TextDraftType { mut text_draft, text } => {
            text_draft.type_text(&text);

            WorkspaceReply::TextDraftType { updated: text_draft }
        }
        WorkspaceRequest::TextDraftCommit { mut text_draft, over } => {
            let returned = text_draft.commit_over(&over);

            WorkspaceReply::TextDraftCommit { updated: text_draft, returned }
        }
        WorkspaceRequest::TextDraftCancel { mut text_draft } => {
            text_draft.cancel();

            WorkspaceReply::TextDraftCancel { updated: text_draft }
        }
        WorkspaceRequest::ToolPressConstants => {
            WorkspaceReply::ToolPressConstants(ToolPressConstants { hold_seconds: ToolPress::HOLD_SECONDS })
        }
        WorkspaceRequest::ToolbarLayoutInit { width } => {
            WorkspaceReply::ToolbarLayoutInit(ToolbarLayout::of_width(width))
        }
        WorkspaceRequest::UnexplainedMenuRowsConstants => {
            WorkspaceReply::UnexplainedMenuRowsConstants(UnexplainedMenuRowsConstants {
                deepest_submenu: UnexplainedMenuRows::DEEPEST_SUBMENU,
                arrival_separator: UnexplainedMenuRows::ARRIVAL_SEPARATOR.to_owned(),
            })
        }
        WorkspaceRequest::UnexplainedMenuRowsNamesArrival { arrives } => {
            WorkspaceReply::UnexplainedMenuRowsNamesArrival(UnexplainedMenuRows::names_arrival(arrives.as_deref()))
        }
        WorkspaceRequest::WindowRequestWorkspaceId { window_request } => {
            WorkspaceReply::WindowRequestWorkspaceId(window_request.workspace_id().to_owned())
        }
        WorkspaceRequest::WindowRequestIsSingleArea { window_request } => {
            WorkspaceReply::WindowRequestIsSingleArea(window_request.is_single_area())
        }
        WorkspaceRequest::WorkspaceConstants => WorkspaceReply::WorkspaceConstants(WorkspaceConstants {
            canvas_share: Workspace::CANVAS_SHARE,
            stage_argument: Workspace::STAGE_ARGUMENT.to_owned(),
            viewports_without_overlays: owned_texts(&Workspace::VIEWPORTS_WITHOUT_OVERLAYS),
            viewports_through_camera: owned_texts(&Workspace::VIEWPORTS_THROUGH_CAMERA),
            viewports_in_material_preview: owned_texts(&Workspace::VIEWPORTS_IN_MATERIAL_PREVIEW),
        }),
        WorkspaceRequest::WorkspaceReference => WorkspaceReply::WorkspaceReference(Workspace::blender().to_vec()),
        WorkspaceRequest::WorkspaceMelyth => WorkspaceReply::WorkspaceMelyth(Workspace::melyth().to_vec()),
        WorkspaceRequest::WorkspaceAll => WorkspaceReply::WorkspaceAll(Workspace::all().to_vec()),
        WorkspaceRequest::WorkspaceNamed { id } => WorkspaceReply::WorkspaceNamed(Workspace::named(&id)),
        WorkspaceRequest::WorkspaceShown { including_melyth_tools } => {
            WorkspaceReply::WorkspaceShown(Workspace::shown(including_melyth_tools).to_vec())
        }
        WorkspaceRequest::WorkspaceStartPropertiesTab { workspace } => {
            WorkspaceReply::WorkspaceStartPropertiesTab(workspace.start_properties_tab())
        }
        WorkspaceRequest::WorkspaceStartMode { workspace } => {
            WorkspaceReply::WorkspaceStartMode(workspace.start_mode())
        }
        WorkspaceRequest::WorkspaceOpeningMode { workspace } => {
            WorkspaceReply::WorkspaceOpeningMode(workspace.opening_mode())
        }
        WorkspaceRequest::WorkspaceIsMelythTool { workspace } => {
            WorkspaceReply::WorkspaceIsMelythTool(workspace.is_melyth_tool())
        }
        WorkspaceRequest::WorkspaceWaitsForReferences { workspace, shows_melyth_tools, has_references } => {
            WorkspaceReply::WorkspaceWaitsForReferences(
                workspace.waits_for_references(shows_melyth_tools, has_references),
            )
        }
        WorkspaceRequest::WorkspaceCopy { workspace, titled, layout, id } => {
            WorkspaceReply::WorkspaceCopy(workspace.copy(&titled, layout, &id))
        }
        WorkspaceRequest::WorkspaceFromLaunchArguments { arguments } => {
            WorkspaceReply::WorkspaceFromLaunchArguments(Workspace::from_launch_arguments(&arguments))
        }
        WorkspaceRequest::WorkspaceStartingSecondOutliners => {
            WorkspaceReply::WorkspaceStartingSecondOutliners(Workspace::starting_second_outliners())
        }
        WorkspaceRequest::WorkspaceTemplates => WorkspaceReply::WorkspaceTemplates(Workspace::templates().to_vec()),
        WorkspaceRequest::WorkspaceRefreshedFromItsTemplate { workspace } => {
            WorkspaceReply::WorkspaceRefreshedFromItsTemplate(workspace.refreshed_from_its_template())
        }
        WorkspaceRequest::ImageEditorModeTitle { image_editor_mode } => {
            WorkspaceReply::ImageEditorModeTitle(image_editor_mode.title().to_owned())
        }
    }
}
