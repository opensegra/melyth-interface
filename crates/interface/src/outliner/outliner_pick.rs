use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_actions::keymap::bound_operation::BoundOperation;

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
