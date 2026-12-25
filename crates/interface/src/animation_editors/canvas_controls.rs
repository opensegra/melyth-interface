use melyth_interface_draw::point_rect::PointRect;

use crate::animation_editors::editor_painter::EditorPainter;
use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::layout_leaf::LeafNeighbours;

pub const ICON_ACTION: &str = include_str!("../../data/interface/forms/canvas_icon_action.tsv");
pub const TEXT_ACTION: &str = include_str!("../../data/interface/forms/canvas_text_action.tsv");
pub const CHANNEL_SLIDER: &str = include_str!("../../data/interface/forms/canvas_channel_slider.tsv");
pub const TEXT_FIELD: &str = include_str!("../../data/interface/forms/canvas_text_field.tsv");
pub const KEY_SLIDER: &str = include_str!("../../data/interface/forms/canvas_key_slider.tsv");
pub const POPOVER_TOGGLE: &str = include_str!("../../data/interface/forms/canvas_popover_toggle.tsv");

const OPERATION_KEY: &str = "operation";

impl EditorPainter<'_> {
    pub fn place_table_control(
        &mut self,
        table: &str,
        texts: &[(&str, &str)],
        operation: Option<PressedOperation>,
        rect: PointRect,
    ) {
        let operations = operation.map(|pressed| (OPERATION_KEY, pressed)).into_iter().collect();
        let layout = form_of_table(table, &AppWindowSnapshot::of_texts(texts, operations));
        let Some(control) = layout.panels.first().and_then(|panel| panel.body.first()) else { return };

        self.place_row(control, rect, LeafNeighbours::default());
    }
}
