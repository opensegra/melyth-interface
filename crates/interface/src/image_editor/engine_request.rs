use crate::image_editor::image_tool_field::ImageToolField;
use melyth_actions::operator_ids::Action;

#[derive(Clone, Debug, PartialEq)]
pub enum RequestArgument {
    Flag(bool),
    Number(f64),
    Whole(i64),
    Text(String),
    Numbers(Vec<f64>),
}

impl From<bool> for RequestArgument {
    fn from(flag: bool) -> Self {
        Self::Flag(flag)
    }
}

impl From<f64> for RequestArgument {
    fn from(number: f64) -> Self {
        Self::Number(number)
    }
}

impl From<f32> for RequestArgument {
    fn from(number: f32) -> Self {
        Self::Number(f64::from(number))
    }
}

impl From<i64> for RequestArgument {
    fn from(whole: i64) -> Self {
        Self::Whole(whole)
    }
}

impl From<u64> for RequestArgument {
    fn from(whole: u64) -> Self {
        Self::Whole(i64::try_from(whole).unwrap_or(i64::MAX))
    }
}

impl From<u32> for RequestArgument {
    fn from(whole: u32) -> Self {
        Self::Whole(i64::from(whole))
    }
}

impl From<&str> for RequestArgument {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<String> for RequestArgument {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

impl From<[f32; 2]> for RequestArgument {
    fn from(pair: [f32; 2]) -> Self {
        Self::Numbers(pair.iter().map(|number| f64::from(*number)).collect())
    }
}

impl From<[f32; 4]> for RequestArgument {
    fn from(quad: [f32; 4]) -> Self {
        Self::Numbers(quad.iter().map(|number| f64::from(*number)).collect())
    }
}

impl From<[u32; 2]> for RequestArgument {
    fn from(pair: [u32; 2]) -> Self {
        Self::Numbers(pair.iter().map(|number| f64::from(*number)).collect())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaintFrame {
    pub image: u64,
    pub region_size_pixels: [f32; 2],
    pub image_origin_pixels: [f32; 2],
    pub pixels_per_texel: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ImageEditorCommand {
    Apply(Box<Action>),
    SetToolSetting { field: ImageToolField, setting: RequestArgument },
    PaintBegin { frame: PaintFrame, point_pixels: [f32; 2], pressure: f32, inverted: bool, gesture: u64 },
    PaintMove { point_pixels: [f32; 2], pressure: f32, gesture: u64 },
    PaintEnd { point_pixels: [f32; 2], gesture: u64 },
}

const PREFIX: &str = "image_editor.";
const APPLY_VERB: &str = "apply";
const TOOL_SETTING_VERB: &str = "tool_setting";
const PAINT_BEGIN_VERB: &str = "paint_begin";
const PAINT_MOVE_VERB: &str = "paint_move";
const PAINT_END_VERB: &str = "paint_end";

impl ImageEditorCommand {
    pub fn operator_id(&self) -> String {
        match self {
            Self::Apply(action) => format!("{PREFIX}{APPLY_VERB}:{}", action.name()),
            Self::SetToolSetting { field, .. } => format!("{PREFIX}{TOOL_SETTING_VERB}:{}", field.reflect_path()),
            Self::PaintBegin { gesture, .. } => format!("{PREFIX}{PAINT_BEGIN_VERB}:{gesture}"),
            Self::PaintMove { gesture, .. } => format!("{PREFIX}{PAINT_MOVE_VERB}:{gesture}"),
            Self::PaintEnd { gesture, .. } => format!("{PREFIX}{PAINT_END_VERB}:{gesture}"),
        }
    }

    pub fn action(&self) -> Option<&Action> {
        match self {
            Self::Apply(action) => Some(action.as_ref()),
            _ => None,
        }
    }
}
