use melyth_action_values::operator_connection::OperatorId;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::row_operation::PanelTemplate;
use crate::panels::header_bars::header_bar_rows;
use crate::panels::panel_row::PanelRow;
use crate::top_bar::top_bar_header_rows::{
    TOP_BAR_EDITOR_MENUS, TOP_BAR_HEADER_REGION, TOP_BAR_SPACE, TopBarHeaderValues, pressed_of, recorded_top_bar_menus,
};

fn left_header_rows(shows_menus: bool, area_maximized: bool) -> Vec<PanelRow> {
    let values = TopBarHeaderValues::left_side(shows_menus, area_maximized);

    header_bar_rows(TOP_BAR_SPACE, TOP_BAR_HEADER_REGION, &values.bar_values())
}

fn laid_rows(rows: &[PanelRow]) -> Vec<&PanelRow> {
    rows.iter()
        .flat_map(|row| match row {
            PanelRow::Bar { children } | PanelRow::Row { children, .. } | PanelRow::Pulldown { children } => {
                laid_rows(children)
            }
            other => vec![other],
        })
        .collect()
}

fn controls_of(rows: &[PanelRow]) -> Vec<(String, String, bool)> {
    laid_rows(rows)
        .into_iter()
        .filter_map(pressed_of)
        .map(|(operation, label, has_icon)| (operation.control_id(), label.to_owned(), has_icon))
        .collect()
}

fn enabled_of(rows: &[PanelRow], control_id: &str) -> Option<bool> {
    rows.iter().find_map(|row| match row {
        PanelRow::Operator { operation, enabled, .. } if operation.control_id() == control_id => Some(*enabled),
        other => enabled_of(other.child_rows(), control_id),
    })
}

#[test]
fn the_recorded_menus_are_the_application_menu_then_file_edit_render_window_and_help() {
    let menus = recorded_top_bar_menus();

    assert_eq!(
        menus,
        [
            "TOPBAR_MT_blender",
            "TOPBAR_MT_file",
            "TOPBAR_MT_edit",
            "TOPBAR_MT_render",
            "TOPBAR_MT_window",
            "TOPBAR_MT_help"
        ]
    );
}

#[test]
fn the_left_header_shows_the_logo_menu_and_the_recorded_menus_then_the_tabs() {
    let rows = left_header_rows(true, false);
    let controls = controls_of(&rows);

    assert_eq!(controls[0], ("menu.TOPBAR_MT_blender".to_owned(), String::new(), true), "the logo has no title");
    assert_eq!(
        controls[1..6].iter().map(|(_, label, _)| label.as_str()).collect::<Vec<&str>>(),
        ["File", "Edit", "Render", "Window", "Help"]
    );

    let separators = laid_rows(&rows).into_iter().filter(|row| {
        let PanelRow::Separator = row else { return false };

        true
    });

    assert_eq!(separators.count(), 1, "the recorded line separator parts the menus from the tabs");

    let tabs = laid_rows(&rows).into_iter().filter_map(pressed_of).any(|(operation, _, _)| {
        matches!(operation, PressedOperation::Template { template: PanelTemplate::IdTabs, .. })
    });

    assert!(tabs, "the recorded tabs template places the workspace tabs");
}

#[test]
fn hidden_menus_collapse_into_one_menu_titled_with_the_application_name() {
    let rows = left_header_rows(false, false);
    let collapsed = laid_rows(&rows).into_iter().filter_map(pressed_of).find_map(|(operation, _, _)| match operation {
        PressedOperation::CollapsedMenus { editor_menus, menus } => Some((editor_menus.clone(), menus.clone())),
        _ => None,
    });
    let (editor_menus, menus) = collapsed.unwrap_or_else(|| panic!("no collapsed menu in {rows:?}"));

    assert_eq!(editor_menus, TOP_BAR_EDITOR_MENUS);
    assert_eq!(
        menus.iter().map(|menu| menu.title.as_str()).collect::<Vec<&str>>(),
        ["Melyth", "File", "Edit", "Render", "Window", "Help"]
    );
    assert!(!controls_of(&rows).iter().any(|(control_id, _, _)| control_id == "menu.TOPBAR_MT_file"));
}

#[test]
fn a_maximized_area_offers_back_to_previous_in_place_of_the_tabs() {
    let rows = left_header_rows(true, true);
    let back = PressedOperation::of_operator(OperatorId::SCREEN_BACK_TO_PREVIOUS).control_id();
    let controls = controls_of(&rows);

    assert!(controls.contains(&(back.clone(), "Back to Previous".to_owned(), true)), "{controls:?}");
    assert_eq!(enabled_of(&rows, &back), Some(true));
    assert!(!laid_rows(&rows).into_iter().filter_map(pressed_of).any(|(operation, _, _)| {
        matches!(operation, PressedOperation::Template { template: PanelTemplate::IdTabs, .. })
    }));
}
