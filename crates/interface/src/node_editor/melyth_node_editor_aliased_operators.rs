use crate::operations::node_editor_operator::{InterfaceEdit, NodeItemEdit};
use melyth_action_values::rigging::driver::node_socket::SocketType;
use melyth_actions::node_operations::{InterfaceOperation, ItemListEdit};

pub fn item_list_edit(edit: &NodeItemEdit) -> ItemListEdit {
    match edit {
        NodeItemEdit::Add => ItemListEdit::Add { name: None, socket_type: None },
        NodeItemEdit::Remove { index } => ItemListEdit::Remove { index: *index },
        NodeItemEdit::MoveUp => ItemListEdit::MoveUp,
        NodeItemEdit::MoveDown => ItemListEdit::MoveDown,
        NodeItemEdit::Activate { index } => ItemListEdit::Activate { index: *index },
        NodeItemEdit::Rename { index, name } => ItemListEdit::Rename { index: *index, name: name.clone() },
    }
}

pub fn interface_operation(edit: &InterfaceEdit) -> InterfaceOperation {
    match edit {
        InterfaceEdit::AddSocket { is_input, panel } => InterfaceOperation::AddSocket {
            name: "Socket".to_owned(),
            socket_type: SocketType::Value,
            is_input: *is_input,
            panel: *panel,
        },
        InterfaceEdit::AddPanel => InterfaceOperation::AddPanel { name: "Panel".to_owned(), panel: None },
        InterfaceEdit::Remove { identifier } => InterfaceOperation::Remove { identifier: identifier.clone() },
        InterfaceEdit::Duplicate { identifier } => InterfaceOperation::Duplicate { identifier: identifier.clone() },
        InterfaceEdit::SetActive { identifier } => InterfaceOperation::SetActive { identifier: identifier.clone() },
        InterfaceEdit::MakePanelToggle { identifier } => {
            InterfaceOperation::MakePanelToggle { identifier: identifier.clone() }
        }
        InterfaceEdit::NewPanelToggle { identifier } => {
            InterfaceOperation::NewPanelToggle { identifier: identifier.clone() }
        }
        InterfaceEdit::UnlinkPanelToggle { identifier } => {
            InterfaceOperation::UnlinkPanelToggle { identifier: identifier.clone() }
        }
    }
}
