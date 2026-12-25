use crate::data_browsers::file_browser_commands::{FileBrowserCommand, parse_property};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::RegionCommand;

impl FileBrowserCommand {
    pub fn of_region_command(command: &RegionCommand) -> Option<FileBrowserCommand> {
        match command {
            RegionCommand::RunOperator { operation: PressedOperation::FileBrowser(command) } => Some(command.clone()),
            RegionCommand::RunOperator { operation: PressedOperation::Operator { operator, choice } } => {
                FileBrowserCommand::of_operator(*operator, choice)
            }
            RegionCommand::SetProperty { field: path, value: shown, .. } => parse_property(path, shown),
            _ => None,
        }
    }
}
