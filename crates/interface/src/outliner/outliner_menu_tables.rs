use melyth_action_values::operator_connection::OperatorId;

pub enum MenuEntry {
    Operation { key: &'static str, title: &'static str, arrives: Option<&'static str>, icon: Option<&'static str> },
    Separator,
    Submenu { menu: &'static str, title: &'static str, icon: Option<&'static str> },
}

pub struct MenuTable {
    pub title: &'static str,
    pub entries: &'static [MenuEntry],
}

const ASSETS_ARRIVE: Option<&str> = Some("#156");
const LIBRARIES_ARRIVE: Option<&str> = Some("#157");
pub const RELOCATE_LIBRARY: &str = "outliner.lib_operation.relocate";
pub const RELOCATE_LINKED_BLOCK: &str = OperatorId::OUTLINER_ID_LINKED_RELOCATE.idname();

const fn operation(key: &'static str, title: &'static str) -> MenuEntry {
    MenuEntry::Operation { key, title, arrives: None, icon: None }
}

const fn drawn(key: &'static str, title: &'static str, icon: &'static str) -> MenuEntry {
    MenuEntry::Operation { key, title, arrives: None, icon: Some(icon) }
}

const fn arriving(key: &'static str, title: &'static str, arrives: Option<&'static str>) -> MenuEntry {
    MenuEntry::Operation { key, title, arrives, icon: None }
}

const fn arriving_drawn(
    key: &'static str,
    title: &'static str,
    arrives: Option<&'static str>,
    icon: &'static str,
) -> MenuEntry {
    MenuEntry::Operation { key, title, arrives, icon: Some(icon) }
}

const fn submenu(menu: &'static str, title: &'static str) -> MenuEntry {
    MenuEntry::Submenu { menu, title, icon: None }
}

const fn drawn_submenu(menu: &'static str, title: &'static str, icon: &'static str) -> MenuEntry {
    MenuEntry::Submenu { menu, title, icon: Some(icon) }
}

const SEPARATOR: MenuEntry = MenuEntry::Separator;

const ASSET_AND_VIEW_TAIL: &[MenuEntry] = &[
    arriving_drawn(OperatorId::ASSET_MARK.idname(), "Mark as Asset", ASSETS_ARRIVE, "ASSET_MANAGER"),
    arriving(OperatorId::ASSET_CLEAR.idname(), "Clear Asset", ASSETS_ARRIVE),
    arriving("asset.clear.set_fake_user", "Clear Asset (Set Fake User)", ASSETS_ARRIVE),
    SEPARATOR,
    drawn_submenu("OUTLINER_MT_liboverride", "Library Override", "LIBRARY_DATA_OVERRIDE"),
    SEPARATOR,
    submenu("OUTLINER_MT_context_menu_view", "View"),
    SEPARATOR,
    submenu("INFO_MT_area", "Area"),
    SEPARATOR,
];

const AREA: &[MenuEntry] = &[
    operation(OperatorId::SCREEN_REGION_QUADVIEW.idname(), "Toggle Quad View"),
    SEPARATOR,
    operation(OperatorId::SCREEN_AREA_SPLIT.idname(), "Horizontal Split"),
    operation("screen.area_split.vertical", "Vertical Split"),
    SEPARATOR,
    operation(OperatorId::SCREEN_SCREEN_FULL_AREA.idname(), "Maximize Area"),
    operation("screen.screen_full_area.use_hide_panels", "Focus Mode"),
    operation(OperatorId::SCREEN_AREA_DUPLI.idname(), "Duplicate Area into New Window"),
    SEPARATOR,
    operation(OperatorId::SCREEN_AREA_CLOSE.idname(), "Close Area"),
];

const COLLECTION: &[MenuEntry] = &[
    operation(OperatorId::OUTLINER_COLLECTION_NEW.idname(), "New"),
    operation(OperatorId::OUTLINER_COLLECTION_DUPLICATE.idname(), "Duplicate Collection"),
    operation(OperatorId::OUTLINER_COLLECTION_DUPLICATE_LINKED.idname(), "Duplicate Linked"),
    drawn(OperatorId::OUTLINER_ID_COPY.idname(), "Copy", "COPYDOWN"),
    drawn(OperatorId::OUTLINER_ID_PASTE.idname(), "Paste", "PASTEDOWN"),
    SEPARATOR,
    drawn(OperatorId::OUTLINER_DELETE.idname(), "Delete", "X"),
    operation("outliner.delete.hierarchy", "Delete Hierarchy"),
    SEPARATOR,
    drawn(OperatorId::OUTLINER_COLLECTION_OBJECTS_SELECT.idname(), "Select Objects", "RESTRICT_SELECT_OFF"),
    operation(OperatorId::OUTLINER_COLLECTION_OBJECTS_DESELECT.idname(), "Deselect Objects"),
    SEPARATOR,
    operation(OperatorId::OUTLINER_COLLECTION_INSTANCE.idname(), "Instance to Scene"),
    operation(OperatorId::OUTLINER_COLLECTION_LINK.idname(), "Link to Scene"),
    operation("outliner.id_operation.unlink", "Unlink"),
    SEPARATOR,
    submenu("OUTLINER_MT_collection_visibility", "Visibility"),
    SEPARATOR,
    drawn_submenu("OUTLINER_MT_collection_view_layer", "View Layer", "RENDERLAYERS"),
    SEPARATOR,
    submenu("OUTLINER_MT_collection_color_tag", "Set Color Tag"),
    SEPARATOR,
    submenu("OUTLINER_MT_id_data", "ID Data"),
    SEPARATOR,
];

const COLLECTION_COLOR_TAG: &[MenuEntry] = &[
    operation(OperatorId::OUTLINER_COLLECTION_COLOR_TAG_SET.idname(), "None"),
    operation("outliner.collection_color_tag_set.color_01", "Color 01"),
    operation("outliner.collection_color_tag_set.color_02", "Color 02"),
    operation("outliner.collection_color_tag_set.color_03", "Color 03"),
    operation("outliner.collection_color_tag_set.color_04", "Color 04"),
    operation("outliner.collection_color_tag_set.color_05", "Color 05"),
    operation("outliner.collection_color_tag_set.color_06", "Color 06"),
    operation("outliner.collection_color_tag_set.color_07", "Color 07"),
    operation("outliner.collection_color_tag_set.color_08", "Color 08"),
];

const SPACE_MENU_HEAD: &[MenuEntry] = &[
    operation(OperatorId::OUTLINER_COLLECTION_NEW.idname(), "New Collection"),
    drawn(OperatorId::OUTLINER_ID_PASTE.idname(), "Paste Data-Blocks", "PASTEDOWN"),
    SEPARATOR,
];

const COLLECTION_VIEW_LAYER: &[MenuEntry] = &[
    operation(OperatorId::OUTLINER_COLLECTION_EXCLUDE_SET.idname(), "Disable from View Layer"),
    operation(OperatorId::OUTLINER_COLLECTION_EXCLUDE_CLEAR.idname(), "Enable in View Layer"),
    operation(OperatorId::OUTLINER_COLLECTION_HOLDOUT_SET.idname(), "Set Holdout"),
    operation(OperatorId::OUTLINER_COLLECTION_HOLDOUT_CLEAR.idname(), "Clear Holdout"),
    operation(OperatorId::OUTLINER_COLLECTION_INDIRECT_ONLY_SET.idname(), "Set Indirect Only"),
    operation(OperatorId::OUTLINER_COLLECTION_INDIRECT_ONLY_CLEAR.idname(), "Clear Indirect Only"),
];

const COLLECTION_VISIBILITY: &[MenuEntry] = &[
    operation(OperatorId::OUTLINER_COLLECTION_ISOLATE.idname(), "Isolate"),
    SEPARATOR,
    drawn(OperatorId::OUTLINER_COLLECTION_SHOW.idname(), "Show", "HIDE_OFF"),
    operation(OperatorId::OUTLINER_COLLECTION_SHOW_INSIDE.idname(), "Show All Inside"),
    drawn(OperatorId::OUTLINER_COLLECTION_HIDE.idname(), "Hide", "HIDE_ON"),
    operation(OperatorId::OUTLINER_COLLECTION_HIDE_INSIDE.idname(), "Hide All Inside"),
    SEPARATOR,
    drawn(OperatorId::OUTLINER_COLLECTION_ENABLE.idname(), "Enable in Viewports", "RESTRICT_VIEW_OFF"),
    operation(OperatorId::OUTLINER_COLLECTION_DISABLE.idname(), "Disable in Viewports"),
    SEPARATOR,
    drawn(OperatorId::OUTLINER_COLLECTION_ENABLE_RENDER.idname(), "Enable in Render", "RESTRICT_RENDER_OFF"),
    operation(OperatorId::OUTLINER_COLLECTION_DISABLE_RENDER.idname(), "Disable in Render"),
];

const CONTEXT_VIEW: &[MenuEntry] = &[
    operation(OperatorId::OUTLINER_SHOW_ACTIVE.idname(), "Show Active"),
    SEPARATOR,
    operation(OperatorId::OUTLINER_EXPANDED_TOGGLE.idname(), "Expand/Collapse All"),
    operation(OperatorId::OUTLINER_SHOW_HIERARCHY.idname(), "Show Object Hierarchy"),
    operation(OperatorId::OUTLINER_SHOW_ONE_LEVEL.idname(), "Show One Level"),
    operation("outliner.show_one_level.no_open", "Hide One Level"),
];

const EDIT_DATA_BLOCKS: &[MenuEntry] = &[
    operation(OperatorId::OUTLINER_KEYINGSET_ADD_SELECTED.idname(), "Keying Set Add Selected"),
    operation(OperatorId::OUTLINER_KEYINGSET_REMOVE_SELECTED.idname(), "Keying Set Remove Selected"),
    SEPARATOR,
    operation(OperatorId::OUTLINER_DRIVERS_ADD_SELECTED.idname(), "Add Drivers for Selected"),
    operation(OperatorId::OUTLINER_DRIVERS_DELETE_SELECTED.idname(), "Delete Drivers for Selected"),
];

const RNA_PROPERTY: &[MenuEntry] = &[
    drawn(OperatorId::OUTLINER_KEYINGSET_ADD_SELECTED.idname(), "Keying Set Add Selected", "ADD"),
    drawn(OperatorId::OUTLINER_KEYINGSET_REMOVE_SELECTED.idname(), "Keying Set Remove Selected", "REMOVE"),
    SEPARATOR,
    drawn(OperatorId::OUTLINER_DRIVERS_ADD_SELECTED.idname(), "Add Drivers for Selected", "DRIVER"),
    operation(OperatorId::OUTLINER_DRIVERS_DELETE_SELECTED.idname(), "Delete Drivers for Selected"),
];

const LIBRARY: &[MenuEntry] = &[
    drawn("outliner.lib_operation.delete", "Delete", "X"),
    operation(RELOCATE_LIBRARY, "Relocate"),
    drawn("outliner.lib_operation.reload", "Reload", "FILE_REFRESH"),
];

const LIBRARY_OVERRIDE_PROPERTY: &[MenuEntry] = &[
    drawn(OperatorId::OUTLINER_LIBOVERRIDE_PROPERTY_REMOVE.idname(), "Remove", "X"),
    SEPARATOR,
    drawn_submenu("OUTLINER_MT_liboverride", "Library Override", "LIBRARY_DATA_OVERRIDE"),
];

const ID_DATA: &[MenuEntry] = &[
    operation("outliner.id_operation.unlink", "Unlink"),
    arriving("outliner.id_operation.local", "Make Local", LIBRARIES_ARRIVE),
    operation("outliner.id_operation.single", "Make Single User"),
    operation("outliner.id_operation.delete", "Delete"),
    operation("outliner.id_operation.remap", "Remap Users"),
    operation("outliner.id_operation.copy", "Copy"),
    operation("outliner.id_operation.paste", "Paste"),
    operation("outliner.id_operation.add_fake", "Add Fake User"),
    operation("outliner.id_operation.clear_fake", "Clear Fake User"),
    operation("outliner.id_operation.rename", "Rename"),
    operation("outliner.id_operation.select_linked", "Select Linked"),
    SEPARATOR,
    operation(RELOCATE_LINKED_BLOCK, "Relocate"),
];

const LIBRARY_OVERRIDE: &[MenuEntry] = &[
    submenu("OUTLINER_MT_liboverride_make", "Make"),
    submenu("OUTLINER_MT_liboverride_reset", "Reset"),
    submenu("OUTLINER_MT_liboverride_clear", "Clear"),
    SEPARATOR,
    submenu("OUTLINER_MT_liboverride_troubleshoot", "Troubleshoot"),
];

const LIBRARY_OVERRIDE_MAKE: &[MenuEntry] = &[
    operation("outliner.liboverride_operation.make.selected", "Selected"),
    operation("outliner.liboverride_operation.make.content", "Content"),
    operation("outliner.liboverride_operation.make.selected_and_content", "Selected & Content"),
];

const LIBRARY_OVERRIDE_RESET: &[MenuEntry] = &[
    operation("outliner.liboverride_operation.reset.selected", "Selected"),
    operation("outliner.liboverride_operation.reset.content", "Content"),
    operation("outliner.liboverride_operation.reset.selected_and_content", "Selected & Content"),
];

const LIBRARY_OVERRIDE_CLEAR: &[MenuEntry] = &[
    operation("outliner.liboverride_operation.clear.selected", "Selected"),
    operation("outliner.liboverride_operation.clear.content", "Content"),
    operation("outliner.liboverride_operation.clear.selected_and_content", "Selected & Content"),
];

const LIBRARY_OVERRIDE_TROUBLESHOOT: &[MenuEntry] = &[
    operation("outliner.liboverride_troubleshoot_operation.resync", "Resync"),
    operation("outliner.liboverride_troubleshoot_operation.resync_enforce", "Resync Enforce"),
    operation("outliner.liboverride_troubleshoot_operation.delete", "Delete"),
];

const OBJECT: &[MenuEntry] = &[
    drawn(OperatorId::OUTLINER_ID_COPY.idname(), "Copy", "COPYDOWN"),
    drawn(OperatorId::OUTLINER_ID_PASTE.idname(), "Paste", "PASTEDOWN"),
    SEPARATOR,
    drawn(OperatorId::OUTLINER_DELETE.idname(), "Delete", "X"),
    operation("outliner.delete.hierarchy", "Delete Hierarchy"),
    SEPARATOR,
    drawn("outliner.object_operation.select", "Select", "RESTRICT_SELECT_OFF"),
    operation("outliner.object_operation.select_hierarchy", "Select Hierarchy"),
    operation("outliner.object_operation.deselect", "Deselect"),
    SEPARATOR,
    operation("outliner.id_operation.unlink", "Unlink"),
    SEPARATOR,
    operation(OperatorId::OUTLINER_COLLECTION_NEW.idname(), "New Collection"),
    SEPARATOR,
    submenu("OUTLINER_MT_id_data", "ID Data"),
    SEPARATOR,
];

const VIEW_PIE: &[MenuEntry] = &[
    operation(OperatorId::OUTLINER_SHOW_HIERARCHY.idname(), "Show Hierarchy"),
    drawn(OperatorId::OUTLINER_SHOW_ACTIVE.idname(), "Show Active", "ZOOM_SELECTED"),
];

pub fn menu_table(menu: &str) -> Option<MenuTable> {
    let (title, entries): (&'static str, &'static [MenuEntry]) = match menu {
        "INFO_MT_area" => ("Area", AREA),
        "OUTLINER_MT_collection" => ("Collection", COLLECTION),
        "OUTLINER_MT_collection_color_tag" => ("Set Color Tag", COLLECTION_COLOR_TAG),
        "OUTLINER_MT_collection_new" | "OUTLINER_MT_context_menu" => ("Outliner", SPACE_MENU_HEAD),
        "OUTLINER_MT_collection_view_layer" => ("View Layer", COLLECTION_VIEW_LAYER),
        "OUTLINER_MT_collection_visibility" => ("Visibility", COLLECTION_VISIBILITY),
        "OUTLINER_MT_context_menu_view" => ("View", CONTEXT_VIEW),
        "OUTLINER_MT_edit_datablocks" => ("Edit", EDIT_DATA_BLOCKS),
        "OUTLINER_MT_id_data" => ("ID Data", ID_DATA),
        "OUTLINER_MT_lib" => ("Library", LIBRARY),
        "OUTLINER_MT_liboverride" => ("Library Override", LIBRARY_OVERRIDE),
        "OUTLINER_MT_liboverride_clear" => ("Clear", LIBRARY_OVERRIDE_CLEAR),
        "OUTLINER_MT_liboverride_make" => ("Make", LIBRARY_OVERRIDE_MAKE),
        "OUTLINER_MT_liboverride_property" => ("Library Override", LIBRARY_OVERRIDE_PROPERTY),
        "OUTLINER_MT_liboverride_reset" => ("Reset", LIBRARY_OVERRIDE_RESET),
        "OUTLINER_MT_liboverride_troubleshoot" => ("Troubleshoot", LIBRARY_OVERRIDE_TROUBLESHOOT),
        "OUTLINER_MT_rna_property" => ("Property", RNA_PROPERTY),
        "OUTLINER_MT_object" => ("Object", OBJECT),
        "OUTLINER_MT_view_pie" => ("View", VIEW_PIE),
        _ => return None,
    };

    Some(MenuTable { title, entries })
}

pub fn has_shared_tail(menu: &str) -> bool {
    matches!(
        menu,
        "OUTLINER_MT_object" | "OUTLINER_MT_collection" | "OUTLINER_MT_collection_new" | "OUTLINER_MT_context_menu"
    )
}

pub fn shared_tail() -> &'static [MenuEntry] {
    ASSET_AND_VIEW_TAIL
}
