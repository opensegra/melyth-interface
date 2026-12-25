use crate::data_browsers::file_browser_popover_kind::FileBrowserPopover;
use crate::image_editor::image_menu_table::ImageMenuName;
use crate::outliner::outliner_context_menu::OutlinerPopup;
use crate::region::property_field_menu::popup_id_of;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PopupIdentity {
    Recorded { id: String },
    Outliner(OutlinerPopup),
    PropertyField { path: String },
    ImageMenu(ImageMenuName),
    FileBrowser(FileBrowserPopover),
    FormContext { popup: &'static str, subject: String },
}

impl PopupIdentity {
    pub fn id(&self) -> String {
        match self {
            PopupIdentity::Recorded { id } => id.clone(),
            PopupIdentity::Outliner(popup) => popup.popup_id(),
            PopupIdentity::PropertyField { path } => popup_id_of(path),
            PopupIdentity::ImageMenu(menu) => menu.popup_id(),
            PopupIdentity::FileBrowser(popover) => popover.popup_id().to_owned(),
            PopupIdentity::FormContext { popup, subject } => format!("{popup}{POPUP_SUBJECT_SEPARATOR}{subject}"),
        }
    }
}

pub const POPUP_SUBJECT_SEPARATOR: char = '|';
