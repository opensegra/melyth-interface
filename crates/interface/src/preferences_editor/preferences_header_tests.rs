use super::*;

fn pressed_of(rows: &[PanelRow]) -> Vec<(String, String)> {
    rows.iter()
        .flat_map(|row| match row {
            PanelRow::Operator { operation, label, .. } => vec![(operation.control_id(), label.clone())],
            other => pressed_of(other.child_rows()),
        })
        .collect()
}

fn menu_id(menu: &str) -> String {
    PressedOperation::Menu { menu: menu.to_owned() }.control_id()
}

fn values_with(auto_save: bool, dirty: bool) -> HashMap<String, ShownValue> {
    HashMap::from([
        (AUTO_SAVE_PATH.to_owned(), ShownValue::Flag(auto_save)),
        (DIRTY_PATH.to_owned(), ShownValue::Flag(dirty)),
    ])
}

#[test]
fn the_preferences_header_draws_the_recorded_rows_in_the_reference_s_order() {
    let rows = preferences_header_rows(&values_with(false, false), true);
    let ids: Vec<String> = pressed_of(&rows).into_iter().map(|(id, _)| id).collect();

    assert_eq!(
        ids,
        vec![
            PressedOperation::EditorTypeMenu.control_id(),
            menu_id("USERPREF_MT_view"),
            menu_id("USERPREF_MT_save_load"),
            save_operation().control_id(),
        ]
    );
    assert!(matches!(rows.as_slice(), [PanelRow::Bar { children }] if children.contains(&PanelRow::FlexibleSpace)));
}

#[test]
fn auto_save_hides_the_save_button_and_a_dirty_state_marks_it() {
    let hidden = pressed_of(&preferences_header_rows(&values_with(true, false), true));
    let dirty = pressed_of(&preferences_header_rows(&values_with(false, true), true));

    assert!(hidden.iter().all(|(id, _)| *id != save_operation().control_id()));
    assert_eq!(dirty.last(), Some(&(save_operation().control_id(), "* Save Preferences".to_owned())));
}

#[test]
fn hidden_menus_collapse_into_the_recorded_editor_menus() {
    let ids: Vec<String> =
        pressed_of(&preferences_header_rows(&values_with(false, false), false)).into_iter().map(|(id, _)| id).collect();

    assert!(!ids.contains(&menu_id("USERPREF_MT_view")));
    assert_eq!(ids.last(), Some(&save_operation().control_id()));
}
