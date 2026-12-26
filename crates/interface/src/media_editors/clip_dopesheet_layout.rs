use crate::hit_path::hit_list::{HitAction, HitTarget, WidgetKind};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::widget_identity::widget_id_of;
use crate::media_editors::media_widget_press::MediaWidgetPress;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::point_rect::PointRect;

use crate::media_editors::clip_canvas_snapshot::{ClipCanvas, ClipCoverage, ClipDopesheetCanvas, ClipDopesheetChannel};
use crate::media_editors::media_colours::{clip_back, rgba_of_hex};
use crate::media_editors::media_editor_operators::{CHANNEL_LOCKED_ICON, CHANNEL_UNLOCKED_ICON};
use crate::media_editors::media_painter::MediaPainter;
use crate::media_editors::time_strip::paint_clip_time;
use melyth_action_values::sequencer::strip::effect::TextAlignment;

pub const CHANNEL_HEIGHT_UNITS: f32 = 0.8;
pub const CHANNEL_SKIP_UNITS: f32 = 0.1;
pub const STRIP_HEIGHT_HALF_UNITS: f32 = 0.25;
pub const SCRUB_MARGIN_POINTS: f32 = 23.0;
pub const CHANNEL_PAD_POINTS: f32 = 4.0;

const CHANNEL_NAME_WIDTH_POINTS: f32 = 140.0;
const LOCK_ICON_SIDE_POINTS: f32 = 16.0;
const LOCKED_ALPHA: f32 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DopesheetMetrics {
    pub widget_unit_points: f32,
    pub first_centre_y_points: f32,
}

impl DopesheetMetrics {
    pub fn of(widget_unit_points: f32) -> DopesheetMetrics {
        let first_centre_y_points =
            SCRUB_MARGIN_POINTS + (CHANNEL_SKIP_UNITS + 0.5 * CHANNEL_HEIGHT_UNITS) * widget_unit_points;

        DopesheetMetrics { widget_unit_points, first_centre_y_points }
    }

    pub fn channel_height_points(&self) -> f32 {
        CHANNEL_HEIGHT_UNITS * self.widget_unit_points
    }

    pub fn channel_step_points(&self) -> f32 {
        (CHANNEL_HEIGHT_UNITS + CHANNEL_SKIP_UNITS) * self.widget_unit_points
    }

    pub fn strip_height_points(&self) -> f32 {
        2.0 * STRIP_HEIGHT_HALF_UNITS * self.widget_unit_points
    }

    pub fn centre_y_points(&self, row: usize) -> f32 {
        self.first_centre_y_points + row as f32 * self.channel_step_points()
    }
}

fn channel_back() -> Rgba {
    rgba_of_hex(0x1212_1299)
}

fn channel_back_selected() -> Rgba {
    rgba_of_hex(0x60c0_4044)
}

fn strip_fill() -> Rgba {
    rgba_of_hex(0xffff_ff1f)
}

fn strip_fill_selected() -> Rgba {
    rgba_of_hex(0xff8c_0099)
}

fn keyframe_fill(selected: bool) -> Rgba {
    if selected { rgba_of_hex(0xffbe_33ff) } else { rgba_of_hex(0xbfbf_bfff) }
}

fn coverage_band_fill(coverage: ClipCoverage) -> Rgba {
    match coverage {
        ClipCoverage::Bad => Rgba::new(1.0, 0.0, 0.0, 0.07),
        ClipCoverage::Acceptable => Rgba::new(1.0, 1.0, 0.0, 0.07),
    }
}

fn faded_by(colour: Rgba, alpha_factor: f32) -> Rgba {
    Rgba::new(colour.red, colour.green, colour.blue, colour.alpha * alpha_factor)
}

fn mixed_with_back(custom: [f32; 3], back: Rgba) -> Rgba {
    Rgba::new(0.5 * (custom[0] + back.red), 0.5 * (custom[1] + back.green), 0.5 * (custom[2] + back.blue), 1.0)
}

fn channel_colour(channel: &ClipDopesheetChannel, selected_shade: bool) -> Rgba {
    let Some(custom) = channel.custom_colour else {
        return if selected_shade { channel_back_selected() } else { channel_back() };
    };

    mixed_with_back(custom, channel_back())
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DopesheetFrame {
    rows: PointRect,
    frame_min: f32,
    frame_span: f32,
}

impl DopesheetFrame {
    pub fn of(rows: PointRect, dopesheet: &ClipDopesheetCanvas) -> DopesheetFrame {
        let frame_span = dopesheet.frame_range[1] - dopesheet.frame_range[0];

        DopesheetFrame {
            rows,
            frame_min: dopesheet.frame_range[0],
            frame_span: if frame_span.abs() < 1e-6 { 1.0 } else { frame_span },
        }
    }

    pub fn x_of(&self, frame: f32) -> f32 {
        self.rows.x + (frame - self.frame_min) / self.frame_span * self.rows.width
    }
}

fn lay_out_coverage_bands(painter: &mut MediaPainter<'_>, frame: &DopesheetFrame, dopesheet: &ClipDopesheetCanvas) {
    for band in &dopesheet.coverage_bands {
        let left = frame.x_of(band.start_frame as f32);
        let right = frame.x_of(band.end_frame as f32);

        painter.push_flat_box(
            PointRect::new(left, frame.rows.y, (right - left).max(1.0), frame.rows.height),
            coverage_band_fill(band.coverage),
        );
    }
}

fn lay_out_keyframe(painter: &mut MediaPainter<'_>, (x, centre_y): (f32, f32), fill: Rgba, side_points: f32) {
    let half = 0.5 * side_points;

    painter.push_flat_box(PointRect::new(x - half, centre_y - half, side_points, side_points), fill);
}

fn lay_out_channel_row(
    painter: &mut MediaPainter<'_>,
    frame: &DopesheetFrame,
    (channel, centre_y): (&ClipDopesheetChannel, f32),
    metrics: DopesheetMetrics,
) {
    let half_row = 0.5 * metrics.channel_height_points();
    let half_strip = 0.5 * metrics.strip_height_points();
    let alpha_factor = if channel.locked { LOCKED_ALPHA } else { 1.0 };

    if channel.selected {
        painter.push_flat_box(
            PointRect::new(frame.rows.x, centre_y - half_row, frame.rows.width, 2.0 * half_row),
            channel_colour(channel, true),
        );
    }

    let strip = if channel.selected { strip_fill_selected() } else { strip_fill() };

    for held in &channel.strips {
        let left = frame.x_of(held.start_frame as f32);
        let right = frame.x_of(held.end_frame as f32);

        if held.start_frame != held.end_frame {
            painter.push_flat_box(
                PointRect::new(left, centre_y - half_strip, (right - left).max(1.0), 2.0 * half_strip),
                faded_by(strip, alpha_factor),
            );
            lay_out_keyframe(
                painter,
                (left, centre_y),
                faded_by(keyframe_fill(channel.selected), alpha_factor),
                metrics.strip_height_points(),
            );
            lay_out_keyframe(
                painter,
                (right, centre_y),
                faded_by(keyframe_fill(channel.selected), alpha_factor),
                metrics.strip_height_points(),
            );
            continue;
        }

        lay_out_keyframe(
            painter,
            (left, centre_y),
            faded_by(keyframe_fill(channel.selected), alpha_factor),
            metrics.strip_height_points(),
        );
    }

    for keyed in &channel.keyframe_frames {
        lay_out_keyframe(
            painter,
            (frame.x_of(*keyed as f32), centre_y),
            faded_by(keyframe_fill(channel.selected), alpha_factor),
            metrics.strip_height_points(),
        );
    }
}

fn lay_out_channel_name(
    painter: &mut MediaPainter<'_>,
    names: PointRect,
    (index, channel, centre_y): (usize, &ClipDopesheetChannel, f32),
    metrics: DopesheetMetrics,
) {
    let half_row = 0.5 * metrics.channel_height_points();
    let row = PointRect::new(names.x, centre_y - half_row, names.width, 2.0 * half_row);
    let press = MediaWidgetPress::ClipChannel { index };
    let control_id = press.control_id();
    let widget = widget_id_of(&control_id);
    let text_colour = if channel.selected { painter.theme.text } else { painter.theme.text_dimmed };

    painter.push_flat_box(row, channel_colour(channel, channel.selected));
    painter.push_text(
        &channel.name,
        PointRect::new(
            row.x + CHANNEL_PAD_POINTS,
            row.y,
            (row.width - LOCK_ICON_SIDE_POINTS - 2.0 * CHANNEL_PAD_POINTS).max(0.0),
            row.height,
        ),
        TextAlignment::Left,
        text_colour,
    );
    painter.push_icon(
        PointRect::new(
            row.max_x() - LOCK_ICON_SIDE_POINTS - CHANNEL_PAD_POINTS,
            centre_y - 0.5 * LOCK_ICON_SIDE_POINTS,
            LOCK_ICON_SIDE_POINTS,
            LOCK_ICON_SIDE_POINTS,
        ),
        if channel.locked { CHANNEL_LOCKED_ICON } else { CHANNEL_UNLOCKED_ICON },
        text_colour,
    );
    painter.push_hit(HitTarget {
        rect: row,
        widget,
        kind: WidgetKind::Button,
        action: HitAction::RunOperator { operation: PressedOperation::MediaWidget(press) },
        control_id,
        tooltip: Some(format!("{} · average error {:.2} px", channel.name, channel.average_error)),
        enabled: true,
        ..HitTarget::default()
    });
}

pub fn lay_out_clip_dopesheet(painter: &mut MediaPainter<'_>, area: PointRect, canvas: &ClipCanvas) {
    painter.push_flat_box(area, clip_back());

    if area.width <= 0.0 || area.height <= 0.0 {
        return;
    }

    let metrics = DopesheetMetrics::of(painter.theme.widget_unit_points);
    let names_width = CHANNEL_NAME_WIDTH_POINTS.min(0.4 * area.width);
    let names = PointRect::new(area.x, area.y, names_width, area.height);
    let rows = PointRect::new(area.x + names_width, area.y, area.width - names_width, area.height);
    let frame = DopesheetFrame::of(rows, &canvas.dopesheet);

    painter.push_clip(area);
    lay_out_coverage_bands(painter, &frame, &canvas.dopesheet);

    for (index, channel) in canvas.dopesheet.channels.iter().enumerate() {
        let centre_y = area.y + metrics.centre_y_points(index);

        if centre_y - metrics.channel_height_points() > area.max_y() {
            break;
        }

        lay_out_channel_row(painter, &frame, (channel, centre_y), metrics);
        lay_out_channel_name(painter, names, (index, channel, centre_y), metrics);
    }

    painter.pop_clip();
    paint_clip_time(painter, rows, canvas.dopesheet.frame_range, canvas.scene_clock);
}
