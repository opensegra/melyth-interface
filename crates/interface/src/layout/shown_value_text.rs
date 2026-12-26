use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_interface_draw::property_units::DisplayUnit;

const MEMBER_SEPARATOR: char = ',';

pub fn write_number_text(text: &mut String, number: f64, precision: u8, unit: Option<&str>) {
    text.clear();
    text.push_str(&DisplayUnit::of_token(unit).shown_real_text(number, precision));
}

pub fn write_shown_number_text(text: &mut String, shown: &ShownValue, precision: u8, unit: Option<&str>) {
    match shown {
        ShownValue::Whole(number) => {
            text.clear();
            text.push_str(&DisplayUnit::of_token(unit).shown_whole_text(*number));
        }
        ShownValue::Real(number) => write_number_text(text, *number, precision, unit),
        _ => text.clear(),
    }
}

pub fn number_of(shown: &ShownValue) -> Option<f64> {
    match shown {
        ShownValue::Real(number) => Some(*number),
        ShownValue::Whole(number) => Some(*number as f64),
        _ => None,
    }
}

pub fn element_number_of(shown: &ShownValue, element: usize) -> Option<f64> {
    match shown {
        ShownValue::Reals(numbers) => numbers.get(element).copied(),
        _ => None,
    }
}

pub fn chosen_option_index(options: &[ChoiceOption], shown: &ShownValue) -> Option<usize> {
    let ShownValue::Choice(identifier) = shown else { return None };

    options.iter().position(|option| option.identifier == *identifier)
}

pub fn is_chosen_option(option: &ChoiceOption, shown: &ShownValue) -> bool {
    match shown {
        ShownValue::Choice(identifier) => option.identifier == *identifier,
        ShownValue::Text(members) => {
            members.split(MEMBER_SEPARATOR).any(|member| member.trim().eq_ignore_ascii_case(&option.identifier))
        }
        _ => false,
    }
}

pub fn element_suffix(element: usize) -> &'static str {
    match element {
        0 => "X",
        1 => "Y",
        2 => "Z",
        3 => "W",
        _ => "",
    }
}
