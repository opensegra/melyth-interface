pub use crate::ffi_editor_snapshots::melyth_reference_editor_snapshot::reference_editor_commands::ReferenceEditorOutcome;
use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::reference_editor::reference_command::ReferenceCommand;

pub mod reference_editor_commands;

pub fn apply_reference_editor_typed(melyth: &mut MelythEngine, command: ReferenceCommand) -> ReferenceEditorOutcome {
    let outcome = reference_editor_commands::apply_typed_reference_command(melyth, command);

    if outcome.needs_refresh() {
        melyth.note_unpublished_change();
    }

    outcome
}
