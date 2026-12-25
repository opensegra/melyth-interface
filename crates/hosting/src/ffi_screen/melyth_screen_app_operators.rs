use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_screen::file_select_actions::asked_file_select;
use crate::interface_orchestrator::operator_calls::perform;
use crate::interface_orchestrator::view_operator_table::perform_view_operator;
pub use crate::interface_orchestrator::view_operators::PointerPlace;
use crate::interface_orchestrator::view_operators::{OperatorRouting, note_unrouted_operator};
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::operator_call::{OperatorCall, OperatorOutcome};
use melyth_action_values::operator_connection::operator_place::OperatorPlace;
use melyth_action_values::rigging::part_selection::ClickSelect;
use melyth_actions::interface::workspace_actions::WorkspaceAction;
use melyth_actions::mesh::mesh_select_actions::mesh_select_action::MeshSelectAction;
use melyth_actions::object::object_actions::object_action::ObjectAction;
use melyth_actions::operator_ids::Action;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::KeyModifiers;
use melyth_interface::operations::place_modifiers::place_modifiers_of;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::melyth_screen_app_operators::click_select_of;
use melyth_interface::screen::melyth_screen_operator::OperatorEventOutcome;
use melyth_interface::view_state::screen_entry::ScreenEntry;
use melyth_interface::viewport_chrome::chrome_mode::ChromeMode;
use melyth_interface::viewport_chrome::chrome_readings::chrome_mode_of;
use melyth_interface::window_bars::workspace_operation::WorkspaceOperation;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_screen_values::workspace::workspace_shelf::WorkspaceShelf;

pub fn record_bug_draft(melyth: &MelythEngine, entry: &mut ScreenEntry) {
    use melyth_interface::text_editors::info_log::InfoReportKind;

    let report = melyth.engine.bug_report_body();

    entry.hosts.info_log.record(InfoReportKind::Info, &report);
}

pub fn ran_app_operator(melyth: &mut MelythEngine, operation: &PressedOperation, place: Option<PointerPlace>) -> bool {
    app_operator_outcome(melyth, operation, place).ran()
}

pub fn entered_workspace(melyth: &MelythEngine) -> Option<String> {
    melyth.engine.entered_workspace()
}

fn deleted_other_workspaces(melyth: &mut MelythEngine, kept: &str) -> bool {
    let shelved = WorkspaceShelf::shelved_ids(&melyth.engine.published_snapshot().view().workspace_pins);

    if !shelved.iter().any(|id| id == kept) {
        return false;
    }

    let entered = entered_workspace(melyth);
    let (entered_others, others): (Vec<String>, Vec<String>) =
        shelved.into_iter().filter(|id| id != kept).partition(|id| entered.as_ref() == Some(id));
    let mut deleted = true;

    for other in others.into_iter().chain(entered_others) {
        let action = WorkspaceAction::DeleteWorkspace { workspace: Some(other) };

        deleted &= melyth.engine.start_or_apply_action(Action::Workspace(action)).is_ok();
    }

    melyth.note_unpublished_change();

    deleted
}

pub fn app_operator_outcome(
    melyth: &mut MelythEngine,
    operation: &PressedOperation,
    place: Option<PointerPlace>,
) -> OperatorEventOutcome {
    if let PressedOperation::Workspace(WorkspaceOperation::DeleteOthers { workspace }) = operation {
        return OperatorEventOutcome::finished_when(deleted_other_workspaces(melyth, workspace));
    }
    if let PressedOperation::Workspace(workspace) = operation
        && let Some(action) = workspace.engine_action()
    {
        let applied = melyth.engine.start_or_apply_action(Action::Workspace(action)).is_ok();

        if applied {
            melyth.note_unpublished_change();
        }

        return OperatorEventOutcome::finished_when(applied);
    }

    let PressedOperation::Operator { operator, choice } = operation else {
        note_unrouted_operator(&operation.control_id());

        return OperatorEventOutcome::PassedThrough;
    };

    if asked_file_select(melyth, *operator, choice) {
        return OperatorEventOutcome::Finished;
    }

    let outcome = routed_app_operator_outcome(melyth, *operator, choice, place);

    if outcome.ran() {
        melyth.note_unpublished_change();
    }

    outcome
}

fn routed_app_operator_outcome(
    melyth: &mut MelythEngine,
    operator: OperatorId,
    choice: &OperatorChoice,
    place: Option<PointerPlace>,
) -> OperatorEventOutcome {
    if let Some(mode) = click_select_of(operator, choice) {
        let Some(place) = place else { return OperatorEventOutcome::PassedThrough };

        return match ran_click_select(melyth, place, mode) {
            true => OperatorEventOutcome::FinishedPassingThrough,
            false => OperatorEventOutcome::PassedThrough,
        };
    }
    if let Some(outcome) = view_routing_outcome(perform_view_operator(melyth, operator, choice, place)) {
        return outcome;
    }

    let call = OperatorCall { choice, place: operator_place_of(place), values: &[] };
    let outcome = event_outcome_of(&perform(melyth, operator, &call));

    if outcome == OperatorEventOutcome::PassedThrough {
        note_unrouted_operator(operator.idname());
    }

    outcome
}

fn view_routing_outcome(routing: OperatorRouting) -> Option<OperatorEventOutcome> {
    match routing {
        OperatorRouting::Ran => Some(OperatorEventOutcome::Finished),
        OperatorRouting::RanPassingThrough => Some(OperatorEventOutcome::FinishedPassingThrough),
        OperatorRouting::Refused | OperatorRouting::NotAViewOperator | OperatorRouting::WantsAPointerInAView => None,
    }
}

fn event_outcome_of(performed: &OperatorOutcome) -> OperatorEventOutcome {
    match performed {
        OperatorOutcome::Performed | OperatorOutcome::Cancelled(_) => OperatorEventOutcome::Finished,
        OperatorOutcome::Failed(_) => OperatorEventOutcome::Failed,
        OperatorOutcome::NotApplied | OperatorOutcome::Blocked(_) | OperatorOutcome::NoPerformer(_) => {
            OperatorEventOutcome::PassedThrough
        }
    }
}

fn picks_elements(melyth: &mut MelythEngine) -> bool {
    matches!(chrome_mode_of(&melyth.engine.published_snapshot()), ChromeMode::Edit | ChromeMode::Pose)
}

fn ran_click_select(melyth: &mut MelythEngine, place: PointerPlace, mode: ClickSelect) -> bool {
    let action = match picks_elements(melyth) {
        true => picked_element_action(melyth, place, mode),
        false => picked_part_action(melyth, place, mode),
    };
    let Some(action) = action else {
        return false;
    };

    melyth.engine.apply_action(action).is_ok()
}

fn picked_part_action(melyth: &mut MelythEngine, place: PointerPlace, mode: ClickSelect) -> Option<Action> {
    let mut picked = None;

    melyth.with_session(place.view, |view, session| {
        picked = Some(view.pick_part_cycling(session, place.pixel, place.has_motion));
    });

    let picked = picked?;

    Some(Action::Object(ObjectAction::Select { part: picked.map(|part| part.0), mode }))
}

fn picked_element_action(melyth: &mut MelythEngine, place: PointerPlace, mode: ClickSelect) -> Option<Action> {
    let mut picked = None;

    melyth.with_session(place.view, |view, session| {
        picked = Some(view.pick_element(session, place.pixel, Some(place.has_motion)));
    });

    let picked = picked?;

    Some(Action::MeshSelect(MeshSelectAction::SelectElement {
        part: picked.map(|(part, _)| part.0),
        kind: picked.map(|(_, element)| element.kind),
        index: picked.map(|(_, element)| element.index),
        mode,
        curve_handles: None,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::operator_connection::choice::OperatorChoice;

    fn click_of(choice: &str) -> Option<ClickSelect> {
        click_select_of(OperatorId::VIEW3D_SELECT, &OperatorChoice::parse_choice(choice))
    }

    #[test]
    fn every_select_row_the_pointer_table_names_has_its_own_click_mode() {
        assert_eq!(click_of("deselect_all"), Some(ClickSelect::Set));
        assert_eq!(click_of("toggle"), Some(ClickSelect::Toggle));
        assert_eq!(click_of("extend"), Some(ClickSelect::Extend));
        assert_eq!(click_of("deselect"), Some(ClickSelect::Deselect));
        assert_eq!(click_of("deselect_all.select_passthrough"), Some(ClickSelect::SetUnlessSelected));
    }

    #[test]
    fn an_operator_the_table_does_not_name_is_left_to_the_regions() {
        assert_eq!(click_select_of(OperatorId::OBJECT_DELETE, &OperatorChoice::NONE), None);
        assert_eq!(click_select_of(OperatorId::VIEW3D_SELECT_BOX, &OperatorChoice::NONE), None);
    }

    #[test]
    fn every_keymap_variant_of_select_reads_its_mode_from_its_words() {
        assert_eq!(click_of(""), Some(ClickSelect::Set));
        assert_eq!(click_of("enumerate"), Some(ClickSelect::Set));
        assert_eq!(click_of("center.object"), Some(ClickSelect::Set));
        assert_eq!(click_of("center.enumerate.toggle"), Some(ClickSelect::Toggle));
        assert_eq!(click_of("center.toggle"), Some(ClickSelect::Toggle));
    }
}

#[cfg(test)]
mod table_operator_tests {
    use crate::interface_orchestrator::view_operators::finishes_and_passes_through;

    use super::*;

    #[test]
    fn a_performed_or_cancelled_outcome_consumes_the_press_and_one_that_did_nothing_passes_it_through() {
        assert_eq!(event_outcome_of(&OperatorOutcome::Performed), OperatorEventOutcome::Finished);
        assert_eq!(event_outcome_of(&OperatorOutcome::Cancelled("same vertex")), OperatorEventOutcome::Finished);
        assert_eq!(event_outcome_of(&OperatorOutcome::Failed(String::new())), OperatorEventOutcome::Failed);
        assert_eq!(event_outcome_of(&OperatorOutcome::NotApplied), OperatorEventOutcome::PassedThrough);
        assert_eq!(
            event_outcome_of(&OperatorOutcome::Blocked("not in edit mode")),
            OperatorEventOutcome::PassedThrough
        );
    }

    #[test]
    fn the_cursor_press_finishes_and_passes_through_so_its_drag_moves_the_cursor() {
        let cursor = view_routing_outcome(OperatorRouting::RanPassingThrough);

        assert!(finishes_and_passes_through(OperatorId::VIEW3D_CURSOR3D));
        assert!(!finishes_and_passes_through(OperatorId::VIEW3D_RULER_ADD));
        assert_eq!(cursor, Some(OperatorEventOutcome::FinishedPassingThrough));
        assert!(cursor.is_some_and(|outcome| !outcome.consumes_drag() && outcome.consumes_click()));
        assert_eq!(view_routing_outcome(OperatorRouting::Ran), Some(OperatorEventOutcome::Finished));
        assert_eq!(view_routing_outcome(OperatorRouting::Refused), None);
    }
}

pub fn pointer_place_of(
    screen: &InterfaceScreen,
    point: RegionPoint,
    pixels_per_point: f32,
    has_motion: bool,
    modifiers: KeyModifiers,
) -> Option<PointerPlace> {
    let area = screen.shown_areas().iter().find(|area| area.content.contains(point))?;
    let view = area.bound_view?;
    let pixel_x = ((point.x - area.content.x) * pixels_per_point).max(0.0) as u32;
    let pixel_y = ((point.y - area.content.y) * pixels_per_point).max(0.0) as u32;

    Some(PointerPlace { view, pixel: (pixel_x, pixel_y), has_motion, modifiers })
}

pub fn operator_place_of(place: Option<PointerPlace>) -> OperatorPlace {
    let Some(place) = place else {
        return OperatorPlace::default();
    };

    OperatorPlace {
        view: Some(place.view),
        pixel: Some((place.pixel.0 as f32, place.pixel.1 as f32)),
        modifiers: place_modifiers_of(place.modifiers),
        location: None,
    }
}
