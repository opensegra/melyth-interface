use melyth_action_values::operator_connection::OperatorId;

const WHOLE_ARRAY_WORD: &str = "all";
const PATH_SEPARATOR: char = '|';

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertyAnimation {
    InsertKeyframes { all: bool },
    DeleteKeyframes { all: bool },
    ClearKeyframes { all: bool },
    ViewInGraphEditor { all: bool },
    AddDriver,
    EditDriver,
    RemoveDrivers { all: bool },
    CopyDriver,
    PasteDriver,
    CopyDriverToSelected { all: bool },
    AddToKeyingSet { all: bool },
    RemoveFromKeyingSet,
}

impl PropertyAnimation {
    pub fn operator(self) -> OperatorId {
        match self {
            Self::InsertKeyframes { .. } => OperatorId::ANIM_KEYFRAME_INSERT_BUTTON,
            Self::DeleteKeyframes { .. } => OperatorId::ANIM_KEYFRAME_DELETE_BUTTON,
            Self::ClearKeyframes { .. } => OperatorId::ANIM_KEYFRAME_CLEAR_BUTTON,
            Self::ViewInGraphEditor { .. } => OperatorId::ANIM_VIEW_CURVE_IN_GRAPH_EDITOR,
            Self::AddDriver => OperatorId::ANIM_DRIVER_BUTTON_ADD,
            Self::EditDriver => OperatorId::ANIM_DRIVER_BUTTON_EDIT,
            Self::RemoveDrivers { .. } => OperatorId::ANIM_DRIVER_BUTTON_REMOVE,
            Self::CopyDriver => OperatorId::ANIM_COPY_DRIVER_BUTTON,
            Self::PasteDriver => OperatorId::ANIM_PASTE_DRIVER_BUTTON,
            Self::CopyDriverToSelected { .. } => OperatorId::UI_COPY_DRIVER_TO_SELECTED_BUTTON,
            Self::AddToKeyingSet { .. } => OperatorId::ANIM_KEYINGSET_BUTTON_ADD,
            Self::RemoveFromKeyingSet => OperatorId::ANIM_KEYINGSET_BUTTON_REMOVE,
        }
    }

    pub fn reaches_whole_array(self) -> bool {
        match self {
            Self::InsertKeyframes { all }
            | Self::DeleteKeyframes { all }
            | Self::ClearKeyframes { all }
            | Self::ViewInGraphEditor { all }
            | Self::RemoveDrivers { all }
            | Self::CopyDriverToSelected { all }
            | Self::AddToKeyingSet { all } => all,
            Self::AddDriver | Self::EditDriver | Self::CopyDriver | Self::PasteDriver | Self::RemoveFromKeyingSet => {
                false
            }
        }
    }

    pub fn row_key(self) -> String {
        let name = self.operator().idname();

        if self.reaches_whole_array() { format!("{name}.{WHOLE_ARRAY_WORD}") } else { name.to_owned() }
    }

    pub fn control_id(self, path: &str) -> String {
        format!("{}{PATH_SEPARATOR}{path}", self.row_key())
    }
}
