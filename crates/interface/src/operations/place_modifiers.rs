use crate::hit_path::region_event::KeyModifiers;
use melyth_action_values::operator_connection::operator_place::PlaceModifiers;

pub fn place_modifiers_of(keys: KeyModifiers) -> PlaceModifiers {
    PlaceModifiers {
        shift: keys.shift,
        control: keys.control,
        option: keys.option,
        command: keys.command,
        numeric_pad: keys.numeric_pad,
    }
}

pub fn key_modifiers_of(place: PlaceModifiers) -> KeyModifiers {
    KeyModifiers {
        shift: place.shift,
        control: place.control,
        option: place.option,
        command: place.command,
        numeric_pad: place.numeric_pad,
    }
}
