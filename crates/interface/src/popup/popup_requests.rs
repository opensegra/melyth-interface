use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::popup::form_rows::FormSpec;
use crate::popup::popup_error::PopupError;
use crate::popup::popup_geometry::SpecRect;
use crate::popup::popup_reply::{PickedValue, PopupChoice, StackReply};
use crate::popup::popup_spec::PopupSpec;
use crate::popup::statistics_form::SystemStatisticsFigures;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PickedAnswer {
    Pressed,
    Flag { flag: bool },
    Choice { identifier: String },
    Number { number: f64 },
    Released,
    Text { text: String },
    Colour { colour: [f32; 4] },
}

impl From<&PickedValue> for PickedAnswer {
    fn from(picked: &PickedValue) -> Self {
        match picked {
            PickedValue::Pressed => Self::Pressed,
            PickedValue::Flag(flag) => Self::Flag { flag: *flag },
            PickedValue::Choice(identifier) => Self::Choice { identifier: identifier.clone() },
            PickedValue::Operation(chosen) => Self::Choice { identifier: chosen.operation().control_id() },
            PickedValue::Number(number) => Self::Number { number: *number },
            PickedValue::Released => Self::Released,
            PickedValue::Text(text) => Self::Text { text: text.clone() },
            PickedValue::Colour(colour) => Self::Colour { colour: *colour },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct ChoiceAnswer {
    pub popup: u32,
    pub control_id: String,
    pub picked: PickedAnswer,
}

impl From<&PopupChoice> for ChoiceAnswer {
    fn from(choice: &PopupChoice) -> Self {
        Self { popup: choice.popup.0, control_id: choice.control_id.clone(), picked: (&choice.picked).into() }
    }
}

#[derive(
    Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct PopupAnswer {
    pub popup: Option<u32>,
    pub error: Option<String>,
    pub message: Option<String>,
    pub redraw: bool,
    pub consumed: bool,
    pub opened: Vec<u32>,
    pub closed: Vec<u32>,
    pub choices: Vec<ChoiceAnswer>,
    pub tooltip: Option<String>,
    pub frame: Option<SpecRect>,
    pub animating: bool,
    #[serde(default)]
    pub engine_changed: bool,
}

impl PopupAnswer {
    pub fn of(answered: &StackReply) -> Self {
        Self {
            redraw: answered.redraw,
            consumed: answered.consumed,
            opened: answered.opened.iter().map(|id| id.0).collect(),
            closed: answered.closed.iter().map(|id| id.0).collect(),
            choices: answered.choices.iter().map(ChoiceAnswer::from).collect(),
            tooltip: answered.tooltip.clone(),
            frame: answered.frame.map(|frame| SpecRect {
                x: frame.x,
                y: frame.y,
                width: frame.width,
                height: frame.height,
            }),
            animating: answered.animating,
            ..Self::default()
        }
    }

    pub fn refused(error: &PopupError) -> Self {
        Self { error: Some(error.kind().to_owned()), message: Some(error.to_string()), ..Self::default() }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "request", rename_all = "snake_case")]
pub enum PopupRequest {
    SpecProblem { spec: PopupSpec },
    StatisticsForm { figures: SystemStatisticsFigures },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "request", content = "reply", rename_all = "snake_case")]
pub enum PopupReply {
    SpecProblem(Option<String>),
    StatisticsForm(FormSpec),
}

pub fn answer_popup_request(request: PopupRequest) -> PopupReply {
    match request {
        PopupRequest::SpecProblem { spec } => {
            PopupReply::SpecProblem(spec.validated().err().map(|error| error.kind().to_owned()))
        }
        PopupRequest::StatisticsForm { figures } => PopupReply::StatisticsForm(figures.statistics_form()),
    }
}
