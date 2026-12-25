use crate::outliner::outliner_control_ids::{ICON_MEMBERS_CONTROL, VALUE_CHOICE_PREFIX};
use crate::outliner::outliner_geometry::HeaderControl;
use crate::outliner::outliner_header_layout::FILTER_ENTRY_PREFIX;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutlinerOpenMenu {
    DisplayMode,
    TypeFilterKind,
    OverrideForm,
    Value { path: String },
    IconMembers,
    FilterEntry { key: String },
}

impl OutlinerOpenMenu {
    pub fn control_id(&self) -> String {
        match self {
            OutlinerOpenMenu::DisplayMode => HeaderControl::DisplayMode.control_id().to_owned(),
            OutlinerOpenMenu::TypeFilterKind => HeaderControl::TypeFilterKind.control_id().to_owned(),
            OutlinerOpenMenu::OverrideForm => HeaderControl::OverrideForm.control_id().to_owned(),
            OutlinerOpenMenu::Value { path } => format!("{VALUE_CHOICE_PREFIX}{path}"),
            OutlinerOpenMenu::IconMembers => ICON_MEMBERS_CONTROL.to_owned(),
            OutlinerOpenMenu::FilterEntry { key } => format!("{FILTER_ENTRY_PREFIX}{key}"),
        }
    }
}
