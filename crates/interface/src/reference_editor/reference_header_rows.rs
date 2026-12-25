use crate::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use crate::app_windows::form_table::form_of_table;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::panel_row::RegionLayout;
use crate::panels::row_look::RowLook;
use crate::reference_editor::reference_header_press::ReferenceHeaderPress;
use crate::reference_editor::reference_snapshot::ReferenceEditorSnapshot;
use crate::reference_editor::reference_view_state::ReferenceViewState;
use crate::region::properties_header::EDITOR_TYPE_CONTROL_ID;

const EDITOR_ICON: &str = "IMAGE_REFERENCE";
const HEADER_FORM: &str = include_str!("../../data/interface/forms/reference_header.tsv");

fn header_values(snapshot: &ReferenceEditorSnapshot, state: &ReferenceViewState) -> AppWindowSnapshot {
    let mode = snapshot.modes.by_id(state.mode.clone());
    let (title, icon) = mode.map_or(("", ""), |mode| (mode.title.as_str(), mode.icon.as_str()));
    let mut shown = AppWindowSnapshot::default()
        .with_text("editor_icon", EDITOR_ICON)
        .with_text("mode.title", title)
        .with_text("mode.icon", icon)
        .with_look("mode.look", RowLook::PLAIN.menu());
    let mut references = Vec::new();

    shown.operations.insert(EDITOR_TYPE_CONTROL_ID.to_owned(), PressedOperation::EditorTypeMenu);
    shown.operations.insert(
        ReferenceHeaderPress::ModeMenu.control_id(),
        PressedOperation::ReferenceHeader(ReferenceHeaderPress::ModeMenu),
    );

    for reference in &snapshot.references {
        let press = ReferenceHeaderPress::ShowReference(reference.id);
        let look = RowLook::PLAIN.pressed(state.active_reference == Some(reference.id));

        shown.looks.insert(format!("look.{}", reference.id), look);
        shown.operations.insert(press.control_id(), PressedOperation::ReferenceHeader(press));
        references.push(ListedEntry {
            id: reference.id.to_string(),
            label: reference.label(),
            detail: String::new(),
            enabled: true,
            picture: 0,
        });
    }

    shown.with_list("references", references)
}

pub fn header_layout(snapshot: &ReferenceEditorSnapshot, state: &ReferenceViewState) -> RegionLayout {
    form_of_table(HEADER_FORM, &header_values(snapshot, state))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::panel_row::PanelRow;

    fn controls_of(rows: &[PanelRow], shown: &mut Vec<String>) {
        for row in rows {
            match row {
                PanelRow::Operator { operation, .. } => shown.push(operation.control_id()),
                _ => controls_of(row.child_rows(), shown),
            }
        }
    }

    #[test]
    fn the_header_bar_loads_its_controls_from_the_table_in_order() {
        let layout = header_layout(&ReferenceEditorSnapshot::default(), &ReferenceViewState::default());
        let mut shown = Vec::new();

        controls_of(&layout.panels[0].body, &mut shown);

        assert!(matches!(layout.panels[0].body.as_slice(), [PanelRow::Bar { .. }]));
        assert_eq!(shown, [EDITOR_TYPE_CONTROL_ID.to_owned(), ReferenceHeaderPress::ModeMenu.control_id()]);
    }
}
