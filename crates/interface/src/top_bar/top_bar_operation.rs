use melyth_action_values::document::scene_data::{NewSceneType, NewViewLayerType};
use melyth_foundation::names::variant_names::variant_name_or_empty;

use crate::top_bar::top_bar_operators::{
    CHECK_VIEWS, SCENE_ACTIVATE_PREFIX, SCENE_DELETE, SCENE_NEW_PREFIX, SHOW_STATISTICS, VIEW_LAYER_ACTIVATE_PREFIX,
    VIEW_LAYER_ADD_PREFIX, VIEW_LAYER_REMOVE,
};

#[derive(Clone, Debug, PartialEq)]
pub enum TopBarOperation {
    ActivateScene { name: String },
    ActivateViewLayer { name: String },
    NewScene { kind: NewSceneType },
    AddViewLayer { kind: NewViewLayerType },
    DeleteScene,
    RemoveViewLayer,
    ShowStatistics,
    CheckViews,
}

impl TopBarOperation {
    pub fn operator_id(&self) -> String {
        match self {
            TopBarOperation::ActivateScene { name } => format!("{SCENE_ACTIVATE_PREFIX}{name}"),
            TopBarOperation::ActivateViewLayer { name } => format!("{VIEW_LAYER_ACTIVATE_PREFIX}{name}"),
            TopBarOperation::NewScene { kind } => format!("{SCENE_NEW_PREFIX}{}", variant_name_or_empty(kind)),
            TopBarOperation::AddViewLayer { kind } => format!("{VIEW_LAYER_ADD_PREFIX}{}", variant_name_or_empty(kind)),
            TopBarOperation::DeleteScene => SCENE_DELETE.to_owned(),
            TopBarOperation::RemoveViewLayer => VIEW_LAYER_REMOVE.to_owned(),
            TopBarOperation::ShowStatistics => SHOW_STATISTICS.to_owned(),
            TopBarOperation::CheckViews => CHECK_VIEWS.to_owned(),
        }
    }
}
