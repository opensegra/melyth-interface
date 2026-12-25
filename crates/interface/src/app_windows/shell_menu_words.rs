use crate::screen::region_context_menu::{FLIP_TO_BOTTOM, FLIP_TO_LEFT, FLIP_TO_RIGHT, FLIP_TO_TOP};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct BuiltInPanelWords {
    pub id: String,
    pub title: String,
}

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct ShellMenuWords {
    pub search_commands: String,
    pub search_menus: String,
    pub recent_mark: String,
    pub add_to_quick_favorites: String,
    pub remove_from_quick_favorites: String,
    pub quick_favorite_help: String,
    pub no_menu_items_found: String,
    pub right_click_to_add: String,
    pub assign_shortcut: String,
    pub change_shortcut: String,
    pub remove_shortcut: String,
    pub flip_to_top: String,
    pub flip_to_bottom: String,
    pub flip_to_left: String,
    pub flip_to_right: String,
    pub visible_tabs: String,
    pub add_attribute: String,
    pub add_color_attribute: String,
    pub convert_attribute_domain: String,
    pub convert_color_attribute_domain: String,
    pub data_type: String,
    pub vertex_group: String,
    pub vertex_groups: String,
    pub all_libraries: String,
    pub current_file: String,
    pub online_essentials: String,
    pub select_object: String,
    pub toggle_object_selection: String,
    pub replace_action: String,
    pub replacement_action: String,
    pub auto_clamped: String,
    pub export_bvh: String,
    pub import_bvh: String,
    pub export_alembic: String,
    pub needs_gltfpack_driver: String,
    pub info_log: String,
    pub set_stereo_3d: String,
    pub duplicate_current: String,
    pub no_references: String,
    pub rename_workspace: String,
    pub add_reference_images: String,
    pub object_data: String,
    pub not_connected: String,
    pub choose_application: String,
    pub choose_folder: String,
    pub install_lights: String,
    pub interactive_navigation: String,
    pub simple_axes: String,
    pub adjust_last_operation: String,
    pub tool_settings: String,
    pub no_active_item: String,
    pub save_system_info: String,
    pub shortcut_prefix: String,
    pub shortcut_label: String,
    pub sentence_separator: String,
    pub shortcut_separator: String,
    pub description_separator: String,
    pub vector_separator: String,
    pub menu_path_separator: String,
    pub arrival_separator: String,
    pub shortcut_choice_separator: String,
    pub base_layer: String,
    pub built_in_panels: Vec<BuiltInPanelWords>,
}

const BUILT_IN_PANELS: [(&str, &str); 11] = [
    ("GRAPH_PT_properties", "Active F-Curve"),
    ("GRAPH_PT_key_properties", "Active Keyframe"),
    ("GRAPH_PT_modifiers", "Modifiers"),
    ("GRAPH_PT_view", "Show Cursor"),
    ("GRAPH_PT_driven_property", "Driven Property"),
    ("GRAPH_PT_drivers", "Driver"),
    ("NODE_PT_node_tree_interface", "Group Sockets"),
    ("NLA_PT_modifiers", "Modifiers"),
    ("NLA_PT_animdata", "Animation Data"),
    ("NLA_PT_stripname", "Active Strip"),
    ("IMAGE_PT_uv_vertex", "UV Vertex"),
];

pub fn shell_menu_words() -> ShellMenuWords {
    ShellMenuWords {
        search_commands: "Search commands".to_owned(),
        search_menus: "Search menus".to_owned(),
        recent_mark: "Recent  ".to_owned(),
        add_to_quick_favorites: "Add to Quick Favorites".to_owned(),
        remove_from_quick_favorites: "Remove from Quick Favorites".to_owned(),
        quick_favorite_help: "Add to a user defined context menu (stored in the user preferences)".to_owned(),
        no_menu_items_found: "No menu items found".to_owned(),
        right_click_to_add: "Right click on buttons to add them to this menu".to_owned(),
        assign_shortcut: "Assign Shortcut…".to_owned(),
        change_shortcut: "Change Shortcut…".to_owned(),
        remove_shortcut: "Remove Shortcut".to_owned(),
        flip_to_top: FLIP_TO_TOP.to_owned(),
        flip_to_bottom: FLIP_TO_BOTTOM.to_owned(),
        flip_to_left: FLIP_TO_LEFT.to_owned(),
        flip_to_right: FLIP_TO_RIGHT.to_owned(),
        visible_tabs: "Visible Tabs".to_owned(),
        add_attribute: "Add Attribute".to_owned(),
        add_color_attribute: "Add Color Attribute".to_owned(),
        convert_attribute_domain: "Convert Attribute Domain".to_owned(),
        convert_color_attribute_domain: "Convert Color Attribute Domain".to_owned(),
        data_type: "Data Type".to_owned(),
        vertex_group: "Vertex Group".to_owned(),
        vertex_groups: "Vertex Groups".to_owned(),
        all_libraries: "All Libraries".to_owned(),
        current_file: "Current File".to_owned(),
        online_essentials: "Online Essentials".to_owned(),
        select_object: "Select Object".to_owned(),
        toggle_object_selection: "Toggle Object Selection".to_owned(),
        replace_action: "Replace Action".to_owned(),
        replacement_action: "Replacement Action".to_owned(),
        auto_clamped: "Auto Clamped".to_owned(),
        export_bvh: "Export BVH".to_owned(),
        import_bvh: "Import BVH".to_owned(),
        export_alembic: "Export Alembic".to_owned(),
        needs_gltfpack_driver: "Needs the gltfpack driver".to_owned(),
        info_log: "Info Log".to_owned(),
        set_stereo_3d: "Set Stereo 3D".to_owned(),
        duplicate_current: "Duplicate Current".to_owned(),
        no_references: "No References".to_owned(),
        rename_workspace: "Rename Workspace".to_owned(),
        add_reference_images: "Add Reference Images".to_owned(),
        object_data: "Object Data".to_owned(),
        not_connected: "Not connected".to_owned(),
        choose_application: "Choose Application".to_owned(),
        choose_folder: "Choose Folder".to_owned(),
        install_lights: "Install Lights".to_owned(),
        interactive_navigation: "Interactive Navigation".to_owned(),
        simple_axes: "Simple Axes".to_owned(),
        adjust_last_operation: "Adjust Last Operation".to_owned(),
        tool_settings: "Tool Settings".to_owned(),
        no_active_item: "No active item".to_owned(),
        save_system_info: "Save System Info".to_owned(),
        shortcut_prefix: "Shortcut".to_owned(),
        shortcut_label: "Shortcut: ".to_owned(),
        sentence_separator: ". ".to_owned(),
        shortcut_separator: ", ".to_owned(),
        description_separator: " · ".to_owned(),
        vector_separator: ", ".to_owned(),
        menu_path_separator: " ▸ ".to_owned(),
        arrival_separator: " — ".to_owned(),
        shortcut_choice_separator: " / ".to_owned(),
        base_layer: "base layer".to_owned(),
        built_in_panels: BUILT_IN_PANELS
            .iter()
            .map(|(id, title)| BuiltInPanelWords { id: (*id).to_owned(), title: (*title).to_owned() })
            .collect(),
    }
}

pub fn searched_menu_placeholder(menu: &str) -> String {
    format!("Search {menu}")
}

pub fn arrives_with(arrives: &str) -> String {
    format!("Arrives with {arrives}")
}

pub fn arriving_row(title: &str, arrives: &str) -> String {
    format!("{title} — {arrives}")
}

pub fn menu_path(path: &str, title: &str) -> String {
    format!("{path} ▸ {title}")
}

pub fn chosen_menu_path(path: &str, title: &str, choice: &str) -> String {
    format!("{path} ▸ {title} ▸ {choice}")
}

pub fn operator_tooltip(id: &str) -> String {
    format!("Operator: {id}")
}

pub fn suggested_parts(client: &str, parts: u32) -> String {
    format!("{client} suggests {parts} part{}", if parts == 1 { "" } else { "s" })
}

pub fn part_layer(layer: i64) -> String {
    format!("layer {layer}")
}

pub fn part_follows(followed: &str) -> String {
    format!("follows {followed}")
}

pub fn connection_status(disconnected: bool, connected: bool) -> String {
    if disconnected {
        "Disconnected".to_owned()
    } else if connected {
        "Connected".to_owned()
    } else {
        "Not connected".to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menus_name_what_they_open() {
        let said = shell_menu_words();

        assert_eq!(said.flip_to_bottom, "Flip to Bottom");
        assert_eq!(said.built_in_panels.len(), 11);
        assert_eq!(searched_menu_placeholder("File"), "Search File");
        assert_eq!(arrives_with("#159"), "Arrives with #159");
        assert_eq!(arriving_row("Link…", "#156"), "Link… — #156");
    }

    #[test]
    fn a_proposal_counts_its_parts() {
        assert_eq!(suggested_parts("Claude", 1), "Claude suggests 1 part");
        assert_eq!(suggested_parts("Claude", 3), "Claude suggests 3 parts");
        assert_eq!(part_layer(2), "layer 2");
        assert_eq!(part_follows("spine"), "follows spine");
    }
}
