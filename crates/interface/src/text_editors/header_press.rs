use crate::hit_path::pressed_operation::PressedOperation;
use crate::text_editors::view_flag::ViewFlag;

#[derive(Clone, Debug, PartialEq)]
pub enum HeaderPress {
    Run(PressedOperation),
    OpenMenu(String),
    EditorTypeMenu,
    FlipView(ViewFlag),
    BrowseTexts,
}
