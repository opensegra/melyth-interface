use crate::outliner::outliner_snapshot::{OutlinerRowKind, ShownOutlinerRow};

pub const OBJECT_MENU: &str = "OUTLINER_MT_object";
pub const COLLECTION_MENU: &str = "OUTLINER_MT_collection";
pub const NEW_COLLECTION_MENU: &str = "OUTLINER_MT_collection_new";
pub const ID_DATA_MENU: &str = "OUTLINER_MT_id_data";
pub const CONTEXT_MENU: &str = "OUTLINER_MT_context_menu";
pub const VIEW_PIE_MENU: &str = "OUTLINER_MT_view_pie";
pub const EDIT_DATA_BLOCKS_MENU: &str = "OUTLINER_MT_edit_datablocks";
pub const LIBRARY_MENU: &str = "OUTLINER_MT_lib";
pub const LIBRARY_OVERRIDE_MENU: &str = "OUTLINER_MT_liboverride";
pub const LIBRARY_OVERRIDE_PROPERTY_MENU: &str = "OUTLINER_MT_liboverride_property";
pub const RNA_PROPERTY_MENU: &str = "OUTLINER_MT_rna_property";
const ROW_SEPARATOR: char = '|';

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlinerPopup {
    pub menu: String,
    pub row: Option<String>,
}

impl OutlinerPopup {
    pub fn of_menu(menu: &str, row: Option<&str>) -> Self {
        Self { menu: menu.to_owned(), row: row.map(str::to_owned) }
    }

    pub fn for_row(row: Option<&ShownOutlinerRow>) -> Self {
        let Some(row) = row else { return Self::of_menu(CONTEXT_MENU, None) };

        let menu = match row.kind {
            OutlinerRowKind::Object => OBJECT_MENU,
            OutlinerRowKind::Collection => COLLECTION_MENU,
            OutlinerRowKind::SceneCollection => NEW_COLLECTION_MENU,
            OutlinerRowKind::DataBlock | OutlinerRowKind::ObjectData => ID_DATA_MENU,
            OutlinerRowKind::Library => LIBRARY_MENU,
            OutlinerRowKind::OverrideBase => LIBRARY_OVERRIDE_MENU,
            OutlinerRowKind::OverrideProperty => LIBRARY_OVERRIDE_PROPERTY_MENU,
            OutlinerRowKind::RnaProperty | OutlinerRowKind::RnaArrayElement => RNA_PROPERTY_MENU,
            _ => return Self::of_menu(CONTEXT_MENU, None),
        };

        Self::of_menu(menu, Some(&row.id))
    }

    pub fn popup_id(&self) -> String {
        match &self.row {
            Some(row) => format!("{}{ROW_SEPARATOR}{row}", self.menu),
            None => self.menu.clone(),
        }
    }
}
