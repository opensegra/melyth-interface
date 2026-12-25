use melyth_foundation::interface_draw_list::shown_value::ShownValue;

pub const SETTING_PREFIX: &str = "setting:";
pub const VIEW_SETTING_PREFIX: &str = "view.";
pub const TOOL_SETTING_PREFIX: &str = "tool.";
pub const OPERATION_SETTING_PREFIX: &str = "operation.";
pub const MEDIAN_SETTING_PREFIX: &str = "median.";
pub const WEIGHT_SETTING_PREFIX: &str = "weights.";
pub const CUSTOM_PROPERTY_PREFIX: &str = "custom.";
pub const HEADER_SETTING_PREFIX: &str = "header.";
pub const LIST_MEMBER_SEPARATOR: char = ':';
pub const DEGREES_SUFFIX: &str = "@degrees";
pub const CUSTOM_ORIENTATION_PREFIX: &str = "custom:";
const CUSTOM_ORIENTATION_KIND: &str = "custom";
pub const ORIENTATION_SLOTS_FIELD: &str = "orientation_slots";
pub const OBJECT_VIEWPORT_FLAG_PREFIX: &str = "show_object_viewport_";
pub const OBJECT_SELECT_FLAG_PREFIX: &str = "show_object_select_";
pub const ROTATION_INCREMENT_FIELD: &str = "snap_angle_increment_3d";
pub const ROTATION_PRECISION_FIELD: &str = "snap_angle_increment_3d_precision";
pub const ORIENTATION_SLOT_TYPE: &str = "type";
pub const CUSTOM_ORIENTATION_FIELD: &str = "custom_orientation";
pub const CUSTOM_ORIENTATION_NAME: &str = "name";
pub const SNAP_SETTING_PATH: &str = "tool.use_snap";
pub const PROPORTIONAL_ELEMENTS_SETTING_PATH: &str = "tool.use_proportional_edit";
pub const PROPORTIONAL_OBJECTS_SETTING_PATH: &str = "tool.use_proportional_edit_objects";
const NAMESPACE_SEPARATOR: char = '.';
const VIEW_NAMESPACE: &str = "view";
const TOOL_NAMESPACE: &str = "tool";
const OPERATION_NAMESPACE: &str = "operation";
const MEDIAN_NAMESPACE: &str = "median";
const WEIGHT_NAMESPACE: &str = "weights";
const CUSTOM_NAMESPACE: &str = "custom";
const HEADER_NAMESPACE: &str = "header";
const VALUE_SEPARATOR: char = '\u{1f}';
const GESTURE_SEPARATOR: char = '\u{1e}';
const KIND_SEPARATOR: char = ':';
const REALS_SEPARATOR: char = ',';

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReflectedField<'path> {
    pub name: &'path str,
    pub in_degrees: bool,
}

pub fn parse_reflected_field(field: &str) -> ReflectedField<'_> {
    match field.strip_suffix(DEGREES_SUFFIX) {
        Some(name) => ReflectedField { name, in_degrees: true },
        None => ReflectedField { name: field, in_degrees: false },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewAreaField<'path> {
    Stereo(&'path str),
    QuadView(&'path str),
    Other,
}

pub fn parse_view_area_field(field: &str) -> ViewAreaField<'_> {
    if STEREO_FIELD_PREFIXES.iter().any(|prefix| field.starts_with(prefix)) {
        return ViewAreaField::Stereo(field);
    }

    match field.strip_prefix("quad_view.") {
        Some(quad) => ViewAreaField::QuadView(reflected_quad_field(quad)),
        None => ViewAreaField::Other,
    }
}

const STEREO_FIELD_PREFIXES: [&str; 2] = ["stereo_3d_", "show_stereo_3d_"];

const QUAD_VIEW_FIELDS: [(&str, &str); 3] =
    [("lock_rotation", "locksRotation"), ("show_sync_view", "syncsView"), ("use_box_clip", "clipsContents")];

fn reflected_quad_field(field: &str) -> &str {
    QUAD_VIEW_FIELDS.iter().find(|(recorded, _)| *recorded == field).map_or(field, |(_, reflected)| reflected)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingOwner {
    View,
    Tool,
    Operation,
    Median,
    Weight,
    Custom,
    Header,
    Engine,
    EngineInDegrees,
}

impl SettingOwner {
    pub fn parse(path: &str) -> Self {
        let namespace = path.split_once(NAMESPACE_SEPARATOR).map(|(namespace, _)| namespace);

        match namespace {
            Some(VIEW_NAMESPACE) => Self::View,
            Some(TOOL_NAMESPACE) => Self::Tool,
            Some(OPERATION_NAMESPACE) => Self::Operation,
            Some(MEDIAN_NAMESPACE) => Self::Median,
            Some(WEIGHT_NAMESPACE) => Self::Weight,
            Some(CUSTOM_NAMESPACE) => Self::Custom,
            Some(HEADER_NAMESPACE) => Self::Header,
            _ if path.ends_with(DEGREES_SUFFIX) => Self::EngineInDegrees,
            _ => Self::Engine,
        }
    }

    pub fn is_chrome_owned(self) -> bool {
        !matches!(self, Self::Engine)
    }
}

pub fn custom_orientation_name(choice: &str) -> Option<&str> {
    choice.split_once(LIST_MEMBER_SEPARATOR).filter(|(kind, _)| *kind == CUSTOM_ORIENTATION_KIND).map(|(_, name)| name)
}

#[derive(Clone, Debug, PartialEq)]
pub struct SettingChange {
    pub path: String,
    pub value: ShownValue,
    pub gesture: Option<u64>,
}

impl SettingChange {
    pub fn new(path: &str, shown_value: ShownValue) -> Self {
        Self { path: path.to_owned(), value: shown_value, gesture: None }
    }

    pub fn owner(&self) -> SettingOwner {
        SettingOwner::parse(&self.path)
    }

    pub fn operator_id(&self) -> String {
        let gesture = self.gesture.map_or_else(String::new, |gesture| format!("{GESTURE_SEPARATOR}{gesture}"));

        format!("{SETTING_PREFIX}{}{gesture}{VALUE_SEPARATOR}{}", self.path, encoded_value(&self.value))
    }

    pub fn widget_name(&self) -> String {
        match self.value {
            ShownValue::Flag(_) => format!("{SETTING_PREFIX}{}", self.path),
            _ => self.operator_id(),
        }
    }
}

fn encoded_value(shown_value: &ShownValue) -> String {
    match shown_value {
        ShownValue::Flag(flag) => format!("flag{KIND_SEPARATOR}{}", u8::from(*flag)),
        ShownValue::Whole(whole) => format!("whole{KIND_SEPARATOR}{whole}"),
        ShownValue::Real(real) => format!("real{KIND_SEPARATOR}{real}"),
        ShownValue::Reals(reals) => {
            let joined: Vec<String> = reals.iter().map(f64::to_string).collect();

            format!("reals{KIND_SEPARATOR}{}", joined.join(&REALS_SEPARATOR.to_string()))
        }
        ShownValue::Flags(flags) => {
            let joined: Vec<String> = flags.iter().map(|flag| u8::from(*flag).to_string()).collect();

            format!("flags{KIND_SEPARATOR}{}", joined.join(&REALS_SEPARATOR.to_string()))
        }
        ShownValue::Choice(choice) => format!("choice{KIND_SEPARATOR}{choice}"),
        ShownValue::Text(text) => format!("text{KIND_SEPARATOR}{text}"),
        ShownValue::Missing => "missing".to_owned(),
    }
}

pub fn listed_members(shown: &ShownValue) -> Vec<&str> {
    match shown {
        ShownValue::Text(joined) | ShownValue::Choice(joined) => {
            joined.split(REALS_SEPARATOR).map(str::trim).filter(|member| !member.is_empty()).collect()
        }
        _ => Vec::new(),
    }
}

pub fn orientation_slot_path(index: usize) -> String {
    format!("{TOOL_SETTING_PREFIX}{ORIENTATION_SLOTS_FIELD}.{index}.{ORIENTATION_SLOT_TYPE}")
}
