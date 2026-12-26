use melyth_action_values::sequencer::strip::effect::TextAlignment;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_interface_draw::point_rect::PointRect;

use crate::components::cell_widget::{CellShown, CellWidget, cell_row};
use crate::data_browsers::browser_colours::{header_edge, panel_back, panel_outline, side_back, text_dimmed};
use crate::data_browsers::file_browser_colours::row_text;
use crate::data_browsers::file_browser_snapshot::OperatorPanelShown;
use crate::data_browsers::file_format_form::FileFormatForm;
use crate::data_browsers::region_painter::RegionPainter;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::layout_leaf::LeafNeighbours;

const MARGIN_POINTS: f32 = 8.0;
const SPACING_POINTS: f32 = 4.0;
const PANEL_RADIUS_POINTS: f32 = 4.0;
const DEFAULT_SETTINGS_NOTE: &str = "Default settings";
const PRESET_MENU: &str = "WM_MT_operator_presets";
const PRESET_ICON: &str = "PRESET";
const PRESET_TOOLTIP: &str = "Operator Presets";

pub fn lay_out_operator_panel(
    painter: &mut RegionPainter<'_>,
    area: PointRect,
    panel: &OperatorPanelShown,
    form: Option<&mut FileFormatForm>,
) {
    let unit = painter.unit();
    let step = unit + SPACING_POINTS;
    let left = area.x + MARGIN_POINTS;
    let width = (area.width - 2.0 * MARGIN_POINTS).max(0.0);
    let header = PointRect::new(left, area.y + MARGIN_POINTS, width, unit);
    let title = PointRect::new(left + unit, header.y, (width - 2.0 * unit).max(0.0), unit);
    let presets = PointRect::new(header.max_x() - unit, header.y, unit, unit);
    let mut y = header.y + step;

    painter.push_flat_box(area, side_back());
    painter.push_vertical_line(area.x + 0.5, area.y, area.max_y(), header_edge());
    painter.push_clip(area);
    painter.push_rounded_fill(header, PANEL_RADIUS_POINTS, panel_back(), panel_outline());
    painter.push_text(&panel.title, title, TextAlignment::Left, row_text());
    painter.place_row(
        &cell_row(
            CellWidget::pressed(PressedOperation::Menu { menu: PRESET_MENU.to_owned() }, "", Some(PRESET_ICON)),
            &CellShown::described(PRESET_TOOLTIP),
        ),
        presets,
        LeafNeighbours::default(),
    );

    if panel.flags.is_empty() && form.is_none() {
        painter.push_text(
            DEFAULT_SETTINGS_NOTE,
            PointRect::new(left, y, width, unit),
            TextAlignment::Left,
            text_dimmed(),
        );
    }

    for flag in &panel.flags {
        painter.show_value(&flag.path, ShownValue::Flag(flag.shown));
        painter.place_row(
            &cell_row(
                CellWidget::field(&flag.path, &flag.label, PropertyControl::Toggle),
                &CellShown::described(&flag.tooltip),
            ),
            PointRect::new(left, y, width, unit),
            LeafNeighbours::default(),
        );
        y += step;
    }

    if let Some(form) = form {
        form.append_into(painter, PointRect::new(area.x + 1.0, y, area.width - 1.0, (area.max_y() - y).max(0.0)));
    }

    painter.pop_clip();
}
