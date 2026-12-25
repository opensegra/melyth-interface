use crate::hit_path::hit_list::{HitAction, HitTarget, WidgetKind};
use crate::layout::widget_identity::widget_id_of;
use melyth_interface_draw::point_rect::PointRect;

use crate::components::cell_widget::{CellShown, CellWidget, cell_row};
use crate::data_browsers::browser_colours::{header_edge, panel_back, panel_outline, row_text, side_back, text_dimmed};
use crate::data_browsers::region_painter::RegionPainter;
use crate::data_browsers::spreadsheet_commands::SpreadsheetCommand;
use crate::data_browsers::spreadsheet_commands::{ADD_ROW_FILTER, REMOVE_ROW_FILTER, filter_field_path};
use crate::data_browsers::spreadsheet_snapshot::{
    SpreadsheetFilterOperation, SpreadsheetFilterShown, SpreadsheetSnapshot,
};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::image_editor::image_forms::recorded_tooltip;
use crate::layout::layout_leaf::LeafNeighbours;
use melyth_action_values::sequencer::strip::effect::TextAlignment;
use melyth_actions::operator_names::{description_of, name_of};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

const MARGIN_POINTS: f32 = 8.0;
const SPACING_POINTS: f32 = 4.0;
const PANEL_RADIUS_POINTS: f32 = 4.0;
const LABEL_FRACTION: f32 = 0.4;
const FILTER_VALUE_STEP: f64 = 0.1;
const FILTER_VALUE_PRECISION: u8 = 3;
const COLUMN_NAME_PATH: &str = "SpreadsheetRowFilter.column_name";
const OPERATION_PATH: &str = "SpreadsheetRowFilter.operation";
const THRESHOLD_PATH: &str = "SpreadsheetRowFilter.threshold";
const VALUE_PATH: &str = "SpreadsheetRowFilter.value_float";
const REMOVE_ICON: &str = "X";
const ADD_ICON: &str = "ADD";

fn shown_cell(tooltip: &str, active: bool) -> CellShown {
    CellShown { enabled: active, ..CellShown::described(tooltip) }
}

fn field_cell(path: &str, active: bool) -> CellShown {
    shown_cell(&recorded_tooltip(path).unwrap_or_default(), active)
}

fn operator_cell(id: &str, active: bool) -> CellShown {
    let tooltip = match (name_of(id), description_of(id)) {
        (Some(name), Some(description)) if !description.is_empty() => format!("{name}: {description}"),
        (Some(name), _) => name.to_owned(),
        _ => String::new(),
    };

    shown_cell(&tooltip, active)
}

fn toggle_cell(path: &str, icon: &str) -> CellWidget {
    CellWidget::Field {
        path: path.to_owned(),
        label: String::new(),
        control: PropertyControl::Toggle,
        icon: Some(icon.to_owned()),
    }
}

fn operation_options() -> Vec<ChoiceOption> {
    SpreadsheetFilterOperation::ALL
        .into_iter()
        .map(|operation| ChoiceOption {
            identifier: operation.identifier().to_owned(),
            label: operation.title().to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect()
}

pub fn filter_summary(filter: &SpreadsheetFilterShown) -> String {
    let shown: Vec<String> = filter.values.iter().map(|number| format!("{number:.3}")).collect();
    let compared = if shown.len() == 1 { shown[0].clone() } else { format!("({})", shown.join(", ")) };
    let column = if filter.column.is_empty() { "?" } else { filter.column.as_str() };

    format!("{column} {} {compared}", filter.operation.sign())
}

fn names_visible_column(filter: &SpreadsheetFilterShown) -> bool {
    filter.column_found && !filter.column.is_empty()
}

pub fn filter_body_rows(filter: &SpreadsheetFilterShown) -> usize {
    if !filter.expanded {
        return 0;
    }

    if !names_visible_column(filter) {
        return 1;
    }

    let operation_rows = usize::from(!filter.is_flag);
    let value_rows = if filter.is_flag { 1 } else { filter.values.len().max(1) };
    let threshold_rows = usize::from(filter.is_decimal && filter.operation == SpreadsheetFilterOperation::Equal);

    1 + operation_rows + value_rows + threshold_rows
}

pub fn filters_content_height(snapshot: &SpreadsheetSnapshot, unit: f32) -> f32 {
    let step = unit + SPACING_POINTS;
    let rules: f32 =
        snapshot.filters.iter().map(|filter| (1 + filter_body_rows(filter)) as f32 * step + 2.0 * SPACING_POINTS).sum();

    2.0 * MARGIN_POINTS + step + rules + step
}

struct FilterRows<'painter, 'frame> {
    painter: &'painter mut RegionPainter<'frame>,
    left: f32,
    width: f32,
    y: f32,
    step: f32,
}

impl FilterRows<'_, '_> {
    fn labelled_rect(&mut self, label: &str, active: bool) -> PointRect {
        let unit = self.painter.unit();
        let label_width = (self.width * LABEL_FRACTION).floor();
        let label_rect = PointRect::new(self.left, self.y, label_width - SPACING_POINTS, unit);
        let tint = if active { row_text() } else { text_dimmed() };

        self.painter.push_text(label, label_rect, TextAlignment::Right, tint);

        PointRect::new(self.left + label_width, self.y, self.width - label_width, unit)
    }

    fn advance(&mut self) {
        self.y += self.step;
    }

    fn place_flag(&mut self, path: &str, icon: &str, tooltip: &str, on: bool, active: bool, left: f32) {
        let unit = self.painter.unit();

        self.painter.show_value(path, ShownValue::Flag(on));
        self.painter.place_row(
            &cell_row(toggle_cell(path, icon), &shown_cell(tooltip, active)),
            PointRect::new(left, self.y, unit, unit),
            LeafNeighbours::default(),
        );
    }

    fn place_rule_header(&mut self, index: usize, filter: &SpreadsheetFilterShown, active: bool) {
        let unit = self.painter.unit();
        let expanded_path = filter_field_path(index, "expanded");
        let enabled_path = filter_field_path(index, "enabled");
        let summary_left = self.left + 2.0 * unit + SPACING_POINTS;
        let summary_rect = PointRect::new(
            summary_left,
            self.y,
            (self.left + self.width - unit - SPACING_POINTS - summary_left).max(0.0),
            unit,
        );
        let summary_id = format!("{}.summary", filter_field_path(index, "column"));
        let tooltip = if filter.column_found || filter.column.is_empty() {
            None
        } else {
            Some(format!("No column named \u{201c}{}\u{201d} in this domain, so this filter is ignored", filter.column))
        };

        let expanded_icon = if filter.expanded { "DOWNARROW_HLT" } else { "RIGHTARROW" };
        let enabled_icon = if filter.enabled { "CHECKBOX_HLT" } else { "CHECKBOX_DEHLT" };

        self.place_flag(
            &expanded_path,
            expanded_icon,
            "Show the filter's settings",
            filter.expanded,
            active,
            self.left,
        );
        self.place_flag(&enabled_path, enabled_icon, "Enabled", filter.enabled, active, self.left + unit);
        self.painter.push_text(
            &filter_summary(filter),
            summary_rect,
            TextAlignment::Left,
            if active { row_text() } else { text_dimmed() },
        );
        self.painter.push_hit(HitTarget {
            rect: summary_rect,
            widget: widget_id_of(&summary_id),
            kind: WidgetKind::Button,
            tooltip,
            action: HitAction::Scroll,
            control_id: summary_id,
            enabled: active,
            ..HitTarget::default()
        });

        let remove = PressedOperation::Spreadsheet(SpreadsheetCommand::RemoveRowFilter { index });

        self.painter.place_row(
            &cell_row(
                CellWidget::pressed(remove, "", Some(REMOVE_ICON)),
                &operator_cell(REMOVE_ROW_FILTER, active),
            ),
            PointRect::new(self.left + self.width - unit, self.y, unit, unit),
            LeafNeighbours::default(),
        );
        self.advance();
    }

    fn place_rule_body(&mut self, index: usize, filter: &SpreadsheetFilterShown, active: bool) {
        let column_path = filter_field_path(index, "column");
        let rect = self.labelled_rect("Column", active);

        self.painter.show_value(&column_path, ShownValue::Text(filter.column.clone()));
        self.painter.place_row(
            &cell_row(CellWidget::field(&column_path, "", PropertyControl::Text), &field_cell(COLUMN_NAME_PATH, active)),
            rect,
            LeafNeighbours::default(),
        );
        self.advance();

        if !names_visible_column(filter) {
            return;
        }

        if !filter.is_flag {
            let operation_path = filter_field_path(index, "operation");
            let control = PropertyControl::Choice { options: operation_options(), expanded: false };
            let rect = self.labelled_rect("Operation", active);

            self.painter.show_value(&operation_path, ShownValue::Choice(filter.operation.identifier().to_owned()));
            self.painter.place_row(
                &cell_row(CellWidget::field(&operation_path, "", control), &field_cell(OPERATION_PATH, active)),
                rect,
                LeafNeighbours::default(),
            );
            self.advance();
        }

        self.place_values(index, filter, active);

        if filter.is_decimal && filter.operation == SpreadsheetFilterOperation::Equal {
            let threshold_path = filter_field_path(index, "threshold");
            let rect = self.labelled_rect("Threshold", active);

            self.painter.show_value(&threshold_path, ShownValue::Real(filter.threshold));
            self.painter.place_row(
                &cell_row(filter_number_cell(&threshold_path), &field_cell(THRESHOLD_PATH, active)),
                rect,
                LeafNeighbours::default(),
            );
            self.advance();
        }
    }

    fn place_values(&mut self, index: usize, filter: &SpreadsheetFilterShown, active: bool) {
        if filter.is_flag {
            let value_path = filter_field_path(index, "value.0");
            let on = filter.values.first().is_some_and(|number| *number != 0.0);
            let rect = self.labelled_rect("Value", active);

            let value_icon = if on { "CHECKBOX_HLT" } else { "CHECKBOX_DEHLT" };

            self.place_flag(&value_path, value_icon, "Value", on, active, rect.x);
            self.advance();

            return;
        }

        let count = filter.values.len().max(1);

        for component in 0..count {
            let value_path = filter_field_path(index, &format!("value.{component}"));
            let rect = self.labelled_rect(if component == 0 { "Value" } else { "" }, active);

            let neighbours =
                LeafNeighbours { above: component > 0, below: component + 1 < count, ..LeafNeighbours::default() };

            self.painter
                .show_value(&value_path, ShownValue::Real(filter.values.get(component).copied().unwrap_or(0.0)));
            self.painter.place_row(
                &cell_row(filter_number_cell(&value_path), &field_cell(VALUE_PATH, active)),
                rect,
                neighbours,
            );
            self.advance();
        }
    }
}

fn filter_number_cell(path: &str) -> CellWidget {
    let number = PropertyControl::Number {
        minimum: f64::MIN,
        maximum: f64::MAX,
        step: FILTER_VALUE_STEP,
        precision: FILTER_VALUE_PRECISION,
        unit: None,
        soft_range: None,
    };

    CellWidget::field(path, "", number)
}

pub fn lay_out_filters_panel(
    painter: &mut RegionPainter<'_>,
    area: PointRect,
    snapshot: &SpreadsheetSnapshot,
    scroll_points: f32,
) {
    if area.width <= 0.0 || area.height <= 0.0 {
        return;
    }

    let unit = painter.unit();
    let step = unit + SPACING_POINTS;
    let left = area.x + MARGIN_POINTS;
    let width = (area.width - 2.0 * MARGIN_POINTS).max(0.0);

    painter.push_flat_box(area, side_back());
    painter.push_vertical_line(area.x + 0.5, area.y, area.max_y(), header_edge());
    painter.push_clip(area);

    let add = CellWidget::pressed(PressedOperation::Spreadsheet(SpreadsheetCommand::AddRowFilter), "", Some(ADD_ICON));

    painter.place_row(
        &cell_row(add, &operator_cell(ADD_ROW_FILTER, snapshot.uses_filter)),
        PointRect::new(left, area.y + MARGIN_POINTS - scroll_points, width, unit),
        LeafNeighbours::default(),
    );

    let mut rows = FilterRows {
        painter,
        left: left + SPACING_POINTS,
        width: width - 2.0 * SPACING_POINTS,
        y: area.y + MARGIN_POINTS + step - scroll_points,
        step,
    };

    for (index, filter) in snapshot.filters.iter().enumerate() {
        let panel_height = (1 + filter_body_rows(filter)) as f32 * step + SPACING_POINTS;
        let panel = PointRect::new(left, rows.y, width, panel_height);
        let named = filter.column.is_empty() || filter.column_found;
        let heading_active = snapshot.uses_filter && named;

        rows.y += SPACING_POINTS;
        rows.painter.push_rounded_fill(panel, PANEL_RADIUS_POINTS, panel_back(), panel_outline());
        rows.place_rule_header(index, filter, heading_active);
        if filter.expanded {
            rows.place_rule_body(index, filter, heading_active && filter.enabled);
        }

        rows.y = panel.max_y() + SPACING_POINTS;
    }

    rows.painter.pop_clip();
}
