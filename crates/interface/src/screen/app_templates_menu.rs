use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};
use melyth_engine_session::installed_app_template::InstalledAppTemplate;

use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::popup::menu_list_spec::MenuRow;
use crate::popup::popup_spec::{PopupContent, PopupSpec};

const GENERAL_ROW: &str = "wm.read_homefile.no_app_template";
const TEMPLATE_ICON: &str = "FILE_NEW";

fn template_row(template: &InstalledAppTemplate) -> MenuRow {
    let choice = OperatorChoice::of_parts(vec![ChoicePart::Text(template.folder_name.clone())]);

    MenuRow {
        key: format!("{}.{}", OperatorId::WM_READ_HOMEFILE.idname(), template.folder_name),
        label: template.name.clone(),
        icon: Some(TEMPLATE_ICON.to_owned()),
        operation: Some(ChoiceMenuOperation::Session(PressedOperation::of_choice(
            OperatorId::WM_READ_HOMEFILE,
            choice,
        ))),
        ..MenuRow::default()
    }
}

fn holds_general_row(rows: &[MenuRow]) -> bool {
    rows.iter().any(|row| row.key == GENERAL_ROW || holds_general_row(&row.submenu))
}

fn listed_in_rows(rows: &mut Vec<MenuRow>, templates: &[InstalledAppTemplate]) {
    if rows.iter().any(|row| row.key == GENERAL_ROW) {
        rows.retain(|row| !templates.iter().any(|template| template.name == row.label));
    }

    if let Some(at) = rows.iter().position(|row| row.key == GENERAL_ROW) {
        rows.splice(at + 1..at + 1, templates.iter().map(template_row));
    }

    for row in rows {
        listed_in_rows(&mut row.submenu, templates);
    }
}

pub fn list_app_templates(spec: &mut PopupSpec, installed: impl FnOnce() -> Vec<InstalledAppTemplate>) {
    let PopupContent::MenuList(list) = &mut spec.content else { return };

    if holds_general_row(&list.rows) {
        listed_in_rows(&mut list.rows, &installed());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::melyth_screen_menus::reference_menu_popup_spec;
    use melyth_interface_draw::point_rect::PointRect;

    fn template(folder_name: &str, name: &str) -> InstalledAppTemplate {
        InstalledAppTemplate { folder_name: folder_name.to_owned(), name: name.to_owned(), has_startup_file: true }
    }

    fn rows_of(menu: &str, installed: impl FnOnce() -> Vec<InstalledAppTemplate>) -> Vec<MenuRow> {
        let place = PointRect::new(0.0, 0.0, 800.0, 600.0);
        let mut spec =
            reference_menu_popup_spec(menu, place, place, false).unwrap_or_else(|| panic!("{menu} has rows"));

        list_app_templates(&mut spec, installed);

        let PopupContent::MenuList(list) = spec.content else { panic!("a menu is a menu list") };

        list.rows
    }

    #[test]
    fn new_file_lists_the_installed_templates_after_general() {
        let rows = rows_of("TOPBAR_MT_file_new", || vec![template("harbour_yard", "Harbour Yard")]);
        let general = rows.iter().position(|row| row.key == GENERAL_ROW).unwrap_or_else(|| panic!("General is shown"));
        let added = &rows[general + 1];
        let Some(ChoiceMenuOperation::Session(PressedOperation::Operator { operator, choice })) = &added.operation
        else {
            panic!("a template starts a new file")
        };

        assert_eq!(added.label, "Harbour Yard");
        assert_eq!((*operator, choice.free_text()), (OperatorId::WM_READ_HOMEFILE, Some("harbour_yard")));
    }

    #[test]
    fn an_installed_template_takes_the_place_of_the_one_with_its_name() {
        let rows = rows_of("TOPBAR_MT_file_new", || vec![template("Sculpting", "Sculpting")]);
        let named: Vec<&str> =
            rows.iter().filter(|row| row.label == "Sculpting").map(|row| row.key.as_str()).collect();

        assert_eq!(named, ["wm.read_homefile.Sculpting"]);
    }

    #[test]
    fn a_menu_without_new_file_never_reads_the_templates() {
        rows_of("TOPBAR_MT_edit", || panic!("nothing to list"));
    }
}
