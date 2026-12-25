use crate::layout::region_frame::RegionType;
use crate::screen::area_family::AreaFamily;
use crate::screen::melyth_screen_tree::screen_editor_of_kind;
use crate::screen::screen_area_tree::ScreenEditor;
use crate::timeline::timeline_operators::TimelineOperation;
use crate::view_state::screen_entry::ScreenEntry;
use crate::viewport_chrome::chrome_command::ChromeCommand;
use crate::viewport_chrome::setting_path::{
    PROPORTIONAL_ELEMENTS_SETTING_PATH, PROPORTIONAL_OBJECTS_SETTING_PATH, SNAP_SETTING_PATH,
};
use melyth_action_values::io::export::property::PropertyPath;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::rigging::property_steps::PropertyStep;
use melyth_actions::data::DataAction;
use melyth_actions::keymap::bound_operation::BoundOperation;
use melyth_actions::operator_ids::Action;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_operators::viewport_operators::paint_masks::paint_mask_mesh_path;
use melyth_screen_values::screen_layout::editor_kind::EditorKind;
use melyth_screen_values::screen_layout::object_mode_tools::ObjectModeTools;
use melyth_screen_values::workspace::space_type_cycling::SpaceTypeCycling;
use std::collections::HashMap;
use std::sync::LazyLock;

pub const TOOL_SETTINGS_PATH: &str = "scene.tool_settings.";

const SELECT_TOOL_CYCLE_ROW: &str = "wm.tool_set_by_id.cycle.builtin.select_box";

pub const MESH_PAINT_MASKS: [ChoiceWord; 2] = [ChoiceWord::UsePaintMask, ChoiceWord::UsePaintMaskVertex];

pub enum KeymapRun {
    Ran,
    ShowNextWorkspace { backwards: bool },
    ToggleEditMode,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ScreenKeymapPress {
    ShowNextWorkspace { backwards: bool },
    ToggleEditMode,
    Timeline(TimelineOperation),
    Region(RegionType),
    Chrome(ChromeCommand),
    CycleSpace(Vec<EditorKind>),
    CycleTool(&'static [&'static str]),
}

fn timeline_bindings() -> [(BoundOperation, TimelineOperation); 8] {
    [
        (BoundOperation::of_operator(OperatorId::SCREEN_ANIMATION_PLAY), TimelineOperation::Play),
        (
            BoundOperation::of_words(OperatorId::SCREEN_ANIMATION_PLAY, &[ChoiceWord::Reverse]),
            TimelineOperation::PlayReverse,
        ),
        (BoundOperation::of_operator(OperatorId::SCREEN_FRAME_JUMP), TimelineOperation::JumpToStart),
        (BoundOperation::of_words(OperatorId::SCREEN_FRAME_JUMP, &[ChoiceWord::End]), TimelineOperation::JumpToEnd),
        (BoundOperation::of_operator(OperatorId::SCREEN_KEYFRAME_JUMP), TimelineOperation::JumpToNextKey),
        (
            BoundOperation::of_words(OperatorId::SCREEN_KEYFRAME_JUMP, &[ChoiceWord::NoNext]),
            TimelineOperation::JumpToPreviousKey,
        ),
        (BoundOperation::of_operator(OperatorId::SCREEN_TIME_JUMP), TimelineOperation::TimeJumpForward),
        (
            BoundOperation::of_words(OperatorId::SCREEN_TIME_JUMP, &[ChoiceWord::Backward]),
            TimelineOperation::TimeJumpBackward,
        ),
    ]
}

fn chrome_bindings() -> [BoundOperation; 8] {
    [
        BoundOperation::Property { field: ChoiceWord::ShowOverlays },
        BoundOperation::Property { field: ChoiceWord::ShowGizmo },
        BoundOperation::Property { field: ChoiceWord::UseGpencilEditLines },
        BoundOperation::Property { field: ChoiceWord::UseGpencilMultieditLineOnly },
        BoundOperation::of_operator(OperatorId::VIEW3D_TOGGLE_XRAY),
        BoundOperation::Property { field: ChoiceWord::UseSnap },
        BoundOperation::Property { field: ChoiceWord::UseProportionalEdit },
        BoundOperation::Property { field: ChoiceWord::UseProportionalEditObjects },
    ]
}

static PRESSED_BINDING_INDEX: LazyLock<HashMap<BoundOperation, ScreenKeymapPress>> = LazyLock::new(|| {
    let mut index = HashMap::new();

    index.insert(
        BoundOperation::of_operator(OperatorId::SCREEN_WORKSPACE_CYCLE),
        ScreenKeymapPress::ShowNextWorkspace { backwards: false },
    );
    index.insert(
        BoundOperation::of_words(OperatorId::SCREEN_WORKSPACE_CYCLE, &[ChoiceWord::Prev]),
        ScreenKeymapPress::ShowNextWorkspace { backwards: true },
    );
    index.insert(
        BoundOperation::of_words(OperatorId::OBJECT_MODE_SET, &[ChoiceWord::Edit, ChoiceWord::Toggle]),
        ScreenKeymapPress::ToggleEditMode,
    );
    for region in RegionType::ALL {
        if let Some(field) = region.show_flag() {
            index.insert(BoundOperation::Property { field }, ScreenKeymapPress::Region(region));
        }
    }

    for (binding, id) in timeline_bindings() {
        index.insert(binding, ScreenKeymapPress::Timeline(id));
    }

    for binding in chrome_bindings() {
        if let Some(command) = chrome_operator_of_binding(&binding) {
            index.insert(binding, ScreenKeymapPress::Chrome(command));
        }
    }

    if let Some(binding) = BoundOperation::parse_bound_operation(SELECT_TOOL_CYCLE_ROW) {
        index.insert(binding, ScreenKeymapPress::CycleTool(&ObjectModeTools::SELECT_TOOL_TITLES));
    }

    for (space, kinds) in SpaceTypeCycling::spaces() {
        let choice = OperatorChoice::parse_choice(space);
        let binding = BoundOperation::Operator { operator: OperatorId::SCREEN_SPACE_TYPE_SET_OR_CYCLE, choice };

        index.insert(binding, ScreenKeymapPress::CycleSpace(kinds));
    }

    index
});

const VIEW_2D_OPERATORS: [OperatorId; 14] = [
    OperatorId::VIEW2D_EDGE_PAN,
    OperatorId::VIEW2D_NDOF,
    OperatorId::VIEW2D_PAN,
    OperatorId::VIEW2D_RESET,
    OperatorId::VIEW2D_SCROLL_DOWN,
    OperatorId::VIEW2D_SCROLL_LEFT,
    OperatorId::VIEW2D_SCROLL_RIGHT,
    OperatorId::VIEW2D_SCROLL_UP,
    OperatorId::VIEW2D_SCROLLER_ACTIVATE,
    OperatorId::VIEW2D_SMOOTHVIEW,
    OperatorId::VIEW2D_ZOOM,
    OperatorId::VIEW2D_ZOOM_BORDER,
    OperatorId::VIEW2D_ZOOM_IN,
    OperatorId::VIEW2D_ZOOM_OUT,
];

pub fn prepare_keymap_runs() {
    LazyLock::force(&PRESSED_BINDING_INDEX);
}

pub fn pressed_binding_of(bound: &BoundOperation) -> Option<ScreenKeymapPress> {
    PRESSED_BINDING_INDEX.get(bound).cloned()
}

pub fn timeline_operator_of_binding(bound: &BoundOperation) -> Option<TimelineOperation> {
    timeline_bindings().into_iter().find_map(|(binding, id)| (binding == *bound).then_some(id))
}

pub fn chrome_operator_of_binding(bound: &BoundOperation) -> Option<ChromeCommand> {
    let flipped = |path: &str| ChromeCommand::FlipSetting { path: path.to_owned() };

    match bound {
        BoundOperation::Property { field: ChoiceWord::ShowOverlays } => Some(ChromeCommand::ToggleOverlays),
        BoundOperation::Property { field: ChoiceWord::ShowGizmo } => Some(ChromeCommand::ToggleGizmos),
        BoundOperation::Property { field: ChoiceWord::UseGpencilEditLines } => {
            Some(ChromeCommand::ToggleGreasePencilEditLines)
        }
        BoundOperation::Property { field: ChoiceWord::UseGpencilMultieditLineOnly } => {
            Some(ChromeCommand::ToggleGreasePencilMultieditLines)
        }
        BoundOperation::Operator { operator: OperatorId::VIEW3D_TOGGLE_XRAY, choice } if choice.is_empty() => {
            Some(ChromeCommand::ToggleXray)
        }
        BoundOperation::Property { field: ChoiceWord::UseSnap } => Some(flipped(SNAP_SETTING_PATH)),
        BoundOperation::Property { field: ChoiceWord::UseProportionalEdit } => {
            Some(flipped(PROPORTIONAL_ELEMENTS_SETTING_PATH))
        }
        BoundOperation::Property { field: ChoiceWord::UseProportionalEditObjects } => {
            Some(flipped(PROPORTIONAL_OBJECTS_SETTING_PATH))
        }
        _ => None,
    }
}

pub fn cycled_space_of_binding(bound: &BoundOperation) -> Option<Vec<EditorKind>> {
    match pressed_binding_of(bound)? {
        ScreenKeymapPress::CycleSpace(kinds) => Some(kinds),
        _ => None,
    }
}

pub fn cycled_tool_title(group: &[&'static str], active: Option<&str>) -> Option<&'static str> {
    let head = group.first()?;
    let place = active.and_then(|title| group.iter().position(|member| *member == title));

    match place {
        Some(index) => group.get((index + 1) % group.len()).copied(),
        None => Some(head),
    }
}

pub fn binding_polls_over(bound: &BoundOperation, family: Option<AreaFamily>) -> bool {
    family != Some(AreaFamily::Viewport)
        || !bound.operator().is_some_and(|operator| VIEW_2D_OPERATORS.contains(&operator))
}

pub fn cycled_editor_shown(entry: &mut ScreenEntry, area_id: i64, kinds: &[EditorKind]) -> bool {
    let shown = entry.screen.area_editor(area_id).cloned();
    let editors: Vec<ScreenEditor> = kinds.iter().copied().filter_map(screen_editor_of_kind).collect();
    let exact = shown.as_ref().and_then(|editor| editors.iter().position(|named| named == editor));
    let same_family =
        shown.as_ref().and_then(|editor| editors.iter().position(|named| named.family() == editor.family()));

    let wanted = match (exact, same_family) {
        (Some(index), _) => editors[(index + 1) % editors.len()].clone(),
        (None, Some(_)) => return false,
        (None, None) => match editors.first() {
            Some(first) => first.clone(),
            None => return false,
        },
    };

    entry.screen.show_editor_in_area(area_id, &wanted)
}

pub fn tool_setting_toggle(engine: &EngineSnapshot, bound: &BoundOperation) -> Option<Action> {
    let BoundOperation::Property { field } = bound else { return None };

    let text = match MESH_PAINT_MASKS.contains(field) {
        true => {
            let project = engine.project();
            let active_mesh = project.active_part().and_then(|part| project.mesh_of(part));

            format!("{}.{}", paint_mask_mesh_path(active_mesh.map(|mesh| mesh.name.as_str()))?, field.name())
        }
        false => format!("{TOOL_SETTINGS_PATH}{}", field.name()),
    };
    let path = PropertyPath::parse(&text).ok()?;

    Some(Action::Data(DataAction::StepProperty { path, step: PropertyStep::ToggleBoolean }))
}
