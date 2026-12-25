use melyth_screen_values::screen_layout::editor_kind::EditorKind;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorSwitch {
    GraphEditor,
    DopeSheet,
}

impl EditorSwitch {
    pub const ALL: [EditorSwitch; 2] = [EditorSwitch::GraphEditor, EditorSwitch::DopeSheet];

    pub fn control_id(self) -> &'static str {
        match self {
            EditorSwitch::GraphEditor => "property.area.type.graph_editor",
            EditorSwitch::DopeSheet => "property.area.type.dopesheet_editor",
        }
    }

    pub fn parse(control_id: &str) -> Option<EditorSwitch> {
        EditorSwitch::ALL.into_iter().find(|switch| switch.control_id() == control_id)
    }

    pub fn editor(self) -> EditorKind {
        let editor = match self {
            EditorSwitch::GraphEditor => OtherEditor::Graph,
            EditorSwitch::DopeSheet => OtherEditor::DopeSheet,
        };

        EditorKind::Other { editor }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hit_path::pressed_operation::PressedOperation;

    #[test]
    fn the_two_menu_rows_parse_to_the_editor_they_show() {
        for switch in EditorSwitch::ALL {
            assert_eq!(PressedOperation::parsed(switch.control_id()), Some(PressedOperation::SwitchEditor(switch)));
        }

        assert_eq!(EditorSwitch::GraphEditor.editor(), EditorKind::Other { editor: OtherEditor::Graph });
    }
}
