use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::image_editor::image_editor_controls::ImageEditorPress;
use melyth_interface::image_editor_drawing::canvas_controls::{
    PRESENTED_ACTION, SHOWN_TEXT, TOOL_SETTINGS_BAR, control_layout,
};
use melyth_interface::panels::panel_row::PanelRow;
use melyth_interface::panels::row_look::{BarWidth, RowLook};

fn first_row(table: &str, texts: &[(&str, &str)], operation: Option<PressedOperation>, look: RowLook) -> PanelRow {
    let layout = control_layout(table, texts, operation, look);

    layout.panels.first().and_then(|panel| panel.body.first()).cloned().unwrap_or_else(|| panic!("no control"))
}

#[test]
fn a_tool_button_comes_from_the_presented_action_table() {
    let press = PressedOperation::ImagePress(ImageEditorPress::GizmoZoom);
    let shown = |enabled: &str, look: RowLook| {
        first_row(PRESENTED_ACTION, &[("tooltip", "Zoom"), ("enabled", enabled)], Some(press.clone()), look)
    };

    let PanelRow::Tooltip { text, children } = shown(SHOWN_TEXT, RowLook::PLAIN.pressed(true)) else {
        panic!("a tooltip row")
    };

    assert_eq!(text, "Zoom");
    assert!(matches!(
        &children[..],
        [PanelRow::Presented { look, children }]
            if *look == RowLook::PLAIN.pressed(true)
                && matches!(&children[..], [PanelRow::Operator { enabled: true, icon: None, .. }])
    ));

    let PanelRow::Tooltip { children, .. } = shown("", RowLook::PLAIN.flat()) else { panic!("a tooltip row") };

    assert!(matches!(
        &children[..],
        [PanelRow::Presented { look, children }]
            if *look == RowLook::PLAIN.flat() && matches!(&children[..], [PanelRow::Operator { enabled: false, .. }])
    ));
}

#[test]
fn the_tool_settings_bar_opens_with_its_titled_label() {
    let bar = first_row(TOOL_SETTINGS_BAR, &[("title", "Grab")], None, RowLook::points(120.0));

    assert!(matches!(
        &bar,
        PanelRow::Bar { children } if matches!(
            &children[..],
            [PanelRow::Presented { look, children }]
                if look.width == Some(BarWidth::Points(120.0))
                    && matches!(&children[..], [PanelRow::Label { text, .. }] if text == "Grab")
        )
    ));
}
