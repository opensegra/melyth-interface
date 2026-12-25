use crate::node_editor::melyth_node_editor_outcome::reference_id;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

pub fn texture_socket_index(identifier: &str) -> usize {
    identifier.rsplit('_').next().and_then(|number| number.parse().ok()).unwrap_or_default()
}

pub fn texture_node_number(node: i32) -> u32 {
    u32::try_from(node).unwrap_or_default()
}

pub fn texture_input_value(kind: &str, shown: &ShownValue) -> Option<[f32; 4]> {
    let numbers: Vec<f32> = match shown {
        ShownValue::Real(number) => vec![*number as f32],
        ShownValue::Whole(number) => vec![*number as f32],
        ShownValue::Reals(numbers) => numbers.iter().map(|number| *number as f32).collect(),
        _ => return None,
    };
    let component = |index: usize| numbers.get(index).copied().unwrap_or(0.0);
    let alpha = numbers.get(3).copied().unwrap_or(1.0);

    match kind {
        "float" => Some([component(0), 0.0, 0.0, 1.0]),
        "vector" => Some([component(0), component(1), component(2), 1.0]),
        "rgba" => Some([component(0), component(1), component(2), alpha]),
        _ => None,
    }
}

pub fn texture_property_value(kind: &str, shown: &ShownValue) -> Option<ShownValue> {
    match (kind, shown) {
        ("string", ShownValue::Text(text)) => Some(ShownValue::Text(text.clone())),
        ("menu", ShownValue::Choice(choice)) => Some(ShownValue::Choice(choice.clone())),
        ("boolean", ShownValue::Flag(flag)) => Some(ShownValue::Flag(*flag)),
        ("float", ShownValue::Real(number)) => Some(ShownValue::Real(*number)),
        ("float", ShownValue::Whole(number)) => Some(ShownValue::Real(*number as f64)),
        ("int", ShownValue::Whole(number)) => Some(ShownValue::Whole(*number)),
        ("int", ShownValue::Real(number)) => Some(ShownValue::Whole(number.round() as i64)),
        ("data_block", _) => Some(
            reference_id(shown).and_then(|id| i64::try_from(id).ok()).map_or(ShownValue::Missing, ShownValue::Whole),
        ),
        _ => None,
    }
}
