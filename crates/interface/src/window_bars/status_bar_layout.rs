use crate::glyph_atlas::text_style_look::widget_text_points;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::header_strip::HeaderStrip;
use crate::layout::layout_colours::editor_border;
use crate::panels::row_look::RowLook;
use crate::tree::read_keys::LOG_READS;
use crate::window_bars::status_bar_shown_reads::{STATUS_HINT_READS, STATUS_JOB_READS, status_info_reads};
use crate::window_bars::window_bar_icons::{MOUSE_LEFT_DRAG_ICON, MOUSE_MIDDLE_DRAG_ICON, MOUSE_RIGHT_DRAG_ICON};
use melyth_interface_draw::point_rect::PointRect;

use crate::window_bars::bar_cells::BarCell;
use crate::window_bars::bar_colours::{STATUS_WARNING, status_back, status_text, status_text_bright};
use crate::window_bars::bar_painter::{BarPainter, centred_square};
use crate::window_bars::bar_pointer::BarPointerStates;
use crate::window_bars::running_jobs_template::{PlacedJobRow, running_job_rows, running_job_width_points};
use crate::window_bars::status_bar_snapshot::{
    ExtensionsUpdates, HintInput, INFO_SEPARATOR, StatusBarSnapshot, StatusHint,
};
use crate::window_bars::window_bar_icons::WARNING_ICON;
use melyth_action_values::sequencer::strip::effect::TextAlignment;

pub const STATUS_BAR_HEIGHT_POINTS: f32 = 22.0;

const WIDGET_UNIT_POINTS: f32 = 20.0;
const SIDE_MARGIN_POINTS: f32 = 4.0;
const ICON_SIDE_POINTS: f32 = 16.0;
const KEY_GAP_POINTS: f32 = 3.0;
const LABEL_GAP_POINTS: f32 = 5.0;
const SEPARATOR_UNIT_POINTS: f32 = 6.0;
const CLICK_ICON_PULL_FACTOR: f32 = -0.9;
const DRAG_ICON_PULL_FACTOR: f32 = -0.4;
const HINT_SPACE_FACTOR: f32 = 0.6;
const LABEL_PAD_UNITS: f32 = 0.25;
const LABEL_TEXT_INSET_POINTS: f32 = 1.0;
const DRAG_ICONS: [&str; 3] = [MOUSE_LEFT_DRAG_ICON, MOUSE_MIDDLE_DRAG_ICON, MOUSE_RIGHT_DRAG_ICON];
const EDGE_BAND_POINTS: f32 = 2.0;
const WARNING_GAP_POINTS: f32 = 8.0;
const SPACER_WIDTH_POINTS: f32 = 0.3 * WIDGET_UNIT_POINTS;
const SPACER_PADDING_POINTS: f32 = 8.0;

pub struct StatusFrame {
    pub width_points: f32,
    pub height_points: f32,
}

pub struct BarGroupWidths {
    pub hints: f32,
    pub middle: f32,
    pub info: f32,
}

pub struct BarGroupLefts {
    pub middle: f32,
    pub info: f32,
    pub natural_width: f32,
}

pub fn flexible_group_lefts(bar_width: f32, groups: &BarGroupWidths) -> BarGroupLefts {
    let hints_end = SIDE_MARGIN_POINTS + groups.hints;
    let first_spacer = hints_end + SPACER_WIDTH_POINTS + SPACER_PADDING_POINTS;
    let middle_left = hints_end + SPACER_WIDTH_POINTS;
    let middle_end = middle_left + groups.middle;
    let second_spacer = middle_end + SPACER_WIDTH_POINTS + SPACER_PADDING_POINTS;
    let info_left = middle_end + SPACER_WIDTH_POINTS;
    let natural_width = (info_left + groups.info + SPACER_PADDING_POINTS).ceil();
    if bar_width <= natural_width {
        return BarGroupLefts { middle: middle_left, info: info_left, natural_width };
    }

    let mut remaining = bar_width - natural_width;
    let mut offset = 0.0;
    let first_end = 0.5 * bar_width - 0.5 * (second_spacer - first_spacer);

    if first_end > first_spacer {
        let step = remaining.min(first_end - first_spacer);

        remaining -= step;
        offset += step;
    }

    let middle = middle_left + offset;
    let second_end = bar_width - (natural_width - second_spacer);

    if second_end > second_spacer + offset {
        offset += remaining.min(second_end - second_spacer - offset);
    }

    BarGroupLefts { middle, info: info_left + offset, natural_width }
}

pub fn lay_out_status_bar(
    painter: &mut BarPainter<'_>,
    snapshot: &StatusBarSnapshot,
    states: BarPointerStates,
    frame: &StatusFrame,
    strip: &mut HeaderStrip,
) {
    let whole = PointRect::new(0.0, 0.0, frame.width_points, frame.height_points);
    if whole.width <= 0.0 || whole.height <= 0.0 {
        return;
    }

    let shift = strip.offset_points();

    let band = EDGE_BAND_POINTS.min(whole.height);

    painter.push_flat_box(PointRect::new(0.0, band, whole.width, whole.height - band), status_back());
    painter.push_flat_box(PointRect::new(0.0, 0.0, whole.width, band), editor_border());
    painter.push_clip(whole);

    let hints_area = PointRect::new(whole.x - shift, whole.y, whole.width, whole.height);
    let hints_end = painter.placed_reading(&STATUS_HINT_READS, |painter| place_hints(painter, snapshot, hints_area));
    let warning_width = snapshot.warning.as_deref().map_or(0.0, |warning| warning_width_points(painter, warning));
    let warning_gap = if warning_width > 0.0 { WARNING_GAP_POINTS } else { 0.0 };
    let job_rows = snapshot.job.as_ref().map(|job| running_job_rows(job, painter.atlas)).unwrap_or_default();
    let job_width = running_job_width_points(&job_rows);
    let middle = warning_width + warning_gap + job_width;
    let info_width = info_group_width_points(painter, snapshot);
    let widths = BarGroupWidths { hints: hints_end + shift - SIDE_MARGIN_POINTS, middle, info: info_width };
    let lefts = flexible_group_lefts(whole.width, &widths);

    if let Some(warning) = &snapshot.warning {
        let warning_area = PointRect::new(lefts.middle - shift, whole.y, warning_width, whole.height);

        painter.placed_reading(&LOG_READS, |painter| place_warning(painter, warning, warning_area));
    }

    if !job_rows.is_empty() {
        let job_left = lefts.middle + warning_width + warning_gap - shift;
        let job_area = PointRect::new(job_left, whole.y, job_width, whole.height);

        painter.placed_reading(&STATUS_JOB_READS, |painter| place_job_rows(painter, &job_rows, states, job_area));
    }

    let info_area = PointRect::new(lefts.info - shift, whole.y, info_width, whole.height);

    painter.placed_reading(&status_info_reads(), |painter| place_info_group(painter, snapshot, states, info_area));
    painter.pop_clip();
    strip.adopt_measured(lefts.natural_width, whole.width);
}

fn info_group_width_points(painter: &mut BarPainter<'_>, snapshot: &StatusBarSnapshot) -> f32 {
    let Some(updates) = snapshot.extensions_updates else {
        return painter.measure(&snapshot.info_text(), widget_text_points()).ceil();
    };

    let before = snapshot.info_text_before_updates();
    let version = snapshot.version.clone().unwrap_or_default();
    let separator = painter.measure(INFO_SEPARATOR, widget_text_points()).ceil();
    let mut width = painter.measure(&before, widget_text_points()).ceil();

    if width > 0.0 {
        width += separator;
    }

    width += ICON_SIDE_POINTS;

    if let Some(count) = updates.count_text() {
        width += LABEL_GAP_POINTS + painter.measure(&count, widget_text_points()).ceil();
    }

    if !version.is_empty() {
        width += separator + painter.measure(&version, widget_text_points()).ceil();
    }

    width
}

fn place_info_group(
    painter: &mut BarPainter<'_>,
    snapshot: &StatusBarSnapshot,
    states: BarPointerStates,
    group: PointRect,
) {
    let Some(updates) = snapshot.extensions_updates else {
        place_left_text(painter, &snapshot.info_text(), group.x, group);

        return;
    };

    let before = snapshot.info_text_before_updates();
    let version = snapshot.version.clone().unwrap_or_default();
    let mut x = group.x;

    if !before.is_empty() {
        x += place_left_text(painter, &before, x, group);
        x += place_left_text(painter, INFO_SEPARATOR, x, group);
    }

    x = place_extensions_updates(painter, updates, states, PointRect::new(x, group.y, group.width, group.height));

    if version.is_empty() {
        return;
    }

    x += place_left_text(painter, INFO_SEPARATOR, x, group);
    place_left_text(painter, &version, x, group);
}

fn place_extensions_updates(
    painter: &mut BarPainter<'_>,
    updates: ExtensionsUpdates,
    states: BarPointerStates,
    area: PointRect,
) -> f32 {
    let icon_slot = PointRect::new(area.x, area.y, ICON_SIDE_POINTS, area.height);
    let button = BarCell {
        cell: "status.extensions",
        look: RowLook::PLAIN.flat(),
        press: Some(PressedOperation::of_operator(updates.operator())),
        icon: updates.icon(),
        tooltip: updates.tooltip(),
        ..BarCell::default()
    };
    let mut x = area.x + ICON_SIDE_POINTS;

    painter.place_cell(&button, icon_slot, states);

    if let Some(count) = updates.count_text() {
        x += LABEL_GAP_POINTS;
        x += place_left_text(painter, &count, x, area);
    }

    x
}

fn warning_width_points(painter: &mut BarPainter<'_>, warning: &str) -> f32 {
    ICON_SIDE_POINTS + LABEL_GAP_POINTS + painter.measure(warning, widget_text_points()).ceil()
}

fn place_job_rows(painter: &mut BarPainter<'_>, rows: &[PlacedJobRow], states: BarPointerStates, group: PointRect) {
    let height = WIDGET_UNIT_POINTS.min(group.height);
    let top = (group.y + 0.5 * (group.height - height)).floor();

    for placed in rows {
        let slot = PointRect::new(group.x + placed.left_points, top, placed.width_points, height);
        let rect = if placed.square {
            centred_square(slot, placed.width_points.min(height), painter.atlas.pixels_per_point())
        } else {
            slot
        };

        painter.place_row(&placed.row, rect, states);
    }
}

fn place_warning(painter: &mut BarPainter<'_>, warning: &str, area: PointRect) {
    let icon_slot = PointRect::new(area.x, area.y, ICON_SIDE_POINTS, area.height);

    painter.push_icon(
        centred_square(icon_slot, ICON_SIDE_POINTS, painter.atlas.pixels_per_point()),
        WARNING_ICON,
        STATUS_WARNING,
    );
    place_left_text(painter, warning, area.x + ICON_SIDE_POINTS + LABEL_GAP_POINTS, area);
}

fn place_hints(painter: &mut BarPainter<'_>, snapshot: &StatusBarSnapshot, area: PointRect) -> f32 {
    let mut x = area.x + SIDE_MARGIN_POINTS;

    if let Some(description) = &snapshot.hover_description {
        return x + place_left_text(painter, description, x, area) + separator_points(painter, HINT_SPACE_FACTOR);
    }

    for hint in &snapshot.hints {
        if x >= area.max_x() {
            break;
        }

        x = place_hint(painter, hint, x, area) + separator_points(painter, HINT_SPACE_FACTOR);
    }

    x
}

fn separator_points(painter: &BarPainter<'_>, factor: f32) -> f32 {
    let pixels_per_point = painter.atlas.pixels_per_point();

    (SEPARATOR_UNIT_POINTS * pixels_per_point * factor).trunc() / pixels_per_point
}

fn label_width_points(painter: &mut BarPainter<'_>, text: &str) -> f32 {
    let pixels_per_point = painter.atlas.pixels_per_point();
    let text_pixels = (painter.measure(text, widget_text_points()) * pixels_per_point).trunc();
    let pad_pixels = (WIDGET_UNIT_POINTS * pixels_per_point * LABEL_PAD_UNITS).ceil();

    (text_pixels + pad_pixels) / pixels_per_point
}

fn place_hint(painter: &mut BarPainter<'_>, hint: &StatusHint, left: f32, area: PointRect) -> f32 {
    let mut x = left;

    for input in &hint.inputs {
        match input {
            HintInput::Icon(icon) => {
                let icon_slot = PointRect::new(x, area.y, WIDGET_UNIT_POINTS, area.height);
                let pull =
                    if DRAG_ICONS.contains(&icon.as_str()) { DRAG_ICON_PULL_FACTOR } else { CLICK_ICON_PULL_FACTOR };

                painter.push_icon(
                    centred_square(icon_slot, ICON_SIDE_POINTS, painter.atlas.pixels_per_point()),
                    icon,
                    status_text(),
                );
                x += WIDGET_UNIT_POINTS + separator_points(painter, pull);
            }
            HintInput::Key(key) => {
                let rect = PointRect::new(x, area.y, (area.max_x() - x).max(0.0), area.height);
                x += painter.push_text(key, rect, TextAlignment::Left, widget_text_points(), status_text_bright())
                    + KEY_GAP_POINTS;
            }
        }
    }

    place_left_text(painter, &hint.label, x + LABEL_TEXT_INSET_POINTS, area);

    x + label_width_points(painter, &hint.label)
}

fn place_left_text(painter: &mut BarPainter<'_>, text: &str, x: f32, area: PointRect) -> f32 {
    let rect = PointRect::new(x, area.y, (area.max_x() - x).max(0.0), area.height);

    painter.push_text(text, rect, TextAlignment::Left, widget_text_points(), status_text())
}
