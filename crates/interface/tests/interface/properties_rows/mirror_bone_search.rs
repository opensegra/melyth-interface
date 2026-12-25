use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_interface::components::component_kind::{ComponentKind, component_of_leaf};
use melyth_interface::panels::panel_row::PanelRow;
use melyth_interface::panels::panel_tables::panels_of_tab;

const ANIMATION_TAB: &str = "sidebar.animation";
const MIRROR_PANEL: &str = "VIEW3D_PT_copy_global_transform_mirror";
const MIRROR_BONE: &str = "anim_mirror_bone";

fn bone_rows_of(rows: &[PanelRow], found: &mut Vec<PanelRow>) {
    for row in rows {
        match row {
            PanelRow::Property { field, .. } if field.path().ends_with(MIRROR_BONE) => found.push(row.clone()),
            PanelRow::Shown { children, .. }
            | PanelRow::Row { children, .. }
            | PanelRow::Column { children, .. }
            | PanelRow::Tooltip { children, .. } => bone_rows_of(children, found),
            _ => {}
        }
    }
}

fn mirror_bone_rows() -> Vec<PanelRow> {
    let mut found = Vec::new();

    for panel in panels_of_tab(ANIMATION_TAB).iter().filter(|panel| panel.id == MIRROR_PANEL) {
        bone_rows_of(&panel.body, &mut found);
    }

    found
}

#[test]
fn the_mirror_bone_is_a_search_in_the_armature_states_and_a_text_field_otherwise() {
    let rows = mirror_bone_rows();
    let searches = rows
        .iter()
        .filter(|row| matches!(row, PanelRow::Property { control: PropertyControl::Search { .. }, .. }))
        .count();
    let texts =
        rows.iter().filter(|row| matches!(row, PanelRow::Property { control: PropertyControl::Text, .. })).count();

    assert_eq!((searches, texts), (2, 1), "{rows:?}");
}

#[test]
fn a_search_row_is_drawn_by_the_search_menu_component() {
    let rows = mirror_bone_rows();
    let search = rows
        .iter()
        .find(|row| matches!(row, PanelRow::Property { control: PropertyControl::Search { .. }, .. }))
        .unwrap_or_else(|| panic!("no search row in {rows:?}"));

    assert_eq!(component_of_leaf(search), Some(ComponentKind::SearchMenu));
}
