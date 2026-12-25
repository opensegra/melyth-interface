use crate::hit_path::hit_list::WidgetId;
use crate::hit_path::pressed_operation::OperationChoice;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::viewport_chrome::chrome_command::ChromeCommand;

pub const MODE_MENU_ID: &str = "mode";
const TOOL_GROUP_MENU_SCALE_Y: f32 = 2.0;

pub fn menu_rows_scale_y(choices: &[OperationChoice]) -> Option<f32> {
    let picks_tool = choices
        .iter()
        .any(|choice| matches!(choice.operation, PressedOperation::Chrome(ChromeCommand::PickGroupTool { .. })));

    picks_tool.then_some(TOOL_GROUP_MENU_SCALE_Y)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChromeWidgetStates {
    pub hovered: Option<WidgetId>,
    pub pressed: Option<WidgetId>,
    pub menu_opener: Option<WidgetId>,
    pub hovered_axis: Option<usize>,
}

impl ChromeWidgetStates {
    pub fn is_lit(&self, widget: WidgetId) -> bool {
        self.hovered == Some(widget) || self.menu_opener == Some(widget)
    }

    pub fn is_pressed(&self, widget: WidgetId) -> bool {
        self.pressed == Some(widget)
    }
}
