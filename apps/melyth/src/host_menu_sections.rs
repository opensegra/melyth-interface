use std::collections::HashMap;

use melyth_actions::operator_names::app_shell_operators::{app_shell_operator_words, arrival_of};
use melyth_interface::panels::recorded_tables::{RecordedRowKind, RecordedRowRule, recorded_menu};
use melyth_screen_values::main_menu_bar::{MainMenuPlacement, MainMenuSectionShown, shown_main_menu_sections};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2::sel;
use objc2_app_kit::{NSMenu, NSMenuItem};
use objc2_foundation::{NSString, NSUserDefaults};

use crate::host_menu_choices::{HostMenuChoices, tag_of_operator};

const MELYTH_TOOLS_PREFERENCE: &str = "showsMelythTools";
const DEEPEST_SUBMENU: usize = 6;

pub fn shows_melyth_tools() -> bool {
    NSUserDefaults::standardUserDefaults().boolForKey(&NSString::from_str(MELYTH_TOOLS_PREFERENCE))
}

fn operator_titles() -> HashMap<String, String> {
    app_shell_operator_words()
        .into_iter()
        .map(|words| (words.id.clone(), words.menu_title.unwrap_or(words.title)))
        .collect()
}

fn row_is_hidden(row: &RecordedRowRule, shown: &MainMenuSectionShown) -> bool {
    if row.kind == RecordedRowKind::Operation {
        return shown.hidden_operations.contains(&row.key);
    }

    row.arrives.is_some() && shown.hidden_label_prefixes.iter().any(|prefix| row.title.starts_with(prefix.as_str()))
}

fn operator_item(
    id: &str,
    label: &str,
    target: &Retained<HostMenuChoices>,
    main: MainThreadMarker,
) -> Retained<NSMenuItem> {
    let row_item = NSMenuItem::new(main);

    row_item.setTitle(&NSString::from_str(label));
    row_item.setTag(tag_of_operator(id));

    if arrival_of(id).is_some() {
        row_item.setEnabled(false);

        return row_item;
    }

    unsafe {
        row_item.setAction(Some(sel!(melythRunOperator:)));
        row_item.setTarget(Some(target));
    }

    row_item
}

fn shown_label(row: &RecordedRowRule, titles: &HashMap<String, String>) -> String {
    if !row.title.is_empty() {
        return row.title.clone();
    }

    titles.get(&row.key).cloned().unwrap_or_else(|| row.key.clone())
}

fn disabled_item(label: &str, main: MainThreadMarker) -> Retained<NSMenuItem> {
    let row_item = NSMenuItem::new(main);

    row_item.setTitle(&NSString::from_str(label));
    row_item.setEnabled(false);

    row_item
}

fn row_items(
    rows: &[RecordedRowRule],
    shown: &MainMenuSectionShown,
    titles: &HashMap<String, String>,
    target: &Retained<HostMenuChoices>,
    depth: usize,
    main: MainThreadMarker,
) -> Vec<Retained<NSMenuItem>> {
    let mut items = Vec::new();

    for row in rows {
        if row_is_hidden(row, shown) {
            continue;
        }

        let label = shown_label(row, titles);

        match row.kind {
            RecordedRowKind::Separator => items.push(NSMenuItem::separatorItem(main)),
            RecordedRowKind::Operation => items.push(operator_item(&row.key, &label, target, main)),
            RecordedRowKind::Submenu if depth < DEEPEST_SUBMENU => {
                let row_item = NSMenuItem::new(main);
                let nested = NSMenu::new(main);
                let inner = recorded_menu(&row.key).map(|menu| menu.rows.as_slice()).unwrap_or_default();

                nested.setTitle(&NSString::from_str(&label));
                row_item.setTitle(&NSString::from_str(&label));

                for nested_item in row_items(inner, shown, titles, target, depth + 1, main) {
                    nested.addItem(&nested_item);
                }

                if nested.numberOfItems() == 0 {
                    items.push(disabled_item(&label, main));

                    continue;
                }

                row_item.setSubmenu(Some(&nested));
                items.push(row_item);
            }
            _ => items.push(disabled_item(&label, main)),
        }
    }

    items
}

fn melyth_items(
    shown: &MainMenuSectionShown,
    titles: &HashMap<String, String>,
    target: &Retained<HostMenuChoices>,
    main: MainThreadMarker,
) -> Vec<Retained<NSMenuItem>> {
    let Some(label) = &shown.melyth_label else {
        return Vec::new();
    };

    if shown.melyth_operations.is_empty() || !shows_melyth_tools() {
        return Vec::new();
    }

    let mut items = vec![NSMenuItem::separatorItem(main), disabled_item(label, main)];

    for id in &shown.melyth_operations {
        let named = titles.get(id).cloned().unwrap_or_else(|| id.clone());

        items.push(operator_item(id, &named, target, main));
    }

    items
}

pub fn section_items(
    shown: &MainMenuSectionShown,
    target: &Retained<HostMenuChoices>,
    main: MainThreadMarker,
) -> Vec<Retained<NSMenuItem>> {
    let titles = operator_titles();
    let rows = recorded_menu(&shown.reference_menu).map(|menu| menu.rows.as_slice()).unwrap_or_default();
    let mut items = row_items(rows, shown, &titles, target, 0, main);

    items.extend(melyth_items(shown, &titles, target, main));

    items
}

pub fn insertion_index(menu: &NSMenu, placement: &MainMenuPlacement) -> usize {
    let count = menu.numberOfItems().max(0) as usize;

    match placement {
        MainMenuPlacement::Top => 0,
        MainMenuPlacement::End => count,
        MainMenuPlacement::After(anchor) => {
            let found = (0..count)
                .find(|index| menu.itemAtIndex(*index as isize).is_some_and(|row| row.title().to_string() == *anchor));

            found.map_or(count, |index| index + 1)
        }
    }
}

pub fn placed_sections(bar: &NSMenu, target: &Retained<HostMenuChoices>, main: MainThreadMarker) -> usize {
    let mut placed = 0;

    for shown in shown_main_menu_sections() {
        let Some(menu) = bar_menu_of(bar, &shown, main) else {
            continue;
        };

        let items = section_items(&shown, target, main);
        let first = insertion_index(&menu, &shown.placement);

        for (index, row_item) in (first..).zip(items.iter()) {
            menu.insertItem_atIndex(row_item, index as isize);
            placed += 1;
        }
    }

    placed
}

fn bar_item_index(bar: &NSMenu, title: &str) -> Option<usize> {
    let count = bar.numberOfItems().max(0) as usize;

    (0..count).find(|index| bar.itemAtIndex(*index as isize).is_some_and(|row| row.title().to_string() == *title))
}

fn bar_menu_of(bar: &NSMenu, shown: &MainMenuSectionShown, main: MainThreadMarker) -> Option<Retained<NSMenu>> {
    if let Some(index) = bar_item_index(bar, &shown.title) {
        return bar.itemAtIndex(index as isize)?.submenu();
    }

    let before = shown.creates_item_before.as_ref().and_then(|anchor| bar_item_index(bar, anchor));
    let bar_item = NSMenuItem::new(main);
    let menu = NSMenu::new(main);

    menu.setTitle(&NSString::from_str(&shown.title));
    bar_item.setTitle(&NSString::from_str(&shown.title));
    bar_item.setSubmenu(Some(&menu));

    match before {
        Some(index) => bar.insertItem_atIndex(&bar_item, index as isize),
        None => bar.addItem(&bar_item),
    }

    Some(menu)
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::operator_connection::OperatorId;

    #[test]
    fn every_section_names_a_reference_menu_the_recorded_tables_hold() {
        let sections = shown_main_menu_sections();

        assert!(!sections.is_empty());

        for shown in sections {
            assert!(
                recorded_menu(&shown.reference_menu).is_some(),
                "{} names {}, which the recorded tables do not hold",
                shown.title,
                shown.reference_menu
            );
        }
    }

    #[test]
    fn the_file_sections_rows_carry_the_import_and_export_submenus_the_reference_shows() {
        let Some(menu) = recorded_menu("TOPBAR_MT_file") else {
            panic!("the recorded tables hold TOPBAR_MT_file");
        };

        let submenus: Vec<&str> =
            menu.rows.iter().filter(|row| row.kind == RecordedRowKind::Submenu).map(|row| row.key.as_str()).collect();

        assert!(submenus.contains(&"TOPBAR_MT_file_import"), "{submenus:?}");
        assert!(submenus.contains(&"TOPBAR_MT_file_export"), "{submenus:?}");
        assert!(menu.rows.iter().any(|row| row.kind == RecordedRowKind::Operation), "{} rows", menu.rows.len());
    }

    #[test]
    fn a_row_the_section_hides_is_left_out_by_its_operation_or_its_label() {
        let shown = MainMenuSectionShown {
            title: "Melyth".to_owned(),
            placement: MainMenuPlacement::Top,
            creates_item_before: None,
            reference_menu: "TOPBAR_MT_blender".to_owned(),
            hidden_operations: vec![OperatorId::WM_SPLASH_ABOUT.idname().to_owned()],
            hidden_label_prefixes: vec!["About".to_owned()],
            melyth_operations: Vec::new(),
            melyth_label: None,
        };
        let splash = RecordedRowRule {
            kind: RecordedRowKind::Operation,
            key: OperatorId::WM_SPLASH_ABOUT.idname().to_owned(),
            operator: Some(OperatorId::WM_SPLASH_ABOUT),
            title: "About Melyth".to_owned(),
            arrives: None,
            icon: None,
            shown_when: None,
            choices: Vec::new(),
        };
        let planned = RecordedRowRule {
            kind: RecordedRowKind::Label,
            key: String::new(),
            operator: None,
            title: "About This Build".to_owned(),
            arrives: Some("#157".to_owned()),
            icon: None,
            shown_when: None,
            choices: Vec::new(),
        };
        let kept = RecordedRowRule {
            kind: RecordedRowKind::Operation,
            key: OperatorId::WM_SPLASH.idname().to_owned(),
            operator: Some(OperatorId::WM_SPLASH),
            title: "Splash Screen".to_owned(),
            arrives: None,
            icon: None,
            shown_when: None,
            choices: Vec::new(),
        };

        assert!(row_is_hidden(&splash, &shown));
        assert!(row_is_hidden(&planned, &shown));
        assert!(!row_is_hidden(&kept, &shown));
    }

    #[test]
    fn a_row_with_no_recorded_title_is_labelled_by_the_operator_it_runs() {
        let titles = HashMap::from([("file.import_images".to_owned(), "Reference Images…".to_owned())]);
        let unnamed = RecordedRowRule {
            kind: RecordedRowKind::Operation,
            key: "file.import_images".to_owned(),
            operator: OperatorId::from_idname("file.import_images"),
            title: String::new(),
            arrives: None,
            icon: None,
            shown_when: None,
            choices: Vec::new(),
        };

        assert_eq!(shown_label(&unnamed, &titles), "Reference Images…");
    }
}
