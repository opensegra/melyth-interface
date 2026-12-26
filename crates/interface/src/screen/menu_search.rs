use std::collections::HashSet;

use melyth_action_values::operator_connection::OperatorId;
use melyth_actions::operator_names::app_shell_operators::app_shell_operator_words;
use melyth_screen_values::workspace::editor_type_choices::EditorTypeChoices;

use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::media_editors::media_editor_kind::MediaEditorKind;
use crate::panels::header_menu::HeaderMenu;
use crate::popup::menu_list_spec::MenuRow;
use crate::popup::popup_painter::{CHECKED_ICON, UNCHECKED_ICON};
use crate::popup::text_search::MENU_PATH_ARROW;
use crate::screen::melyth_screen_menus::rows_of_recorded_menu;
use crate::screen::melyth_screen_tree::screen_editor_of_kind;
use crate::screen::screen_area_tree::ScreenEditor;
use crate::top_bar::top_bar_header_rows::TOP_BAR_EDITOR_MENUS;

pub const TOP_BAR_PREFIX: &str = "Top Bar";

const OUTLINER_CONTEXT_MENU: &str = "OUTLINER_MT_context_menu";
const CONTEXT_MENU_SUFFIX: &str = "_context_menu";
const UNSEARCHED_MENUS: [&str; 2] = ["TOPBAR_MT_file_open_recent", "TOPBAR_MT_undo_history"];
const MENU_ID_MARK: &str = "_mt_";
const DRAWN_MENU_ID_MARK: &str = "_MT_";

#[derive(Clone, Debug, PartialEq)]
pub struct SearchedEditor {
    pub area: Option<i64>,
    pub prefix: Option<String>,
    pub menus: Vec<HeaderMenu>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FoundCommand {
    pub area: Option<i64>,
    pub row: MenuRow,
}

pub fn editor_menu_bar_of(editor: &ScreenEditor) -> Option<&'static str> {
    match editor {
        ScreenEditor::TopBar => Some(TOP_BAR_EDITOR_MENUS),
        ScreenEditor::Viewport => Some("VIEW3D_MT_editor_menus"),
        ScreenEditor::Outliner { .. } => Some("OUTLINER_MT_editor_menus"),
        ScreenEditor::Timeline => Some("DOPESHEET_MT_editor_menus"),
        ScreenEditor::Image { .. } => Some("IMAGE_MT_editor_menus"),
        ScreenEditor::Nodes { .. } => Some("NODE_MT_editor_menus"),
        ScreenEditor::Animation { kind } => Some(kind.editor_menus()),
        ScreenEditor::Media { editor: MediaEditorKind::Sequencer } => Some("SEQUENCER_MT_editor_menus"),
        ScreenEditor::Media { editor: MediaEditorKind::Clip } => Some("CLIP_MT_tracking_editor_menus"),
        ScreenEditor::Preferences => Some("USERPREF_MT_editor_menus"),
        ScreenEditor::Text => Some("TEXT_MT_editor_menus"),
        ScreenEditor::Console => Some("CONSOLE_MT_editor_menus"),
        ScreenEditor::Info => Some("INFO_MT_editor_menus"),
        ScreenEditor::FileBrowser { .. } => Some("FILEBROWSER_MT_editor_menus"),
        ScreenEditor::Properties { .. }
        | ScreenEditor::WorkspaceSidebar
        | ScreenEditor::StatusBar
        | ScreenEditor::Notice { .. }
        | ScreenEditor::Spreadsheet
        | ScreenEditor::Reference { .. } => None,
    }
}

pub fn editor_title_of(editor: &ScreenEditor) -> Option<String> {
    let choices = EditorTypeChoices::all();

    choices
        .iter()
        .find(|choice| screen_editor_of_kind(choice.editor).is_some_and(|shown| shown.is_same_choice_as(editor)))
        .map(|choice| choice.title.clone())
}

pub fn menus_of_bar(bar: &str) -> Vec<HeaderMenu> {
    rows_of_recorded_menu(bar)
        .into_iter()
        .filter(|row| !row.submenu.is_empty())
        .map(|row| HeaderMenu::new(&row.label, &row.key))
        .collect()
}

pub fn menu_id_of_word(word: &str) -> String {
    match word.split_once(MENU_ID_MARK) {
        Some((space, name)) => format!("{}{DRAWN_MENU_ID_MARK}{name}", space.to_uppercase()),
        None => word.to_owned(),
    }
}

fn is_left_out(menu: &str) -> bool {
    UNSEARCHED_MENUS.contains(&menu) || (menu.ends_with(CONTEXT_MENU_SUFFIX) && menu != OUTLINER_CONTEXT_MENU)
}

fn opens_the_search(row: &MenuRow) -> bool {
    matches!(
        &row.operation,
        Some(ChoiceMenuOperation::Session(PressedOperation::Operator {
            operator: OperatorId::WM_SEARCH_SINGLE_MENU,
            ..
        }))
    )
}

struct MenuWalk {
    seen: HashSet<String>,
    found: Vec<FoundCommand>,
}

impl MenuWalk {
    fn add_menu(&mut self, menu: &str, path: &str, area: Option<i64>, rows: Vec<MenuRow>) {
        if !self.seen.insert(menu.to_owned()) {
            return;
        }

        for row in rows {
            let label = format!("{path}{}", row.label);

            if !row.submenu.is_empty() {
                if !is_left_out(&row.key) {
                    self.add_menu(&row.key, &format!("{label} {MENU_PATH_ARROW} "), area, row.submenu);
                }

                continue;
            }

            if row.heading || row.operation.is_none() || opens_the_search(&row) {
                continue;
            }

            let checked_icon = row.checked.map(|on| if on { CHECKED_ICON } else { UNCHECKED_ICON }.to_owned());

            self.found.push(FoundCommand {
                area,
                row: MenuRow { label, icon: checked_icon.or(row.icon), starts_group: false, checked: None, ..row },
            });
        }
    }

    fn sorted(mut self) -> Vec<FoundCommand> {
        self.found.sort_by(|left, right| left.row.label.cmp(&right.row.label));

        self.found
    }
}

pub fn commands_of_editors(
    editors: &[SearchedEditor],
    mut rows_of: impl FnMut(&str, Option<i64>) -> Vec<MenuRow>,
) -> Vec<FoundCommand> {
    let mut walk = MenuWalk { seen: HashSet::new(), found: Vec::new() };

    for editor in editors {
        let prefix = editor.prefix.as_ref().map(|prefix| format!("{prefix}: ")).unwrap_or_default();

        for menu in editor.menus.iter().filter(|menu| !is_left_out(&menu.menu_id)) {
            let path = format!("{prefix}{} {MENU_PATH_ARROW} ", menu.title);

            walk.add_menu(&menu.menu_id, &path, editor.area, rows_of(&menu.menu_id, editor.area));
        }
    }

    walk.sorted()
}

pub fn commands_of_menu(menu: &str, title: &str, rows: Vec<MenuRow>, area: Option<i64>) -> Vec<FoundCommand> {
    let mut walk = MenuWalk { seen: HashSet::new(), found: Vec::new() };
    let path = format!("{title} {MENU_PATH_ARROW} ");

    walk.add_menu(menu, &path, area, rows);

    walk.sorted()
}

pub fn commands_of_operators(area: Option<i64>) -> Vec<FoundCommand> {
    let mut found: Vec<FoundCommand> = app_shell_operator_words()
        .into_iter()
        .filter_map(|words| {
            let operation = PressedOperation::parsed(&words.id)?;

            Some(FoundCommand {
                area,
                row: MenuRow {
                    key: words.id,
                    label: format!("{} {MENU_PATH_ARROW} {}", words.category, words.title),
                    enabled: words.arrives.is_none(),
                    arrives: words.arrives,
                    operation: Some(ChoiceMenuOperation::Session(operation)),
                    ..MenuRow::default()
                },
            })
        })
        .collect();

    found.sort_by(|left, right| left.row.label.cmp(&right.row.label));

    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn top_bar() -> SearchedEditor {
        SearchedEditor { area: None, prefix: None, menus: menus_of_bar(TOP_BAR_EDITOR_MENUS) }
    }

    #[test]
    fn an_entry_carries_the_path_that_leads_to_it() {
        let commands = commands_of_editors(&[top_bar()], |menu, _| rows_of_recorded_menu(menu));

        assert!(commands.iter().any(|command| command.row.label.starts_with("Edit \u{25b8} ")));
        assert!(commands.windows(2).all(|pair| pair[0].row.label <= pair[1].row.label));
    }

    #[test]
    fn a_search_of_the_whole_window_names_each_editor() {
        let bar = SearchedEditor { prefix: Some(TOP_BAR_PREFIX.to_owned()), ..top_bar() };
        let commands = commands_of_editors(&[bar], |menu, _| rows_of_recorded_menu(menu));

        assert!(!commands.is_empty());
        assert!(commands.iter().all(|command| command.row.label.starts_with("Top Bar: ")));
    }

    #[test]
    fn a_menu_named_by_an_operator_s_choice_is_the_drawn_menu() {
        assert_eq!(menu_id_of_word("node_mt_add"), "NODE_MT_add");
        assert_eq!(menu_id_of_word("topbar_mt_file_open_recent"), "TOPBAR_MT_file_open_recent");
    }
}
