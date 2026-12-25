use melyth_interface::app_windows::app_window_snapshot::AppWindowSnapshot;
use melyth_interface::app_windows::form_table::form_of_table;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::node_editor::node_row_widgets::{GIZMO_ROW, LABEL_ROW, VECTOR_ROW};
use melyth_interface::operations::node_editor_operator::NodeEditorOperator;
use melyth_interface::panels::panel_row::PanelRow;
use melyth_interface::panels::row_look::RowLook;
use melyth_interface_draw::layout_tree::{LabelAlignment, PropertyControl};

fn first_row(table: &str, snapshot: &AppWindowSnapshot) -> PanelRow {
    let layout = form_of_table(table, snapshot);

    layout.panels.first().and_then(|panel| panel.body.first()).cloned().unwrap_or_else(|| panic!("no row"))
}

#[test]
fn a_vector_socket_row_is_a_titled_column_with_the_supplied_control() {
    let control = PropertyControl::Colour { has_alpha: false };
    let mut snapshot =
        AppWindowSnapshot::of_texts(&[("label", "Offset"), ("path", "node.4.input.reals.Offset")], Vec::new());

    snapshot.controls.insert("node.4.input.reals.Offset".to_owned(), control.clone());

    let PanelRow::Column { children, aligned: false, .. } = first_row(VECTOR_ROW, &snapshot) else {
        panic!("a spaced column")
    };

    assert!(matches!(
        &children[..],
        [PanelRow::StyledLabel { text, alignment: LabelAlignment::Left, .. }, PanelRow::Property { label, control: shown, .. }]
            if text == "Offset" && label.is_empty() && *shown == control
    ));
}

#[test]
fn an_inactive_label_row_and_an_output_label_come_from_the_label_table() {
    let snapshot =
        AppWindowSnapshot::of_texts(&[("inactive", "1"), ("label", "Result"), ("alignment", "right")], Vec::new());

    let PanelRow::Inactive { children } = first_row(LABEL_ROW, &snapshot) else { panic!("an inactive row") };

    assert!(matches!(
        &children[..],
        [PanelRow::StyledLabel { text, alignment: LabelAlignment::Right, .. }] if text == "Result"
    ));
}

#[test]
fn an_unpinned_gizmo_is_an_icon_label_and_a_pin_is_a_presented_operator() {
    let PanelRow::Label { icon, .. } = first_row(GIZMO_ROW, &AppWindowSnapshot::default()) else {
        panic!("an icon label")
    };

    assert_eq!(icon.as_deref(), Some("EMPTY_ARROWS"));

    let operation = PressedOperation::NodeEditor(NodeEditorOperator::SetPanelOpen {
        node: 4,
        panel: "Panel".to_owned(),
        open: true,
    });
    let pinned = AppWindowSnapshot::of_texts(&[("pin", "1")], vec![("operation", operation)])
        .with_look("look", RowLook::PLAIN.flat().pressed(true));

    let PanelRow::Tooltip { children, .. } = first_row(GIZMO_ROW, &pinned) else { panic!("a tooltip row") };

    assert!(matches!(
        &children[..],
        [PanelRow::Presented { look, children }]
            if *look == RowLook::PLAIN.flat().pressed(true) && matches!(&children[..], [PanelRow::Operator { .. }])
    ));
}
