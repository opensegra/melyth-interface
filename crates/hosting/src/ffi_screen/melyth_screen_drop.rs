use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::screen::melyth_screen_drop::dropped_action;

pub fn dropped_on_property(melyth: &mut MelythEngine, path: &str, payload: &str) -> bool {
    let Some(action) = dropped_action(path, payload) else { return false };

    melyth.engine.apply_action(action).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_actions::data::DataAction;
    use melyth_actions::operator_ids::Action;

    #[test]
    fn a_material_slot_takes_the_material_drop_and_anything_else_takes_a_name() {
        let slot = dropped_action("objects[\"Cube\"].material_slots[0].material", "Red");
        let other = dropped_action("objects[\"Cube\"].name", "Red");

        assert!(matches!(slot, Some(Action::Data(DataAction::DropMaterial { .. }))));
        assert!(matches!(other, Some(Action::Data(DataAction::DropName { .. }))));
    }

    #[test]
    fn a_path_the_engine_cannot_read_drops_nothing() {
        assert!(dropped_action("", "Red").is_none());
    }
}
