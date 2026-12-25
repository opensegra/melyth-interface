use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_actions::keymap::bound_operation::BoundOperation;

const RELOCATE: &str = "relocate";

#[derive(Clone, Debug, PartialEq)]
pub struct OutlinerPick {
    pub operator: OperatorId,
    pub choice: OperatorChoice,
}

impl OutlinerPick {
    pub fn parse_pick(text: &str) -> Option<OutlinerPick> {
        match BoundOperation::parse_bound_operation(text)? {
            BoundOperation::Operator { operator, choice } => Some(OutlinerPick { operator, choice }),
            _ => None,
        }
    }

    pub fn is(&self, operator: OperatorId, words: &[ChoiceWord]) -> bool {
        self.operator == operator && self.choice.parts().iter().map(word_of).eq(words.iter().map(|word| Some(*word)))
    }

    pub fn relocates_library(&self) -> bool {
        self.operator == OperatorId::OUTLINER_LIB_OPERATION && self.choice.first_name() == Some(RELOCATE)
    }

    pub fn relocates_linked_block(&self) -> bool {
        self.operator == OperatorId::OUTLINER_ID_LINKED_RELOCATE
    }

    pub fn words(&self) -> Vec<ChoiceWord> {
        self.choice.parts().iter().filter_map(word_of).collect()
    }
}

fn word_of(part: &ChoicePart) -> Option<ChoiceWord> {
    match part {
        ChoicePart::Word(word) => Some(*word),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outliner::outliner_menu_tables::RELOCATE_LIBRARY;

    #[test]
    fn only_the_relocate_row_of_a_library_relocates_it() {
        let relocates = |row: &str| OutlinerPick::parse_pick(row).is_some_and(|pick| pick.relocates_library());

        assert!(relocates(RELOCATE_LIBRARY));
        assert!(!relocates("outliner.lib_operation.reload"));
        assert!(!relocates("outliner.lib_operation.delete"));
    }
}
