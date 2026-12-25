use crate::app_windows::dialog_windows::DIALOG_WINDOWS;
use crate::app_windows::form_definition::FormDefinition;
use crate::app_windows::options_windows::OPTIONS_WINDOWS;

pub fn form_window_definition(window_id: &str) -> Option<FormDefinition> {
    OPTIONS_WINDOWS
        .iter()
        .chain(DIALOG_WINDOWS.iter())
        .find(|(id, _)| *id == window_id)
        .map(|(_, definition)| *definition)
}
