use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::rigging::part_selection::ClickSelect;

pub fn click_select_of(operator: OperatorId, choice: &OperatorChoice) -> Option<ClickSelect> {
    if operator != OperatorId::VIEW3D_SELECT {
        return None;
    }

    Some(if choice.names(ChoiceWord::Toggle) {
        ClickSelect::Toggle
    } else if choice.names(ChoiceWord::Extend) {
        ClickSelect::Extend
    } else if choice.names(ChoiceWord::Deselect) {
        ClickSelect::Deselect
    } else if choice.names(ChoiceWord::SelectPassthrough) {
        ClickSelect::SetUnlessSelected
    } else {
        ClickSelect::Set
    })
}
