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
    pub const ALL: [RedrawTimerKind; 7] = [
        RedrawTimerKind::Draw,
        RedrawTimerKind::DrawSwap,
        RedrawTimerKind::DrawWindow,
        RedrawTimerKind::DrawWindowSwap,
        RedrawTimerKind::AnimationStep,
        RedrawTimerKind::AnimationPlay,
        RedrawTimerKind::Undo,
    ];

    pub fn word(self) -> &'static str {
        match self {
            RedrawTimerKind::Draw => "draw",
            RedrawTimerKind::DrawSwap => "draw_swap",
            RedrawTimerKind::DrawWindow => "draw_win",
            RedrawTimerKind::DrawWindowSwap => "draw_win_swap",
            RedrawTimerKind::AnimationStep => "anim_step",
            RedrawTimerKind::AnimationPlay => "anim_play",
            RedrawTimerKind::Undo => "undo",
        }
    }

    pub fn of_word(word: &str) -> Option<RedrawTimerKind> {
        RedrawTimerKind::ALL.into_iter().find(|kind| kind.word() == word)
    }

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
