use crate::panels::panel_row::PanelRow;
use crate::panels::scope_shape::ScopeShape;
use melyth_interface_draw::layout_tree::PropertyControl;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ComponentKind {
    Button,
    IconButton,
    MenuButton,
    Toggle,
    ChoiceRow,
    ChoiceMenu,
    SearchMenu,
    NumberField,
    Slider,
    TextField,
    ColourSwatch,
    ColourWheel,
    ColourCube,
    ColourRamp,
    CurveEditor,
    ProfileEditor,
    VectorBall,
    ListView,
    TreeView,
    GridView,
    Picture,
    Histogram,
    Waveform,
    Vectorscope,
    TrackPreview,
    Label,
    Separator,
    Spacer,
    Grip,
    Decorator,
    Progress,
    KeyCapture,
    Tab,
    ScrollBar,
    PanelHeader,
    NodeSocket,
}

impl ComponentKind {
    pub fn painter_arrives_in(self) -> Option<&'static str> {
        match self {
            ComponentKind::Histogram
            | ComponentKind::Waveform
            | ComponentKind::Vectorscope
            | ComponentKind::TrackPreview => Some("Part 5 (image, clip and sequencer editors)"),
            ComponentKind::ColourCube => Some("Part 4 (colour picker popup)"),
            ComponentKind::ProfileEditor | ComponentKind::VectorBall => Some("Part 4 (properties editor)"),
            ComponentKind::KeyCapture => Some("Part 5 (preferences keymap)"),
            ComponentKind::NodeSocket => Some("Part 5 (node editors)"),
            _ => None,
        }
    }
}

pub fn component_of_leaf(leaf: &PanelRow) -> Option<ComponentKind> {
    let kind = match leaf {
        PanelRow::Property { control, .. } => match control {
            PropertyControl::Toggle => ComponentKind::Toggle,
            PropertyControl::Number { .. } | PropertyControl::Vector { .. } => ComponentKind::NumberField,
            PropertyControl::Slider { .. } => ComponentKind::Slider,
            PropertyControl::Choice { expanded: true, .. } | PropertyControl::ChoiceGrid { .. } => {
                ComponentKind::ChoiceRow
            }
            PropertyControl::Choice { expanded: false, .. } => ComponentKind::ChoiceMenu,
            PropertyControl::Colour { .. } | PropertyControl::PaletteSwatch { .. } => ComponentKind::ColourSwatch,
            PropertyControl::ColourWheel => ComponentKind::ColourWheel,
            PropertyControl::Text => ComponentKind::TextField,
            PropertyControl::IdPointer { .. } | PropertyControl::Search { .. } => ComponentKind::SearchMenu,
            PropertyControl::IconView { .. } => ComponentKind::GridView,
        },
        PanelRow::Operator { label, .. } if label.is_empty() => ComponentKind::IconButton,
        PanelRow::Operator { .. } => ComponentKind::Button,
        PanelRow::Label { .. } | PanelRow::StyledLabel { .. } => ComponentKind::Label,
        PanelRow::Separator => ComponentKind::Separator,
        PanelRow::Picture { .. } => ComponentKind::Picture,
        PanelRow::Scope { shape: ScopeShape::Curves { filled: true, .. }, .. } => ComponentKind::Histogram,
        PanelRow::Scope { shape: ScopeShape::Curves { filled: false, .. }, .. } => ComponentKind::Waveform,
        PanelRow::Scope { shape: ScopeShape::Picture { square: true, .. }, .. } => ComponentKind::Vectorscope,
        PanelRow::Scope { shape: ScopeShape::Picture { square: false, .. }, .. } => ComponentKind::Waveform,
        PanelRow::Progress { .. } => ComponentKind::Progress,
        PanelRow::ColourRamp { .. } => ComponentKind::ColourRamp,
        PanelRow::CurveMapping { .. } => ComponentKind::CurveEditor,
        _ => return None,
    };

    Some(kind)
}
