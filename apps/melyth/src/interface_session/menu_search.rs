use super::*;
use melyth_hosting::ffi_viewport_chrome::melyth_viewport_chrome_snapshot::viewport_chrome_snapshot;
use melyth_interface::panels::recorded_tables::recorded_menu;
use melyth_interface::popup::menu_list_region::searched_menu_of;
use melyth_interface::popup::menu_list_spec::MenuRow;
use melyth_interface::popup::menu_search_spec::MenuSearchSpec;
use melyth_interface::popup::popup_geometry::{PopupPlacement, SpecRect};
use melyth_interface::popup::popup_reply::StackReply;
use melyth_interface::popup::popup_spec::PopupSpec;
use melyth_interface::screen::melyth_screen_menus::rows_of_recorded_menu;
use melyth_interface::screen::menu_search::{
    FoundCommand, SearchedEditor, TOP_BAR_PREFIX, commands_of_editors, commands_of_menu, commands_of_operators,
    editor_menu_bar_of, editor_title_of, menu_id_of_word, menus_of_bar,
};
use melyth_interface::screen::named_row_menus::list_engine_rows;
use melyth_interface::screen::node_add_menus::searched_node_menu;
use melyth_interface::top_bar::top_bar_header_rows::TOP_BAR_EDITOR_MENUS;

const ROW_PREFIX: &str = "search_row.";

struct SearchedArea {
    id: i64,
    editor: ScreenEditor,
    size: f32,
}

#[derive(Default)]
pub(super) struct MenuSearchDialog {
    shown: Option<(PopupId, Vec<FoundCommand>)>,
    recent: Vec<String>,
}

impl MenuSearchDialog {
    fn note_chosen(&mut self, label: &str) {
        self.recent.retain(|kept| kept != label);
        self.recent.push(label.to_owned());
    }
}

impl InterfaceSession {
    pub(super) fn ran_menu_search(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::Operator { operator, choice } = operation else { return None };

        let commands = match *operator {
            OperatorId::WM_SEARCH_MENU => {
                let editors = self.searched_editors();
                let snapshot = self.melyth.engine.published_snapshot();

                commands_of_editors(&editors, |menu, area| {
                    let mut rows = rows_of_recorded_menu(menu);

                    list_engine_rows(Some(menu), &mut rows, &*snapshot);
                    self.placed_node_menus(&mut rows, area);

                    rows
                })
            }
            OperatorId::WM_SEARCH_SINGLE_MENU => self.commands_of_shown_menu(&menu_id_of_word(&choice.text())),
            OperatorId::WM_SEARCH_OPERATOR => commands_of_operators(self.entry.screen.hovered_area()),
            _ => return None,
        };

        Some(self.opened_menu_search(commands, ""))
    }

    fn commands_of_shown_menu(&mut self, menu: &str) -> Vec<FoundCommand> {
        let area = self.entry.screen.hovered_area();
        let of_nodes = self.node_menus_of(area).and_then(|menus| searched_node_menu(&menus, menu));

        if let Some((title, rows)) = of_nodes {
            return commands_of_menu(menu, &title, rows, area);
        }

        let Some(recorded) = recorded_menu(menu) else { return Vec::new() };
        let mut rows = rows_of_recorded_menu(menu);

        list_engine_rows(Some(menu), &mut rows, &*self.melyth.engine.published_snapshot());
        self.placed_node_menus(&mut rows, area);

        commands_of_menu(menu, &recorded.title, rows, area)
    }

    fn searched_areas(&self) -> Vec<SearchedArea> {
        let shown = |area: &melyth_interface::screen::screen_area::ScreenArea| SearchedArea {
            id: area.id,
            editor: area.editor.clone(),
            size: area.outer.width * area.outer.height,
        };
        let hovered = self.entry.screen.hovered_area();
        let under = self.entry.screen.every_shown_area().find(|area| Some(area.id) == hovered).map(shown);

        match under {
            Some(under) if !under.editor.is_top_bar() => vec![under],
            _ => {
                let mut largest: Vec<SearchedArea> = Vec::new();

                for area in self.entry.screen.every_shown_area().filter(|area| !area.editor.is_global()).map(shown) {
                    match largest.iter_mut().find(|kept| kept.editor.is_same_choice_as(&area.editor)) {
                        Some(kept) if area.size > kept.size => *kept = area,
                        Some(_) => {}
                        None => largest.push(area),
                    }
                }

                largest
            }
        }
    }

    fn searched_editors(&mut self) -> Vec<SearchedEditor> {
        let covers_the_window = self.hovered_screen_editor().is_none_or(|editor| editor.is_top_bar());
        let mut editors = vec![SearchedEditor {
            area: None,
            prefix: covers_the_window.then(|| TOP_BAR_PREFIX.to_owned()),
            menus: menus_of_bar(TOP_BAR_EDITOR_MENUS),
        }];

        for area in self.searched_areas() {
            let Some(bar) = editor_menu_bar_of(&area.editor) else { continue };
            let menus = match area.editor {
                ScreenEditor::Viewport => {
                    viewport_chrome_snapshot(&*self.melyth.engine.published_snapshot()).header_menus
                }
                _ => menus_of_bar(bar),
            };
            let prefix = editor_title_of(&area.editor).filter(|_| covers_the_window);

            editors.push(SearchedEditor { area: Some(area.id), prefix, menus });
        }

        editors
    }

    fn opened_menu_search(&mut self, commands: Vec<FoundCommand>, typed: &str) -> bool {
        let bounds = self.entry.screen.bounds();
        let anchor = match self.last_pointer_point {
            Some(point) => SpecRect { x: point.x, y: point.y, width: 0.0, height: 0.0 },
            None => SpecRect { x: 0.5 * bounds.width, y: 0.5 * bounds.height, width: 0.0, height: 0.0 },
        };
        let content = PopupContent::MenuSearch(MenuSearchSpec {
            rows: commands
                .iter()
                .enumerate()
                .map(|(index, command)| MenuRow { key: format!("{ROW_PREFIX}{index}"), ..command.row.clone() })
                .collect(),
            typed: typed.to_owned(),
            recent: self.dialogs.menu_search.recent.clone(),
        });
        let spec = PopupSpec {
            anchor,
            confine: SpecRect { x: 0.0, y: 0.0, width: bounds.width, height: bounds.height },
            placement: PopupPlacement::FirstRowOnAnchor,
            opened_seconds: 0.0,
            closes_on_leave: false,
            anchor_shows_text: false,
            content,
        };

        self.closed_popups();

        let Ok((popup, _)) = self.popups.open(spec, &mut self.atlas) else { return false };

        self.dialogs.menu_search.shown = Some((popup, commands));

        true
    }

    fn typed_into_a_menu(&self, reply: &StackReply) -> Option<(String, String)> {
        reply.choices.iter().find_map(|choice| match &choice.picked {
            PickedValue::Text(typed) => Some((searched_menu_of(&choice.control_id)?.to_owned(), typed.clone())),
            _ => None,
        })
    }

    pub(super) fn answered_menu_search(&mut self, reply: &StackReply) -> bool {
        if let Some((menu, typed)) = self.typed_into_a_menu(reply) {
            let commands = self.commands_of_shown_menu(&menu);

            return self.opened_menu_search(commands, &typed);
        }

        let Some((popup, commands)) = self.dialogs.menu_search.shown.take() else { return false };
        let chosen = reply
            .choices
            .iter()
            .filter(|choice| choice.popup == popup)
            .find_map(|choice| choice.control_id.strip_prefix(ROW_PREFIX)?.parse::<usize>().ok())
            .and_then(|index| commands.get(index))
            .cloned();

        let Some(command) = chosen else {
            if reply.closed.contains(&popup) {
                self.repaint_every_region();
            } else {
                self.dialogs.menu_search.shown = Some((popup, commands));
            }

            return false;
        };

        self.dialogs.menu_search.note_chosen(&command.row.label);

        if let Some(area) = command.area {
            self.entry.screen.point_at_area(area);
        }

        if let Some(ChoiceMenuOperation::Session(operation)) = &command.row.operation {
            self.run_operator(operation);
        }

        self.repaint_every_region();

        true
    }
}
