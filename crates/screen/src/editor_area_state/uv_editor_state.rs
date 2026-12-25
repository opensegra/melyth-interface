use melyth_actions_core::uv::{UvSculptTool, UvSelectOperation};
use melyth_action_values::screen_rect::ScreenPoint;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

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
pub enum UVModalKind {
    Move,
    Rotate,
    Scale,
    Shear,
    VertexSlide,
    EdgeSlide,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(rename_all = "snake_case")]
pub struct UVModal {
    pub kind: UVModalKind,
    pub gesture: u64,
    pub last: Option<ScreenPoint>,
    pub slide_direction: Option<Vec<f64>>,
    pub start: Option<ScreenPoint>,
    pub origin: Option<Vec<f64>>,
    pub applied_move: Vec<f64>,
    pub applied_angle: f64,
    pub applied_scale: f64,
}

impl UVModal {
    pub fn new(kind: UVModalKind, gesture: u64) -> UVModal {
        UVModal {
            kind,
            gesture,
            last: None,
            slide_direction: None,
            start: None,
            origin: None,
            applied_move: vec![0.0, 0.0],
            applied_angle: 0.0,
            applied_scale: 1.0,
        }
    }
}

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    melyth_field_reflect_derive::FieldReflect,
)]
#[serde(tag = "kind", content = "operation", rename_all = "snake_case")]
pub enum UVSelectTool {
    #[default]
    Box,
    BoxPinned,
    Circle,
    Lasso(UvSelectOperation),
    CustomRegion,
}

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    melyth_field_reflect_derive::FieldReflect,
)]
pub enum UVEditorTool {
    Tweak,
    #[default]
    #[serde(rename = "Select Box")]
    SelectBox,
    #[serde(rename = "Select Circle")]
    SelectCircle,
    #[serde(rename = "Select Lasso")]
    SelectLasso,
    Cursor,
    Move,
    Rotate,
    Scale,
    Transform,
    #[serde(rename = "Rip Region")]
    RipRegion,
    Grab,
    Relax,
    Pinch,
}

impl UVEditorTool {
    pub const ALL: [UVEditorTool; 13] = [
        UVEditorTool::Tweak,
        UVEditorTool::SelectBox,
        UVEditorTool::SelectCircle,
        UVEditorTool::SelectLasso,
        UVEditorTool::Cursor,
        UVEditorTool::Move,
        UVEditorTool::Rotate,
        UVEditorTool::Scale,
        UVEditorTool::Transform,
        UVEditorTool::RipRegion,
        UVEditorTool::Grab,
        UVEditorTool::Relax,
        UVEditorTool::Pinch,
    ];

    pub fn raw_value(self) -> &'static str {
        match self {
            UVEditorTool::Tweak => "Tweak",
            UVEditorTool::SelectBox => "Select Box",
            UVEditorTool::SelectCircle => "Select Circle",
            UVEditorTool::SelectLasso => "Select Lasso",
            UVEditorTool::Cursor => "Cursor",
            UVEditorTool::Move => "Move",
            UVEditorTool::Rotate => "Rotate",
            UVEditorTool::Scale => "Scale",
            UVEditorTool::Transform => "Transform",
            UVEditorTool::RipRegion => "Rip Region",
            UVEditorTool::Grab => "Grab",
            UVEditorTool::Relax => "Relax",
            UVEditorTool::Pinch => "Pinch",
        }
    }

    pub fn from_raw_value(raw_value: &str) -> Option<UVEditorTool> {
        Self::ALL.into_iter().find(|tool| tool.raw_value() == raw_value)
    }

    pub fn sculpt_tool(self) -> Option<UvSculptTool> {
        match self {
            UVEditorTool::Grab => Some(UvSculptTool::Grab),
            UVEditorTool::Relax => Some(UvSculptTool::Relax),
            UVEditorTool::Pinch => Some(UvSculptTool::Pinch),
            _ => None,
        }
    }

    pub fn modal_kind(self) -> Option<UVModalKind> {
        match self {
            UVEditorTool::Tweak | UVEditorTool::Move | UVEditorTool::Transform | UVEditorTool::RipRegion => {
                Some(UVModalKind::Move)
            }
            UVEditorTool::Rotate => Some(UVModalKind::Rotate),
            UVEditorTool::Scale => Some(UVModalKind::Scale),
            _ => None,
        }
    }
}

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum UVEdgeDisplay {
    #[default]
    Outline,
    Dash,
    Black,
    White,
}

impl UVEdgeDisplay {
    pub fn title(self) -> &'static str {
        match self {
            UVEdgeDisplay::Outline => "Outline",
            UVEdgeDisplay::Dash => "Dash",
            UVEdgeDisplay::Black => "Black",
            UVEdgeDisplay::White => "White",
        }
    }

    pub fn help(self) -> &'static str {
        match self {
            UVEdgeDisplay::Outline => "Display white edges with black outline",
            UVEdgeDisplay::Dash => "Display dashed black-white edges",
            UVEdgeDisplay::Black => "Display black edges",
            UVEdgeDisplay::White => "Display white edges",
        }
    }
}

impl UVEdgeDisplay {
    pub const ALL: [UVEdgeDisplay; 4] =
        [UVEdgeDisplay::Outline, UVEdgeDisplay::Dash, UVEdgeDisplay::Black, UVEdgeDisplay::White];

    pub fn raw_value(self) -> &'static str {
        match self {
            UVEdgeDisplay::Outline => "OUTLINE",
            UVEdgeDisplay::Dash => "DASH",
            UVEdgeDisplay::Black => "BLACK",
            UVEdgeDisplay::White => "WHITE",
        }
    }
}
