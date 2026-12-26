use std::path::Path;

use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};

use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::popup::menu_list_spec::MenuRow;
use crate::popup::popup_spec::{PopupContent, PopupSpec};

const RECENT_FILES_ROWS: [&str; 2] = ["menu.TOPBAR_MT_file_open_recent", "template.recent_files"];
const CLEAR_RECENT_FILES: &str = "Clear Recent Files List...";
const CLEAR_RECENT_ICON: &str = "TRASH";
const NO_RECENT_FILES: &str = "No Recent Files";

fn recent_file_row(path: &str) -> MenuRow {
    let file_name = Path::new(path).file_name().and_then(|name| name.to_str()).unwrap_or(path);
    let choice = OperatorChoice::of_parts(vec![ChoicePart::Text(path.to_owned())]);

    MenuRow {
        key: format!("{}.{path}", OperatorId::WM_OPEN_MAINFILE.idname()),
        label: file_name.to_owned(),
        tooltip: Some(path.to_owned()),
        operation: Some(ChoiceMenuOperation::Session(PressedOperation::of_choice(
            OperatorId::WM_OPEN_MAINFILE,
            choice,
        ))),
        ..MenuRow::default()
    }
}

fn clear_recent_row() -> MenuRow {
    MenuRow {
        key: OperatorId::WM_CLEAR_RECENT_FILES.idname().to_owned(),
        label: CLEAR_RECENT_FILES.to_owned(),
        icon: Some(CLEAR_RECENT_ICON.to_owned()),
        starts_group: true,
        operation: Some(ChoiceMenuOperation::Session(PressedOperation::of_choice(
            OperatorId::WM_CLEAR_RECENT_FILES,
            OperatorChoice::NONE,
        ))),
        ..MenuRow::default()
    }
}

fn recent_file_rows(recent_files: &[String]) -> Vec<MenuRow> {
    if recent_files.is_empty() {
        return vec![MenuRow { label: NO_RECENT_FILES.to_owned(), enabled: false, ..MenuRow::default() }];
    }

    recent_files.iter().map(|path| recent_file_row(path)).chain([clear_recent_row()]).collect()
}

fn listed_in_rows(rows: &mut Vec<MenuRow>, recent_files: &[String]) {
    if let Some(at) = rows.iter().position(|row| RECENT_FILES_ROWS.contains(&row.key.as_str())) {
        rows.splice(at..=at, recent_file_rows(recent_files));
    }

    for row in rows {
        listed_in_rows(&mut row.submenu, recent_files);
    }
}

pub fn list_recent_files(spec: &mut PopupSpec, recent_files: &[String]) {
    if let PopupContent::MenuList(list) = &mut spec.content {
        listed_in_rows(&mut list.rows, recent_files);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::melyth_screen_menus::reference_menu_popup_spec;
    use melyth_interface_draw::point_rect::PointRect;

    fn labels_of(menu: &str, recent_files: &[String]) -> Vec<(String, bool)> {
        let place = PointRect::new(0.0, 0.0, 800.0, 600.0);
        let mut spec =
            reference_menu_popup_spec(menu, place, place, false).unwrap_or_else(|| panic!("{menu} has rows"));

        list_recent_files(&mut spec, recent_files);

        let PopupContent::MenuList(list) = spec.content else { panic!("a menu is a menu list") };
        let recent = list.rows.iter().find(|row| row.key == "TOPBAR_MT_file_open_recent");
        let rows = recent.map_or(list.rows.as_slice(), |row| row.submenu.as_slice());

        rows.iter().map(|row| (row.label.clone(), row.enabled)).collect()
    }

    #[test]
    fn open_recent_lists_the_files_by_name_in_the_file_menu_and_on_its_own() {
        let recent = ["/work/first.melyth".to_owned(), "/work/second.blend".to_owned()];
        let expected = vec![
            ("first.melyth".to_owned(), true),
            ("second.blend".to_owned(), true),
            (CLEAR_RECENT_FILES.to_owned(), true),
        ];

        assert_eq!(labels_of("TOPBAR_MT_file", &recent), expected);
        assert_eq!(labels_of("TOPBAR_MT_file_open_recent", &recent), expected);
    }

    #[test]
    fn with_no_recent_files_one_disabled_row_says_so() {
        assert_eq!(labels_of("TOPBAR_MT_file", &[]), vec![(NO_RECENT_FILES.to_owned(), false)]);
    }

    #[test]
    fn a_recent_row_opens_its_whole_path() {
        let row = recent_file_row("/work/a.b/first.melyth");
        let Some(ChoiceMenuOperation::Session(PressedOperation::Operator { operator, choice })) = row.operation else {
            panic!("a recent file opens")
        };

        assert_eq!((operator, choice.free_text()), (OperatorId::WM_OPEN_MAINFILE, Some("/work/a.b/first.melyth")));
    }
}
