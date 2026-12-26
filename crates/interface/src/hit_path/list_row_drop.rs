use melyth_actions::grease_pencil_data_action::LayerDropPlace;

use crate::hit_path::hit_list::WidgetId;

const LIST_ROW_DROP_PREFIX: &str = "properties_list_drop.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListRowDrop {
    pub list: String,
    pub from: usize,
    pub onto: usize,
    pub place: LayerDropPlace,
}

impl ListRowDrop {
    pub fn id(&self) -> String {
        format!("{LIST_ROW_DROP_PREFIX}{}.{}.{}", self.list, self.from, self.onto)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowLanding {
    pub widget: WidgetId,
    pub row: usize,
    pub place: LayerDropPlace,
}
