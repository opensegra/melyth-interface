use super::*;
use melyth_actions::interface::WorkspaceAction;
use melyth_actions::operator_ids::Action;
use melyth_hosting::ffi_viewport_chrome::melyth_viewport_chrome_snapshot::applied_chrome_command;
use melyth_interface::region::workspace_rows::opening_mode_of;
use melyth_interface::viewport_chrome::chrome_command::ChromeCommand;
use melyth_interface::viewport_chrome::chrome_readings::chrome_mode_of;
use melyth_screen_values::workspace::workspace_shelf::WorkspaceShelf;

impl InterfaceSession {
    pub fn show_opening_mode(&mut self, workspace: &str) -> bool {
        self.entered_in_engine(workspace);

        let snapshot = self.melyth.engine.published_snapshot();
        let wanted = opening_mode_of(snapshot.workspace_pins(), workspace);

        if chrome_mode_of(&*snapshot) == wanted {
            return false;
        }

        self.shown_in_mode(wanted)
    }

    fn entered_in_engine(&mut self, workspace: &str) {
        let snapshot = self.melyth.engine.published_snapshot();
        let pins = snapshot.workspace_pins();

        if WorkspaceShelf::active_id(pins).as_deref() == Some(workspace)
            || !WorkspaceShelf::shelved_ids(pins).iter().any(|shelved| shelved == workspace)
        {
            return;
        }

        let entered = Action::Workspace(WorkspaceAction::EnterWorkspace { workspace: workspace.to_owned() });

        match self.melyth.engine.apply_action(entered) {
            Ok(_) => self.melyth.note_unpublished_change(),
            Err(error) => println!("the engine did not enter the workspace {workspace}: {error:?}"),
        }
    }

    pub(super) fn shown_in_mode(&mut self, wanted: ChromeMode) -> bool {
        let command = ChromeCommand::SetMode { mode: wanted };
        let Some(area_id) = viewport_area_of_screen(&self.entry.screen) else {
            return applied_chrome_command(&mut self.melyth, command);
        };

        let operation = PressedOperation::Chrome(command);
        let ran = ran_operator_in_area(&mut self.melyth, &mut self.entry, area_id, &operation);

        self.open_requested_popups();

        ran.is_some()
    }
}
