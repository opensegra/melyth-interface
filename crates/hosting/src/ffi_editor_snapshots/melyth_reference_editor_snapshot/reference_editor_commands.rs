use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::engine_session_error::EngineSessionError;
use melyth_interface::reference_editor::reference_area_request::ReferenceAreaRequest;
use melyth_interface::reference_editor::reference_command::ReferenceCommand;
use melyth_interface::reference_editor::reference_press::{ReferencePress, reference_command_press};
use melyth_interface::reference_editor::reference_view_state::OutlineSelect;

const BUSY_BACKGROUND: &str = "busy_background";

#[derive(Clone, Debug, PartialEq)]
pub enum ReferenceEditorOutcome {
    Applied(bool),
    Area(ReferenceAreaRequest),
}

impl ReferenceEditorOutcome {
    pub fn needs_refresh(&self) -> bool {
        !matches!(self, Self::Applied(false))
    }
}

fn auto_outline(melyth: &mut MelythEngine, action: Action) -> ReferenceEditorOutcome {
    match melyth.engine.start_or_apply_action(action) {
        Ok(_) => ReferenceEditorOutcome::Applied(true),
        Err(EngineSessionError::Refused { kind: BUSY_BACKGROUND }) => {
            ReferenceEditorOutcome::Area(ReferenceAreaRequest::ChooseOutlineSelect(Some(OutlineSelect::Lasso)))
        }
        Err(_) => ReferenceEditorOutcome::Applied(false),
    }
}

pub fn apply_typed_reference_command(melyth: &mut MelythEngine, command: ReferenceCommand) -> ReferenceEditorOutcome {
    match reference_command_press(&*melyth.engine.published_snapshot(), command) {
        ReferencePress::AutoOutline(action) => auto_outline(melyth, *action),
        ReferencePress::Plan(plan) => ReferenceEditorOutcome::Applied(melyth.engine.perform_press_plan(plan)),
    }
}
