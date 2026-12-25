use std::collections::{BTreeSet, HashSet};

use melyth_actions::keymap::pointer_binding::PointerBinding;
use melyth_actions::keymap::shortcut::{ModifierFlags, Shortcut};
use melyth_actions::keymap_requests::held_keymap::HeldKeymap;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use melyth_screen_values::screen_layout::armature_tools::ArmatureTools;
use melyth_screen_values::screen_layout::asset_shelf_content::AssetShelfContent;
use melyth_screen_values::screen_layout::drag_direction::DragDirection;
use melyth_screen_values::screen_layout::edit_curve_tools::EditCurveTools;
use melyth_screen_values::screen_layout::edit_mesh_tools::EditMeshTools;
use melyth_screen_values::screen_layout::editor_header_control::EditorHeaderControl;
use melyth_screen_values::screen_layout::editor_kind::{
    EditorFamily, EditorKind, OutlinerDisplay, PropertiesTab, ReferenceMode,
};
use melyth_screen_values::screen_layout::editor_regions::EditorFooter;
use melyth_screen_values::screen_layout::editor_tool::{EditorTool, ToolMember};
use melyth_screen_values::screen_layout::object_mode_tools::{
    ActiveToolTitles, ObjectModeToolPick, ObjectModeTools, ToolPickModes,
};
use melyth_screen_values::screen_layout::other_editor::{EditorGroup, OtherEditor};
use melyth_screen_values::screen_layout::properties_context_path::{
    PropertiesContext, PropertiesCrumb, PropertiesObjectFacts,
};
use melyth_screen_values::screen_layout::toolbar_popup_keys::ToolbarPopupKeys;
use melyth_screen_values::screen_layout::viewport_mode::{EditedData, ViewportMode};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "request", rename_all = "snake_case")]
pub enum ScreenLayoutEditorRequest {
    EditorKindFamily {
        editor_kind: EditorKind,
    },
    EditorKindAssetShelf {
        editor_kind: EditorKind,
        in_mode: ViewportMode,
    },
    EditorFamilyAll,
    EditorFamilyId {
        editor_family: EditorFamily,
    },
    EditorFamilyGroup {
        editor_family: EditorFamily,
    },
    EditorFamilyKeymaps {
        editor_family: EditorFamily,
    },
    EditorFamilyMenus {
        editor_family: EditorFamily,
    },
    EditorGroupAll,
    ReferenceModeAll,
    ReferenceModeId {
        reference_mode: ReferenceMode,
    },
    ReferenceModeTitle {
        reference_mode: ReferenceMode,
    },
    ReferenceModeIcon {
        reference_mode: ReferenceMode,
    },
    PropertiesTabAll,
    PropertiesTabId {
        properties_tab: PropertiesTab,
    },
    PropertiesTabConstants,
    PropertiesTabTitle {
        properties_tab: PropertiesTab,
    },
    PropertiesTabIcon {
        properties_tab: PropertiesTab,
    },
    PropertiesTabHelpText {
        properties_tab: PropertiesTab,
    },
    PropertiesTabRailIcon {
        properties_tab: PropertiesTab,
        in_context: PropertiesContext,
    },
    PropertiesTabContextPath {
        properties_tab: PropertiesTab,
        in_context: PropertiesContext,
    },
    PropertiesTabAvailable {
        in_context: PropertiesContext,
        hiding: HashSet<PropertiesTab>,
    },
    PropertiesTabShown {
        chosen: PropertiesTab,
        previous: Option<PropertiesTab>,
        in_context: PropertiesContext,
        hiding: HashSet<PropertiesTab>,
    },
    OutlinerDisplayAll,
    OutlinerDisplayId {
        outliner_display: OutlinerDisplay,
    },
    OutlinerDisplayArrives {
        outliner_display: OutlinerDisplay,
    },
    OtherEditorAll,
    OtherEditorConstants,
    OtherEditorId {
        other_editor: OtherEditor,
    },
    OtherEditorSpace {
        other_editor: OtherEditor,
    },
    OtherEditorGroup {
        other_editor: OtherEditor,
    },
    OtherEditorViewMenu {
        other_editor: OtherEditor,
    },
    OtherEditorMenus {
        other_editor: OtherEditor,
    },
    OtherEditorArrives {
        other_editor: OtherEditor,
    },
    OtherEditorContextMenu {
        other_editor: OtherEditor,
    },
    OtherEditorFooter {
        other_editor: OtherEditor,
    },
    OtherEditorShowsFooterAtFirst {
        other_editor: OtherEditor,
        in_workspace: String,
    },
    OtherEditorShowsSidebarAtFirst {
        other_editor: OtherEditor,
        in_workspace: String,
    },
    OtherEditorToolSettings {
        other_editor: OtherEditor,
        in_mode: ViewportMode,
        shows_toolbar: bool,
    },
    OtherEditorHasChannels {
        other_editor: OtherEditor,
    },
    OtherEditorTogglesChannelsWithoutRegion {
        other_editor: OtherEditor,
    },
    OtherEditorLeadingControls {
        other_editor: OtherEditor,
    },
    OtherEditorTrailingControls {
        other_editor: OtherEditor,
    },
    OtherEditorIsAnimationEditor {
        other_editor: OtherEditor,
    },
    OtherEditorTools {
        other_editor: OtherEditor,
    },
    OtherEditorToolsIn {
        other_editor: OtherEditor,
        in_mode: ViewportMode,
    },
    OtherEditorAssetShelf {
        other_editor: OtherEditor,
        in_mode: ViewportMode,
    },
    ViewportModeAll,
    ViewportModeConstants,
    ViewportModeId {
        viewport_mode: ViewportMode,
    },
    ViewportModeEngineMode {
        viewport_mode: ViewportMode,
    },
    ViewportModeInit {
        engine_mode: String,
    },
    ViewportModeKeymaps {
        viewport_mode: ViewportMode,
        of: HashSet<String>,
    },
    ViewportModeKeymapsEditing {
        viewport_mode: ViewportMode,
        of: HashSet<String>,
        editing: EditedData,
    },
    ViewportModeKeymap {
        viewport_mode: ViewportMode,
    },
    ViewportModeMenus {
        viewport_mode: ViewportMode,
    },
    ViewportModeMenusEditing {
        viewport_mode: ViewportMode,
        editing: EditedData,
    },
    ViewportModeContextMenu {
        viewport_mode: ViewportMode,
    },
    ViewportModeTools {
        viewport_mode: ViewportMode,
    },
    ViewportModeToolsEditing {
        viewport_mode: ViewportMode,
        editing: EditedData,
    },
    ViewportModeHeaderControls {
        viewport_mode: ViewportMode,
    },
    ViewportModeToolPanelsKey {
        viewport_mode: ViewportMode,
    },
    ViewportModeUsesBrushes {
        viewport_mode: ViewportMode,
    },
    ViewportModeAssetShelf {
        viewport_mode: ViewportMode,
    },
    EditedDataConstants,
    EditorHeaderControlIsLive {
        editor_header_control: EditorHeaderControl,
    },
    EditorHeaderControlArrives {
        editor_header_control: EditorHeaderControl,
    },
    ToolMemberIsWired {
        tool_member: ToolMember,
    },
    ToolMemberIdname {
        tool_member: ToolMember,
        viewport_mode: Option<String>,
    },
    ToolbarPopupKeysAssign {
        members: Vec<ToolMember>,
        active_keymaps: Vec<String>,
    },
    ToolbarPopupKeysTooltipLines {
        member: ToolMember,
        group: Vec<ToolMember>,
        popup_key: Option<Shortcut>,
        active_keymaps: Vec<String>,
    },
    EditorToolInit {
        title: String,
        icon: String,
        arrives: Option<String>,
        before: Vec<ToolMember>,
        variants: Vec<ToolMember>,
    },
    EditorToolTitle {
        editor_tool: EditorTool,
    },
    EditorToolArrives {
        editor_tool: EditorTool,
    },
    EditorToolIsWired {
        editor_tool: EditorTool,
    },
    EditorToolShown {
        editor_tool: EditorTool,
        active_title: Option<String>,
        last_used: Option<String>,
    },
    EditorToolCycled {
        editor_tool: EditorTool,
        active_title: Option<String>,
        last_used: Option<String>,
    },
    EditorToolWiredSelectBox,
    EditorToolTransformTools,
    EditorToolAnnotate {
        arrives: String,
    },
    EditorToolAddCube {
        arrives: Option<String>,
    },
    EditMeshToolsConstants,
    EditMeshToolsGroups,
    EditMeshToolsMeshTools,
    EditMeshToolsPointerRow {
        of_tool: String,
        event_value: String,
        modifiers: ModifierFlags,
        direction: Option<DragDirection>,
        editing_armature: bool,
    },
    EditMeshToolsPointerRowIn {
        in_keymap: String,
        event_value: String,
        modifiers: ModifierFlags,
        direction: Option<DragDirection>,
    },
    EditMeshToolsModeDragRow {
        modifiers: ModifierFlags,
    },
    EditMeshToolsOperation {
        of: PointerBinding,
    },
    EditMeshToolsConfirmsOnRelease {
        row: PointerBinding,
    },
    EditCurveToolsCurveTools,
    EditCurveToolsKeymap {
        of_tool: String,
    },
    ArmatureToolsEditGroups,
    ArmatureToolsPoseGroup,
    ObjectModeToolsGroups,
    ObjectModeToolsPick {
        tool_title: String,
        modes: ToolPickModes,
    },
    ObjectModeToolsActiveTitle {
        in_mode: ViewportMode,
        titles: ActiveToolTitles,
    },
    ObjectModeToolsIcon {
        active_title: String,
    },
    DragDirectionOf {
        drag_x: f64,
        drag_y_down: f64,
    },
    EditorFamilyTitle {
        editor_family: EditorFamily,
    },
    EditorFamilyIcon {
        editor_family: EditorFamily,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "request", content = "reply", rename_all = "snake_case")]
pub enum ScreenLayoutEditorReply {
    EditorKindFamily(EditorFamily),
    EditorKindAssetShelf(Option<AssetShelfContent>),
    EditorFamilyAll(Vec<EditorFamily>),
    EditorFamilyId(String),
    EditorFamilyGroup(EditorGroup),
    EditorFamilyKeymaps(BTreeSet<String>),
    EditorFamilyMenus(Vec<String>),
    EditorGroupAll(Vec<EditorGroup>),
    ReferenceModeAll(Vec<ReferenceMode>),
    ReferenceModeId(String),
    ReferenceModeTitle(String),
    ReferenceModeIcon(String),
    PropertiesTabAll(Vec<PropertiesTab>),
    PropertiesTabId(String),
    PropertiesTabConstants(PropertiesTabConstants),
    PropertiesTabTitle(String),
    PropertiesTabIcon(String),
    PropertiesTabHelpText(String),
    PropertiesTabRailIcon(String),
    PropertiesTabContextPath(Vec<PropertiesCrumb>),
    PropertiesTabAvailable(Vec<Vec<PropertiesTab>>),
    PropertiesTabShown(PropertiesTab),
    OutlinerDisplayAll(Vec<OutlinerDisplay>),
    OutlinerDisplayId(String),
    OutlinerDisplayArrives(Option<String>),
    OtherEditorAll(Vec<OtherEditor>),
    OtherEditorConstants(OtherEditorConstants),
    OtherEditorId(String),
    OtherEditorSpace(String),
    OtherEditorGroup(EditorGroup),
    OtherEditorViewMenu(String),
    OtherEditorMenus(Vec<(String, String)>),
    OtherEditorArrives(String),
    OtherEditorContextMenu(String),
    OtherEditorFooter(Option<EditorFooter>),
    OtherEditorShowsFooterAtFirst(bool),
    OtherEditorShowsSidebarAtFirst(bool),
    OtherEditorToolSettings(Vec<EditorHeaderControl>),
    OtherEditorHasChannels(bool),
    OtherEditorTogglesChannelsWithoutRegion(bool),
    OtherEditorLeadingControls(Vec<EditorHeaderControl>),
    OtherEditorTrailingControls(Vec<EditorHeaderControl>),
    OtherEditorIsAnimationEditor(bool),
    OtherEditorTools(Vec<Vec<EditorTool>>),
    OtherEditorToolsIn(Vec<Vec<EditorTool>>),
    OtherEditorAssetShelf(Option<AssetShelfContent>),
    ViewportModeAll(Vec<ViewportMode>),
    ViewportModeConstants(ViewportModeConstants),
    ViewportModeId(String),
    ViewportModeEngineMode(String),
    ViewportModeInit(Option<ViewportMode>),
    ViewportModeKeymaps(HashSet<String>),
    ViewportModeKeymapsEditing(HashSet<String>),
    ViewportModeKeymap(String),
    ViewportModeMenus(Vec<(String, String)>),
    ViewportModeMenusEditing(Vec<(String, String)>),
    ViewportModeContextMenu(Option<String>),
    ViewportModeTools(Vec<Vec<EditorTool>>),
    ViewportModeToolsEditing(Vec<Vec<EditorTool>>),
    ViewportModeHeaderControls(Option<Vec<EditorHeaderControl>>),
    ViewportModeToolPanelsKey(String),
    ViewportModeUsesBrushes(bool),
    ViewportModeAssetShelf(Option<AssetShelfContent>),
    EditedDataConstants(EditedDataConstants),
    EditorHeaderControlIsLive(bool),
    EditorHeaderControlArrives(Option<String>),
    ToolMemberIsWired(bool),
    ToolMemberIdname(Option<String>),
    ToolbarPopupKeysAssign(Vec<(ToolMember, Shortcut)>),
    ToolbarPopupKeysTooltipLines(Vec<String>),
    EditorToolInit(EditorTool),
    EditorToolTitle(String),
    EditorToolArrives(Option<String>),
    EditorToolIsWired(bool),
    EditorToolShown(ToolMember),
    EditorToolCycled(ToolMember),
    EditorToolWiredSelectBox(EditorTool),
    EditorToolTransformTools(Vec<EditorTool>),
    EditorToolAnnotate(EditorTool),
    EditorToolAddCube(EditorTool),
    EditMeshToolsConstants(EditMeshToolsConstants),
    EditMeshToolsGroups(Vec<Vec<EditorTool>>),
    EditMeshToolsMeshTools(Vec<ToolMember>),
    EditMeshToolsPointerRow(Option<PointerBinding>),
    EditMeshToolsPointerRowIn(Option<PointerBinding>),
    EditMeshToolsModeDragRow(Option<PointerBinding>),
    EditMeshToolsOperation(String),
    EditMeshToolsConfirmsOnRelease(bool),
    EditCurveToolsCurveTools(Vec<ToolMember>),
    EditCurveToolsKeymap(String),
    ArmatureToolsEditGroups(Vec<Vec<EditorTool>>),
    ArmatureToolsPoseGroup(Vec<EditorTool>),
    ObjectModeToolsGroups(Vec<Vec<EditorTool>>),
    ObjectModeToolsPick(ObjectModeToolPick),
    ObjectModeToolsActiveTitle(Option<String>),
    ObjectModeToolsIcon(String),
    DragDirectionOf(DragDirection),
    EditorFamilyTitle(String),
    EditorFamilyIcon(String),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct PropertiesTabConstants {
    pub empty_data_icon: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct OtherEditorConstants {
    pub spreadsheet_filters_panel: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct ViewportModeConstants {
    pub paint_curve_keymap: String,
    pub uv_editor_host: String,
    pub uv_editor: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct EditedDataConstants {
    pub point_cloud_keymap: String,
    pub curve_keymap: String,
    pub lattice_keymap: String,
    pub metaball_keymap: String,
    pub text_keymap: String,
    pub hair_curves_keymap: String,
    pub armature_keymap: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct EditMeshToolsConstants {
    pub edit_mesh_keymap: String,
    pub tool_keymap_prefix: String,
    pub edit_mesh_keymap_prefix: String,
    pub shared_keymap_tools: Vec<String>,
    pub left_mouse: String,
    pub release_confirm_property: String,
    pub pointer_modifiers: ModifierFlags,
    pub press: String,
    pub click_drag: String,
    pub click: String,
    pub double_click: String,
    pub pose_keymap_names: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct ScreenLayoutEditorMirroredTypes {
    pub editor_kind: EditorKind,
    pub edited_data: EditedData,
    pub properties_crumb: PropertiesCrumb,
    pub properties_object_facts: PropertiesObjectFacts,
    pub properties_context: PropertiesContext,
    pub tool_pick_modes: ToolPickModes,
    pub active_tool_titles: ActiveToolTitles,
}

fn owned_menus(menus: Vec<(&'static str, &'static str)>) -> Vec<(String, String)> {
    menus.into_iter().map(|(id, title)| (id.to_owned(), title.to_owned())).collect()
}

fn owned_texts(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| (*text).to_owned()).collect()
}

pub fn answer_screen_layout_editor_request(request: ScreenLayoutEditorRequest) -> ScreenLayoutEditorReply {
    match request {
        ScreenLayoutEditorRequest::EditorKindFamily { editor_kind } => {
            ScreenLayoutEditorReply::EditorKindFamily(editor_kind.family())
        }
        ScreenLayoutEditorRequest::EditorKindAssetShelf { editor_kind, in_mode } => {
            ScreenLayoutEditorReply::EditorKindAssetShelf(editor_kind.asset_shelf_in(in_mode))
        }
        ScreenLayoutEditorRequest::EditorFamilyAll => {
            ScreenLayoutEditorReply::EditorFamilyAll(EditorFamily::ALL_CASES.to_vec())
        }
        ScreenLayoutEditorRequest::EditorFamilyId { editor_family } => {
            ScreenLayoutEditorReply::EditorFamilyId(editor_family.id().to_owned())
        }
        ScreenLayoutEditorRequest::EditorFamilyGroup { editor_family } => {
            ScreenLayoutEditorReply::EditorFamilyGroup(editor_family.group())
        }
        ScreenLayoutEditorRequest::EditorFamilyKeymaps { editor_family } => {
            ScreenLayoutEditorReply::EditorFamilyKeymaps(editor_family.keymaps())
        }
        ScreenLayoutEditorRequest::EditorFamilyMenus { editor_family } => {
            ScreenLayoutEditorReply::EditorFamilyMenus(editor_family.menus())
        }
        ScreenLayoutEditorRequest::EditorGroupAll => {
            ScreenLayoutEditorReply::EditorGroupAll(EditorGroup::ALL_CASES.to_vec())
        }
        ScreenLayoutEditorRequest::ReferenceModeAll => {
            ScreenLayoutEditorReply::ReferenceModeAll(ReferenceMode::ALL_CASES.to_vec())
        }
        ScreenLayoutEditorRequest::ReferenceModeId { reference_mode } => {
            ScreenLayoutEditorReply::ReferenceModeId(reference_mode.id().to_owned())
        }
        ScreenLayoutEditorRequest::ReferenceModeTitle { reference_mode } => {
            ScreenLayoutEditorReply::ReferenceModeTitle(reference_mode.title().to_owned())
        }
        ScreenLayoutEditorRequest::ReferenceModeIcon { reference_mode } => {
            ScreenLayoutEditorReply::ReferenceModeIcon(reference_mode.icon().to_owned())
        }
        ScreenLayoutEditorRequest::PropertiesTabAll => {
            ScreenLayoutEditorReply::PropertiesTabAll(PropertiesTab::ALL_CASES.to_vec())
        }
        ScreenLayoutEditorRequest::PropertiesTabId { properties_tab } => {
            ScreenLayoutEditorReply::PropertiesTabId(properties_tab.id().to_owned())
        }
        ScreenLayoutEditorRequest::PropertiesTabConstants => {
            ScreenLayoutEditorReply::PropertiesTabConstants(PropertiesTabConstants {
                empty_data_icon: PropertiesTab::EMPTY_DATA_ICON.to_owned(),
            })
        }
        ScreenLayoutEditorRequest::PropertiesTabTitle { properties_tab } => {
            ScreenLayoutEditorReply::PropertiesTabTitle(properties_tab.title().to_owned())
        }
        ScreenLayoutEditorRequest::PropertiesTabIcon { properties_tab } => {
            ScreenLayoutEditorReply::PropertiesTabIcon(properties_tab.icon().to_owned())
        }
        ScreenLayoutEditorRequest::PropertiesTabHelpText { properties_tab } => {
            ScreenLayoutEditorReply::PropertiesTabHelpText(properties_tab.help_text().to_owned())
        }
        ScreenLayoutEditorRequest::PropertiesTabRailIcon { properties_tab, in_context } => {
            ScreenLayoutEditorReply::PropertiesTabRailIcon(properties_tab.rail_icon(&in_context))
        }
        ScreenLayoutEditorRequest::PropertiesTabContextPath { properties_tab, in_context } => {
            ScreenLayoutEditorReply::PropertiesTabContextPath(properties_tab.context_path(&in_context))
        }
        ScreenLayoutEditorRequest::PropertiesTabAvailable { in_context, hiding } => {
            ScreenLayoutEditorReply::PropertiesTabAvailable(PropertiesTab::available(&in_context, &hiding))
        }
        ScreenLayoutEditorRequest::PropertiesTabShown { chosen, previous, in_context, hiding } => {
            ScreenLayoutEditorReply::PropertiesTabShown(PropertiesTab::shown(chosen, previous, &in_context, &hiding))
        }
        ScreenLayoutEditorRequest::OutlinerDisplayAll => {
            ScreenLayoutEditorReply::OutlinerDisplayAll(OutlinerDisplay::ALL_CASES.to_vec())
        }
        ScreenLayoutEditorRequest::OutlinerDisplayId { outliner_display } => {
            ScreenLayoutEditorReply::OutlinerDisplayId(outliner_display.id().to_owned())
        }
        ScreenLayoutEditorRequest::OutlinerDisplayArrives { outliner_display } => {
            ScreenLayoutEditorReply::OutlinerDisplayArrives(outliner_display.arrives().map(str::to_owned))
        }
        ScreenLayoutEditorRequest::OtherEditorAll => {
            ScreenLayoutEditorReply::OtherEditorAll(OtherEditor::ALL_CASES.to_vec())
        }
        ScreenLayoutEditorRequest::OtherEditorConstants => {
            ScreenLayoutEditorReply::OtherEditorConstants(OtherEditorConstants {
                spreadsheet_filters_panel: OtherEditor::SPREADSHEET_FILTERS_PANEL.to_owned(),
            })
        }
        ScreenLayoutEditorRequest::OtherEditorId { other_editor } => {
            ScreenLayoutEditorReply::OtherEditorId(other_editor.id().to_owned())
        }
        ScreenLayoutEditorRequest::OtherEditorSpace { other_editor } => {
            ScreenLayoutEditorReply::OtherEditorSpace(other_editor.space().to_owned())
        }
        ScreenLayoutEditorRequest::OtherEditorGroup { other_editor } => {
            ScreenLayoutEditorReply::OtherEditorGroup(other_editor.group())
        }
        ScreenLayoutEditorRequest::OtherEditorViewMenu { other_editor } => {
            ScreenLayoutEditorReply::OtherEditorViewMenu(other_editor.view_menu().to_owned())
        }
        ScreenLayoutEditorRequest::OtherEditorMenus { other_editor } => {
            ScreenLayoutEditorReply::OtherEditorMenus(owned_menus(other_editor.menus_shown_without_a_text()))
        }
        ScreenLayoutEditorRequest::OtherEditorArrives { other_editor } => {
            ScreenLayoutEditorReply::OtherEditorArrives(other_editor.arrives().to_owned())
        }
        ScreenLayoutEditorRequest::OtherEditorContextMenu { other_editor } => {
            ScreenLayoutEditorReply::OtherEditorContextMenu(other_editor.context_menu().to_owned())
        }
        ScreenLayoutEditorRequest::OtherEditorFooter { other_editor } => {
            ScreenLayoutEditorReply::OtherEditorFooter(other_editor.footer())
        }
        ScreenLayoutEditorRequest::OtherEditorShowsFooterAtFirst { other_editor, in_workspace } => {
            ScreenLayoutEditorReply::OtherEditorShowsFooterAtFirst(other_editor.shows_footer_at_first(&in_workspace))
        }
        ScreenLayoutEditorRequest::OtherEditorShowsSidebarAtFirst { other_editor, in_workspace } => {
            ScreenLayoutEditorReply::OtherEditorShowsSidebarAtFirst(other_editor.shows_sidebar_at_first(&in_workspace))
        }
        ScreenLayoutEditorRequest::OtherEditorToolSettings { other_editor, in_mode, shows_toolbar } => {
            ScreenLayoutEditorReply::OtherEditorToolSettings(other_editor.tool_settings(in_mode, shows_toolbar))
        }
        ScreenLayoutEditorRequest::OtherEditorHasChannels { other_editor } => {
            ScreenLayoutEditorReply::OtherEditorHasChannels(other_editor.has_channels())
        }
        ScreenLayoutEditorRequest::OtherEditorTogglesChannelsWithoutRegion { other_editor } => {
            ScreenLayoutEditorReply::OtherEditorTogglesChannelsWithoutRegion(
                other_editor.toggles_channels_without_region(),
            )
        }
        ScreenLayoutEditorRequest::OtherEditorLeadingControls { other_editor } => {
            ScreenLayoutEditorReply::OtherEditorLeadingControls(other_editor.leading_controls())
        }
        ScreenLayoutEditorRequest::OtherEditorTrailingControls { other_editor } => {
            ScreenLayoutEditorReply::OtherEditorTrailingControls(other_editor.trailing_controls())
        }
        ScreenLayoutEditorRequest::OtherEditorIsAnimationEditor { other_editor } => {
            ScreenLayoutEditorReply::OtherEditorIsAnimationEditor(other_editor.is_animation_editor())
        }
        ScreenLayoutEditorRequest::OtherEditorTools { other_editor } => {
            ScreenLayoutEditorReply::OtherEditorTools(other_editor.tools())
        }
        ScreenLayoutEditorRequest::OtherEditorToolsIn { other_editor, in_mode } => {
            ScreenLayoutEditorReply::OtherEditorToolsIn(other_editor.tools_in(in_mode))
        }
        ScreenLayoutEditorRequest::OtherEditorAssetShelf { other_editor, in_mode } => {
            ScreenLayoutEditorReply::OtherEditorAssetShelf(other_editor.asset_shelf_in(in_mode))
        }
        ScreenLayoutEditorRequest::ViewportModeAll => {
            ScreenLayoutEditorReply::ViewportModeAll(ViewportMode::ALL_CASES.to_vec())
        }
        ScreenLayoutEditorRequest::ViewportModeConstants => {
            ScreenLayoutEditorReply::ViewportModeConstants(ViewportModeConstants {
                paint_curve_keymap: ViewportMode::PAINT_CURVE_KEYMAP.to_owned(),
                uv_editor_host: ViewportMode::UV_EDITOR_HOST.to_owned(),
                uv_editor: ViewportMode::UV_EDITOR.to_owned(),
            })
        }
        ScreenLayoutEditorRequest::ViewportModeId { viewport_mode } => {
            ScreenLayoutEditorReply::ViewportModeId(viewport_mode.id().to_owned())
        }
        ScreenLayoutEditorRequest::ViewportModeEngineMode { viewport_mode } => {
            ScreenLayoutEditorReply::ViewportModeEngineMode(viewport_mode.engine_mode().to_owned())
        }
        ScreenLayoutEditorRequest::ViewportModeInit { engine_mode } => {
            ScreenLayoutEditorReply::ViewportModeInit(ViewportMode::from_engine_mode(&engine_mode))
        }
        ScreenLayoutEditorRequest::ViewportModeKeymaps { viewport_mode, of } => {
            ScreenLayoutEditorReply::ViewportModeKeymaps(viewport_mode.keymaps_of(&of))
        }
        ScreenLayoutEditorRequest::ViewportModeKeymapsEditing { viewport_mode, of, editing } => {
            ScreenLayoutEditorReply::ViewportModeKeymapsEditing(viewport_mode.keymaps_of_editing(&of, editing))
        }
        ScreenLayoutEditorRequest::ViewportModeKeymap { viewport_mode } => {
            ScreenLayoutEditorReply::ViewportModeKeymap(viewport_mode.keymap().to_owned())
        }
        ScreenLayoutEditorRequest::ViewportModeMenus { viewport_mode } => {
            ScreenLayoutEditorReply::ViewportModeMenus(owned_menus(viewport_mode.menus()))
        }
        ScreenLayoutEditorRequest::ViewportModeMenusEditing { viewport_mode, editing } => {
            ScreenLayoutEditorReply::ViewportModeMenusEditing(owned_menus(viewport_mode.menus_editing(editing)))
        }
        ScreenLayoutEditorRequest::ViewportModeContextMenu { viewport_mode } => {
            ScreenLayoutEditorReply::ViewportModeContextMenu(viewport_mode.context_menu().map(str::to_owned))
        }
        ScreenLayoutEditorRequest::ViewportModeTools { viewport_mode } => {
            ScreenLayoutEditorReply::ViewportModeTools(viewport_mode.tools())
        }
        ScreenLayoutEditorRequest::ViewportModeToolsEditing { viewport_mode, editing } => {
            ScreenLayoutEditorReply::ViewportModeToolsEditing(viewport_mode.tools_editing(editing))
        }
        ScreenLayoutEditorRequest::ViewportModeHeaderControls { viewport_mode } => {
            ScreenLayoutEditorReply::ViewportModeHeaderControls(viewport_mode.header_controls())
        }
        ScreenLayoutEditorRequest::ViewportModeToolPanelsKey { viewport_mode } => {
            ScreenLayoutEditorReply::ViewportModeToolPanelsKey(viewport_mode.tool_panels_key().to_owned())
        }
        ScreenLayoutEditorRequest::ViewportModeUsesBrushes { viewport_mode } => {
            ScreenLayoutEditorReply::ViewportModeUsesBrushes(viewport_mode.uses_brushes())
        }
        ScreenLayoutEditorRequest::ViewportModeAssetShelf { viewport_mode } => {
            ScreenLayoutEditorReply::ViewportModeAssetShelf(viewport_mode.asset_shelf())
        }
        ScreenLayoutEditorRequest::EditedDataConstants => {
            ScreenLayoutEditorReply::EditedDataConstants(EditedDataConstants {
                point_cloud_keymap: EditedData::POINT_CLOUD_KEYMAP.to_owned(),
                curve_keymap: EditedData::CURVE_KEYMAP.to_owned(),
                lattice_keymap: EditedData::LATTICE_KEYMAP.to_owned(),
                metaball_keymap: EditedData::METABALL_KEYMAP.to_owned(),
                text_keymap: EditedData::TEXT_KEYMAP.to_owned(),
                hair_curves_keymap: EditedData::HAIR_CURVES_KEYMAP.to_owned(),
                armature_keymap: EditedData::ARMATURE_KEYMAP.to_owned(),
            })
        }
        ScreenLayoutEditorRequest::EditorHeaderControlIsLive { editor_header_control } => {
            ScreenLayoutEditorReply::EditorHeaderControlIsLive(editor_header_control.is_live())
        }
        ScreenLayoutEditorRequest::EditorHeaderControlArrives { editor_header_control } => {
            ScreenLayoutEditorReply::EditorHeaderControlArrives(editor_header_control.arrives().map(str::to_owned))
        }
        ScreenLayoutEditorRequest::ToolMemberIsWired { tool_member } => {
            ScreenLayoutEditorReply::ToolMemberIsWired(tool_member.is_wired())
        }
        ScreenLayoutEditorRequest::ToolMemberIdname { tool_member, viewport_mode } => {
            ScreenLayoutEditorReply::ToolMemberIdname(tool_member.idname(viewport_mode.as_deref()))
        }
        ScreenLayoutEditorRequest::ToolbarPopupKeysAssign { members, active_keymaps } => {
            let active: HashSet<String> = active_keymaps.into_iter().collect();

            ScreenLayoutEditorReply::ToolbarPopupKeysAssign(HeldKeymap::read(|keymap| {
                ToolbarPopupKeys::assign(&members, &active, keymap)
            }))
        }
        ScreenLayoutEditorRequest::ToolbarPopupKeysTooltipLines { member, group, popup_key, active_keymaps } => {
            let active: HashSet<String> = active_keymaps.into_iter().collect();

            ScreenLayoutEditorReply::ToolbarPopupKeysTooltipLines(HeldKeymap::read(|keymap| {
                ToolbarPopupKeys::tooltip_lines(&member, &group, popup_key.as_ref(), &active, keymap)
            }))
        }
        ScreenLayoutEditorRequest::EditorToolInit { title, icon, arrives, before, variants } => {
            ScreenLayoutEditorReply::EditorToolInit(EditorTool::new(
                &title,
                &icon,
                arrives.as_deref(),
                before,
                variants,
            ))
        }
        ScreenLayoutEditorRequest::EditorToolTitle { editor_tool } => {
            ScreenLayoutEditorReply::EditorToolTitle(editor_tool.title().to_owned())
        }
        ScreenLayoutEditorRequest::EditorToolArrives { editor_tool } => {
            ScreenLayoutEditorReply::EditorToolArrives(editor_tool.arrives().map(str::to_owned))
        }
        ScreenLayoutEditorRequest::EditorToolIsWired { editor_tool } => {
            ScreenLayoutEditorReply::EditorToolIsWired(editor_tool.is_wired())
        }
        ScreenLayoutEditorRequest::EditorToolShown { editor_tool, active_title, last_used } => {
            ScreenLayoutEditorReply::EditorToolShown(editor_tool.shown(active_title.as_deref(), last_used.as_deref()))
        }
        ScreenLayoutEditorRequest::EditorToolCycled { editor_tool, active_title, last_used } => {
            ScreenLayoutEditorReply::EditorToolCycled(editor_tool.cycled(active_title.as_deref(), last_used.as_deref()))
        }
        ScreenLayoutEditorRequest::EditorToolWiredSelectBox => {
            ScreenLayoutEditorReply::EditorToolWiredSelectBox(EditorTool::wired_select_box())
        }
        ScreenLayoutEditorRequest::EditorToolTransformTools => {
            ScreenLayoutEditorReply::EditorToolTransformTools(EditorTool::transform_tools())
        }
        ScreenLayoutEditorRequest::EditorToolAnnotate { arrives } => {
            ScreenLayoutEditorReply::EditorToolAnnotate(EditorTool::annotate(&arrives))
        }
        ScreenLayoutEditorRequest::EditorToolAddCube { arrives } => {
            ScreenLayoutEditorReply::EditorToolAddCube(EditorTool::add_cube(arrives.as_deref()))
        }
        ScreenLayoutEditorRequest::EditMeshToolsConstants => {
            ScreenLayoutEditorReply::EditMeshToolsConstants(EditMeshToolsConstants {
                edit_mesh_keymap: EditMeshTools::EDIT_MESH_KEYMAP.to_owned(),
                tool_keymap_prefix: EditMeshTools::TOOL_KEYMAP_PREFIX.to_owned(),
                edit_mesh_keymap_prefix: EditMeshTools::EDIT_MESH_KEYMAP_PREFIX.to_owned(),
                shared_keymap_tools: owned_texts(&EditMeshTools::SHARED_KEYMAP_TOOLS),
                left_mouse: EditMeshTools::LEFT_MOUSE.to_owned(),
                release_confirm_property: EditMeshTools::RELEASE_CONFIRM_PROPERTY.to_owned(),
                pointer_modifiers: EditMeshTools::POINTER_MODIFIERS,
                press: EditMeshTools::PRESS.to_owned(),
                click_drag: EditMeshTools::CLICK_DRAG.to_owned(),
                click: EditMeshTools::CLICK.to_owned(),
                double_click: EditMeshTools::DOUBLE_CLICK.to_owned(),
                pose_keymap_names: owned_texts(&EditMeshTools::POSE_KEYMAP_NAMES),
            })
        }
        ScreenLayoutEditorRequest::EditMeshToolsGroups => {
            ScreenLayoutEditorReply::EditMeshToolsGroups(EditMeshTools::groups().to_vec())
        }
        ScreenLayoutEditorRequest::EditMeshToolsMeshTools => {
            ScreenLayoutEditorReply::EditMeshToolsMeshTools(EditMeshTools::mesh_tools())
        }
        ScreenLayoutEditorRequest::EditMeshToolsPointerRow {
            of_tool,
            event_value,
            modifiers,
            direction,
            editing_armature,
        } => ScreenLayoutEditorReply::EditMeshToolsPointerRow(HeldKeymap::read(|held| {
            EditMeshTools::pointer_row_of_tool(held, &of_tool, &event_value, modifiers, direction, editing_armature)
        })),
        ScreenLayoutEditorRequest::EditMeshToolsPointerRowIn { in_keymap, event_value, modifiers, direction } => {
            ScreenLayoutEditorReply::EditMeshToolsPointerRowIn(HeldKeymap::read(|held| {
                EditMeshTools::pointer_row_in(held, &in_keymap, &event_value, modifiers, direction)
            }))
        }
        ScreenLayoutEditorRequest::EditMeshToolsModeDragRow { modifiers } => {
            ScreenLayoutEditorReply::EditMeshToolsModeDragRow(HeldKeymap::read(|held| {
                EditMeshTools::mode_drag_row(held, modifiers)
            }))
        }
        ScreenLayoutEditorRequest::EditMeshToolsOperation { of } => {
            ScreenLayoutEditorReply::EditMeshToolsOperation(EditMeshTools::operation_of(&of))
        }
        ScreenLayoutEditorRequest::EditMeshToolsConfirmsOnRelease { row } => {
            ScreenLayoutEditorReply::EditMeshToolsConfirmsOnRelease(EditMeshTools::confirms_on_release(&row))
        }
        ScreenLayoutEditorRequest::EditCurveToolsCurveTools => {
            ScreenLayoutEditorReply::EditCurveToolsCurveTools(EditCurveTools::curve_tools())
        }
        ScreenLayoutEditorRequest::EditCurveToolsKeymap { of_tool } => {
            ScreenLayoutEditorReply::EditCurveToolsKeymap(EditCurveTools::keymap_of_tool(&of_tool))
        }
        ScreenLayoutEditorRequest::ArmatureToolsEditGroups => {
            ScreenLayoutEditorReply::ArmatureToolsEditGroups(ArmatureTools::edit_groups())
        }
        ScreenLayoutEditorRequest::ArmatureToolsPoseGroup => {
            ScreenLayoutEditorReply::ArmatureToolsPoseGroup(ArmatureTools::pose_group())
        }
        ScreenLayoutEditorRequest::ObjectModeToolsGroups => {
            ScreenLayoutEditorReply::ObjectModeToolsGroups(ObjectModeTools::groups().to_vec())
        }
        ScreenLayoutEditorRequest::ObjectModeToolsPick { tool_title, modes } => {
            ScreenLayoutEditorReply::ObjectModeToolsPick(ObjectModeTools::pick(&tool_title, modes))
        }
        ScreenLayoutEditorRequest::ObjectModeToolsActiveTitle { in_mode, titles } => {
            ScreenLayoutEditorReply::ObjectModeToolsActiveTitle(ObjectModeTools::active_title(in_mode, &titles))
        }
        ScreenLayoutEditorRequest::ObjectModeToolsIcon { active_title } => {
            ScreenLayoutEditorReply::ObjectModeToolsIcon(ObjectModeTools::icon(&active_title))
        }
        ScreenLayoutEditorRequest::DragDirectionOf { drag_x, drag_y_down } => {
            ScreenLayoutEditorReply::DragDirectionOf(DragDirection::of_drag(drag_x, drag_y_down))
        }
        ScreenLayoutEditorRequest::EditorFamilyTitle { editor_family } => {
            ScreenLayoutEditorReply::EditorFamilyTitle(editor_family.title().to_owned())
        }
        ScreenLayoutEditorRequest::EditorFamilyIcon { editor_family } => {
            ScreenLayoutEditorReply::EditorFamilyIcon(editor_family.icon().to_owned())
        }
    }
}
