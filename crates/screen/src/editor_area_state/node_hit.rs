use melyth_actions::node_operations::operations::SocketRef;
use melyth_action_values::node_editor::node_drawing::NodeDrawingRow;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum NodeHit {
    #[default]
    None,
    Node {
        node: i32,
    },
    Header {
        node: i32,
    },
    CollapseToggle {
        node: i32,
    },
    ViewerToggle {
        node: i32,
    },
    SyncToggle {
        node: i32,
    },
    PreviewToggle {
        node: i32,
    },
    GizmoPin {
        socket: SocketRef,
        is_input: bool,
        is_pinned: bool,
    },
    Resize {
        node: i32,
        on_left: bool,
    },
    Socket {
        socket: SocketRef,
        is_input: bool,
    },
    Row {
        node: i32,
        row: Box<NodeDrawingRow>,
    },
}
