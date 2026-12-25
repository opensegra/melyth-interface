use melyth_interface_draw::point_rect::PointRect;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::image_editor_drawing::image_editor_painter::ImageEditorPainter;
use crate::layout::layout_leaf::LeafNeighbours;
use crate::panels::panel_row::RegionLayout;
use crate::panels::row_look::RowLook;

pub const PRESENTED_ACTION: &str = include_str!("../../data/interface/forms/canvas_presented_action.tsv");
pub const TOOL_SETTINGS_BAR: &str = include_str!("../../data/interface/forms/canvas_tool_settings_bar.tsv");
pub const SHOWN_TEXT: &str = "1";

const OPERATION_KEY: &str = "operation";
const LOOK_KEY: &str = "look";

pub fn control_layout(
    table: &str,
    texts: &[(&str, &str)],
    operation: Option<PressedOperation>,
    look: RowLook,
) -> RegionLayout {
    let operations = operation.map(|pressed| (OPERATION_KEY, pressed)).into_iter().collect();
    let snapshot = AppWindowSnapshot::of_texts(texts, operations).with_look(LOOK_KEY, look);

    form_of_table(table, &snapshot)
}

impl ImageEditorPainter<'_> {
    pub fn place_table_control(
        &mut self,
        table: &str,
        texts: &[(&str, &str)],
        operation: Option<PressedOperation>,
        look: RowLook,
        rect: PointRect,
    ) {
        let layout = control_layout(table, texts, operation, look);
        let Some(control) = layout.panels.first().and_then(|panel| panel.body.first()) else { return };

        self.place_row(control, rect, LeafNeighbours::default());
    }
}
