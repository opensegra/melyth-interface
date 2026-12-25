use super::*;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_interface::window_bars::workspace_operation::WorkspaceOperation;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_screen_values::workspace::workspace_shelf::WorkspaceShelf;

impl InterfaceSession {
    pub(super) fn ran_workspace_row(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::Operator { operator, choice } = operation else { return None };

        match *operator {
            OperatorId::SCREEN_WORKSPACE_CYCLE => Some(self.shown_next_workspace(choice.names(ChoiceWord::Prev))),
            OperatorId::WORKSPACE_DELETE_ALL_OTHERS => {
                let workspace = self.shown_workspace()?;

                Some(self.run_operator(&PressedOperation::Workspace(WorkspaceOperation::DeleteOthers { workspace })))
            }
            _ => None,
        }
    }

    pub(super) fn shelved_workspaces(&self) -> Vec<String> {
        let published = self.melyth.engine.published_snapshot();

        WorkspaceShelf::arranged_ids(&published.view().workspace_pins, self.workspace_order.iter().cloned())
    }
}
