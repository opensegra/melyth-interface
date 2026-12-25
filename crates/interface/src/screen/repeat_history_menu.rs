use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};
use melyth_action_values::operator_connection::choice_words::ChoiceWord;

use crate::screen::operator_enum_menus::{OpenedEnumMenu, OperatorEnumItem};

const REPEAT_HISTORY_TITLE: &str = "Repeat History";

pub fn repeat_history_menu(recent: &[(usize, String)]) -> Option<OpenedEnumMenu> {
    if recent.is_empty() {
        return None;
    }

    let items = recent
        .iter()
        .map(|(index, label)| OperatorEnumItem {
            choice: OperatorChoice::of_parts(vec![ChoicePart::Number {
                word: ChoiceWord::Index,
                number: *index as f64,
            }]),
            label: label.clone(),
            starts_group: false,
        })
        .collect();

    Some(OpenedEnumMenu { operator: OperatorId::SCREEN_REPEAT_HISTORY, title: REPEAT_HISTORY_TITLE, items })
}

pub fn repeated_index(choice: &OperatorChoice) -> Option<usize> {
    choice.number_of(ChoiceWord::Index).filter(|index| *index >= 0.0).map(|index| index as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_with_no_operations_opens_no_menu() {
        assert_eq!(repeat_history_menu(&[]), None);
    }

    #[test]
    fn each_row_keeps_the_place_of_its_operation() {
        let recent = [(0, "Move".to_owned()), (2, "Add Cube".to_owned())];
        let menu = repeat_history_menu(&recent).unwrap_or_else(|| panic!("two operations open a menu"));

        assert_eq!(menu.items.iter().map(|row| row.label.as_str()).collect::<Vec<_>>(), ["Move", "Add Cube"]);
        assert_eq!(menu.items.iter().map(|row| repeated_index(&row.choice)).collect::<Vec<_>>(), [Some(0), Some(2)]);
    }

    #[test]
    fn a_row_s_words_read_back_as_the_same_place() {
        let menu = repeat_history_menu(&[(7, "Bevel".to_owned())]).unwrap_or_else(|| panic!("one operation"));
        let read = OperatorChoice::parse_choice(&menu.items[0].choice.text());

        assert_eq!(repeated_index(&read), Some(7));
    }
}
