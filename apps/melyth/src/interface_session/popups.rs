use super::*;
use crate::host_window::system_reduces_motion;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::hit_path::menu_choice::MenuChoice;
use melyth_interface::hit_path::region_event::LogicalPointerButton;
use melyth_interface::popup::hosted_region::menu_choice_of;
use melyth_interface::popup::popup_geometry::SpecRect;
use melyth_interface::popup::popup_openers::PopupOpener;
use melyth_interface::popup::popup_reply::{PopupChoice, StackReply};
use melyth_interface::popup::popup_spec::PopupSpec;
use melyth_interface::screen::menu_hover_switch::{MenuOpening, OpenMenu};
use melyth_interface::screen::named_row_menus::list_named_rows;
use melyth_interface::screen::operator_enum_menus::{OpenedEnumMenu, operator_enum_popup_spec};
use melyth_interface::screen::stroke_layer_menus::list_stroke_layers;

const ROW_SEPARATOR: char = '|';

fn chosen_event_of(choice: &PopupChoice) -> Option<RegionEvent> {
    let control_id = choice.control_id.clone();

    match &choice.picked {
        PickedValue::Pressed => {
            Some(RegionEvent::MenuChosen { choice: MenuChoice::Value(control_id.clone()), control_id })
        }
        PickedValue::Colour([red, green, blue, alpha]) => {
            Some(RegionEvent::ColourChosen { control_id, colour: Rgba::new(*red, *green, *blue, *alpha) })
        }
        picked => menu_choice_of(picked).map(|chosen| RegionEvent::MenuChosen { control_id, choice: chosen }),
    }
}

impl InterfaceSession {
    pub(super) fn answered_popups(&mut self, event: &PopupEvent) -> Option<bool> {
        let reply = self.popups.respond(event, self.seconds(), &mut self.atlas);

        if self.adopted_popup_reply(&reply) {
            return Some(true);
        }

        reply.consumed.then(|| reply.redraw || self.entry.screen.needs_paint())
    }

    pub(super) fn adopted_popup_reply(&mut self, reply: &StackReply) -> bool {
        self.dismissed_popup_openers(reply);

        if self.answered_dialog(reply) {
            return true;
        }

        let splash_picks: Vec<PressedOperation> = reply
            .choices
            .iter()
            .filter(|choice| self.splash_popup == Some(choice.popup))
            .filter_map(|choice| match &choice.picked {
                PickedValue::Operation(ChoiceMenuOperation::Session(operation)) => Some(operation.clone()),
                _ => None,
            })
            .collect();

        for operation in &splash_picks {
            if self.responded_splash_choice(operation) {
                self.refreshed_areas();
            }
        }

        let chosen: Vec<RegionEvent> = reply
            .choices
            .iter()
            .filter(|choice| self.splash_popup != Some(choice.popup))
            .filter_map(chosen_event_of)
            .collect();

        self.ran_chosen_menu_rows(chosen);

        if !reply.closed.is_empty() && self.popups.is_empty() {
            self.repaint_every_region();
        }

        false
    }

    fn unfolded_requested_pie(&self, control_id: &str, spec: &mut PopupSpec) {
        if !control_id.split(ROW_SEPARATOR).next().is_some_and(is_pie_menu) || !self.unfolded_pie(spec) {
            return;
        }
        if let Some(point) = self.last_pointer_point {
            spec.anchor = SpecRect { x: point.x, y: point.y, width: 0.0, height: 0.0 };
        }
    }

    pub(super) fn open_requested_popups(&mut self) {
        let area = self.entry.screen.keyed_area();

        if !self.entry.opened_popups.is_empty() {
            self.popups.note_fading_menus(!system_reduces_motion());
        }

        for (control_id, mut spec) in std::mem::take(&mut self.entry.opened_popups) {
            list_recent_files(&mut spec, &self.user_state.recent_files);
            list_app_templates(&mut spec, || self.melyth.engine.installed_app_templates());
            list_stroke_layers(&mut spec, &*self.melyth.engine.published_snapshot());
            list_named_rows(&mut spec, &*self.melyth.engine.published_snapshot());
            self.listed_node_menus(&mut spec);
            self.connected_menu_settings(&mut spec);
            self.listed_tool_group(&mut spec);
            self.unfolded_requested_pie(&control_id, &mut spec);

            let is_tooltip = matches!(spec.content, PopupContent::Tooltip(_));

            if is_tooltip && self.popups.shows_a_popup_over_the_screen() {
                continue;
            }

            let Ok((_, reply)) = self.popups.open(spec, &mut self.atlas) else { continue };

            self.dismissed_popup_openers(&reply);

            if !is_tooltip {
                self.popup_openers.note_opened(&reply, &PopupOpener { area, control_id });
            }
        }

        self.pumped_hosted_popups();
    }

    pub(super) fn dismissed_popup_openers(&mut self, reply: &StackReply) {
        for opener in self.popup_openers.take_dismissed(reply) {
            if let Some(area) = opener.area {
                self.entry.screen.dismiss_menu_of(area, &opener.control_id);
            }
        }
    }

    pub(super) fn switched_menu(&mut self, event: &RegionEvent) -> bool {
        let RegionEvent::PointerMoved { point, modifiers } = event else { return false };
        let Some(root) = self.popups.root_menu() else { return false };
        if root.rect.contains(*point) {
            return false;
        }

        let opening = match root.opens_beside_its_anchor() {
            true => MenuOpening::Sideways,
            false => MenuOpening::Downwards,
        };
        let open = OpenMenu { anchor: root.anchor(), width_points: root.rect.width, opening };
        if self.entry.screen.menu_to_switch_to(&open, *point).is_none() {
            return false;
        }

        let closed = self.popups.close_all();

        self.dismissed_popup_openers(&closed);
        self.hosted.clear();

        let pressed = RegionEvent::PointerPressed {
            point: *point,
            button: LogicalPointerButton::Primary,
            modifiers: *modifiers,
            clicks: 1,
        };

        routed_event(&mut self.melyth, &mut self.entry, &pressed);
        self.open_requested_popups();

        true
    }

    pub(super) fn responded_splash_choice(&mut self, operation: &PressedOperation) -> bool {
        let PressedOperation::Operator { operator, .. } = operation else { return false };

        if *operator == OperatorId::WM_CALL_MENU {
            self.closed_popups();

            return self.open_quick_setup();
        }

        if !matches!(
            *operator,
            OperatorId::WM_READ_HOMEFILE | OperatorId::WM_RECOVER_LAST_SESSION | OperatorId::WM_OPEN_MAINFILE
        ) {
            return false;
        }

        self.closed_popups();
        self.run_operator(operation);

        true
    }

    pub(super) fn open_quick_setup(&mut self) -> bool {
        let bounds = self.entry.screen.bounds();
        let top = PointRect::new(bounds.x + 0.4 * bounds.width, bounds.y + 0.25 * bounds.height, 0.0, 0.0);

        self.open_menu_at(QUICK_SETUP_MENU, top)
    }

    pub fn open_splash(&mut self) -> bool {
        let bounds = self.entry.screen.bounds();
        let templates = self.melyth.engine.installed_app_templates();
        let rows = splash_rows(&templates, &self.user_state.recent_files, !self.has_saved_preferences());
        let line_count = rows.len();
        let (width_points, height_points) = splash_size_points(bounds.width, line_count);
        let spec = splash_popup_spec(bounds.width, bounds.height, line_count);
        let Ok((id, _)) = self.popups.open(spec, &mut self.atlas) else {
            return false;
        };

        self.splash_popup = Some(id);

        let laid = laid_out_splash(&mut self.atlas, self.pixels_per_point, width_points, height_points, &rows);

        self.popups.supply_hosted(id, laid, (width_points, height_points))
    }

    pub(super) fn pumped_hosted_popups(&mut self) {
        for (id, host_key) in self.popups.hosted_popups() {
            if self.hosted.contains_key(&id.0) {
                continue;
            }
            let Some(mut popover) = hosted_popover_of(&mut self.melyth, &mut self.entry, &host_key) else {
                continue;
            };

            supply_hosted(&mut self.popups, id, &mut popover, &mut self.atlas);
            self.hosted.insert(id.0, popover);
        }

        let mut answered = StackReply::default();

        let outcome = adopt_hosted_events(
            &mut self.melyth,
            &mut self.entry,
            &mut self.popups,
            &mut self.hosted,
            &mut self.atlas,
            &mut answered,
        );

        let asks_nothing = answered.operations.is_empty() && outcome.preferences.is_empty();

        if asks_nothing && outcome.engine_changed && self.hosted.len() == 1 {
            self.hosted_edits_read = self.melyth.edits_noted;
        }

        for operation in answered.operations {
            self.run_operator(&operation);
        }

        let sets_preferences = !outcome.preferences.is_empty();

        self.adopted_preference_sets(&outcome.preferences);

        if sets_preferences || self.hosted_edits_read != self.melyth.edits_noted {
            self.refreshed_hosted_popups();
        }
    }

    fn refreshed_hosted_popups(&mut self) {
        self.hosted_edits_read = self.melyth.edits_noted;

        for (id, popover) in &mut self.hosted {
            refresh_hosted_popover(&mut self.melyth, &mut self.entry, popover);
            supply_hosted(&mut self.popups, PopupId(*id), popover, &mut self.atlas);
        }
    }

    pub fn closed_popups(&mut self) -> usize {
        let open = self.popups.popups().len();
        let closed = self.popups.close_all();

        self.dismissed_popup_openers(&closed);
        self.hosted.clear();
        self.repaint_every_region();

        open
    }

    pub fn popup_frame(&self) -> Option<PointRect> {
        self.popups.frame()
    }

    pub(super) fn open_operator_enum_menu(&mut self, menu: &OpenedEnumMenu, area: Option<i64>) -> bool {
        let bounds = self.entry.screen.bounds();
        let anchor = area
            .and_then(|area_id| self.entry.screen.every_shown_area().find(|shown| shown.id == area_id))
            .map_or(bounds, |shown| shown.content);
        let spec = operator_enum_popup_spec(menu, anchor, bounds);

        self.popups.open(spec, &mut self.atlas).is_ok()
    }

    pub fn popups_open(&self) -> bool {
        !self.popups.is_empty()
    }

    pub fn popup_kinds(&self) -> Vec<&'static str> {
        self.popups.popups().iter().map(|popup| popup.kind).collect()
    }

    pub fn popups_need_paint(&self) -> bool {
        self.popups.needs_paint()
    }

    pub(super) fn ran_chosen_menu_rows(&mut self, chosen: Vec<RegionEvent>) {
        for closed in chosen {
            if self.took_shelf_popover_pick(&closed) {
                continue;
            }

            if let RegionEvent::MenuChosen { choice, .. } = &closed
                && shown_editor_chosen(&mut self.entry, choice)
            {
                self.refreshed_areas();

                continue;
            }

            if let RegionEvent::MenuChosen { choice, .. } = &closed
                && self.began_shortcut_edit(choice)
            {
                continue;
            }

            if let RegionEvent::MenuChosen { choice, .. } = &closed
                && let Some(operation) = chosen_session_operation(choice)
            {
                self.run_operator(&operation);

                continue;
            }

            let outcome = routed_event(&mut self.melyth, &mut self.entry, &closed);

            self.adopted_preference_sets(&outcome.preference_sets);

            if let Some((operation, area)) = outcome.operator {
                self.ran_left_over_operator(&operation, area, &closed);
            }

            self.open_requested_popups();
        }
    }
}
