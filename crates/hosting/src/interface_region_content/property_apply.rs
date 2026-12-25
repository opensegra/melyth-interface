use crate::ffi_host::melyth_engine::MelythEngine;

use melyth_actions::press_plan::PressPlan;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::region::property_press::property_action_of;

use melyth_actions::operator_ids::Action;

pub fn apply_property(melyth: &mut MelythEngine, path: &str, shown: &ShownValue, gesture: Option<u64>) -> bool {
    let Some(action) = property_action_of(&*melyth.engine.published_snapshot(), path, shown, gesture) else {
        return false;
    };

    melyth.engine.perform_press_plan(PressPlan::of_action(action))
}

pub fn applied_action(melyth: &mut MelythEngine, action: Action) -> bool {
    melyth.engine.perform_press_plan(PressPlan::of_action(action))
}
