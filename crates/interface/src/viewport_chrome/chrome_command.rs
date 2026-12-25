use crate::hit_path::menu_ids::MENU_ACTION_PREFIX;
use crate::hit_path::menu_ids::TOOL_GROUP_MENU_ID;
use crate::viewport_chrome::chrome_mode::{ChromeMode, MeshSelectKind};
use crate::viewport_chrome::l16_animation_row::L16AnimationRow;
use crate::viewport_chrome::l16_form_command::L16FormCommand;
use crate::viewport_chrome::setting_path::SettingChange;
use crate::viewport_chrome::sidebar_tab::SidebarTab;
use crate::viewport_chrome::viewport_popup_kind::ViewportPopup;
use crate::viewport_chrome::viewport_shading::ViewportShading;
use melyth_action_values::operator_connection::OperatorId;
use melyth_interface_draw::area_drag::AreaDrag;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_screen_values::effort_dial::EffortDial;
use melyth_screen_values::l16_ui_tools::L16ViewportTool;

pub const TOOL_PREFIX: &str = "tool.";
pub const HELD_ACTION_PREFIX: &str = "held_action:";
pub const MESH_SELECT_PREFIX: &str = "mesh.select_mode:";
pub const TEXTURE_PAINT_SLOT_PREFIX: &str = "paint.add_texture_paint_slot:";
pub const DYNAMIC_TOPOLOGY_TOGGLE_ID: &str = OperatorId::SCULPT_DYNAMIC_TOPOLOGY_TOGGLE.idname();
pub const MASK_FROM_MESH_BOUNDARY_ID: &str = "sculpt.mask_from_boundary.scene";
pub const MASK_FROM_FACE_SETS_BOUNDARY_ID: &str = "sculpt.mask_from_boundary.face_sets.scene";
pub const MASK_FROM_CAVITY_ID: &str = "sculpt.mask_from_cavity.scene";
pub const WEIGHT_COMMAND_PREFIX: &str = "paint.weight_command:";
pub const FLIP_SETTING_PREFIX: &str = "flip_setting:";
pub const MODE_PREFIX: &str = "mode.";
pub const SHADING_PREFIX: &str = "shading.";
pub const OVERLAYS_TOGGLE_ID: &str = "overlays.toggle";
pub const GIZMOS_TOGGLE_ID: &str = "gizmos.toggle";
pub const XRAY_TOGGLE_ID: &str = "xray.toggle";
pub const GREASE_PENCIL_EDIT_LINES_TOGGLE_ID: &str = "overlay.use_gpencil_edit_lines.toggle";
pub const GREASE_PENCIL_MULTIEDIT_LINES_TOGGLE_ID: &str = "overlay.use_gpencil_multiedit_line_only.toggle";
pub const ZOOM_ID: &str = OperatorId::VIEW3D_ZOOM.idname();
pub const PAN_ID: &str = OperatorId::VIEW3D_MOVE.idname();
pub const CAMERA_VIEW_ID: &str = OperatorId::VIEW3D_VIEW_CAMERA.idname();
pub const PROJECTION_ID: &str = OperatorId::VIEW3D_VIEW_PERSPORTHO.idname();
pub const CAMERA_LOCK_ID: &str = "view3d.lock_camera";
pub const ORBIT_PREFIX: &str = "viewport.orbit:";
pub const LOOK_ALONG_PREFIX: &str = "viewport.look_along:";
pub const NAVIGATION_DRAG_PREFIX: &str = "viewport.navigation_drag:";
pub const SIDEBAR_TOGGLE_ID: &str = "viewport_local.sidebar_toggle";
pub const ORBIT_DRAG_ID: &str = "viewport.orbit";
pub const OPENER_SEPARATOR: char = '@';
pub const QUAD_CENTRE_DRAG_ID: &str = "viewport.quad_centre";
pub const POSE_FRAME_DRAG_ID: &str = "l16.pose_frame.draw";
pub const L16_TOOL_PREFIX: &str = "l16.tool:";
pub const POSE_FRAME_FLIP_PREFIX: &str = "l16.pose_frame.flip_at:";
pub const POSE_FRAME_SOLVE_ID: &str = "l16.pose_frame.solve";
pub const POSE_FRAME_CLEAR_ID: &str = "l16.pose_frame.clear";
pub const MERGE_TWO_SUNS_ID: &str = "l16.sun_rig.merge";
pub const PREVIEW_SIMILAR_ID: &str = "l16.similar_shapes.preview";
pub const SURFACE_CHECK_RUN_ID: &str = "l16.surface_check.run";
pub const SURFACE_CHECK_CLEAR_ID: &str = "l16.surface_check.clear";
pub const SURFACE_FIX_PREFIX: &str = "l16.surface_check.fix:";
pub const SIMILAR_REPLACE_ID: &str = "l16.similar_shapes.replace";
pub const SURFACE_THRESHOLD_STEP_PREFIX: &str = "l16.surface_check.threshold:";
pub const SURFACE_ASYMMETRY_TOGGLE_ID: &str = "l16.surface_check.asymmetry";
pub const TRACKPAD_DRIVES_CYCLE_ID: &str = "l16.trackpad.drives";
pub const LOFT_EXPONENT_STEP_PREFIX: &str = "l16.loft.exponent.";
pub const MOTION_LIBRARY_TOGGLE_ID: &str = "l16.motion_library.toggle";
pub const MOTION_CLIP_SELECT_PREFIX: &str = "l16.motion_library.select:";
pub const MOTION_CLIP_IMPORT_ID: &str = "l16.motion_library.import";
pub const MOTION_CLIP_APPLY_ID: &str = "l16.motion_library.apply";
pub const MOTION_CLIP_REMOVE_ID: &str = "l16.motion_library.remove";
pub const ANIMATION_PANEL_TOGGLE_ID: &str = "l16.animation_panel.toggle";
pub const ANIMATION_CHECK_RUN_ID: &str = "l16.animation_panel.check";
pub const ANIMATION_CHECK_FIX_ID: &str = "l16.animation_panel.fix";
pub const EFFORT_DIAL_STEP_PREFIX: &str = "l16.animation_panel.effort:";
pub const OVERDRAWN_FIND_ID: &str = "l16.overdrawn_strokes.find";
pub const OVERDRAWN_MERGE_ID: &str = "l16.overdrawn_strokes.merge";
pub const READABLE_VIEW_TURN_ID: &str = "l16.readable_view.turn";
pub const READABLE_VIEW_CAMERA_ID: &str = "l16.readable_view.camera";
pub const L16_ANIMATION_ROW_PREFIX: &str = "l16.animation_row:";
pub const L16_FORM_PREFIX: &str = "l16.form:";
pub const TOOL_STROKE_DRAG_ID: &str = "l16.tool_stroke.draw";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GesturePhase {
    Begin,
    Move,
    End,
}

impl GesturePhase {
    pub const ALL: [Self; 3] = [Self::Begin, Self::Move, Self::End];

    pub fn identifier(self) -> &'static str {
        match self {
            Self::Begin => "begin",
            Self::Move => "move",
            Self::End => "end",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavigationCommand {
    Zoom,
    Pan,
    CameraView,
    Projection,
    CameraLock,
}

impl NavigationCommand {
    pub const ALL: [Self; 5] = [Self::Zoom, Self::Pan, Self::CameraView, Self::Projection, Self::CameraLock];

    pub fn operator_id(self) -> &'static str {
        match self {
            Self::Zoom => ZOOM_ID,
            Self::Pan => PAN_ID,
            Self::CameraView => CAMERA_VIEW_ID,
            Self::Projection => PROJECTION_ID,
            Self::CameraLock => CAMERA_LOCK_ID,
        }
    }

    pub fn navigates_by_drag(self) -> bool {
        matches!(self, Self::Zoom | Self::Pan)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChromeDragKind {
    Orbit,
    QuadCentre,
    DrawPoseFrame,
    DrawToolStroke,
    Navigate { navigation: NavigationCommand },
}

impl ChromeDragKind {
    pub fn operator_id(self) -> &'static str {
        match self {
            Self::Orbit => ORBIT_DRAG_ID,
            Self::QuadCentre => QUAD_CENTRE_DRAG_ID,
            Self::DrawPoseFrame => POSE_FRAME_DRAG_ID,
            Self::DrawToolStroke => TOOL_STROKE_DRAG_ID,
            Self::Navigate { navigation } => navigation.operator_id(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChromeMenu {
    Popover(ViewportPopup),
    Named(String),
    Recorded(String),
}

impl ChromeMenu {
    pub fn id(&self) -> String {
        match self {
            ChromeMenu::Popover(popup) => format!("{MENU_ACTION_PREFIX}{}", popup.popup_id()),
            ChromeMenu::Named(menu) => menu.clone(),
            ChromeMenu::Recorded(menu) => format!("{MENU_ACTION_PREFIX}{menu}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ChromeCommand {
    OpenMenu { menu: ChromeMenu, options: Vec<ChoiceOption>, opener: Option<String> },
    OpenToolGroup { head: String, options: Vec<ChoiceOption> },
    PickGroupTool { head: String, title: String },
    Drag { gesture: ChromeDragKind },
    ActivateTool { title: String },
    SetMode { mode: ChromeMode },
    SetShading { shading: ViewportShading },
    ToggleOverlays,
    ToggleGizmos,
    ToggleXray,
    ToggleGreasePencilEditLines,
    ToggleGreasePencilMultieditLines,
    Navigate { navigation: NavigationCommand },
    ChangeSetting { change: SettingChange },
    FlipSetting { path: String },
    ApplyHeldAction { index: usize },
    SetMeshSelectMode { kind: MeshSelectKind, extend: bool, expand: bool },
    AddTexturePaintSlot { layer: String },
    ToggleDynamicTopology,
    MaskFromBoundary { face_sets: bool },
    MaskFromCavity,
    RunWeightCommand { command: WeightCommand, group: Option<usize> },
    OrbitView { phase: GesturePhase, x_points: f32, y_points: f32 },
    LookAlong { axis_index: usize, positive: bool },
    DragNavigation { navigation: NavigationCommand, phase: GesturePhase, x_points: f32, y_points: f32 },
    EditProfile { drag: AreaDrag, adjusts_last_operation: bool },
    ToggleSidebar,
    ShowSidebarTab { tab: SidebarTab },
    SelectL16Tool { tool: L16ViewportTool },
    DrawPoseFrame { phase: GesturePhase, x_points: f32, y_points: f32 },
    FlipPoseJointAt { x_points: f32, y_points: f32 },
    SolvePoseFrame,
    ClearPoseFrame,
    MergeTwoSuns,
    RunSurfaceCheck,
    PreviewSimilarShapes,
    ClearSurfaceFindings,
    FixSurfaceMarker { id: u32 },
    ReplaceSimilarShapes,
    StepSurfaceThreshold { up: bool },
    ToggleSurfaceAsymmetry,
    CycleTrackpadDrives,
    StepLoftExponent { up: bool },
    ToggleMotionLibrary,
    SelectMotionClip { name: String },
    ImportMotionClip,
    ApplyMotionClip,
    RemoveMotionClip,
    ToggleAnimationPanel,
    RunAnimationPanelCheck,
    FixAnimationPanelFindings,
    StepEffortDial { dial: EffortDial, up: bool },
    FindOverdrawnStrokes,
    MergeOverdrawnGroups,
    TurnToReadableView,
    AimCameraAtReadableView,
    RunL16AnimationRow { row: L16AnimationRow },
    DrawToolStroke { phase: GesturePhase, x_points: f32, y_points: f32, held_shift: bool },
    RunL16Form { form: L16FormCommand },
}

impl ChromeCommand {
    pub fn select_mesh_mode(kind: MeshSelectKind, extend: bool, expand: bool) -> Self {
        Self::SetMeshSelectMode { kind, extend, expand }
    }

    pub fn operator_id(&self) -> String {
        match self {
            Self::OpenMenu { menu, opener: None, .. } => menu.id(),
            Self::OpenMenu { menu, opener: Some(opener), .. } => format!("{}{OPENER_SEPARATOR}{opener}", menu.id()),
            Self::OpenToolGroup { head, .. } => format!("{TOOL_GROUP_MENU_ID}.{head}"),
            Self::PickGroupTool { head, title } => format!("{TOOL_GROUP_MENU_ID}.{head}.{title}"),
            Self::Drag { gesture } => gesture.operator_id().to_owned(),
            Self::ActivateTool { title } => format!("{TOOL_PREFIX}{title}"),
            Self::SetMode { mode } => format!("{MODE_PREFIX}{}", mode.identifier()),
            Self::SetShading { shading } => format!("{SHADING_PREFIX}{}", shading.identifier()),
            Self::ToggleOverlays => OVERLAYS_TOGGLE_ID.to_owned(),
            Self::ToggleGizmos => GIZMOS_TOGGLE_ID.to_owned(),
            Self::ToggleXray => XRAY_TOGGLE_ID.to_owned(),
            Self::ToggleGreasePencilEditLines => GREASE_PENCIL_EDIT_LINES_TOGGLE_ID.to_owned(),
            Self::ToggleGreasePencilMultieditLines => GREASE_PENCIL_MULTIEDIT_LINES_TOGGLE_ID.to_owned(),
            Self::Navigate { navigation } => navigation.operator_id().to_owned(),
            Self::ChangeSetting { change } => change.operator_id(),
            Self::FlipSetting { path } => format!("{FLIP_SETTING_PREFIX}{path}"),
            Self::ApplyHeldAction { index } => format!("{HELD_ACTION_PREFIX}{index}"),
            Self::SetMeshSelectMode { kind, extend, expand } => {
                format!("{MESH_SELECT_PREFIX}{}:{extend}:{expand}", kind.identifier())
            }
            Self::AddTexturePaintSlot { layer } => format!("{TEXTURE_PAINT_SLOT_PREFIX}{layer}"),
            Self::ToggleDynamicTopology => DYNAMIC_TOPOLOGY_TOGGLE_ID.to_owned(),
            Self::MaskFromCavity => MASK_FROM_CAVITY_ID.to_owned(),
            Self::MaskFromBoundary { face_sets: true } => MASK_FROM_FACE_SETS_BOUNDARY_ID.to_owned(),
            Self::MaskFromBoundary { face_sets: false } => MASK_FROM_MESH_BOUNDARY_ID.to_owned(),
            Self::RunWeightCommand { command, group } => match group {
                Some(group) => format!("{WEIGHT_COMMAND_PREFIX}{}:{group}", command.identifier()),
                None => format!("{WEIGHT_COMMAND_PREFIX}{}", command.identifier()),
            },
            Self::OrbitView { phase, x_points, y_points } => {
                format!("{ORBIT_PREFIX}{}:{x_points}:{y_points}", phase.identifier())
            }
            Self::DragNavigation { navigation, phase, x_points, y_points } => format!(
                "{NAVIGATION_DRAG_PREFIX}{}:{}:{x_points}:{y_points}",
                navigation.operator_id(),
                phase.identifier()
            ),
            Self::EditProfile { drag, .. } => drag.operator_id(),
            Self::LookAlong { axis_index, positive } => {
                format!("{LOOK_ALONG_PREFIX}{axis_index}:{}", if *positive { "+" } else { "-" })
            }
            Self::ToggleSidebar => SIDEBAR_TOGGLE_ID.to_owned(),
            Self::ShowSidebarTab { tab } => tab.control_id(),
            Self::SelectL16Tool { tool } => format!("{L16_TOOL_PREFIX}{tool:?}"),
            Self::DrawPoseFrame { phase, x_points, y_points } => {
                format!("{POSE_FRAME_DRAG_ID}:{}:{x_points}:{y_points}", phase.identifier())
            }
            Self::FlipPoseJointAt { x_points, y_points } => format!("{POSE_FRAME_FLIP_PREFIX}{x_points}:{y_points}"),
            Self::SolvePoseFrame => POSE_FRAME_SOLVE_ID.to_owned(),
            Self::ClearPoseFrame => POSE_FRAME_CLEAR_ID.to_owned(),
            Self::MergeTwoSuns => MERGE_TWO_SUNS_ID.to_owned(),
            Self::RunSurfaceCheck => SURFACE_CHECK_RUN_ID.to_owned(),
            Self::PreviewSimilarShapes => PREVIEW_SIMILAR_ID.to_owned(),
            Self::ClearSurfaceFindings => SURFACE_CHECK_CLEAR_ID.to_owned(),
            Self::FixSurfaceMarker { id } => format!("{SURFACE_FIX_PREFIX}{id}"),
            Self::ReplaceSimilarShapes => SIMILAR_REPLACE_ID.to_owned(),
            Self::StepSurfaceThreshold { up } => {
                format!("{SURFACE_THRESHOLD_STEP_PREFIX}{}", if *up { "up" } else { "down" })
            }
            Self::ToggleSurfaceAsymmetry => SURFACE_ASYMMETRY_TOGGLE_ID.to_owned(),
            Self::CycleTrackpadDrives => TRACKPAD_DRIVES_CYCLE_ID.to_owned(),
            Self::StepLoftExponent { up } => format!("{LOFT_EXPONENT_STEP_PREFIX}{}", if *up { "up" } else { "down" }),
            Self::ToggleMotionLibrary => MOTION_LIBRARY_TOGGLE_ID.to_owned(),
            Self::SelectMotionClip { name } => format!("{MOTION_CLIP_SELECT_PREFIX}{name}"),
            Self::ImportMotionClip => MOTION_CLIP_IMPORT_ID.to_owned(),
            Self::ApplyMotionClip => MOTION_CLIP_APPLY_ID.to_owned(),
            Self::RemoveMotionClip => MOTION_CLIP_REMOVE_ID.to_owned(),
            Self::ToggleAnimationPanel => ANIMATION_PANEL_TOGGLE_ID.to_owned(),
            Self::RunAnimationPanelCheck => ANIMATION_CHECK_RUN_ID.to_owned(),
            Self::FixAnimationPanelFindings => ANIMATION_CHECK_FIX_ID.to_owned(),
            Self::FindOverdrawnStrokes => OVERDRAWN_FIND_ID.to_owned(),
            Self::MergeOverdrawnGroups => OVERDRAWN_MERGE_ID.to_owned(),
            Self::TurnToReadableView => READABLE_VIEW_TURN_ID.to_owned(),
            Self::AimCameraAtReadableView => READABLE_VIEW_CAMERA_ID.to_owned(),
            Self::RunL16AnimationRow { row } => format!("{L16_ANIMATION_ROW_PREFIX}{}", row.identifier()),
            Self::DrawToolStroke { phase, x_points, y_points, held_shift } => {
                format!("{TOOL_STROKE_DRAG_ID}:{}:{x_points}:{y_points}:{held_shift}", phase.identifier())
            }
            Self::RunL16Form { form } => format!("{L16_FORM_PREFIX}{}", form.identifier()),
            Self::StepEffortDial { dial, up } => {
                format!("{EFFORT_DIAL_STEP_PREFIX}{}:{}", dial.identifier(), if *up { "up" } else { "down" })
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeightCommand {
    PasteVertexWeight,
    DeleteVertexWeight,
    SetActiveWeightGroup,
    CopyActiveVertexWeights,
    NormalizeActiveVertex,
}

impl WeightCommand {
    pub const ALL: [Self; 5] = [
        Self::PasteVertexWeight,
        Self::DeleteVertexWeight,
        Self::SetActiveWeightGroup,
        Self::CopyActiveVertexWeights,
        Self::NormalizeActiveVertex,
    ];

    pub fn identifier(self) -> &'static str {
        match self {
            Self::PasteVertexWeight => "paste_vertex_weight",
            Self::DeleteVertexWeight => "delete_vertex_weight",
            Self::SetActiveWeightGroup => "set_active_weight_group",
            Self::CopyActiveVertexWeights => "copy_active_vertex_weights",
            Self::NormalizeActiveVertex => "normalize_active_vertex",
        }
    }
}
