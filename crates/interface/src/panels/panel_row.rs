use melyth_interface_draw::layout_tree::{CurvePoints, LabelAlignment, LabelTone, PropertyControl, RampStop};

use crate::fields::panel_field::PanelField;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::row_look::RowLook;
use crate::panels::scope_shape::ScopeShape;
use crate::panels::shown_condition::Condition;
use melyth_foundation::data_block_store::Store;
use melyth_foundation::data_block_store::StoredBlock;

#[derive(Clone, Debug, PartialEq)]
pub enum PanelRow {
    Property { field: PanelField, label: String, control: PropertyControl, icon: Option<String>, enabled: bool },
    Operator { operation: PressedOperation, label: String, icon: Option<String>, enabled: bool },
    Label { text: String, icon: Option<String> },
    StyledLabel { text: String, icon: Option<String>, alignment: LabelAlignment, tone: LabelTone },
    Separator,
    Row { children: Vec<PanelRow>, aligned: bool },
    Column { children: Vec<PanelRow>, aligned: bool, heading: Option<String> },
    Split { factor: f32, children: Vec<PanelRow> },
    Boxed { children: Vec<PanelRow> },
    Shown { condition: Condition, children: Vec<PanelRow> },
    Picture { picture: u64, height_points: f32 },
    Scope { shape: ScopeShape, height_points: f32 },
    Progress { text: String, fraction: f32 },
    ColourRamp { control_id: String, stops: Vec<RampStop>, active: Option<usize>, enabled: bool },
    CurveMapping { control_id: String, curves: Vec<CurvePoints>, active_curve: usize, view: [f32; 4], enabled: bool },
    Tooltip { text: String, children: Vec<PanelRow> },
    ActiveWhen { condition: Condition, children: Vec<PanelRow> },
    EnabledWhen { condition: Condition, children: Vec<PanelRow> },
    Inactive { children: Vec<PanelRow> },
    Pulldown { children: Vec<PanelRow> },
    Indented { levels: u8, children: Vec<PanelRow> },
    Bar { children: Vec<PanelRow> },
    FlexibleSpace,
    Presented { look: RowLook, children: Vec<PanelRow> },
}

impl PanelRow {
    pub fn property_path(&self) -> Option<&str> {
        self.property_field().map(PanelField::path)
    }

    pub fn property_field(&self) -> Option<&PanelField> {
        match self {
            Self::Property { field, .. } => Some(field),
            _ => None,
        }
    }

    pub fn child_rows(&self) -> &[PanelRow] {
        match self {
            Self::Row { children, .. }
            | Self::Column { children, .. }
            | Self::Split { children, .. }
            | Self::Boxed { children }
            | Self::Shown { children, .. }
            | Self::ActiveWhen { children, .. }
            | Self::EnabledWhen { children, .. }
            | Self::Tooltip { children, .. }
            | Self::Inactive { children }
            | Self::Pulldown { children }
            | Self::Bar { children }
            | Self::Presented { children, .. }
            | Self::Indented { children, .. } => children,
            Self::Property { .. }
            | Self::Operator { .. }
            | Self::Label { .. }
            | Self::StyledLabel { .. }
            | Self::Separator
            | Self::FlexibleSpace
            | Self::Picture { .. }
            | Self::Scope { .. }
            | Self::Progress { .. }
            | Self::ColourRamp { .. }
            | Self::CurveMapping { .. } => &[],
        }
    }
}

impl StoredBlock for PanelLayout {
    type Key = String;

    fn store_key(&self) -> String {
        self.id.clone()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PanelLayout {
    pub id: String,
    pub title: String,
    pub closed: bool,
    pub hides_header: bool,
    pub header: Vec<PanelRow>,
    pub body: Vec<PanelRow>,
    pub children: Vec<PanelLayout>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegionLayout {
    pub panels: Store<PanelLayout>,
    pub property_split: bool,
}
