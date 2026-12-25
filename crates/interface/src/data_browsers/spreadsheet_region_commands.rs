use crate::data_browsers::spreadsheet_commands::{SpreadsheetCommand, parse_property};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::RegionCommand;

impl SpreadsheetCommand {
    pub fn of_region_command(command: &RegionCommand) -> Option<SpreadsheetCommand> {
        match command {
            RegionCommand::RunOperator { operation: PressedOperation::Spreadsheet(command) } => Some(command.clone()),
            RegionCommand::SetProperty { field: path, value: shown, .. } => parse_property(path, shown),
            _ => None,
        }
    }
}
