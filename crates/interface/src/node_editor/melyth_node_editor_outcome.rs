use crate::hit_path::pressed_operation::PressedOperation;
use crate::node_editor::node_editor_snapshot::{GeometryNodesContext, TextureTreeKind};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_screen_values::node_editor_tools::ShaderTreeKind;

#[derive(Clone, Debug, PartialEq)]
pub enum NodeEditorAreaRequest {
    ShowTree(Option<u64>),
    EnterGroup { group: u64, node: i32 },
    ExitGroup,
    TogglePin,
    OpenMenu(String),
    RunAppOperator(PressedOperation),
    SetShaderKind(ShaderTreeKind),
    SetTextureKind(TextureTreeKind),
    SetGeometryContext(GeometryNodesContext),
    MoveBackdrop { zoom: f32, offset: [f32; 2] },
    ShowReadout(String),
    AnimateInsertOffset(Vec<(i32, f32)>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum NodeEditorOutcome {
    Applied(bool),
    Area(NodeEditorAreaRequest),
}

pub fn applied_outcome(flag: bool) -> NodeEditorOutcome {
    NodeEditorOutcome::Applied(flag)
}

pub fn reference_id(shown: &ShownValue) -> Option<u64> {
    match shown {
        ShownValue::Choice(identifier) => identifier.parse().ok(),
        _ => None,
    }
}
