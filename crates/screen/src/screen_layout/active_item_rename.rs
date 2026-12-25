use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use melyth_screen_values::screen_layout::editor_kind::EditorKind;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub enum ActiveItemKind {
    Object,
    Node,
    SequenceStrip,
    NlaStrip,
    Marker,
}

impl ActiveItemKind {
    pub fn title(self) -> &'static str {
        match self {
            ActiveItemKind::Object => "Object Name",
            ActiveItemKind::Node => "Node Label",
            ActiveItemKind::SequenceStrip => "Sequence Strip Name",
            ActiveItemKind::NlaStrip => "NLA Strip Name",
            ActiveItemKind::Marker => "Marker Name",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            ActiveItemKind::Object => "OBJECT_DATA",
            ActiveItemKind::Node => "NODE",
            ActiveItemKind::SequenceStrip => "SEQUENCE",
            ActiveItemKind::NlaStrip => "NLA",
            ActiveItemKind::Marker => "MARKER_HLT",
        }
    }
}

impl ActiveItemKind {
    pub fn over(editor: Option<EditorKind>) -> ActiveItemKind {
        match editor {
            Some(EditorKind::Other {
                editor:
                    OtherEditor::Compositor | OtherEditor::TextureNodes | OtherEditor::GeometryNodes | OtherEditor::Shader,
            }) => ActiveItemKind::Node,
            Some(EditorKind::Other { editor: OtherEditor::Sequencer }) => ActiveItemKind::SequenceStrip,
            Some(EditorKind::Other { editor: OtherEditor::NonlinearAnimation }) => ActiveItemKind::NlaStrip,
            _ => ActiveItemKind::Object,
        }
    }

    pub fn renamed(typed: &str, current: &str) -> Option<String> {
        (typed != current).then(|| typed.to_owned())
    }
}
