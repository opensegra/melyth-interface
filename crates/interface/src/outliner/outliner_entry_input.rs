use crate::hit_path::menu_choice::MenuChoice;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{KeyModifiers, RegionCommand, RegionReply};
use crate::interface_widgets::text_editing::{TextKeyOutcome, apply_text_key, begin_text_editing, insert_typed_text};
use crate::panels::header_menu::HeaderMenu;
use crate::popup::popup_identity::PopupIdentity;
use melyth_action_values::operator_connection::OperatorId;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_interface_draw::point_rect::PointRect;

use crate::outliner::outliner_context_menu::{EDIT_DATA_BLOCKS_MENU, OutlinerPopup, VIEW_PIE_MENU};
use crate::outliner::outliner_geometry::{HeaderControl, PointerSpot, RowZone};
use crate::outliner::outliner_open_menu::OutlinerOpenMenu;
use crate::outliner::outliner_operator::OutlinerOperator;
use crate::outliner::outliner_region::{OutlinerRegion, TextEntry, open_menu, run_operator};
use crate::outliner::outliner_row_value::TypedValueKind;
use crate::outliner::outliner_snapshot::{FilterEntryControl, override_form_choices};
use crate::outliner::outliner_view_state::OutlinerViewOpening;
use crate::region::keying_set_rows::ACTIVE_SCENE_SET_PATH;

const OUTLINER_EDITOR_MENUS: &str = "OUTLINER_MT_editor_menus";
const EDIT_MENU_TITLE: &str = "Edit";

const RENAME_CONTROL: &str = "rename";
const HIDE: &str = OperatorId::OUTLINER_HIDE.idname();
const WALK: &str = "outliner.select_walk.";
const WALK_EXTEND: &str = ".extend";
const UNHIDE_ALL: &str = OperatorId::OUTLINER_UNHIDE_ALL.idname();
const DELETE: &str = OperatorId::OUTLINER_DELETE.idname();
const COPY: &str = OperatorId::OUTLINER_ID_COPY.idname();
const PASTE: &str = OperatorId::OUTLINER_ID_PASTE.idname();
const NEW_COLLECTION: &str = OperatorId::OUTLINER_COLLECTION_NEW.idname();

fn pick_menu(reply: &mut RegionReply, operation: &str) {
    run_operator(reply, &OutlinerOperator::MenuPick { operation: operation.to_owned(), row: None });
}

fn menu_below(rect: PointRect) -> PointRect {
    PointRect::new(rect.x, rect.max_y(), rect.width, 0.0)
}

fn typed_value_of(kind: TypedValueKind, typed: &str) -> Option<ShownValue> {
    match kind {
        TypedValueKind::Text => Some(ShownValue::Text(typed.to_owned())),
        TypedValueKind::Whole => typed.parse().ok().map(ShownValue::Whole),
        TypedValueKind::Real => typed.parse().ok().map(ShownValue::Real),
        TypedValueKind::Reals => {
            let reals: Option<Vec<f64>> = typed.split(',').map(|part| part.trim().parse().ok()).collect();

            reals.filter(|reals| !reals.is_empty()).map(ShownValue::Reals)
        }
    }
}

impl OutlinerRegion {
    pub fn end_text_entry_outside(&mut self, spot: PointerSpot, reply: &mut RegionReply) {
        let keeps = match (&self.text_entry, spot) {
            (Some(TextEntry::Search(_)), PointerSpot::Header(HeaderControl::Search)) => true,
            (Some(TextEntry::Rename { row, .. }), PointerSpot::Row { index, zone: RowZone::Name }) => {
                self.snapshot.rows.get(index).is_some_and(|shown| shown.id == *row)
            }
            (Some(TextEntry::Value { path, .. }), PointerSpot::Row { index, zone: RowZone::Value }) => {
                self.snapshot.rows.get(index).is_some_and(|shown| {
                    shown.value.as_ref().and_then(|shown_value| shown_value.property_path()) == Some(path.as_str())
                })
            }
            (None, _) => true,
            _ => false,
        };

        if !keeps {
            self.finish_text_entry(true, reply);
        }
    }

    pub fn finish_text_entry(&mut self, commits: bool, reply: &mut RegionReply) {
        let Some(entry) = self.text_entry.take() else { return };

        match entry {
            TextEntry::Rename { row, editing } => {
                let unchanged =
                    self.snapshot.rows.by_name(row.as_str()).is_some_and(|shown| shown.name == editing.text);
                let name = editing.text.trim();

                if commits && !unchanged && !name.is_empty() {
                    run_operator(reply, &OutlinerOperator::Rename { row, name: name.to_owned() });
                }
            }
            TextEntry::Value { path, kind, editing } => {
                if let Some(typed) = commits.then(|| typed_value_of(kind, editing.text.trim())).flatten() {
                    reply.commands.push(RegionCommand::SetProperty { field: path.into(), value: typed, gesture: None });
                }
            }
            TextEntry::Search(_) => {}
        }

        reply.commands.push(RegionCommand::EndTextEditing);
        self.forget_layout();
        reply.redraw = true;
    }

    pub fn start_value_entry(&mut self, path: String, kind: TypedValueKind, text: String, reply: &mut RegionReply) {
        self.text_entry = Some(TextEntry::Value { path: path.clone(), kind, editing: begin_text_editing(text) });
        reply.commands.push(RegionCommand::StartTextEditing { control_id: path });
        self.forget_layout();
        reply.redraw = true;
    }

    pub fn start_rename(&mut self, row: &str, reply: &mut RegionReply) {
        let Some(shown) = self.snapshot.rows.by_name(row).filter(|shown| shown.renamable) else { return };

        self.text_entry =
            Some(TextEntry::Rename { row: shown.id.clone(), editing: begin_text_editing(shown.name.clone()) });
        reply.commands.push(RegionCommand::StartTextEditing { control_id: RENAME_CONTROL.to_owned() });
        self.forget_layout();
        reply.redraw = true;
    }

    pub fn start_search(&mut self, reply: &mut RegionReply) {
        if !self.snapshot.header.shows_search || matches!(self.text_entry, Some(TextEntry::Search(_))) {
            return;
        }

        self.text_entry = Some(TextEntry::Search(begin_text_editing(self.state.search_text.clone())));
        reply
            .commands
            .push(RegionCommand::StartTextEditing { control_id: HeaderControl::Search.control_id().to_owned() });
        self.forget_layout();
        reply.redraw = true;
    }

    pub fn set_search_text(&mut self, text: String, reply: &mut RegionReply) {
        if self.state.search_text == text {
            return;
        }

        self.state.search_text = text;
        self.refresh_view(reply);
    }

    pub fn press_header(&mut self, control: HeaderControl, rect: PointRect, reply: &mut RegionReply) {
        match control {
            HeaderControl::EditorType => {
                reply.commands.push(RegionCommand::RunOperator { operation: PressedOperation::EditorTypeMenu })
            }
            HeaderControl::DisplayMode => {
                let options = self
                    .snapshot
                    .displays
                    .iter()
                    .map(|display| ChoiceOption {
                        identifier: display.id.clone(),
                        label: match &display.arrives {
                            Some(arrives) => format!("{} — {arrives}", display.title),
                            None => display.title.clone(),
                        },
                        icon: Some(display.icon.clone()),
                        tooltip: None,
                        arrives: None,
                    })
                    .collect();

                open_menu(&mut self.open_menu, OutlinerOpenMenu::DisplayMode, options, menu_below(rect), reply);
            }
            HeaderControl::Search => self.start_search(reply),
            HeaderControl::SearchClear => {
                if let Some(TextEntry::Search(editing)) = &mut self.text_entry {
                    editing.text.clear();
                    editing.cursor_chars = 0;
                    editing.selection_start_chars = None;
                }

                self.set_search_text(String::new(), reply);
            }
            HeaderControl::FilterPopover => {
                if self.snapshot.header.shows_filter_popover {
                    self.popover_open = true;
                    self.popover_scroll_points = 0.0;
                    self.forget_layout();
                    reply.redraw = true;
                }
            }
            HeaderControl::TypeFilterToggle => {
                self.state.type_filter_on = !self.state.type_filter_on;
                self.refresh_view(reply);
            }
            HeaderControl::TypeFilterKind => {
                let options = self.snapshot.header.type_choices.clone();

                open_menu(&mut self.open_menu, OutlinerOpenMenu::TypeFilterKind, options, menu_below(rect), reply);
            }
            HeaderControl::NewCollection => run_operator(reply, &OutlinerOperator::NewCollection),
            HeaderControl::Purge => run_operator(reply, &OutlinerOperator::PurgeUnused),
            HeaderControl::EditMenu => {
                reply.commands.push(RegionCommand::OpenPopup {
                    popup: PopupIdentity::Outliner(OutlinerPopup::of_menu(
                        EDIT_DATA_BLOCKS_MENU,
                        self.pressed_row.as_deref(),
                    )),
                    anchor: rect,
                });
            }
            HeaderControl::CollapsedMenus => {
                let menus = vec![HeaderMenu::new(EDIT_MENU_TITLE, EDIT_DATA_BLOCKS_MENU)];
                let operation =
                    PressedOperation::CollapsedMenus { editor_menus: OUTLINER_EDITOR_MENUS.to_owned(), menus };

                reply.commands.push(RegionCommand::RunOperator { operation });
            }
            HeaderControl::OverrideForm => {
                let options = override_form_choices();

                open_menu(&mut self.open_menu, OutlinerOpenMenu::OverrideForm, options, menu_below(rect), reply);
            }
            HeaderControl::KeyingSet => {
                let options = self.snapshot.header.keying_sets.clone();
                let menu = OutlinerOpenMenu::Value { path: ACTIVE_SCENE_SET_PATH.to_owned() };

                open_menu(&mut self.open_menu, menu, options, menu_below(rect), reply);
            }
        }
    }

    pub fn press_filter_entry(&mut self, index: usize, reply: &mut RegionReply) {
        let Some(entry) = self.snapshot.filter_entries.get(index).cloned() else { return };
        if !entry.enabled {
            return;
        }
        if let Some(operator) = entry.operator {
            reply.commands.push(RegionCommand::RunOperator { operation: operator.into() });
            return;
        }

        match entry.control {
            FilterEntryControl::Toggle { on } => {
                self.state.filter_flags.insert(entry.key.clone(), !on);
                self.refresh_view(reply);
            }
            FilterEntryControl::Choice { options, .. } => {
                let Some(popover) = self.popover() else { return };

                let top =
                    crate::outliner::outliner_geometry::popover_entry_top(popover, index, self.popover_scroll_points);
                let below = PointRect::new(popover.x + popover.width / 2.0, top + 20.0, popover.width / 2.0, 0.0);

                open_menu(&mut self.open_menu, OutlinerOpenMenu::FilterEntry { key: entry.key }, options, below, reply);
            }
            FilterEntryControl::Heading | FilterEntryControl::Arrives { .. } => {}
        }
    }

    pub fn choose_menu(&mut self, control_id: &str, choice: &MenuChoice, reply: &mut RegionReply) {
        let Some(menu) = self.open_menu.take_if(|menu| menu.control_id() == control_id) else { return };
        let Some(identifier) = choice.value() else { return };

        match menu {
            OutlinerOpenMenu::DisplayMode => {
                if self.state.display != identifier {
                    self.state.display = identifier.to_owned();
                    self.scroll_y_points = 0.0;
                    self.popover_open = false;
                    self.refresh_view(reply);
                }
            }
            OutlinerOpenMenu::TypeFilterKind => {
                self.state.type_filter_kind = identifier.to_owned();
                self.refresh_view(reply);
            }
            OutlinerOpenMenu::OverrideForm => {
                if self.state.override_form != identifier {
                    self.state.override_form = identifier.to_owned();
                    self.scroll_y_points = 0.0;
                    self.refresh_view(reply);
                }
            }
            OutlinerOpenMenu::Value { path } => {
                reply.commands.push(RegionCommand::SetProperty {
                    field: path.into(),
                    value: ShownValue::Choice(identifier.to_owned()),
                    gesture: None,
                });
                reply.redraw = true;
            }
            OutlinerOpenMenu::IconMembers => {
                let member = identifier.to_owned();

                run_operator(reply, &OutlinerOperator::ActivateIconMember { member, extend: false });
            }
            OutlinerOpenMenu::FilterEntry { key } => {
                self.state.filter_choices.insert(key, identifier.to_owned());
                self.refresh_view(reply);
            }
        }
    }

    pub fn type_text(&mut self, text: &str, reply: &mut RegionReply) {
        match &mut self.text_entry {
            Some(TextEntry::Search(editing)) => {
                insert_typed_text(editing, text);

                let typed = editing.text.clone();

                self.set_search_text(typed, reply);
            }
            Some(TextEntry::Rename { editing, .. }) | Some(TextEntry::Value { editing, .. }) => {
                insert_typed_text(editing, text);
                self.forget_drawing();
                reply.redraw = true;
            }
            None => {}
        }
    }

    fn press_entry_key(&mut self, key: &str, modifiers: KeyModifiers, reply: &mut RegionReply) {
        let is_search = matches!(self.text_entry, Some(TextEntry::Search(_)));
        let outcome = match &mut self.text_entry {
            Some(TextEntry::Search(editing))
            | Some(TextEntry::Rename { editing, .. })
            | Some(TextEntry::Value { editing, .. }) => apply_text_key(editing, key, modifiers),
            None => return,
        };

        match outcome {
            TextKeyOutcome::Edited => {
                if let Some(TextEntry::Search(editing)) = &self.text_entry {
                    let typed = editing.text.clone();

                    self.set_search_text(typed, reply);
                }

                self.forget_layout();
                reply.redraw = true;
            }
            TextKeyOutcome::Committed => self.finish_text_entry(true, reply),
            TextKeyOutcome::Cancelled if is_search => {
                self.finish_text_entry(false, reply);
                self.set_search_text(String::new(), reply);
            }
            TextKeyOutcome::Cancelled => self.finish_text_entry(false, reply),
            TextKeyOutcome::Ignored => {}
        }
    }

    pub fn press_key(&mut self, key: &str, modifiers: KeyModifiers, reply: &mut RegionReply) {
        if self.text_entry.is_some() {
            self.press_entry_key(key, modifiers, reply);
            return;
        }

        let command = modifiers.command || modifiers.control;

        match key {
            "escape" if self.popover_open || self.box_armed => {
                self.popover_open = false;
                self.box_armed = false;
                self.forget_layout();
                reply.redraw = true;
            }
            "f" if command => self.start_search(reply),
            "f" if modifiers.option => self.set_search_text(String::new(), reply),
            "up" | "down" | "left" | "right" => {
                let extend = if modifiers.shift { WALK_EXTEND } else { "" };

                pick_menu(reply, &format!("{WALK}{key}{extend}"));
            }
            "page_up" => self.scroll_page(-1.0, reply),
            "page_down" => self.scroll_page(1.0, reply),
            "f2" => {
                if let Some(target) =
                    self.snapshot.rename_target.clone().filter(|target| self.rename_row_visible(target))
                {
                    self.start_rename(&target, reply);
                }
            }
            "b" if !command => self.box_armed = true,
            "a" if modifiers.shift && !command => self.open_rows(OutlinerViewOpening::ExpandedToggle, reply),
            "a" if modifiers.option => run_operator(reply, &OutlinerOperator::DeselectAll),
            "a" if !command => run_operator(reply, &OutlinerOperator::SelectAll { inverts: false }),
            "i" if command => run_operator(reply, &OutlinerOperator::SelectAll { inverts: true }),
            "." | "period" | "numpad_period" => self.open_rows(OutlinerViewOpening::ShowActive, reply),
            "home" => self.open_rows(OutlinerViewOpening::ShowHierarchy, reply),
            "+" | "=" | "numpad_plus" => self.open_rows(OutlinerViewOpening::OneLevel { opens: true }, reply),
            "-" | "numpad_minus" => self.open_rows(OutlinerViewOpening::OneLevel { opens: false }, reply),
            "`" | "grave" => {
                let middle = PointRect::new(self.view.width_points / 2.0, self.view.height_points / 2.0, 0.0, 0.0);

                reply.commands.push(RegionCommand::OpenPopup {
                    popup: PopupIdentity::Outliner(OutlinerPopup::of_menu(VIEW_PIE_MENU, None)),
                    anchor: middle,
                });
            }
            "h" if modifiers.option => pick_menu(reply, UNHIDE_ALL),
            "h" if !command => pick_menu(reply, HIDE),
            "x" | "delete" | "backspace" if !command => pick_menu(reply, DELETE),
            "c" if command => pick_menu(reply, COPY),
            "v" if command => pick_menu(reply, PASTE),
            "c" => pick_menu(reply, NEW_COLLECTION),
            _ => {}
        }
    }
}
