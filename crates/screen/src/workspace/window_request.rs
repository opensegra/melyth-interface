use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use melyth_action_values::screen_rect::ScreenRect;
use melyth_screen_values::screen_layout::editor_kind::EditorKind;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WindowRequest {
    Main { workspace_id: String },
    Area { id: i64, editor: EditorKind, workspace_id: String, frame_in_window: Option<ScreenRect> },
}

impl WindowRequest {
    pub fn workspace_id(&self) -> &str {
        match self {
            Self::Main { workspace_id } | Self::Area { workspace_id, .. } => workspace_id,
        }
    }

    pub fn is_single_area(&self) -> bool {
        matches!(self, Self::Area { .. })
    }
}
