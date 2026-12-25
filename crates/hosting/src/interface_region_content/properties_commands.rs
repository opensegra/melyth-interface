use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::region::properties_editor::PropertiesEditor;
use melyth_interface::region::properties_press::properties_command_plan;

pub fn apply_properties_command(
    melyth: &mut MelythEngine,
    editor: &PropertiesEditor,
    operation: &PressedOperation,
) -> Option<bool> {
    let plan = properties_command_plan(&*melyth.engine.published_snapshot(), editor, operation)?;

    Some(melyth.engine.perform_press_plan(plan))
}
