use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub const FULL_DEFLECTION: f32 = 350.0;
pub const STARTING_SECONDS: f32 = 0.0125;
pub const AXIS_COUNT: usize = 6;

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
#[schemars(description = "Where a 3D mouse motion is: starting, in progress or finishing.")]
pub enum SpaceMousePhase {
    Starting,
    InProgress,
    Finishing,
}

impl SpaceMousePhase {
    pub fn code(self) -> u32 {
        match self {
            Self::Starting => 0,
            Self::InProgress => 1,
            Self::Finishing => 2,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[schemars(
    description = "One 3D mouse motion event: translation and rotation in full deflections, the seconds since the last event, and its phase."
)]
pub struct SpaceMouseMotionEvent {
    pub translation: [f32; 3],
    pub rotation: [f32; 3],
    pub seconds: f32,
    pub phase: SpaceMousePhase,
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
#[serde(rename_all = "snake_case")]
pub enum SpaceMouseMotionState {
    #[default]
    NotStarted,
    InProgress,
    Finished,
}

#[derive(
    Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[schemars(description = "A 3D mouse's motion: its dead zone, last axes and whether a motion is in progress.")]
pub struct SpaceMouseMotion {
    pub dead_zone: f32,
    pub translation: [f32; 3],
    pub rotation: [f32; 3],
    pub state: SpaceMouseMotionState,
    pub last_milliseconds: u64,
}

impl SpaceMouseMotion {
    pub fn update(&mut self, axes: &[i16], now_milliseconds: u64) -> Option<SpaceMouseMotionEvent> {
        if axes.len() != AXIS_COUNT {
            return None;
        }

        let scale = 1.0 / FULL_DEFLECTION;
        let axis = |index: usize| f32::from(axes[index]) * scale;

        self.translation = [axis(0), -axis(2), axis(1)];
        self.rotation = [-axis(3), axis(5), -axis(4)];

        let mut seconds = now_milliseconds.wrapping_sub(self.last_milliseconds) as f32 / 1000.0;
        let dead_zone = self.dead_zone;
        let moving = self
            .translation
            .iter()
            .chain(&self.rotation)
            .any(|component| if dead_zone == 0.0 { *component != 0.0 } else { component.abs() >= dead_zone });

        self.last_milliseconds = now_milliseconds;

        let phase = match self.state {
            SpaceMouseMotionState::NotStarted | SpaceMouseMotionState::Finished => {
                if !moving {
                    return None;
                }

                self.state = SpaceMouseMotionState::InProgress;
                seconds = STARTING_SECONDS;

                SpaceMousePhase::Starting
            }
            SpaceMouseMotionState::InProgress => {
                if !moving {
                    self.state = SpaceMouseMotionState::Finished;
                }

                if moving { SpaceMousePhase::InProgress } else { SpaceMousePhase::Finishing }
            }
        };

        Some(SpaceMouseMotionEvent { translation: self.translation, rotation: self.rotation, seconds, phase })
    }

    pub fn forget(&mut self) {
        self.state = SpaceMouseMotionState::NotStarted;
    }
}
