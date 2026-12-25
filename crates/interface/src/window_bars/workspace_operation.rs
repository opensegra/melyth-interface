use crate::window_bars::window_bar_operators::{
    ADD_WORKSPACE_MENU, compose_workspace_activation, compose_workspace_context_menu, compose_workspace_rename,
};
use melyth_action_values::operator_connection::OperatorId;
use melyth_actions::interface::workspace_actions::WorkspaceAction;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkspaceOperation {
    Activate { workspace: String },
    Rename { workspace: String },
    ContextMenu { workspace: String },
    AddMenu,
    Duplicate { workspace: String },
    Delete { workspace: String },
    DeleteOthers { workspace: String },
    ReorderToFront { workspace: String },
    ReorderToBack { workspace: String },
}

impl WorkspaceOperation {
    pub fn on_tab(operator: OperatorId, workspace: &str) -> Option<Self> {
        let workspace = workspace.to_owned();

        match operator {
            OperatorId::WORKSPACE_DUPLICATE => Some(Self::Duplicate { workspace }),
            OperatorId::WORKSPACE_DELETE => Some(Self::Delete { workspace }),
            OperatorId::WORKSPACE_DELETE_ALL_OTHERS => Some(Self::DeleteOthers { workspace }),
            OperatorId::WORKSPACE_REORDER_TO_FRONT => Some(Self::ReorderToFront { workspace }),
            OperatorId::WORKSPACE_REORDER_TO_BACK => Some(Self::ReorderToBack { workspace }),
            _ => None,
        }
    }

    pub fn operator_id(&self) -> String {
        match self {
            WorkspaceOperation::Activate { workspace } => compose_workspace_activation(workspace),
            WorkspaceOperation::Rename { workspace } => compose_workspace_rename(workspace),
            WorkspaceOperation::ContextMenu { workspace } => compose_workspace_context_menu(workspace),
            WorkspaceOperation::AddMenu => ADD_WORKSPACE_MENU.to_owned(),
            WorkspaceOperation::Duplicate { workspace } => on_workspace(OperatorId::WORKSPACE_DUPLICATE, workspace),
            WorkspaceOperation::Delete { workspace } => on_workspace(OperatorId::WORKSPACE_DELETE, workspace),
            WorkspaceOperation::DeleteOthers { workspace } => {
                on_workspace(OperatorId::WORKSPACE_DELETE_ALL_OTHERS, workspace)
            }
            WorkspaceOperation::ReorderToFront { workspace } => {
                on_workspace(OperatorId::WORKSPACE_REORDER_TO_FRONT, workspace)
            }
            WorkspaceOperation::ReorderToBack { workspace } => {
                on_workspace(OperatorId::WORKSPACE_REORDER_TO_BACK, workspace)
            }
        }
    }

    pub fn engine_action(&self) -> Option<WorkspaceAction> {
        match self {
            WorkspaceOperation::Duplicate { workspace } => {
                Some(WorkspaceAction::DuplicateWorkspace { workspace: Some(workspace.clone()) })
            }
            WorkspaceOperation::Delete { workspace } => {
                Some(WorkspaceAction::DeleteWorkspace { workspace: Some(workspace.clone()) })
            }
            WorkspaceOperation::ReorderToFront { workspace } => {
                Some(WorkspaceAction::ReorderWorkspaceToFront { workspace: Some(workspace.clone()) })
            }
            WorkspaceOperation::ReorderToBack { workspace } => {
                Some(WorkspaceAction::ReorderWorkspaceToBack { workspace: Some(workspace.clone()) })
            }
            WorkspaceOperation::Activate { .. }
            | WorkspaceOperation::Rename { .. }
            | WorkspaceOperation::ContextMenu { .. }
            | WorkspaceOperation::AddMenu
            | WorkspaceOperation::DeleteOthers { .. } => None,
        }
    }
}

fn on_workspace(operator: OperatorId, workspace: &str) -> String {
    format!("{}:{workspace}", operator.idname())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn context_rows_carry_their_engine_actions() {
        let delete = WorkspaceOperation::Delete { workspace: "Shading".to_owned() };
        let front = WorkspaceOperation::ReorderToFront { workspace: "Shading".to_owned() };

        assert_eq!(
            delete.engine_action(),
            Some(WorkspaceAction::DeleteWorkspace { workspace: Some("Shading".to_owned()) })
        );
        assert_eq!(
            front.engine_action(),
            Some(WorkspaceAction::ReorderWorkspaceToFront { workspace: Some("Shading".to_owned()) })
        );
        assert_eq!(delete.operator_id(), "workspace.delete:Shading");
        assert_eq!(WorkspaceOperation::AddMenu.engine_action(), None);
    }
}
