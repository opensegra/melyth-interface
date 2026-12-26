use std::collections::HashMap;

use crate::hit_path::property_standing::PropertyStanding;
use crate::panels::panel_row::RegionLayout;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::draw_list::LineSegment;
use melyth_interface_draw::layout_tree::ChoiceOption;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PanelLabelAnchor {
    #[default]
    BottomLeft,
    Centre,
    Left,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ViewLabel {
    pub text: String,
    pub x_points: f32,
    pub y_points: f32,
    pub colour: Rgba,
    pub anchor: PanelLabelAnchor,
    pub outlined: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewportActiveObject {
    pub name: String,
    pub locked: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LastOperationFacts {
    pub label: String,
    pub kind: String,
    pub open: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectTypeFacts {
    pub index: usize,
    pub reference_name: String,
    pub title: String,
    pub type_icon: String,
    pub arrives: Option<String>,
    pub shown: bool,
    pub selectable: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MotionPathFacts {
    pub start_frame: i64,
    pub points: Vec<Option<(f32, f32)>>,
    pub key_frames: Vec<i64>,
    pub current_frame: i64,
    pub frame_step: i64,
    pub shows_frame_numbers: bool,
    pub shows_keyframe_highlight: bool,
    pub shows_keyframe_numbers: bool,
    pub colour: Option<Rgba>,
    pub line_thickness_points: f32,
    pub draws_lines: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConstraintLineFacts {
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub colour: Rgba,
    pub dashed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MedianFacts {
    pub vertices: usize,
    pub edges: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeightRowFacts {
    pub group: usize,
    pub name: String,
    pub active: bool,
    pub locked: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VertexWeightsFacts {
    pub rows: Vec<WeightRowFacts>,
    pub copy_disabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InfoRow {
    pub label: String,
    pub value: String,
    pub alarming: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewportPanelsSnapshot {
    pub values: HashMap<String, ShownValue>,
    pub standings: HashMap<String, PropertyStanding>,
    pub choices: HashMap<String, Vec<ChoiceOption>>,
    pub table_layouts: HashMap<String, RegionLayout>,
    pub option_pictures: HashMap<String, Vec<u64>>,
    pub active_object: Option<ViewportActiveObject>,
    pub in_edit_mode: bool,
    pub has_camera_frame: bool,
    pub last_operation: Option<LastOperationFacts>,
    pub transform_readout: Option<String>,
    pub labels: Vec<ViewLabel>,
    pub ghost_lines: std::sync::Arc<[LineSegment]>,
    pub motion_paths: Vec<MotionPathFacts>,
    pub constraint_lines: Vec<ConstraintLineFacts>,
    pub auto_keying_warning: bool,
    pub object_types: Vec<ObjectTypeFacts>,
    pub object_types_icon: String,
    pub custom_orientations: Vec<String>,
    pub objects: Vec<String>,
    pub timing_rows: Vec<InfoRow>,
    pub statistic_rows: Vec<InfoRow>,
    pub median: Option<MedianFacts>,
    pub vertex_weights: Option<VertexWeightsFacts>,
    pub guides: crate::viewport_chrome::viewport_guides_snapshot::ViewGuidesFacts,
    pub sidebar: crate::viewport_chrome::viewport_sidebar_snapshot::SidebarFacts,
    pub tool_header: crate::viewport_chrome::viewport_tool_header_snapshot::ToolHeaderFacts,
    pub l16_tools: melyth_screen_values::l16_ui_tools::L16ViewportToolsViewState,
}

impl ViewportPanelsSnapshot {
    pub fn value(&self, path: &str) -> &ShownValue {
        static MISSING: ShownValue = ShownValue::Missing;

        self.values.get(path).unwrap_or(&MISSING)
    }

    pub fn flag(&self, path: &str) -> bool {
        matches!(self.value(path), ShownValue::Flag(true))
    }

    pub fn choice(&self, path: &str) -> Option<&str> {
        match self.value(path) {
            ShownValue::Choice(choice) | ShownValue::Text(choice) => Some(choice),
            _ => None,
        }
    }
}

pub const PARTICLE_SELECT_MODE_PATH: &str = "scene.tool_settings.particle_edit.select_mode";

pub fn object_path(name: &str, attribute: &str) -> String {
    format!("objects[\"{}\"].{attribute}", name.replace('\\', "\\\\").replace('"', "\\\""))
}
