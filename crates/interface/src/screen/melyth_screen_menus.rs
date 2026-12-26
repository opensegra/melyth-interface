use crate::hit_path::menu_choice::{ChoiceMenuOperation, MenuChoice};
use crate::hit_path::pressed_operation::OperationChoice;
use crate::hit_path::pressed_operation::PressedOperation;
use std::collections::HashMap;

use crate::panels::header_menu::HeaderMenu;
use crate::panels::recorded_tables::{RecordedRowKind, RecordedRowRule, recorded_menu};
use crate::popup::colour_picker_spec::{ColourPickerSpec, PickerMode};
use crate::popup::menu_list_spec::{MenuListSpec, MenuRow, MenuSearchStart};
use crate::popup::popup_geometry::{PopupPlacement, SpecRect};
use crate::popup::popup_spec::{PopupContent, PopupSpec};
use crate::screen::menu_row_arrivals::row_arrival;
use crate::screen::menu_row_states::object_condition;
use crate::viewport_chrome::chrome_press::menu_rows_scale_y;
use crate::viewport_chrome::melyth_header_menus::NODE_TOOLS_MENU;
use crate::window_bars::workspace_operation::WorkspaceOperation;
use melyth_actions::operator_names::app_shell_operators::app_shell_operator_words;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_interface_draw::point_rect::PointRect;

fn spec_rect(rect: PointRect) -> SpecRect {
    SpecRect { x: rect.x, y: rect.y, width: rect.width, height: rect.height }
}

fn menu_row_of(option: &ChoiceOption) -> MenuRow {
    MenuRow {
        key: option.identifier.clone(),
        label: option.label.clone(),
        icon: option.icon.clone(),
        enabled: option.arrives.is_none(),
        ..MenuRow::default()
    }
}

pub fn menu_popup_spec(_control_id: &str, options: &[ChoiceOption], below: PointRect, confine: PointRect) -> PopupSpec {
    PopupSpec {
        anchor: spec_rect(below),
        confine: spec_rect(confine),
        placement: PopupPlacement::BelowAnchor,
        opened_seconds: 0.0,
        closes_on_leave: false,
        anchor_shows_text: true,
        content: PopupContent::MenuList(MenuListSpec {
            rows: options.iter().map(menu_row_of).collect(),
            ..MenuListSpec::default()
        }),
    }
}

pub fn colour_picker_popup_spec(
    control_id: &str,
    colour: Rgba,
    has_alpha: bool,
    below: PointRect,
    confine: PointRect,
) -> PopupSpec {
    PopupSpec {
        anchor: spec_rect(below),
        confine: spec_rect(confine),
        placement: PopupPlacement::BelowAnchor,
        opened_seconds: 0.0,
        closes_on_leave: false,
        anchor_shows_text: false,
        content: PopupContent::ColourPicker(ColourPickerSpec {
            control_id: control_id.to_owned(),
            colour: [colour.red, colour.green, colour.blue, colour.alpha],
            has_alpha,
            mode: PickerMode::Hsv,
        }),
    }
}

pub fn operation_menu_popup_spec(
    control_id: &str,
    choices: &[OperationChoice],
    below: PointRect,
    confine: PointRect,
) -> PopupSpec {
    let options: Vec<ChoiceOption> = choices.iter().map(|choice| choice.option.clone()).collect();
    let mut spec = menu_popup_spec(control_id, &options, below, confine);

    if let PopupContent::MenuList(list) = &mut spec.content {
        list.rows_scale_y = menu_rows_scale_y(choices);
        for (row, choice) in list.rows.iter_mut().zip(choices) {
            row.operation = Some(ChoiceMenuOperation::Region(choice.operation.clone()));
        }
    }

    spec
}

const WORKSPACE_MENU: &str = "TOPBAR_MT_workspace_menu";
const DEEPEST_SUBMENU: usize = 6;

fn operator_titles() -> HashMap<String, String> {
    app_shell_operator_words()
        .into_iter()
        .map(|words| (words.id.clone(), words.menu_title.unwrap_or(words.title)))
        .collect()
}

fn labelled(row: &RecordedRowRule, titles: &HashMap<String, String>) -> String {
    if !row.title.is_empty() {
        return row.title.clone();
    }

    titles.get(&row.key).cloned().unwrap_or_else(|| row.key.clone())
}

fn parse_recorded_menu_rows(rows: &[RecordedRowRule], titles: &HashMap<String, String>, depth: usize) -> Vec<MenuRow> {
    let mut built: Vec<MenuRow> = Vec::new();
    let mut starts_group = false;

    for row in rows {
        if row.kind == RecordedRowKind::Separator {
            starts_group = !built.is_empty();

            continue;
        }

        let label = labelled(row, titles);
        let arrives = row_arrival(row);
        let submenu = match row.kind {
            RecordedRowKind::Submenu if depth < DEEPEST_SUBMENU => {
                let inner = recorded_menu(&row.key).map(|menu| menu.rows.as_slice()).unwrap_or_default();

                parse_recorded_menu_rows(inner, titles, depth + 1)
            }
            RecordedRowKind::Choices => parse_recorded_menu_rows(&row.choices, titles, depth + 1),
            _ => Vec::new(),
        };

        let opens_a_submenu = matches!(row.kind, RecordedRowKind::Submenu | RecordedRowKind::Choices);
        let empty_submenu = opens_a_submenu && submenu.is_empty();

        let operation = match row.kind {
            RecordedRowKind::Operation | RecordedRowKind::Property => PressedOperation::parsed(&row.key)
                .or_else(|| PressedOperation::parsed(&row.key.to_lowercase()))
                .map(ChoiceMenuOperation::Session),
            _ => None,
        };

        built.push(MenuRow {
            key: row.key.clone(),
            operation,
            label,
            icon: row.icon.clone(),
            enabled: arrives.is_none() && row.kind != RecordedRowKind::Label && !empty_submenu,
            heading: row.kind == RecordedRowKind::Label,
            arrives,
            starts_group: std::mem::take(&mut starts_group),
            submenu,
            shown_when: row.shown_when.as_deref().and_then(object_condition),
            ..MenuRow::default()
        });
    }

    built
}

pub fn rows_of_recorded_menu(menu: &str) -> Vec<MenuRow> {
    let rows = recorded_menu(menu).map(|recorded| recorded.rows.as_slice()).unwrap_or_default();

    parse_recorded_menu_rows(rows, &operator_titles(), 0)
}

fn workspace_context_rows(workspace_id: &str) -> Vec<MenuRow> {
    let mut rows = rows_of_recorded_menu(WORKSPACE_MENU);

    for row in &mut rows {
        let pressed = row.operation.as_ref().and_then(|operation| operation.operation().operator());
        let Some(on_tab) = pressed.and_then(|operator| WorkspaceOperation::on_tab(operator, workspace_id)) else {
            continue;
        };

        row.key = on_tab.operator_id();
        row.operation = Some(ChoiceMenuOperation::Session(PressedOperation::Workspace(on_tab)));
    }

    rows
}

pub fn workspace_context_popup_spec(workspace_id: &str, below: PointRect, confine: PointRect) -> PopupSpec {
    PopupSpec {
        anchor: spec_rect(below),
        confine: spec_rect(confine),
        placement: PopupPlacement::BelowAnchor,
        opened_seconds: 0.0,
        closes_on_leave: false,
        anchor_shows_text: false,
        content: PopupContent::MenuList(MenuListSpec {
            title: Some("Workspace".to_owned()),
            rows: workspace_context_rows(workspace_id),
            ..MenuListSpec::default()
        }),
    }
}

pub fn reference_menu_popup_spec(
    menu: &str,
    below: PointRect,
    confine: PointRect,
    anchor_shows_text: bool,
) -> Option<PopupSpec> {
    let menu = recorded_menu(menu)?;
    let rows = parse_recorded_menu_rows(&menu.rows, &operator_titles(), 0);

    if rows.is_empty() && menu.id != NODE_TOOLS_MENU {
        return None;
    }

    Some(PopupSpec {
        anchor: spec_rect(below),
        confine: spec_rect(confine),
        placement: PopupPlacement::BelowAnchor,
        opened_seconds: 0.0,
        closes_on_leave: false,
        anchor_shows_text,
        content: PopupContent::MenuList(MenuListSpec {
            title: Some(menu.title.clone()),
            rows,
            search_start: Some(match menu.searches_on_key_press {
                true => MenuSearchStart::Letters,
                false => MenuSearchStart::Space,
            }),
            searched_menu: Some(menu.id.clone()),
            ..MenuListSpec::default()
        }),
    })
}

pub fn collapsed_menus_popup_spec(menus: &[HeaderMenu], below: PointRect, confine: PointRect) -> Option<PopupSpec> {
    let titles = operator_titles();
    let rows: Vec<MenuRow> = menus
        .iter()
        .map(|menu| {
            let inner = recorded_menu(&menu.menu_id).map(|recorded| recorded.rows.as_slice()).unwrap_or_default();
            let submenu = parse_recorded_menu_rows(inner, &titles, 1);

            MenuRow {
                key: menu.menu_id.clone(),
                label: menu.title.clone(),
                enabled: !submenu.is_empty(),
                submenu,
                ..MenuRow::default()
            }
        })
        .collect();

    if rows.is_empty() {
        return None;
    }

    Some(PopupSpec {
        anchor: spec_rect(below),
        confine: spec_rect(confine),
        placement: PopupPlacement::BelowAnchor,
        opened_seconds: 0.0,
        closes_on_leave: false,
        anchor_shows_text: false,
        content: PopupContent::MenuList(MenuListSpec { rows, ..MenuListSpec::default() }),
    })
}

pub fn chosen_session_operation(choice: &MenuChoice) -> Option<PressedOperation> {
    match choice {
        MenuChoice::Session(operation) => Some(operation.clone()),
        MenuChoice::Value(_) | MenuChoice::Region(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timeline::timeline_operators::{TOGGLE_KEYS_FROM_SELECTED_ONLY, TimelineOperation};
    use crate::viewport_chrome::chrome_command::ChromeCommand;
    use melyth_action_values::operator_connection::OperatorId;

    fn option(identifier: &str, label: &str) -> ChoiceOption {
        ChoiceOption {
            identifier: identifier.to_owned(),
            label: label.to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        }
    }

    #[test]
    fn every_choice_becomes_a_row_that_keeps_its_identifier() {
        let options = [option("front", "Front"), option("back", "Back")];
        let spec = menu_popup_spec(
            "mode",
            &options,
            PointRect::new(4.0, 8.0, 40.0, 20.0),
            PointRect::new(0.0, 0.0, 900.0, 600.0),
        );

        let PopupContent::MenuList(list) = &spec.content else { panic!("a menu is a menu list") };

        assert_eq!(list.rows.len(), 2);
        assert_eq!(list.rows[0].key, "front");
        assert_eq!(list.rows[1].label, "Back");
        assert_eq!(spec.anchor.x, 4.0);
    }

    #[test]
    fn a_reference_menu_builds_its_rows_from_the_recorded_table() {
        let bounds = PointRect::new(0.0, 0.0, 1280.0, 772.0);
        let Some(spec) =
            reference_menu_popup_spec("VIEW3D_MT_view", PointRect::new(184.0, 4.0, 39.0, 20.0), bounds, true)
        else {
            panic!("VIEW3D_MT_view is recorded");
        };

        let PopupContent::MenuList(list) = &spec.content else { panic!("a menu is a menu list") };

        assert!(list.rows.len() > 4, "{} rows", list.rows.len());
        assert!(list.rows.iter().any(|row| !row.submenu.is_empty()), "no submenu among {} rows", list.rows.len());
        assert!(list.rows.iter().any(|row| row.starts_group), "no group among {} rows", list.rows.len());
        assert_eq!(reference_menu_popup_spec("NOT_A_MENU", PointRect::default(), bounds, true), None);
    }

    #[test]
    fn a_tool_group_menu_doubles_its_row_height() {
        let options = vec![ChoiceOption {
            identifier: "Add Cone".to_owned(),
            label: "Add Cone".to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        }];
        let below = PointRect::new(0.0, 0.0, 10.0, 10.0);
        let bounds = PointRect::new(0.0, 0.0, 900.0, 600.0);
        let picks = vec![OperationChoice {
            option: options[0].clone(),
            operation: PressedOperation::Chrome(ChromeCommand::PickGroupTool {
                head: "Add Cube".to_owned(),
                title: "Add Cone".to_owned(),
            }),
        }];
        let grouped = operation_menu_popup_spec("tool_group", &picks, below, bounds);
        let plain = menu_popup_spec("mode", &options, below, bounds);
        let scale_of = |spec: &PopupSpec| match &spec.content {
            PopupContent::MenuList(list) => list.rows_scale_y,
            _ => None,
        };

        assert_eq!(scale_of(&grouped), Some(2.0));
        assert_eq!(scale_of(&plain), None);
    }

    fn rows_carry(rows: &[MenuRow], operation: &ChoiceMenuOperation) -> bool {
        rows.iter().any(|row| row.operation.as_ref() == Some(operation) || rows_carry(&row.submenu, operation))
    }

    #[test]
    fn a_row_picked_in_a_reference_menu_carries_the_operation_to_run() {
        let bounds = PointRect::new(0.0, 0.0, 1200.0, 800.0);
        let spec = reference_menu_popup_spec("VIEW3D_MT_view", bounds, bounds, false)
            .unwrap_or_else(|| panic!("the View menu is recorded"));
        let PopupContent::MenuList(list) = &spec.content else { panic!("a reference menu is a menu list") };

        let camera = PressedOperation::of_operator(OperatorId::VIEW3D_VIEW_CAMERA);
        let carried = rows_carry(&list.rows, &ChoiceMenuOperation::Session(camera.clone()));

        assert!(carried);
        assert_eq!(chosen_session_operation(&MenuChoice::Session(camera.clone())), Some(camera.clone()));
        assert_eq!(chosen_session_operation(&MenuChoice::Value("x".to_owned())), None);
        assert_eq!(chosen_session_operation(&MenuChoice::Region(camera)), None);
    }

    #[test]
    fn a_choice_that_has_not_arrived_is_shown_disabled() {
        let unarrived = ChoiceOption { arrives: Some("#142".to_owned()), ..option("later", "Later") };
        let spec = menu_popup_spec(
            "mode",
            &[unarrived],
            PointRect::new(0.0, 0.0, 10.0, 10.0),
            PointRect::new(0.0, 0.0, 900.0, 600.0),
        );

        let PopupContent::MenuList(list) = &spec.content else { panic!("a menu is a menu list") };

        assert!(!list.rows[0].enabled);
    }

    #[test]
    fn the_timeline_view_menu_s_only_show_selected_row_runs_its_typed_toggle() {
        let bounds = PointRect::new(0.0, 0.0, 1200.0, 800.0);
        let spec = reference_menu_popup_spec("TIME_MT_view", bounds, bounds, false)
            .unwrap_or_else(|| panic!("the Timeline's View menu is recorded"));
        let PopupContent::MenuList(list) = &spec.content else { panic!("a reference menu is a menu list") };

        let toggle = PressedOperation::Timeline(TimelineOperation::ToggleKeysFromSelectedOnly);
        let row = list.rows.iter().find(|row| row.key == TOGGLE_KEYS_FROM_SELECTED_ONLY);
        let row = row.unwrap_or_else(|| panic!("the View menu holds Only Show Selected"));

        assert_eq!(row.operation, Some(ChoiceMenuOperation::Session(toggle)));
        assert!(row.enabled);
    }

    #[test]
    fn a_choices_row_opens_its_choices_and_each_runs_its_own_operation() {
        let rows = rows_of_recorded_menu("VIEW3D_MT_edit_lattice");
        let flip = rows
            .iter()
            .find(|row| row.label == "Flip (Distortion Free)")
            .unwrap_or_else(|| panic!("the Lattice menu holds the flip row"));

        assert!(flip.enabled);
        assert_eq!(flip.submenu.len(), 3);
        assert_eq!(flip.submenu[1].key, "lattice.flip.v");
        assert!(flip.submenu.iter().all(|row| row.enabled && row.operation.is_some()));
    }

    #[test]
    fn workspace_context_rows_run_typed_operations_in_the_reference_order() {
        let rows = workspace_context_rows("Shading");
        let labels: Vec<&str> = rows.iter().map(|row| row.label.as_str()).collect();

        assert_eq!(
            labels,
            [
                "Duplicate",
                "Delete",
                "Reorder to Front",
                "Reorder to Back",
                "Previous Workspace",
                "Next Workspace",
                "Delete Other Workspaces"
            ]
        );
        assert!(rows.iter().all(|row| row.enabled && row.arrives.is_none()));
        assert!(rows[2].starts_group && rows[4].starts_group && rows[6].starts_group);
        assert_eq!(rows[6].key, "workspace.delete_all_others:Shading");
        assert_eq!(
            rows[1].operation,
            Some(ChoiceMenuOperation::Session(PressedOperation::Workspace(WorkspaceOperation::Delete {
                workspace: "Shading".to_owned()
            })))
        );
        assert_eq!(rows[0].key, "workspace.duplicate:Shading");
    }
}
