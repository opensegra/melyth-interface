use melyth_action_values::io::export::property::{PropertyKind, PropertyPath, PropertyValue};
use melyth_action_values::operator_connection::OperatorId;
use melyth_actions::data::DataAction;
use melyth_actions::operator_ids::Action;
use melyth_actions_core::action_performed::performed::Performed;
use melyth_engine_session::engine_session_error::EngineSessionError;
use melyth_engine_session::sampled_property::SampledProperty;
use melyth_foundation::raster::srgb_to_linear;

use melyth_render::view_engine_session::ViewEngineSession;

const LINEAR_COLOUR_SUBTYPE: &str = "COLOR";
const DISPLAY_COLOUR_SUBTYPE: &str = "COLOR_GAMMA";
const DISTANCE_SUBTYPE: &str = "DISTANCE";
const COLOUR_CHANNELS: usize = 3;
const COLOUR_WITH_ALPHA: u32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EyedropperSampling {
    Colour,
    Depth,
}

impl EyedropperSampling {
    pub fn of_operator(operator: OperatorId) -> Option<EyedropperSampling> {
        match operator {
            OperatorId::UI_EYEDROPPER_COLOR => Some(EyedropperSampling::Colour),
            OperatorId::UI_EYEDROPPER_DEPTH => Some(EyedropperSampling::Depth),
            _ => None,
        }
    }

    pub fn operator(self) -> OperatorId {
        match self {
            EyedropperSampling::Colour => OperatorId::UI_EYEDROPPER_COLOR,
            EyedropperSampling::Depth => OperatorId::UI_EYEDROPPER_DEPTH,
        }
    }

    fn accepts(self, reading: &SampledProperty) -> bool {
        let is_float = reading.kind == PropertyKind::Float;

        match self {
            EyedropperSampling::Colour => {
                is_float
                    && reading.array_length >= COLOUR_CHANNELS as u32
                    && matches!(reading.subtype, LINEAR_COLOUR_SUBTYPE | DISPLAY_COLOUR_SUBTYPE)
            }
            EyedropperSampling::Depth => is_float && reading.array_length <= 1 && reading.subtype == DISTANCE_SUBTYPE,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EyedropperSample {
    DisplayColour([f32; 3]),
    ViewPixel { x: u32, y: u32, width: u32, height: u32 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct OpenEyedropper {
    sampling: EyedropperSampling,
    path: PropertyPath,
    subtype: &'static str,
    started_with: Option<PropertyValue>,
}

impl OpenEyedropper {
    pub fn begin(session: &dyn ViewEngineSession, operator: OperatorId, path: PropertyPath) -> Option<OpenEyedropper> {
        let sampling = EyedropperSampling::of_operator(operator)?;
        let reading = session.sampled_property(&path)?;

        if !reading.settable || !sampling.accepts(&reading) {
            return None;
        }

        Some(OpenEyedropper { sampling, path, subtype: reading.subtype, started_with: reading.value })
    }

    pub fn sampling(&self) -> EyedropperSampling {
        self.sampling
    }

    pub fn path(&self) -> &PropertyPath {
        &self.path
    }

    pub fn sampled_value(
        &self,
        session: &mut dyn ViewEngineSession,
        sample: EyedropperSample,
    ) -> Option<PropertyValue> {
        match (self.sampling, sample) {
            (EyedropperSampling::Colour, EyedropperSample::DisplayColour(display)) => Some(self.colour_value(display)),
            (EyedropperSampling::Depth, EyedropperSample::ViewPixel { x, y, width, height }) => {
                session.sampled_depth((x, y), (width, height)).map(PropertyValue::Float)
            }
            _ => None,
        }
    }

    fn colour_value(&self, display: [f32; 3]) -> PropertyValue {
        let stored = |channel: f32| match self.subtype {
            LINEAR_COLOUR_SUBTYPE => f64::from(srgb_to_linear(channel)),
            _ => f64::from(channel),
        };
        let mut channels: Vec<f64> = display.iter().copied().map(stored).collect();

        if let Some(PropertyValue::Floats(started)) = &self.started_with
            && started.len() == COLOUR_WITH_ALPHA as usize
        {
            channels.push(started[COLOUR_CHANNELS]);
        }

        PropertyValue::Floats(channels)
    }

    pub fn finish(
        self,
        session: &mut dyn ViewEngineSession,
        sample: EyedropperSample,
    ) -> Option<Result<Performed, EngineSessionError>> {
        let sampled = self.sampled_value(session, sample)?;
        let built = Action::Data(DataAction::SetProperty {
            path: self.path,
            value: sampled,
            scope: Default::default(),
            gesture: None,
        });

        session.perform_sampled_operation(self.sampling.operator(), built)
    }

    pub fn cancel(self) -> Option<PropertyValue> {
        self.started_with
    }
}
