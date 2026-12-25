use crate::hit_path::pressed_operation::OperationChoice;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::window_bars::status_bar_display::StatusBarDisplay;
use melyth_interface_draw::layout_tree::ChoiceOption;

pub fn status_bar_display_toggles() -> Vec<OperationChoice> {
    StatusBarDisplay::ALL
        .into_iter()
        .map(|display| OperationChoice {
            option: ChoiceOption {
                identifier: display.path().to_owned(),
                label: display.label().to_owned(),
                icon: None,
                tooltip: None,
                arrives: display.arrives().map(str::to_owned),
            },
            operation: PressedOperation::StatusBarDisplay(display),
        })
        .collect()
}

pub fn is_status_bar_display_path(path: &str) -> bool {
    StatusBarDisplay::ALL.into_iter().any(|display| display.arrives().is_none() && display.path() == path)
}
