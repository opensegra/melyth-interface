use crate::hit_path::pressed_operation::PressedOperation;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;

pub const BACKDROP_ZOOM_STEP: f32 = 1.2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NodeViewNavigation {
    FrameAll,
    FrameSelected,
    ZoomIn,
    ZoomOut,
    MoveBackdrop,
    ZoomBackdrop { factor: f32 },
    FitBackdrop,
    EditGroup,
}

impl NodeViewNavigation {
    pub fn of_operation(operation: &PressedOperation) -> Option<Self> {
        let PressedOperation::Operator { operator, choice } = operation else { return None };

        match *operator {
            OperatorId::NODE_VIEW_ALL => Some(Self::FrameAll),
            OperatorId::NODE_VIEW_SELECTED => Some(Self::FrameSelected),
            OperatorId::VIEW2D_ZOOM_IN => Some(Self::ZoomIn),
            OperatorId::VIEW2D_ZOOM_OUT => Some(Self::ZoomOut),
            OperatorId::NODE_BACKIMAGE_MOVE => Some(Self::MoveBackdrop),
            OperatorId::NODE_BACKIMAGE_ZOOM => {
                let factor = choice.number_of(ChoiceWord::Factor).map_or(BACKDROP_ZOOM_STEP, |factor| factor as f32);

                Some(Self::ZoomBackdrop { factor })
            }
            OperatorId::NODE_BACKIMAGE_FIT => Some(Self::FitBackdrop),
            OperatorId::NODE_GROUP_EDIT if choice.is_empty() => Some(Self::EditGroup),
            _ => None,
        }
    }
}
