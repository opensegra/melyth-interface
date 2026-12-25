use std::collections::HashMap;

use crate::components::cell_widget::{CellShown, CellWidget, cell_row};
use crate::hit_path::hit_list::{HitAction, HitTarget, WidgetKind};
use crate::layout::header_strip::HeaderStrip;
use crate::layout::kept_header::KeptHeader;
use crate::layout::widget_identity::widget_id_of;
use crate::panels::header_bars::{BarField, BarValues, header_bar_rows};
use crate::panels::panel_row::PanelRow;
use crate::panels::panel_state_context::PanelStateContext;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_theme::space_colours::SpaceKind;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};
use melyth_interface_draw::point_rect::PointRect;

use crate::data_browsers::browser_colours::{
    HOVER_HIGHLIGHT, active_outline, header_back, header_edge, row_text, row_text_highlight, selected_highlight,
    side_back, text_dimmed,
};
use crate::data_browsers::region_painter::{ICON_SIDE_POINTS, RegionPainter, icon_rect_in};
use crate::data_browsers::spreadsheet_commands::SpreadsheetCommand;
use crate::data_browsers::spreadsheet_commands::{
    EVALUATION_PATH, SELECTED_ONLY_PATH, TOGGLE_PIN, USE_FILTER_PATH, dataset_operator_id,
};
use crate::data_browsers::spreadsheet_geometry::{SpreadsheetGeometry, SpreadsheetMetrics};
use crate::data_browsers::spreadsheet_snapshot::{SpreadsheetDatasetRow, SpreadsheetSnapshot};
use melyth_engine_session::spreadsheet_fetch::SpreadsheetEvaluation;
use crate::layout::layout_leaf::LeafNeighbours;
use melyth_action_values::sequencer::strip::effect::TextAlignment;

const HEADER_MARGIN_POINTS: f32 = 8.0;
const SPREADSHEET_ICON: &str = "SPREADSHEET";
const SPREADSHEET_SPACE: &str = "spreadsheet";
const HEADER_REGION: &str = "header";
const SHOW_MENUS_PATH: &str = "Area.show_menus";
const RECORDED_SELECTED_ONLY: &str = "SpaceSpreadsheet.show_only_selected";
const RECORDED_USE_FILTER: &str = "SpaceSpreadsheet.use_filter";
pub const DATASET_TOP_POINTS: f32 = 4.0;
const DATASET_INDENT_POINTS: f32 = 10.0;
const DATASET_PADDING_POINTS: f32 = 4.0;
const HIGHLIGHT_RADIUS_POINTS: f32 = 3.0;

pub fn evaluation_options() -> Vec<ChoiceOption> {
    SpreadsheetEvaluation::ALL
        .into_iter()
        .map(|evaluation| ChoiceOption {
            identifier: evaluation.identifier().to_owned(),
            label: evaluation.title().to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect()
}

fn toggle_field(path: &str, icon: &str, tooltip: &str, enabled: bool) -> BarField {
    BarField { icon: Some(icon.to_owned()), tooltip: Some(tooltip.to_owned()), enabled, ..BarField::bound(path) }
}

fn spreadsheet_header_rows(
    (snapshot, shows_menus): (&SpreadsheetSnapshot, bool),
    shown: &mut HashMap<String, ShownValue>,
) -> Vec<PanelRow> {
    let selected_icon = if snapshot.shows_only_selected { "RESTRICT_SELECT_OFF" } else { "RESTRICT_SELECT_ON" };
    let filter_icon = if snapshot.uses_filter { "FILTER_FILLED" } else { "FILTER" };
    let read = HashMap::from([(SHOW_MENUS_PATH.to_owned(), ShownValue::Flag(shows_menus))]);
    let fields = HashMap::from([
        (
            RECORDED_SELECTED_ONLY.to_owned(),
            toggle_field(SELECTED_ONLY_PATH, selected_icon, "Selected Only", snapshot.selection_filter_available),
        ),
        (RECORDED_USE_FILTER.to_owned(), toggle_field(USE_FILTER_PATH, filter_icon, "Use Filter", true)),
    ]);
    let operations = HashMap::new();
    let data_blocks = HashMap::new();
    let states = PanelStateContext::default();
    let values = BarValues {
        editor_icon: SPREADSHEET_ICON,
        read: &read,
        states: &states,
        fields: &fields,
        operations: &operations,
        data_blocks: &data_blocks,
    };

    shown.insert(SELECTED_ONLY_PATH.to_owned(), ShownValue::Flag(snapshot.shows_only_selected));
    shown.insert(USE_FILTER_PATH.to_owned(), ShownValue::Flag(snapshot.uses_filter));

    header_bar_rows(SPREADSHEET_SPACE, HEADER_REGION, &values)
}

pub fn lay_out_spreadsheet_header(
    painter: &mut RegionPainter<'_>,
    geometry: &SpreadsheetGeometry,
    (snapshot, shows_menus): (&SpreadsheetSnapshot, bool),
    kept: &mut KeptHeader,
    strip: &mut HeaderStrip,
) {
    let header = geometry.header;
    if header.width <= 0.0 || header.height <= 0.0 {
        return;
    }

    let mut shown_values = HashMap::new();
    let rows = spreadsheet_header_rows((snapshot, shows_menus), &mut shown_values);

    kept.hold_rows(rows, shown_values, painter.theme, painter.atlas);

    let hovered = kept.show_states(painter.states);
    let laid =
        strip.laid_out_kept(header, kept, hovered.as_deref(), SpaceKind::Spreadsheet, painter.theme, painter.atlas);

    painter.draw.items.extend(laid.draw.items);
    painter.hits.targets.extend(laid.targets);
}

pub fn lay_out_spreadsheet_footer(
    painter: &mut RegionPainter<'_>,
    geometry: &SpreadsheetGeometry,
    snapshot: &SpreadsheetSnapshot,
) {
    let footer = geometry.footer;
    if footer.width <= 0.0 || footer.height <= 0.0 {
        return;
    }

    let text_rect = PointRect::new(
        footer.x + HEADER_MARGIN_POINTS,
        footer.y,
        (footer.width - 2.0 * HEADER_MARGIN_POINTS).max(0.0),
        footer.height,
    );

    painter.push_flat_box(footer, header_back());
    painter.push_horizontal_line(footer.x, footer.max_x(), footer.y + 0.5, header_edge());
    painter.push_text(&snapshot.footer_summary(), text_rect, TextAlignment::Right, text_dimmed());
}

pub fn context_block_height_points(metrics: SpreadsheetMetrics) -> f32 {
    2.0 * metrics.row_points() + DATASET_TOP_POINTS
}

pub fn dataset_row_rect(area: PointRect, index: usize, scroll_points: f32, metrics: SpreadsheetMetrics) -> PointRect {
    let row_points = metrics.row_points();

    PointRect::new(
        area.x + DATASET_PADDING_POINTS,
        area.y + DATASET_TOP_POINTS + context_block_height_points(metrics) + index as f32 * row_points - scroll_points,
        (area.width - 2.0 * DATASET_PADDING_POINTS).max(0.0),
        row_points,
    )
}

pub fn datasets_content_height(rows: usize, metrics: SpreadsheetMetrics) -> f32 {
    2.0 * DATASET_TOP_POINTS + context_block_height_points(metrics) + rows as f32 * metrics.row_points()
}

fn place_context_block(painter: &mut RegionPainter<'_>, area: PointRect, snapshot: &SpreadsheetSnapshot) {
    let unit = painter.unit();
    let left = area.x + DATASET_PADDING_POINTS;
    let width = (area.width - 2.0 * DATASET_PADDING_POINTS).max(0.0);
    let name_rect = PointRect::new(left, area.y + DATASET_TOP_POINTS, width, unit);
    let icon_rect = icon_rect_in(PointRect::new(left, name_rect.y, unit, unit));
    let icon = snapshot.object.as_ref().map_or("OBJECT_DATA", |object| object.icon.as_str()).to_owned();
    let title = match &snapshot.object {
        Some(object) => format!("{} ({})", object.name, snapshot.evaluation.title()),
        None => String::new(),
    };
    let options = evaluation_options();
    let pin_icon = if snapshot.is_pinned { "PINNED" } else { "UNPINNED" };
    let pin_rect = icon_rect_in(PointRect::new(name_rect.max_x() - unit, name_rect.y, unit, unit));

    painter.push_icon(icon_rect, &icon, row_text());
    painter.push_icon(pin_rect, pin_icon, row_text());
    painter.push_hit(HitTarget {
        rect: pin_rect,
        widget: widget_id_of(TOGGLE_PIN),
        kind: WidgetKind::Toggle,
        tooltip: Some("Turn on or off pinning".to_owned()),
        action: HitAction::RunOperator {
            operation: crate::hit_path::pressed_operation::PressedOperation::Spreadsheet(SpreadsheetCommand::TogglePin),
        },
        control_id: TOGGLE_PIN.to_owned(),
        enabled: snapshot.object.is_some(),
        ..HitTarget::default()
    });
    painter.push_text(
        &title,
        PointRect::new(icon_rect.max_x() + DATASET_PADDING_POINTS, name_rect.y, width, unit),
        TextAlignment::Left,
        row_text_highlight(),
    );

    let control = PropertyControl::Choice { options, expanded: false };
    let shown = CellShown { enabled: snapshot.object.is_some(), ..CellShown::described("Object Evaluation State") };
    let evaluation = cell_row(CellWidget::field(EVALUATION_PATH, "", control), &shown);

    painter.show_value(EVALUATION_PATH, ShownValue::Choice(snapshot.evaluation.identifier().to_owned()));
    painter.place_row(&evaluation, PointRect::new(left, name_rect.max_y(), width, unit), LeafNeighbours::default());
}

fn place_dataset_row(painter: &mut RegionPainter<'_>, row: &SpreadsheetDatasetRow, rect: PointRect, hovered: bool) {
    let left = rect.x + DATASET_PADDING_POINTS + row.depth as f32 * DATASET_INDENT_POINTS;
    let colour = match (row.id.is_some(), row.enabled, row.active) {
        (_, false, _) => text_dimmed(),
        (true, true, true) => row_text_highlight(),
        _ => row_text(),
    };

    if row.active {
        painter.push_rounded_fill(rect, HIGHLIGHT_RADIUS_POINTS, selected_highlight(), active_outline());
    } else if hovered && row.enabled && row.id.is_some() {
        painter.push_rounded_fill(rect, HIGHLIGHT_RADIUS_POINTS, HOVER_HIGHLIGHT, HOVER_HIGHLIGHT);
    }

    let icon_rect =
        PointRect::new(left, rect.y + 0.5 * (rect.height - ICON_SIDE_POINTS), ICON_SIDE_POINTS, ICON_SIDE_POINTS);
    let text_left = icon_rect.max_x() + DATASET_PADDING_POINTS;
    let count_text = row.count.map(|count| count.to_string()).unwrap_or_default();
    let count_width = if count_text.is_empty() { 0.0 } else { painter.measure(&count_text) + DATASET_PADDING_POINTS };
    let label_right = rect.max_x() - DATASET_PADDING_POINTS - count_width;

    painter.push_icon(icon_rect, &row.icon, colour);
    painter.push_text(
        &row.label,
        PointRect::new(text_left, rect.y, (label_right - text_left).max(0.0), rect.height),
        TextAlignment::Left,
        colour,
    );
    if !count_text.is_empty() {
        let count_rect = PointRect::new(label_right, rect.y, count_width, rect.height);

        painter.push_text(&count_text, count_rect, TextAlignment::Right, text_dimmed());
    }

    let Some(id) = &row.id else { return };

    let control_id = dataset_operator_id(id);

    painter.push_hit(HitTarget {
        rect,
        widget: widget_id_of(&control_id),
        kind: WidgetKind::Button,
        tooltip: row.tooltip.clone(),
        action: HitAction::RunOperator {
            operation: crate::hit_path::pressed_operation::PressedOperation::Spreadsheet(
                SpreadsheetCommand::ChooseDataset { id: id.clone() },
            ),
        },
        control_id,
        enabled: row.enabled,
        ..HitTarget::default()
    });
}

pub fn lay_out_datasets(
    painter: &mut RegionPainter<'_>,
    area: PointRect,
    snapshot: &SpreadsheetSnapshot,
    scroll_points: f32,
    metrics: SpreadsheetMetrics,
) {
    painter.push_flat_box(area, side_back());
    painter.push_vertical_line(area.max_x() - 0.5, area.y, area.max_y(), header_edge());
    painter.push_clip(area);
    place_context_block(painter, PointRect::new(area.x, area.y - scroll_points, area.width, area.height), snapshot);
    for (index, row) in snapshot.datasets.iter().enumerate() {
        let rect = dataset_row_rect(area, index, scroll_points, metrics);
        if rect.max_y() < area.y || rect.y > area.max_y() {
            continue;
        }

        let hovered = row.id.as_deref().is_some_and(|id| painter.is_hovered(widget_id_of(&dataset_operator_id(id))));

        place_dataset_row(painter, row, rect, hovered);
    }

    painter.pop_clip();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leaves_of(rows: &[PanelRow]) -> Vec<String> {
        rows.iter()
            .flat_map(|row| match row {
                PanelRow::Operator { operation, .. } => vec![operation.control_id()],
                PanelRow::Property { field, .. } => vec![field.path().to_owned()],
                other => leaves_of(other.child_rows()),
            })
            .collect()
    }

    #[test]
    fn the_spreadsheet_header_draws_the_recorded_rows_in_the_reference_s_order() {
        let snapshot = SpreadsheetSnapshot::default();
        let mut shown = HashMap::new();
        let leaves = leaves_of(&spreadsheet_header_rows((&snapshot, true), &mut shown));

        assert_eq!(leaves.last().map(String::as_str), Some(USE_FILTER_PATH));
        assert_eq!(leaves.get(leaves.len().saturating_sub(2)).map(String::as_str), Some(SELECTED_ONLY_PATH));
        assert!(leaves.iter().any(|leaf| leaf.ends_with("SPREADSHEET_MT_view")), "{leaves:?}");
    }
}
