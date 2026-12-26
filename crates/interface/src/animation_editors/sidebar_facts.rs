use crate::region::custom_property_panel::CustomPropertyPanelShown;
use melyth_action_values::rigging::anim_data::NlaStripKind;
use melyth_interface_draw::layout_tree::ChoiceOption;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActiveCurveFacts {
    pub owner_name: String,
    pub name: String,
    pub path: String,
    pub index: u32,
    pub colour_mode: String,
    pub smoothing: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActiveKeyFacts {
    pub interpolation: String,
    pub easing: String,
    pub uses_easing: bool,
    pub frame: f32,
    pub key_value: f32,
    pub left_handle: String,
    pub right_handle: String,
    pub left: [f32; 2],
    pub right: [f32; 2],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActiveStripFacts {
    pub name: String,
    pub start: f32,
    pub end: f32,
    pub extend: String,
    pub blend: String,
    pub blend_in: f32,
    pub blend_out: f32,
    pub auto_blend: bool,
    pub reversed: bool,
    pub cyclic_time: bool,
    pub inertial: Option<bool>,
    pub influence: f32,
    pub animated_influence: bool,
    pub repeat: f32,
    pub scale: f32,
    pub kind: NlaStripKind,
    pub muted: bool,
    pub animated_time: bool,
    pub strip_time: f32,
    pub action: Option<String>,
    pub action_locked: bool,
    pub slot: Option<String>,
    pub slots: Vec<ChoiceOption>,
    pub action_start: f32,
    pub action_end: f32,
    pub sync_length: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActionRangeFacts {
    pub name: String,
    pub manual: bool,
    pub start: f32,
    pub end: f32,
    pub cyclic: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShapeKeyFacts {
    pub strength: f32,
    pub slider_min: f32,
    pub slider_max: f32,
    pub vertex_group: String,
    pub vertex_groups: Vec<ChoiceOption>,
    pub relative_to: String,
    pub keys: Vec<ChoiceOption>,
    pub takes_values: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SidebarChoices {
    pub interpolation: Vec<ChoiceOption>,
    pub easing: Vec<ChoiceOption>,
    pub handle: Vec<ChoiceOption>,
    pub colour_mode: Vec<ChoiceOption>,
    pub smoothing: Vec<ChoiceOption>,
    pub extend: Vec<ChoiceOption>,
    pub blend: Vec<ChoiceOption>,
    pub modifier_types: Vec<ChoiceOption>,
    pub actions: Vec<ChoiceOption>,
    pub driver: DriverChoices,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SidebarFacts {
    pub active_curve: Option<ActiveCurveFacts>,
    pub active_key: Option<ActiveKeyFacts>,
    pub active_strip: Option<ActiveStripFacts>,
    pub action_range: Option<ActionRangeFacts>,
    pub action_properties: CustomPropertyPanelShown,
    pub has_active_object: bool,
    pub curve_modifiers: Vec<ModifierCard>,
    pub strip_modifiers: Vec<ModifierCard>,
    pub driven_property: Option<String>,
    pub driver: Option<DriverFacts>,
    pub anim_data: Option<AnimDataFacts>,
    pub slot: Option<SlotFacts>,
    pub shape_key: Option<ShapeKeyFacts>,
    pub choices: SidebarChoices,
}

#[derive(Clone, Debug, PartialEq)]
pub enum FieldShown {
    Flag(bool),
    Number(f64),
    Choice { current: String, options: Vec<ChoiceOption> },
    Text(String),
    Unset,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FieldRow {
    pub field: String,
    pub label: String,
    pub element: Option<usize>,
    pub shown: FieldShown,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModifierCard {
    pub name: String,
    pub muted: bool,
    pub fields: Vec<FieldRow>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DriverTargetFacts {
    pub block_kind: String,
    pub block_kinds: Vec<ChoiceOption>,
    pub owner: String,
    pub owners: Vec<ChoiceOption>,
    pub bone: String,
    pub bones: Vec<ChoiceOption>,
    pub path: String,
    pub channel: String,
    pub rotation_mode: String,
    pub space: String,
    pub context: String,
    pub fallback: Option<f32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DriverVariableFacts {
    pub name: String,
    pub kind: String,
    pub shown_number: Option<String>,
    pub targets: Vec<DriverTargetFacts>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DriverFacts {
    pub kind: String,
    pub expression: String,
    pub use_self: bool,
    pub issue: Option<String>,
    pub shown_number: Option<String>,
    pub variables: Vec<DriverVariableFacts>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimDataFacts {
    pub action: Option<String>,
    pub extend: String,
    pub blend: String,
    pub influence: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SlotFacts {
    pub name: String,
    pub id_type: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DriverChoices {
    pub kinds: Vec<ChoiceOption>,
    pub variable_kinds: Vec<ChoiceOption>,
    pub transform_channels: Vec<ChoiceOption>,
    pub transform_spaces: Vec<ChoiceOption>,
    pub rotation_modes: Vec<ChoiceOption>,
    pub contexts: Vec<ChoiceOption>,
}
