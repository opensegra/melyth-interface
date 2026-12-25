use crate::hit_path::pressed_operation::OperationChoice;
use crate::hit_path::pressed_operation::PressedOperation;
use melyth_interface_draw::layout_tree::ChoiceOption;

#[derive(Clone, Debug, PartialEq)]
pub enum ChoiceMenuOperation {
    Region(PressedOperation),
    Session(PressedOperation),
}

impl Eq for ChoiceMenuOperation {}

impl ChoiceMenuOperation {
    pub fn operation(&self) -> &PressedOperation {
        match self {
            ChoiceMenuOperation::Region(operation) | ChoiceMenuOperation::Session(operation) => operation,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MenuChoice {
    Value(String),
    Region(PressedOperation),
    Session(PressedOperation),
}

impl MenuChoice {
    pub fn value(&self) -> Option<&str> {
        match self {
            MenuChoice::Value(chosen) => Some(chosen),
            MenuChoice::Region(_) | MenuChoice::Session(_) => None,
        }
    }
}

impl From<ChoiceMenuOperation> for MenuChoice {
    fn from(chosen: ChoiceMenuOperation) -> Self {
        match chosen {
            ChoiceMenuOperation::Region(operation) => MenuChoice::Region(operation),
            ChoiceMenuOperation::Session(operation) => MenuChoice::Session(operation),
        }
    }
}

pub fn parse_operation_choices(options: &[ChoiceOption]) -> Vec<OperationChoice> {
    options
        .iter()
        .filter_map(|option| {
            let operation = PressedOperation::parsed(&option.identifier)?;

            Some(OperationChoice { option: option.clone(), operation })
        })
        .collect()
}
