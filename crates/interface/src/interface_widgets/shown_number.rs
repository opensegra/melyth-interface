use melyth_foundation::interface_draw_list::shown_value::ShownValue;

pub fn read_shown_number(shown: &ShownValue, element: Option<u8>) -> Option<f64> {
    match shown {
        ShownValue::Real(number) => Some(*number),
        ShownValue::Whole(number) => Some(*number as f64),
        ShownValue::Reals(numbers) => numbers.get(usize::from(element?)).copied(),
        _ => None,
    }
}

pub fn replace_shown_number(shown: &ShownValue, element: Option<u8>, number: f64) -> ShownValue {
    match shown {
        ShownValue::Whole(_) => ShownValue::Whole(number.round() as i64),
        ShownValue::Reals(numbers) => {
            let mut replaced = numbers.clone();

            if let Some(slot) = element.and_then(|index| replaced.get_mut(usize::from(index))) {
                *slot = number;
            }

            ShownValue::Reals(replaced)
        }
        _ => ShownValue::Real(number),
    }
}

pub fn format_number_for_editing(number: f64) -> String {
    let fixed = format!("{number:.6}");
    let trimmed = fixed.trim_end_matches('0');

    if trimmed.ends_with('.') { format!("{trimmed}0") } else { trimmed.to_owned() }
}

pub fn format_shown_for_editing(shown: &ShownValue, element: Option<u8>) -> Option<String> {
    match shown {
        ShownValue::Whole(number) => Some(number.to_string()),
        ShownValue::Text(text) => Some(text.clone()),
        ShownValue::Real(_) | ShownValue::Reals(_) => read_shown_number(shown, element).map(format_number_for_editing),
        _ => None,
    }
}
