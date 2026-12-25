use melyth_action_values::operator_connection::OperatorId;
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
pub enum EyedropperKind {
    Color,
    DataBlock,
    ColorBand,
    ColorBandPoint,
    Depth,
    Driver,
    GreasePencilColor,
    Bone,
}

impl EyedropperKind {
    pub fn operator_id(self) -> &'static str {
        match self {
            EyedropperKind::Color => OperatorId::UI_EYEDROPPER_COLOR.idname(),
            EyedropperKind::DataBlock => OperatorId::UI_EYEDROPPER_ID.idname(),
            EyedropperKind::ColorBand => OperatorId::UI_EYEDROPPER_COLORRAMP.idname(),
            EyedropperKind::ColorBandPoint => OperatorId::UI_EYEDROPPER_COLORRAMP_POINT.idname(),
            EyedropperKind::Depth => OperatorId::UI_EYEDROPPER_DEPTH.idname(),
            EyedropperKind::Driver => OperatorId::UI_EYEDROPPER_DRIVER.idname(),
            EyedropperKind::GreasePencilColor => OperatorId::UI_EYEDROPPER_GREASE_PENCIL_COLOR.idname(),
            EyedropperKind::Bone => OperatorId::UI_EYEDROPPER_BONE.idname(),
        }
    }
}
