use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use melyth_actions::keymap::shortcut::ModifierFlags;

use melyth_action_values::screen_rect::ScreenPoint;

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
pub enum ScriptedStroke {
    Press,
    Down,
    Up,
    Repeat,
}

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
pub enum ScriptedButton {
    Left,
    Right,
    Middle,
}

impl ScriptedButton {
    pub fn raw_value(self) -> i64 {
        match self {
            Self::Left => 0,
            Self::Right => 1,
            Self::Middle => 2,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ScriptedEvent {
    Key { name: String, modifiers: ModifierFlags, stroke: ScriptedStroke },
    Flags { modifiers: ModifierFlags },
    Move { point: ScreenPoint },
    Down { point: ScreenPoint, button: ScriptedButton, modifiers: ModifierFlags, clicks: i64 },
    Drag { point: ScreenPoint, button: ScriptedButton, modifiers: ModifierFlags },
    Up { point: ScreenPoint, button: ScriptedButton, modifiers: ModifierFlags, clicks: i64 },
    Scroll { point: ScreenPoint, dx: f64, dy: f64, modifiers: ModifierFlags },
    Wheel { point: ScreenPoint, dx: f64, dy: f64, modifiers: ModifierFlags },
    Pinch { point: ScreenPoint, magnification: f64 },
    Wait { milliseconds: i64 },
    Choose { path: String },
}

impl ScriptedEvent {
    pub fn held_with(&self) -> ModifierFlags {
        match self {
            Self::Key { modifiers, .. }
            | Self::Down { modifiers, .. }
            | Self::Drag { modifiers, .. }
            | Self::Up { modifiers, .. }
            | Self::Scroll { modifiers, .. }
            | Self::Wheel { modifiers, .. } => *modifiers,
            Self::Flags { .. } | Self::Move { .. } | Self::Pinch { .. } | Self::Wait { .. } | Self::Choose { .. } => {
                ModifierFlags::NONE
            }
        }
    }

    pub fn clicks(&self) -> Option<i64> {
        match self {
            Self::Down { clicks, .. } | Self::Up { clicks, .. } => Some(*clicks),
            _ => None,
        }
    }
}
