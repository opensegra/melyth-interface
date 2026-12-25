use crate::hit_path::hit_list::{HitAction, HitTarget, WidgetKind};
use crate::layout::widget_identity::widget_id_of;
use melyth_interface_draw::point_rect::PointRect;

use crate::data_browsers::browser_colours::{
    MOVING_COLUMN, region_back, row_alternate, row_text, table_index_column_colour, table_line_colour,
    table_top_row_colour, text_dimmed,
};
use crate::data_browsers::region_painter::{ICON_SIDE_POINTS, RegionPainter, icon_rect_in};
use crate::data_browsers::spreadsheet_geometry::{
    CELL_PADDING_POINTS, SpreadsheetMetrics, column_lefts, row_top, visible_rows,
};
use crate::data_browsers::spreadsheet_snapshot::{
    SpreadsheetCell, SpreadsheetCellShown, SpreadsheetColumnShape, SpreadsheetSnapshot,
};
use melyth_action_values::sequencer::strip::effect::TextAlignment;

const HEADING_TOOLTIP: &str =
    "Drag to move this column, drag its right edge to resize it, or double-click the edge to fit it";
const ELLIPSIS: &str = "...";

pub struct TableView<'view> {
    pub metrics: SpreadsheetMetrics,
    pub table: PointRect,
    pub index_width: f32,
    pub columns: &'view [SpreadsheetColumnShape],
    pub scroll_x: f32,
    pub scroll_y: f32,
    pub moving_column: Option<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MeasuredColumn {
    pub heading_points: f32,
    pub widest_cell_points: f32,
}

pub fn heading_control_id(name: &str) -> String {
    format!("spreadsheet.column_heading:{name}")
}

fn cell_control_id(row: usize, column: usize) -> String {
    format!("spreadsheet.cell:{row}:{column}")
}

fn place_cell(painter: &mut RegionPainter<'_>, cell: &SpreadsheetCell, rect: PointRect, components: usize) -> f32 {
    match &cell.shown {
        SpreadsheetCellShown::Numbers(texts) => {
            let count = texts.len().max(components).max(1);
            let component_width = rect.width / count as f32;
            let mut widest = 0.0_f32;

            for (position, text) in texts.iter().enumerate() {
                let component_rect = PointRect::new(
                    rect.x + position as f32 * component_width,
                    rect.y,
                    (component_width - CELL_PADDING_POINTS).max(0.0),
                    rect.height,
                );

                widest = widest.max(painter.push_clipped_text(text, component_rect, TextAlignment::Right, row_text()));
            }

            widest
        }
        SpreadsheetCellShown::Text(text) => {
            let text_rect = PointRect::new(
                rect.x + CELL_PADDING_POINTS,
                rect.y,
                (rect.width - 2.0 * CELL_PADDING_POINTS).max(0.0),
                rect.height,
            );

            painter.push_clipped_text(text, text_rect, TextAlignment::Left, row_text())
        }
        SpreadsheetCellShown::Flag(flag) => {
            painter.push_icon(icon_rect_in(rect), if *flag { "CHECKBOX_HLT" } else { "CHECKBOX_DEHLT" }, row_text());

            ICON_SIDE_POINTS
        }
        SpreadsheetCellShown::Ellipsis => painter.push_clipped_text(ELLIPSIS, rect, TextAlignment::Center, row_text()),
        SpreadsheetCellShown::Empty => 0.0,
    }
}

fn place_headings(
    painter: &mut RegionPainter<'_>,
    view: &TableView<'_>,
    lefts: &[f32],
    measured: &mut [MeasuredColumn],
) {
    let table = view.table;
    let top_row_points = view.metrics.top_row_points();
    let top_row = PointRect::new(table.x, table.y, table.width, top_row_points);
    let headings_clip =
        PointRect::new(table.x + view.index_width, table.y, (table.width - view.index_width).max(0.0), top_row_points);

    painter.push_flat_box(top_row, table_top_row_colour());
    painter.push_clip(headings_clip);
    for (position, (column, left)) in view.columns.iter().zip(lefts).enumerate() {
        let rect = PointRect::new(*left, table.y, column.width_points, top_row_points);
        if rect.max_x() < headings_clip.x || rect.x > headings_clip.max_x() {
            continue;
        }

        if view.moving_column == Some(position) {
            painter.push_flat_box(rect, MOVING_COLUMN);
        }

        let text_rect = PointRect::new(
            rect.x + CELL_PADDING_POINTS,
            rect.y,
            (rect.width - 2.0 * CELL_PADDING_POINTS).max(0.0),
            rect.height,
        );
        let control_id = heading_control_id(&column.name);

        if let Some(column_measure) = measured.get_mut(position) {
            column_measure.heading_points = painter.measure(&column.name);
        }

        painter.push_text(&column.name, text_rect, TextAlignment::Center, row_text());
        painter.push_hit(HitTarget {
            rect: PointRect::new(rect.x.max(headings_clip.x), rect.y, rect.width, rect.height),
            widget: widget_id_of(&control_id),
            kind: WidgetKind::Button,
            tooltip: Some(HEADING_TOOLTIP.to_owned()),
            action: HitAction::Scroll,
            control_id,
            enabled: true,
            ..HitTarget::default()
        });
    }

    painter.pop_clip();
}

pub fn lay_out_table(
    painter: &mut RegionPainter<'_>,
    view: &TableView<'_>,
    snapshot: &SpreadsheetSnapshot,
) -> Vec<MeasuredColumn> {
    let table = view.table;
    let mut measured = vec![MeasuredColumn::default(); view.columns.len()];
    if table.width <= 0.0 || table.height <= 0.0 {
        return measured;
    }

    let top_row_points = view.metrics.top_row_points();
    let row_points = view.metrics.row_points();
    let rows_area =
        PointRect::new(table.x, table.y + top_row_points, table.width, (table.height - top_row_points).max(0.0));
    let shown_rows = visible_rows(view.scroll_y, rows_area.height, snapshot.total_rows, view.metrics);
    let lefts = column_lefts(view.index_width, view.columns, table.x, view.scroll_x);
    let cells_clip = PointRect::new(
        table.x + view.index_width,
        rows_area.y,
        (table.width - view.index_width).max(0.0),
        rows_area.height,
    );

    painter.push_flat_box(table, region_back());
    painter.push_clip(rows_area);
    for row in shown_rows.clone().filter(|row| row % 2 == 1) {
        painter.push_flat_box(
            PointRect::new(table.x, row_top(table, row, view.scroll_y, view.metrics), table.width, row_points),
            row_alternate(),
        );
    }

    painter.push_flat_box(
        PointRect::new(table.x, rows_area.y, view.index_width, rows_area.height),
        table_index_column_colour(),
    );
    for row in shown_rows.clone() {
        let label = snapshot.loaded.row_label(row).map_or(row, |label| label as usize);
        let rect = PointRect::new(
            table.x,
            row_top(table, row, view.scroll_y, view.metrics),
            view.index_width - CELL_PADDING_POINTS,
            row_points,
        );

        painter.push_clipped_text(&label.to_string(), rect, TextAlignment::Right, text_dimmed());
    }

    painter.push_clip(cells_clip);
    for row in shown_rows {
        let top = row_top(table, row, view.scroll_y, view.metrics);

        for (position, (column, left)) in view.columns.iter().zip(&lefts).enumerate() {
            let rect = PointRect::new(*left, top, column.width_points, row_points);
            if rect.max_x() < cells_clip.x || rect.x > cells_clip.max_x() {
                continue;
            }
            let Some(cell) = snapshot.loaded.cell(position, row) else { continue };

            let cell_width = place_cell(painter, cell, rect, column.components);

            if let Some(column_measure) = measured.get_mut(position) {
                column_measure.widest_cell_points = column_measure.widest_cell_points.max(cell_width);
            }
            if let Some(tooltip) = &cell.tooltip {
                let control_id = cell_control_id(row, position);

                painter.push_hit(HitTarget {
                    rect,
                    widget: widget_id_of(&control_id),
                    kind: WidgetKind::Button,
                    tooltip: Some(tooltip.clone()),
                    action: HitAction::Scroll,
                    control_id,
                    enabled: true,
                    ..HitTarget::default()
                });
            }
        }
    }

    painter.pop_clip();
    for (column, left) in view.columns.iter().zip(&lefts) {
        let x = (left + column.width_points).floor() - 0.5;
        if x > cells_clip.x && x < cells_clip.max_x() {
            painter.push_vertical_line(x, table.y, rows_area.max_y(), table_line_colour());
        }
    }

    painter.pop_clip();

    place_headings(painter, view, &lefts, &mut measured);
    painter.push_horizontal_line(table.x, table.max_x(), rows_area.y - 0.5, table_line_colour());
    painter.push_vertical_line(table.x + view.index_width - 0.5, table.y, rows_area.max_y(), table_line_colour());
    if snapshot.object.is_none() {
        painter.push_text("No active object", rows_area, TextAlignment::Center, text_dimmed());
    }

    measured
}
