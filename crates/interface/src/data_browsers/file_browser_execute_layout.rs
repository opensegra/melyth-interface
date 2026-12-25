use melyth_interface_draw::point_rect::PointRect;

use crate::components::cell_widget::{CellShown, CellWidget, cell_row};
use crate::data_browsers::browser_colours::{header_back, header_edge};
use crate::data_browsers::file_browser_commands::FILENAME_PATH;
use crate::data_browsers::file_browser_commands::FileBrowserCommand;
use crate::data_browsers::file_browser_geometry::{
    BAR_GAP_POINTS, BAR_MARGIN_POINTS, EXECUTE_BUTTON_POINTS, EXECUTE_PADDING_POINTS,
};
use crate::data_browsers::file_browser_snapshot::FileSelectBar;
use crate::data_browsers::region_painter::RegionPainter;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::layout_leaf::LeafNeighbours;
use crate::panels::property_definitions::property_definition;
use crate::panels::row_look::RowLook;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

const RECORDED_FILENAME_PATH: &str = "FileSelectParams.filename";
const OVERWRITE_TITLE: &str = "Overwrite";

pub fn lay_out_execute_bar(painter: &mut RegionPainter<'_>, bar: PointRect, select: &FileSelectBar) {
    let row = PointRect::new(
        bar.x + BAR_MARGIN_POINTS,
        bar.y + EXECUTE_PADDING_POINTS,
        (bar.width - 2.0 * BAR_MARGIN_POINTS).max(0.0),
        (bar.height - 2.0 * EXECUTE_PADDING_POINTS).max(0.0),
    );
    let buttons_width = 2.0 * EXECUTE_BUTTON_POINTS + BAR_GAP_POINTS;
    let field_width = (row.width - buttons_width - BAR_GAP_POINTS).max(0.0);
    let cancel = PointRect::new(row.x + field_width + BAR_GAP_POINTS, row.y, EXECUTE_BUTTON_POINTS, row.height);
    let action = PointRect::new(cancel.max_x() + BAR_GAP_POINTS, row.y, EXECUTE_BUTTON_POINTS, row.height);
    let action_title = if select.overwrites { OVERWRITE_TITLE } else { select.action_title.as_str() };

    painter.push_flat_box(bar, header_back());
    painter.push_horizontal_line(bar.x, bar.max_x(), bar.y + 0.5, header_edge());
    painter.push_clip(bar);
    if select.names_file {
        let tooltip = if select.overwrites { "File name, overwrite existing" } else { "File name" };

        let field_label = property_definition(RECORDED_FILENAME_PATH).map_or("", |definition| definition.name.as_str());

        painter.show_value(FILENAME_PATH, ShownValue::Text(select.filename.clone()));
        painter.place_row(
            &cell_row(
                CellWidget::field(FILENAME_PATH, field_label, PropertyControl::Text),
                &CellShown::described(tooltip),
            ),
            PointRect::new(row.x, row.y, field_width, row.height),
            LeafNeighbours::default(),
        );
    }

    let cancel_press =
        CellWidget::pressed(PressedOperation::FileBrowser(FileBrowserCommand::CancelSelect), "Cancel", None);
    let execute =
        CellWidget::pressed(PressedOperation::FileBrowser(FileBrowserCommand::ExecuteSelect), action_title, None);
    let action_look = RowLook::PLAIN.default_action().alert(select.overwrites);
    let cancel_row = cell_row(cancel_press, &CellShown::PLAIN);
    let action_row = cell_row(execute, &CellShown { look: Some(action_look), ..CellShown::PLAIN });

    painter.place_row(&cancel_row, cancel, LeafNeighbours::default());
    painter.place_row(&action_row, action, LeafNeighbours::default());
    painter.pop_clip();
}
