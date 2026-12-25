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
pub enum RedrawTimerKind {
    #[serde(rename = "DRAW")]
    Draw,
    #[serde(rename = "DRAW_SWAP")]
    DrawSwap,
    #[serde(rename = "DRAW_WIN")]
    DrawWindow,
    #[serde(rename = "DRAW_WIN_SWAP")]
    DrawWindowSwap,
    #[serde(rename = "ANIM_STEP")]
    AnimationStep,
    #[serde(rename = "ANIM_PLAY")]
    AnimationPlay,
    #[serde(rename = "UNDO")]
    Undo,
}

impl RedrawTimerKind {
    pub fn title(self) -> &'static str {
        match self {
            RedrawTimerKind::Draw => "Draw Region",
            RedrawTimerKind::DrawSwap => "Draw Region & Swap",
            RedrawTimerKind::DrawWindow => "Draw Window",
            RedrawTimerKind::DrawWindowSwap => "Draw Window & Swap",
            RedrawTimerKind::AnimationStep => "Animation Step",
            RedrawTimerKind::AnimationPlay => "Animation Play",
            RedrawTimerKind::Undo => "Undo/Redo",
        }
    }
}
