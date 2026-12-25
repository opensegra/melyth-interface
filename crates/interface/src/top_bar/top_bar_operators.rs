use crate::panels::collapsed_menus_icon::COLLAPSED_MENUS_ICON;
use crate::window_bars::window_bar_icons::{
    CANCEL_JOB_ICON, COMPOSITING_JOB_ICON, IMAGE_BAKE_JOB_ICON, PHYSICS_BAKE_JOB_ICON, WARNING_ICON,
};
use melyth_action_values::operator_connection::OperatorId;
use melyth_interface_draw::layout_tree::ChoiceOption;

pub const SCENE_ACTIVATE_PREFIX: &str = "scene.activate:";
pub const VIEW_LAYER_ACTIVATE_PREFIX: &str = "view_layer.activate:";
pub const SCENE_NEW_PREFIX: &str = "scene.new:";
pub const SCENE_DELETE: &str = OperatorId::SCENE_DELETE.idname();
pub const VIEW_LAYER_ADD_PREFIX: &str = "scene.view_layer_add:";
pub const VIEW_LAYER_REMOVE: &str = OperatorId::SCENE_VIEW_LAYER_REMOVE.idname();
pub const SHOW_STATISTICS: &str = "statistics.show_detail";
pub const CHECK_VIEWS: &str = "model.check_views";

pub const SCENE_CONTROL: &str = "scene";
pub const SCENE_NAME_CONTROL: &str = SCENE_NAME_PATH;
pub const SCENE_NAME_PATH: &str = "scene.name";
pub const VIEW_LAYER_NAME_PATH: &str = "scene.view_layer.name";
pub const NEW_SCENE_CONTROL: &str = "new_scene";
pub const DELETE_SCENE_CONTROL: &str = SCENE_DELETE;
pub const VIEW_LAYER_CONTROL: &str = "view_layer";
pub const ADD_VIEW_LAYER_CONTROL: &str = "add_view_layer";
pub const REMOVE_VIEW_LAYER_CONTROL: &str = VIEW_LAYER_REMOVE;
pub const STATISTICS_CONTROL: &str = SHOW_STATISTICS;
pub const AI_CONTROL: &str = OperatorId::SCREEN_USERPREF_SHOW.idname();
pub const CHECK_VIEWS_CONTROL: &str = CHECK_VIEWS;
pub const BACK_TO_PREVIOUS_CONTROL: &str = OperatorId::SCREEN_BACK_TO_PREVIOUS.idname();
pub const SCENE_PIN_CONTROL: &str = OperatorId::WORKSPACE_SCENE_PIN_TOGGLE.idname();

pub const SCENE_ICON: &str = "SCENE_DATA";
pub const VIEW_LAYER_ICON: &str = "RENDERLAYERS";
pub const DUPLICATE_ICON: &str = "DUPLICATE";
pub const ADD_ICON: &str = "ADD";
pub const WORKSPACE_TAB_TOOLTIP: &str = "Active workspace showing in the window";
pub const DELETE_ICON: &str = "X";
pub const BACK_TO_PREVIOUS_ICON: &str = "SCREEN_BACK";
pub const AI_CONTROL_ICON: &str = "INTERNET";
pub const CHECK_VIEWS_ICON: &str = "CHECKMARK";
pub const APPLICATION_MENU_ICON: &str = "BLENDER";
pub const PINNED_ICON: &str = "PINNED";
pub const UNPINNED_ICON: &str = "UNPINNED";

pub const APPLICATION_MENU: &str = "TOPBAR_MT_blender";

pub const TOP_BAR_ICONS: [&str; 17] = [
    SCENE_ICON,
    VIEW_LAYER_ICON,
    DUPLICATE_ICON,
    ADD_ICON,
    DELETE_ICON,
    BACK_TO_PREVIOUS_ICON,
    AI_CONTROL_ICON,
    CHECK_VIEWS_ICON,
    APPLICATION_MENU_ICON,
    PINNED_ICON,
    UNPINNED_ICON,
    WARNING_ICON,
    CANCEL_JOB_ICON,
    COMPOSITING_JOB_ICON,
    IMAGE_BAKE_JOB_ICON,
    PHYSICS_BAKE_JOB_ICON,
    COLLAPSED_MENUS_ICON,
];

pub const NEW_SCENE_KINDS: [(&str, &str); 4] =
    [("new", "New"), ("empty", "Copy Settings"), ("link_copy", "Linked Copy"), ("full_copy", "Full Copy")];
pub const NEW_VIEW_LAYER_KINDS: [(&str, &str); 3] = [("new", "New"), ("copy", "Copy Settings"), ("empty", "Blank")];

pub fn list_named_options(names: &[String], icon: &str) -> Vec<ChoiceOption> {
    names
        .iter()
        .map(|name| ChoiceOption {
            identifier: name.clone(),
            label: name.clone(),
            icon: Some(icon.to_owned()),
            tooltip: None,
            arrives: None,
        })
        .collect()
}

pub fn list_kind_options(kinds: &[(&str, &str)]) -> Vec<ChoiceOption> {
    kinds
        .iter()
        .map(|(identifier, label)| ChoiceOption {
            identifier: (*identifier).to_owned(),
            label: (*label).to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect()
}
