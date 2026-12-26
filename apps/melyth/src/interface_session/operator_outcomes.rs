use super::*;
use crate::interface_session::render_view::shows_its_render;
use melyth_actions::operator_names::help_links::{GUIDE, HOME, HelpPage, help_destination, property_guide_url};
use melyth_hosting::ffi_screen::melyth_screen_app_operators::record_bug_draft;
use melyth_hosting::ffi_screen::melyth_screen_app_operators::{app_operator_outcome, entered_workspace};
use melyth_hosting::interface_orchestrator::pointer_picks::drives_paint_stroke;
use melyth_interface::screen::melyth_screen_commands::show_workspace_from_bar;
use melyth_interface::screen::melyth_screen_operator::OperatorEventOutcome;
use melyth_screen_values::workspace::workspace_shelf::WorkspaceShelf;

const API_PRESET: &str = "wm.url_open_preset.api";
const DOCUMENTATION_LINK: &str = "wm.url_open.https://docs.";

fn web_destination(operation: &PressedOperation) -> Option<(Option<HelpPage>, &'static str)> {
    match operation.operator()? {
        OperatorId::WM_DOC_VIEW | OperatorId::WM_DOC_VIEW_MANUAL => Some((None, GUIDE)),
        OperatorId::WM_URL_OPEN | OperatorId::WM_URL_OPEN_PRESET => {
            let named = operation.control_id();

            if let Some((page, url)) = help_destination(&named) {
                return Some((Some(page), url));
            }

            let explains = named == API_PRESET || named.starts_with(DOCUMENTATION_LINK);

            Some((None, if explains { GUIDE } else { HOME }))
        }
        _ => None,
    }
}

impl InterfaceSession {
    pub(crate) fn open_help_page(&mut self, page: HelpPage, url: &str) -> bool {
        if page == HelpPage::ReportBug {
            record_bug_draft(&self.melyth, &mut self.entry);
            self.areas_asked = true;
        }

        crate::host_menu_choices::open_help_url(url)
    }

    pub(super) fn ran_session_operator(&mut self, operation: &PressedOperation) -> Option<bool> {
        if self.held_for_save_prompt(operation) {
            return Some(true);
        }

        self.ran_recovery_operator(operation)
            .or_else(|| self.ran_project_operator(operation))
            .or_else(|| self.ran_preferences_operator(operation))
            .or_else(|| self.ran_keymap_operator(operation))
            .or_else(|| self.ran_studio_light_operator(operation))
            .or_else(|| self.ran_pose_asset_operator(operation))
            .or_else(|| self.ran_asset_file_operator(operation))
            .or_else(|| self.ran_repeat_operator(operation))
            .or_else(|| self.ran_window_operator(operation))
            .or_else(|| self.ran_batch_rename(operation))
            .or_else(|| self.ran_clear_recent(operation))
            .or_else(|| self.ran_menu_search(operation))
            .or_else(|| self.ran_web_operator(operation))
            .or_else(|| self.ran_stroke_layer_operator(operation))
            .or_else(|| self.ran_context_setter(operation))
            .or_else(|| self.ran_menu_setting(operation))
            .or_else(|| self.ran_value_drag(operation))
            .or_else(|| self.ran_marker_drag(operation))
            .or_else(|| self.ran_marker_box(operation))
            .or_else(|| self.ran_size_edit(operation))
            .or_else(|| self.ran_stroke_eyedropper(operation))
            .or_else(|| self.ran_tool_row(operation))
            .or_else(|| self.ran_node_tool(operation))
            .or_else(|| self.ran_modifier_addition(operation))
            .or_else(|| self.ran_workspace_row(operation))
            .or_else(|| self.ran_animation_framing(operation))
            .or_else(|| self.ran_graph_cursor_snap(operation))
            .or_else(|| self.ran_graph_local_view(operation))
            .or_else(|| self.ran_file_framing(operation))
            .or_else(|| self.ran_sequencer_view(operation))
            .or_else(|| self.ran_preview_border(operation))
            .or_else(|| self.ran_clip_view(operation))
            .or_else(|| self.ran_clip_mask_transform(operation))
            .or_else(|| self.ran_canvas_annotation(operation))
            .or_else(|| self.ran_image_view(operation))
            .or_else(|| self.ran_image_host_operator(operation))
            .or_else(|| self.ran_strip_operator(operation))
            .or_else(|| self.ran_channel_rename(operation))
            .or_else(|| self.ran_node_view(operation))
            .or_else(|| self.ran_node_region_operator(operation))
            .or_else(|| self.ran_render_view(operation))
            .or_else(|| self.ran_view_animation(operation))
            .or_else(|| self.ran_extension_repository(operation))
            .or_else(|| self.ran_property_animation(operation))
            .or_else(|| self.ran_custom_property_edit(operation))
            .or_else(|| self.ran_collection_exporter(operation))
            .or_else(|| self.ran_preset_popover(operation))
            .or_else(|| self.ran_named_panel(operation))
            .or_else(|| self.ran_redraw_timer(operation))
            .or_else(|| self.ran_system_menu(operation))
    }

    fn ran_web_operator(&mut self, operation: &PressedOperation) -> Option<bool> {
        let (page, url) = web_destination(operation)?;

        Some(match page {
            Some(page) => self.open_help_page(page, url),
            None => crate::host_menu_choices::open_help_url(url),
        })
    }

    pub fn run_operator(&mut self, operation: &PressedOperation) -> bool {
        self.run_operator_at(operation, None)
    }

    pub fn run_operator_at(&mut self, operation: &PressedOperation, place: Option<PointerPlace>) -> bool {
        self.operator_outcome_at(operation, place).taken()
    }

    pub fn operator_outcome_at(
        &mut self,
        operation: &PressedOperation,
        place: Option<PointerPlace>,
    ) -> OperatorEventOutcome {
        self.areas_asked = true;
        self.matched_clip_picking();
        self.matched_mask_frame();

        let answered = self.clip_canvas_outcome(operation).or_else(|| self.mask_canvas_outcome(operation));

        if let Some(outcome) = answered {
            return outcome;
        }

        if RegionGesture::names_region_operation(operation) {
            self.waiting_region_operation = Some(operation.clone());

            return OperatorEventOutcome::Finished;
        }

        if let Some(changed) = self.ran_screen_operation(operation, self.entry.screen.hovered_area()) {
            return OperatorEventOutcome::finished_when(changed);
        }

        if let PressedOperation::PropertyManual { path } = operation {
            let url = property_guide_url(path);
            let opened = crate::host_menu_choices::open_help_url(&url);

            return OperatorEventOutcome::finished_when(opened);
        }

        if operation.operator() == Some(OperatorId::WM_SPLASH) {
            return OperatorEventOutcome::finished_when(self.open_splash());
        }

        if let Some(ran) = self.ran_session_operator(operation) {
            return OperatorEventOutcome::finished_when(ran);
        }

        if let Some(editor) = panel_operator_editor(operation) {
            self.ask_for_panel(editor);

            return OperatorEventOutcome::Finished;
        }

        let Some(run) = ran_operator_in_screen(&mut self.melyth, &mut self.entry, operation) else {
            return OperatorEventOutcome::Unrouted;
        };

        self.open_requested_popups();

        if !run.left_to_app {
            return OperatorEventOutcome::Finished;
        }

        let outcome = app_operator_outcome(&mut self.melyth, operation, place);

        if outcome.ran() {
            self.entry.hosts.record_operator(&operation.control_id());
            if operation.operator().is_some_and(drives_paint_stroke)
                && let Some(place) = place
            {
                self.sculpt_stroke = Some(place.view);
            }

            if matches!(operation, PressedOperation::Workspace(_)) {
                self.followed_entered_workspace();
            }
            if shows_its_render(operation) {
                self.opened_render_view();
            }

            self.refreshed_areas();
        }

        outcome
    }

    fn followed_entered_workspace(&mut self) -> bool {
        let Some(entered) = entered_workspace(&self.melyth) else { return false };

        if self.entry.screen.shown_workspace() == Some(entered.as_str()) {
            return false;
        }

        if !self.entry.screen.knows_workspace(&entered) {
            let Some(source) = WorkspaceShelf::copied_from(&entered) else { return false };

            let shown_tree = self
                .entry
                .screen
                .shown_screen()
                .filter(|_| self.entry.screen.shown_workspace() == Some(source))
                .map(|screen| screen.tree().clone());
            let Some((known_tree, uses_inspector)) = self.known_workspaces.get(source).cloned() else { return false };

            self.adopt_workspace(&entered, shown_tree.unwrap_or(known_tree), uses_inspector);
        }

        let Some(shown) = show_workspace_from_bar(&mut self.entry, &entered) else { return false };

        self.show_opening_mode(&shown);

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};

    fn web_row(operator: OperatorId, named: &str) -> PressedOperation {
        PressedOperation::of_choice(operator, OperatorChoice::of_parts(vec![ChoicePart::Text(named.to_owned())]))
    }

    #[test]
    fn web_rows_open_melyth_s_own_pages() {
        let page_of = |operator, named| web_destination(&web_row(operator, named));

        assert_eq!(page_of(OperatorId::WM_URL_OPEN_PRESET, "manual"), Some((Some(HelpPage::Manual), GUIDE)));
        assert_eq!(page_of(OperatorId::WM_URL_OPEN_PRESET, "api"), Some((None, GUIDE)));
        assert_eq!(page_of(OperatorId::WM_URL_OPEN_PRESET, "credits"), Some((None, HOME)));
        assert_eq!(page_of(OperatorId::OBJECT_DELETE, "manual"), None);
    }
}
