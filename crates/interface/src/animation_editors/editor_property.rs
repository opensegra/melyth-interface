use std::collections::HashMap;
use std::sync::LazyLock;

use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::animation_editors::editor_field_path::ModifierOwner;

use crate::animation_editors::animation_editor_paths::CURSOR_FRAME;
use crate::animation_editors::animation_editor_paths::{
    ACTION_CYCLIC, ACTION_END, ACTION_MANUAL_RANGE, ACTION_START, ADD_CURVE_MODIFIER, ADD_STRIP_MODIFIER,
    ANIM_DATA_BLEND, ANIM_DATA_EXTEND, ANIM_DATA_INFLUENCE, AREA_AUTO_NORMALIZE, AREA_MODE, AREA_NORMALIZE,
    AREA_ONLY_ERRORS, AREA_ONLY_SELECTED, AREA_ONLY_SLOT_OF_ACTIVE, AREA_PATH_WORD, AREA_PIVOT, AREA_SEARCH,
    AREA_SHOW_HIDDEN, AREA_SHOW_MISSING_NLA, AREA_SHOWS_OVERLAYS, AREA_SHOWS_SCENE_STRIP_RANGE, ASSIGNED_ACTION,
    CURSOR_VALUE, CURVE_COLOUR_MODE, CURVE_INDEX, CURVE_PATH, CURVE_SMOOTHING, DRIVER_EXPRESSION, DRIVER_KIND,
    DRIVER_USE_SELF, EDITOR_PATH_WORD, KEY_EASING, KEY_FRAME, KEY_INTERPOLATION, KEY_LEFT_FRAME, KEY_LEFT_HANDLE,
    KEY_LEFT_VALUE, KEY_RIGHT_FRAME, KEY_RIGHT_HANDLE, KEY_RIGHT_VALUE, KEY_SLIDER_FACTOR, KEY_VALUE,
    PROPORTIONAL_ACTION, PROPORTIONAL_CURVES, SHAPE_KEY_RELATIVE_TO, SHAPE_KEY_SLIDER_MAX, SHAPE_KEY_SLIDER_MIN,
    SHAPE_KEY_VALUE, SHAPE_KEY_VERTEX_GROUP, SHOW_CURSOR, SLOT_NAME, SNAP_DRIVER_KEYS, SNAP_KEYS, STRIP_ACTION,
    STRIP_ACTION_END, STRIP_ACTION_START, STRIP_ANIMATED_INFLUENCE, STRIP_ANIMATED_TIME, STRIP_AUTO_BLEND, STRIP_BLEND,
    STRIP_BLEND_IN, STRIP_BLEND_OUT, STRIP_CYCLIC_TIME, STRIP_END, STRIP_EXTEND, STRIP_INERTIAL, STRIP_INFLUENCE,
    STRIP_MUTED, STRIP_NAME, STRIP_REPEAT, STRIP_REVERSED, STRIP_SCALE, STRIP_SLOT, STRIP_START, STRIP_SYNC_LENGTH,
    STRIP_TIME,
};
use melyth_foundation::names::name_words::leads_with;

const DOPE_SHEET_MODES: [(&str, &str, Option<&str>); 6] = [
    ("dope_sheet", "Dope Sheet", None),
    ("action", "Action Editor", None),
    ("shape_key", "Shape Key Editor", None),
    ("grease_pencil", "Grease Pencil", None),
    ("mask", "Mask", Some("#1211")),
    ("cache_file", "Cache File", Some("#1659")),
];

pub fn dope_sheet_mode_options() -> Vec<ChoiceOption> {
    DOPE_SHEET_MODES
        .iter()
        .map(|(identifier, label, arrives)| ChoiceOption {
            identifier: (*identifier).to_owned(),
            label: (*label).to_owned(),
            icon: None,
            tooltip: None,
            arrives: arrives.map(str::to_owned),
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AreaSetting {
    OnlySelected,
    ShowHidden,
    OnlyErrors,
    Search,
    ShowMissingNla,
    OnlySlotOfActive,
    Normalize,
    AutoNormalize,
    ShowsOverlays,
    ShowsSceneStripRange,
    Mode,
    Pivot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolFlag {
    SnapKeys,
    SnapDriverKeys,
    ProportionalAction,
    ProportionalCurves,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveField {
    Path,
    Index,
    ColourMode,
    Smoothing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyField {
    Interpolation,
    Easing,
    Frame,
    Value,
    LeftHandle,
    LeftFrame,
    LeftValue,
    RightHandle,
    RightFrame,
    RightValue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StripField {
    Name,
    Start,
    End,
    Extend,
    Blend,
    BlendIn,
    BlendOut,
    AutoBlend,
    Reversed,
    CyclicTime,
    Inertial,
    Influence,
    AnimatedInfluence,
    Repeat,
    Scale,
    Muted,
    AnimatedTime,
    StripTime,
    Action,
    Slot,
    ActionStart,
    ActionEnd,
    SyncLength,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionRangeField {
    Manual,
    Start,
    End,
    Cyclic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriverField {
    Kind,
    Expression,
    UseSelf,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimDataField {
    Extend,
    Blend,
    Influence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeKeyField {
    Strength,
    SliderMin,
    SliderMax,
    VertexGroup,
    RelativeTo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorProperty {
    Area(AreaSetting),
    Tool(ToolFlag),
    Curve(CurveField),
    Key(KeyField),
    Strip(StripField),
    ActionRange(ActionRangeField),
    AssignedAction,
    ShowCursor,
    CursorFrame,
    CursorValue,
    KeySliderFactor,
    AddModifier(ModifierOwner),
    Driver(DriverField),
    AnimData(AnimDataField),
    SlotName,
    ShapeKey(ShapeKeyField),
}

const PROPERTIES: [(&str, EditorProperty); 76] = [
    (AREA_ONLY_SELECTED, EditorProperty::Area(AreaSetting::OnlySelected)),
    (AREA_SEARCH, EditorProperty::Area(AreaSetting::Search)),
    (AREA_SHOW_HIDDEN, EditorProperty::Area(AreaSetting::ShowHidden)),
    (AREA_ONLY_ERRORS, EditorProperty::Area(AreaSetting::OnlyErrors)),
    (AREA_SHOW_MISSING_NLA, EditorProperty::Area(AreaSetting::ShowMissingNla)),
    (AREA_ONLY_SLOT_OF_ACTIVE, EditorProperty::Area(AreaSetting::OnlySlotOfActive)),
    (AREA_NORMALIZE, EditorProperty::Area(AreaSetting::Normalize)),
    (AREA_AUTO_NORMALIZE, EditorProperty::Area(AreaSetting::AutoNormalize)),
    (AREA_SHOWS_OVERLAYS, EditorProperty::Area(AreaSetting::ShowsOverlays)),
    (AREA_SHOWS_SCENE_STRIP_RANGE, EditorProperty::Area(AreaSetting::ShowsSceneStripRange)),
    (AREA_MODE, EditorProperty::Area(AreaSetting::Mode)),
    (AREA_PIVOT, EditorProperty::Area(AreaSetting::Pivot)),
    (SNAP_KEYS, EditorProperty::Tool(ToolFlag::SnapKeys)),
    (SNAP_DRIVER_KEYS, EditorProperty::Tool(ToolFlag::SnapDriverKeys)),
    (PROPORTIONAL_ACTION, EditorProperty::Tool(ToolFlag::ProportionalAction)),
    (PROPORTIONAL_CURVES, EditorProperty::Tool(ToolFlag::ProportionalCurves)),
    (CURVE_PATH, EditorProperty::Curve(CurveField::Path)),
    (CURVE_INDEX, EditorProperty::Curve(CurveField::Index)),
    (CURVE_COLOUR_MODE, EditorProperty::Curve(CurveField::ColourMode)),
    (CURVE_SMOOTHING, EditorProperty::Curve(CurveField::Smoothing)),
    (KEY_INTERPOLATION, EditorProperty::Key(KeyField::Interpolation)),
    (KEY_EASING, EditorProperty::Key(KeyField::Easing)),
    (KEY_FRAME, EditorProperty::Key(KeyField::Frame)),
    (KEY_VALUE, EditorProperty::Key(KeyField::Value)),
    (KEY_LEFT_HANDLE, EditorProperty::Key(KeyField::LeftHandle)),
    (KEY_LEFT_FRAME, EditorProperty::Key(KeyField::LeftFrame)),
    (KEY_LEFT_VALUE, EditorProperty::Key(KeyField::LeftValue)),
    (KEY_RIGHT_HANDLE, EditorProperty::Key(KeyField::RightHandle)),
    (KEY_RIGHT_FRAME, EditorProperty::Key(KeyField::RightFrame)),
    (KEY_RIGHT_VALUE, EditorProperty::Key(KeyField::RightValue)),
    (STRIP_NAME, EditorProperty::Strip(StripField::Name)),
    (STRIP_START, EditorProperty::Strip(StripField::Start)),
    (STRIP_END, EditorProperty::Strip(StripField::End)),
    (STRIP_EXTEND, EditorProperty::Strip(StripField::Extend)),
    (STRIP_BLEND, EditorProperty::Strip(StripField::Blend)),
    (STRIP_BLEND_IN, EditorProperty::Strip(StripField::BlendIn)),
    (STRIP_BLEND_OUT, EditorProperty::Strip(StripField::BlendOut)),
    (STRIP_AUTO_BLEND, EditorProperty::Strip(StripField::AutoBlend)),
    (STRIP_REVERSED, EditorProperty::Strip(StripField::Reversed)),
    (STRIP_CYCLIC_TIME, EditorProperty::Strip(StripField::CyclicTime)),
    (STRIP_INERTIAL, EditorProperty::Strip(StripField::Inertial)),
    (STRIP_INFLUENCE, EditorProperty::Strip(StripField::Influence)),
    (STRIP_ANIMATED_INFLUENCE, EditorProperty::Strip(StripField::AnimatedInfluence)),
    (STRIP_REPEAT, EditorProperty::Strip(StripField::Repeat)),
    (STRIP_SCALE, EditorProperty::Strip(StripField::Scale)),
    (STRIP_MUTED, EditorProperty::Strip(StripField::Muted)),
    (STRIP_ANIMATED_TIME, EditorProperty::Strip(StripField::AnimatedTime)),
    (STRIP_TIME, EditorProperty::Strip(StripField::StripTime)),
    (STRIP_ACTION, EditorProperty::Strip(StripField::Action)),
    (STRIP_SLOT, EditorProperty::Strip(StripField::Slot)),
    (STRIP_ACTION_START, EditorProperty::Strip(StripField::ActionStart)),
    (STRIP_ACTION_END, EditorProperty::Strip(StripField::ActionEnd)),
    (STRIP_SYNC_LENGTH, EditorProperty::Strip(StripField::SyncLength)),
    (ACTION_MANUAL_RANGE, EditorProperty::ActionRange(ActionRangeField::Manual)),
    (ACTION_START, EditorProperty::ActionRange(ActionRangeField::Start)),
    (ACTION_END, EditorProperty::ActionRange(ActionRangeField::End)),
    (ACTION_CYCLIC, EditorProperty::ActionRange(ActionRangeField::Cyclic)),
    (ASSIGNED_ACTION, EditorProperty::AssignedAction),
    (SHOW_CURSOR, EditorProperty::ShowCursor),
    (CURSOR_FRAME, EditorProperty::CursorFrame),
    (CURSOR_VALUE, EditorProperty::CursorValue),
    (KEY_SLIDER_FACTOR, EditorProperty::KeySliderFactor),
    (ADD_CURVE_MODIFIER, EditorProperty::AddModifier(ModifierOwner::Curve)),
    (ADD_STRIP_MODIFIER, EditorProperty::AddModifier(ModifierOwner::Strip)),
    (DRIVER_KIND, EditorProperty::Driver(DriverField::Kind)),
    (DRIVER_EXPRESSION, EditorProperty::Driver(DriverField::Expression)),
    (DRIVER_USE_SELF, EditorProperty::Driver(DriverField::UseSelf)),
    (ANIM_DATA_EXTEND, EditorProperty::AnimData(AnimDataField::Extend)),
    (ANIM_DATA_BLEND, EditorProperty::AnimData(AnimDataField::Blend)),
    (ANIM_DATA_INFLUENCE, EditorProperty::AnimData(AnimDataField::Influence)),
    (SLOT_NAME, EditorProperty::SlotName),
    (SHAPE_KEY_VALUE, EditorProperty::ShapeKey(ShapeKeyField::Strength)),
    (SHAPE_KEY_SLIDER_MIN, EditorProperty::ShapeKey(ShapeKeyField::SliderMin)),
    (SHAPE_KEY_SLIDER_MAX, EditorProperty::ShapeKey(ShapeKeyField::SliderMax)),
    (SHAPE_KEY_VERTEX_GROUP, EditorProperty::ShapeKey(ShapeKeyField::VertexGroup)),
    (SHAPE_KEY_RELATIVE_TO, EditorProperty::ShapeKey(ShapeKeyField::RelativeTo)),
];

static PROPERTIES_BY_PATH: LazyLock<HashMap<&'static str, EditorProperty>> =
    LazyLock::new(|| PROPERTIES.iter().copied().collect());

impl EditorProperty {
    pub fn is_editor_path(path: &str) -> bool {
        leads_with(path, &[AREA_PATH_WORD], '.') || leads_with(path, &[EDITOR_PATH_WORD], '.')
    }

    pub fn of_path(path: &str) -> Option<Self> {
        PROPERTIES_BY_PATH.get(path).copied()
    }

    pub fn path(self) -> &'static str {
        PROPERTIES.iter().find(|(_, property)| *property == self).map_or("", |(path, _)| path)
    }
}
