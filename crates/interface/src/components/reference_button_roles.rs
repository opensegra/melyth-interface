use crate::components::component_kind::ComponentKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceButtonRole {
    Component(ComponentKind),
    LayoutContainer,
}

pub const REFERENCE_BUTTON_ROLES: &[(&str, ReferenceButtonRole)] = &[
    ("But", ReferenceButtonRole::Component(ComponentKind::Button)),
    ("Row", ReferenceButtonRole::Component(ComponentKind::ChoiceRow)),
    ("Text", ReferenceButtonRole::Component(ComponentKind::TextField)),
    ("TextBox", ReferenceButtonRole::Component(ComponentKind::TextField)),
    ("Menu", ReferenceButtonRole::Component(ComponentKind::ChoiceMenu)),
    ("ButMenu", ReferenceButtonRole::Component(ComponentKind::MenuButton)),
    ("Num", ReferenceButtonRole::Component(ComponentKind::NumberField)),
    ("NumSlider", ReferenceButtonRole::Component(ComponentKind::Slider)),
    ("Toggle", ReferenceButtonRole::Component(ComponentKind::Toggle)),
    ("ToggleN", ReferenceButtonRole::Component(ComponentKind::Toggle)),
    ("IconToggle", ReferenceButtonRole::Component(ComponentKind::Toggle)),
    ("IconToggleN", ReferenceButtonRole::Component(ComponentKind::Toggle)),
    ("ButToggle", ReferenceButtonRole::Component(ComponentKind::Toggle)),
    ("Checkbox", ReferenceButtonRole::Component(ComponentKind::Toggle)),
    ("CheckboxN", ReferenceButtonRole::Component(ComponentKind::Toggle)),
    ("Color", ReferenceButtonRole::Component(ComponentKind::ColourSwatch)),
    ("Tab", ReferenceButtonRole::Component(ComponentKind::Tab)),
    ("Popover", ReferenceButtonRole::Component(ComponentKind::MenuButton)),
    ("Scroll", ReferenceButtonRole::Component(ComponentKind::ScrollBar)),
    ("Block", ReferenceButtonRole::LayoutContainer),
    ("Label", ReferenceButtonRole::Component(ComponentKind::Label)),
    ("KeyEvent", ReferenceButtonRole::Component(ComponentKind::KeyCapture)),
    ("HsvCube", ReferenceButtonRole::Component(ComponentKind::ColourCube)),
    ("Pulldown", ReferenceButtonRole::Component(ComponentKind::MenuButton)),
    ("Roundbox", ReferenceButtonRole::Component(ComponentKind::PanelHeader)),
    ("ColorBand", ReferenceButtonRole::Component(ComponentKind::ColourRamp)),
    ("Unitvec", ReferenceButtonRole::Component(ComponentKind::VectorBall)),
    ("Curve", ReferenceButtonRole::Component(ComponentKind::CurveEditor)),
    ("CurveProfile", ReferenceButtonRole::Component(ComponentKind::ProfileEditor)),
    ("ListBox", ReferenceButtonRole::Component(ComponentKind::ListView)),
    ("ListRow", ReferenceButtonRole::Component(ComponentKind::ListView)),
    ("HsvCircle", ReferenceButtonRole::Component(ComponentKind::ColourWheel)),
    ("TrackPreview", ReferenceButtonRole::Component(ComponentKind::TrackPreview)),
    ("SearchMenu", ReferenceButtonRole::Component(ComponentKind::SearchMenu)),
    ("Extra", ReferenceButtonRole::Component(ComponentKind::IconButton)),
    ("PreviewTile", ReferenceButtonRole::Component(ComponentKind::GridView)),
    ("HotkeyEvent", ReferenceButtonRole::Component(ComponentKind::KeyCapture)),
    ("Image", ReferenceButtonRole::Component(ComponentKind::Picture)),
    ("Histogram", ReferenceButtonRole::Component(ComponentKind::Histogram)),
    ("Waveform", ReferenceButtonRole::Component(ComponentKind::Waveform)),
    ("Vectorscope", ReferenceButtonRole::Component(ComponentKind::Vectorscope)),
    ("Progress", ReferenceButtonRole::Component(ComponentKind::Progress)),
    ("NodeSocket", ReferenceButtonRole::Component(ComponentKind::NodeSocket)),
    ("Sepr", ReferenceButtonRole::Component(ComponentKind::Separator)),
    ("SeprLine", ReferenceButtonRole::Component(ComponentKind::Separator)),
    ("SeprSpacer", ReferenceButtonRole::Component(ComponentKind::Spacer)),
    ("Grip", ReferenceButtonRole::Component(ComponentKind::Grip)),
    ("Decorator", ReferenceButtonRole::Component(ComponentKind::Decorator)),
    ("ViewItem", ReferenceButtonRole::Component(ComponentKind::TreeView)),
];

pub fn role_of_reference_button(name: &str) -> Option<ReferenceButtonRole> {
    REFERENCE_BUTTON_ROLES.iter().find(|(listed, _)| *listed == name).map(|(_, role)| *role)
}
