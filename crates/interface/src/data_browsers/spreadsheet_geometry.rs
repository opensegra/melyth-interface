use crate::layout::header_side::HeaderSide;
use std::ops::Range;

use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::data_browsers::spreadsheet_snapshot::SpreadsheetColumnShape;

const HEADER_UNITS: f32 = 1.3;
const DATASETS_WIDTH_UNITS: f32 = 7.5;
const FILTERS_WIDTH_UNITS: f32 = 14.0;
const TOP_ROW_UNITS: f32 = 1.1;
const INDEX_PADDING_UNITS: f32 = 0.75;
pub const COLUMN_EDGE_GRAB_POINTS: f32 = 3.0;
pub const NARROWEST_COLUMN_POINTS: f32 = 20.0;
pub const CELL_PADDING_POINTS: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpreadsheetMetrics {
    unit_points: f32,
}

impl Default for SpreadsheetMetrics {
    fn default() -> Self {
        Self { unit_points: 20.0 }
    }
}

impl SpreadsheetMetrics {
    pub fn of_widget_unit(unit_points: f32) -> Self {
        Self { unit_points: unit_points.max(1.0) }
    }

    pub fn header_points(self) -> f32 {
        (HEADER_UNITS * self.unit_points).round()
    }

    pub fn footer_points(self) -> f32 {
        self.header_points()
    }

    pub fn datasets_width_points(self) -> f32 {
        DATASETS_WIDTH_UNITS * self.unit_points
    }

    pub fn filters_width_points(self) -> f32 {
        FILTERS_WIDTH_UNITS * self.unit_points
    }

    pub fn top_row_points(self) -> f32 {
        TOP_ROW_UNITS * self.unit_points
    }

    pub fn row_points(self) -> f32 {
        self.unit_points
    }

    pub fn index_padding_points(self) -> f32 {
        INDEX_PADDING_UNITS * self.unit_points
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpreadsheetGeometry {
    pub metrics: SpreadsheetMetrics,
    pub header: PointRect,
    pub footer: PointRect,
    pub datasets: Option<PointRect>,
    pub filters: Option<PointRect>,
    pub table: PointRect,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableSpot {
    ColumnHeading { column: usize },
    ColumnEdge { column: usize },
    Cell { row: usize, column: Option<usize> },
    Outside,
}

impl SpreadsheetGeometry {
    pub fn of_region(
        width: f32,
        height: f32,
        shows_datasets: bool,
        shows_filters_panel: bool,
        metrics: SpreadsheetMetrics,
        (header_side, footer_on_top): (HeaderSide, bool),
    ) -> Self {
        let whole = PointRect::new(0.0, 0.0, width.max(0.0), height.max(0.0));
        let (header, below_header) = header_side.split(whole, metrics.header_points());
        let footer_side = if footer_on_top { HeaderSide::Top } else { HeaderSide::Bottom };
        let (footer, body) = footer_side.split(below_header, metrics.footer_points());
        let (body_top, body_height) = (body.y, body.height);
        let datasets_width = if shows_datasets { metrics.datasets_width_points().min(width) } else { 0.0 };
        let filters_width =
            if shows_filters_panel { metrics.filters_width_points().min(width - datasets_width).max(0.0) } else { 0.0 };
        let table_width = (width - datasets_width - filters_width).max(0.0);

        Self {
            metrics,
            header,
            footer,
            datasets: shows_datasets.then(|| PointRect::new(0.0, body_top, datasets_width, body_height)),
            filters: shows_filters_panel
                .then(|| PointRect::new(width - filters_width, body_top, filters_width, body_height)),
            table: PointRect::new(datasets_width, body_top, table_width, body_height),
        }
    }

    pub fn rows_height(&self) -> f32 {
        (self.table.height - self.metrics.top_row_points()).max(0.0)
    }
}

pub fn index_column_width(unfiltered_rows: usize, digit_width_points: f32, metrics: SpreadsheetMetrics) -> f32 {
    let digits = unfiltered_rows.saturating_sub(1).to_string().len();
    let measured = digits as f32 * digit_width_points + metrics.index_padding_points();

    measured.round()
}

pub fn visible_rows(
    scroll_y_points: f32,
    rows_height: f32,
    total_rows: usize,
    metrics: SpreadsheetMetrics,
) -> Range<usize> {
    let row_points = metrics.row_points();
    let first = (scroll_y_points / row_points).floor().max(0.0) as usize;
    let last = ((scroll_y_points + rows_height) / row_points).ceil().max(0.0) as usize;
    let first = first.min(total_rows);

    first..last.min(total_rows).max(first)
}

pub fn furthest_scroll_y(total_rows: usize, rows_height: f32, metrics: SpreadsheetMetrics) -> f32 {
    (total_rows as f32 * metrics.row_points() - rows_height).max(0.0)
}

pub fn columns_width(columns: &[SpreadsheetColumnShape]) -> f32 {
    columns.iter().map(|column| column.width_points).sum()
}

pub fn furthest_scroll_x(index_width: f32, columns: &[SpreadsheetColumnShape], table_width: f32) -> f32 {
    (index_width + columns_width(columns) - table_width).max(0.0)
}

pub fn column_lefts(index_width: f32, columns: &[SpreadsheetColumnShape], table_x: f32, scroll_x: f32) -> Vec<f32> {
    let mut left = table_x + index_width - scroll_x;

    columns
        .iter()
        .map(|column| {
            let column_left = left;

            left += column.width_points;

            column_left
        })
        .collect()
}

pub fn row_top(table: PointRect, row: usize, scroll_y_points: f32, metrics: SpreadsheetMetrics) -> f32 {
    table.y + metrics.top_row_points() + row as f32 * metrics.row_points() - scroll_y_points
}

pub struct TablePlacement<'columns> {
    pub metrics: SpreadsheetMetrics,
    pub table: PointRect,
    pub index_width: f32,
    pub columns: &'columns [SpreadsheetColumnShape],
    pub scroll_x: f32,
    pub scroll_y: f32,
    pub total_rows: usize,
}

impl TablePlacement<'_> {
    pub fn locate(&self, point: RegionPoint) -> TableSpot {
        if !self.table.contains(point) {
            return TableSpot::Outside;
        }

        let lefts = column_lefts(self.index_width, self.columns, self.table.x, self.scroll_x);
        let in_columns = point.x >= self.table.x + self.index_width;
        let column = lefts
            .iter()
            .zip(self.columns)
            .position(|(left, shape)| point.x >= *left && point.x < left + shape.width_points)
            .filter(|_| in_columns);

        if point.y < self.table.y + self.metrics.top_row_points() {
            let edge = lefts.iter().zip(self.columns).position(|(left, shape)| {
                let right = left + shape.width_points;

                (point.x - right).abs() <= COLUMN_EDGE_GRAB_POINTS
            });

            return match (edge, column) {
                (Some(column), _) => TableSpot::ColumnEdge { column },
                (None, Some(column)) => TableSpot::ColumnHeading { column },
                (None, None) => TableSpot::Outside,
            };
        }

        let row = ((point.y - self.table.y - self.metrics.top_row_points() + self.scroll_y)
            / self.metrics.row_points())
        .floor();
        if row < 0.0 || row as usize >= self.total_rows {
            return TableSpot::Outside;
        }

        TableSpot::Cell { row: row as usize, column }
    }

    pub fn target_at(&self, point_x: f32) -> usize {
        let mut right = self.table.x + self.index_width - self.scroll_x;

        for (position, column) in self.columns.iter().enumerate() {
            right += column.width_points;

            if point_x < right {
                return position;
            }
        }

        self.columns.len().saturating_sub(1)
    }
}
