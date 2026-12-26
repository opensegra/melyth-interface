use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::animation_editors::animation_snapshot::{AnimationEditorsSnapshot, ChannelLine, DiamondKey, KeyHandle};
use crate::animation_editors::canvas_axes::CanvasAxes;
use crate::animation_editors::editor_colours::{
    interpolation_colour_of, key_border_colour, key_fill_of, key_scale_of, long_key_colour, long_key_selected_colour,
    row_background_of, selected_row_colour,
};
use crate::animation_editors::editor_geometry::{EditorGeometry, key_icon_side_points};
use crate::animation_editors::editor_painter::EditorPainter;

const KEY_BORDER_POINTS: f32 = 1.0;
const LONG_KEY_HEIGHT_FACTOR: f32 = 0.4;
const INTERPOLATION_HEIGHT_FACTOR: f32 = 0.2;
const CIRCLE_SCALE_AREA: f32 = 2.0 / std::f32::consts::PI;
const DIAGONAL_SCALE: f32 = std::f32::consts::FRAC_1_SQRT_2;
const KEY_OUTLINE_BASE_POINTS: f32 = 0.06;
const KEY_OUTLINE_SIZE_SLOPE: f32 = 0.04;
const KEY_OUTLINE_SIZE_ORIGIN_POINTS: f32 = 10.0;
const KEY_LINE_FALLOFF_POINTS: f32 = 1.0;
const INNER_DOT_LINE_FACTOR: f32 = 1.6;

fn inner_dot_radius_points(side_points: f32) -> f32 {
    let half_width = KEY_OUTLINE_BASE_POINTS + (side_points - KEY_OUTLINE_SIZE_ORIGIN_POINTS) * KEY_OUTLINE_SIZE_SLOPE;

    (half_width + KEY_LINE_FALLOFF_POINTS) * INNER_DOT_LINE_FACTOR
}

pub fn paint_row_band(painter: &mut EditorPainter<'_>, line: &ChannelLine, band: PointRect) {
    painter.push_flat_box(band, row_background_of(line.kind, line.expanded));
    if line.selected {
        painter.push_flat_box(band, selected_row_colour());
    }
}

pub fn lay_out_dope_sheet(
    painter: &mut EditorPainter<'_>,
    geometry: &EditorGeometry,
    snapshot: &AnimationEditorsSnapshot,
    axes: &CanvasAxes,
    scroll_points: f32,
) {
    let canvas = geometry.canvas;
    let rows_clip = PointRect::new(canvas.x, geometry.rows.y, canvas.width, geometry.rows.height);

    painter.push_clip(rows_clip);
    for index in geometry.visible_rows(snapshot.channels.len(), scroll_points) {
        let line = &snapshot.channels[index];
        let top = geometry.row_top(index, scroll_points);
        let row_height = geometry.row_height_points;

        paint_row_band(painter, line, PointRect::new(canvas.x, top, canvas.width, row_height));
        paint_key_row(painter, &line.keys, top + 0.5 * row_height, axes, snapshot.display.show_interpolation);
    }

    painter.pop_clip();
}

pub fn paint_key_row(
    painter: &mut EditorPainter<'_>,
    keys: &[DiamondKey],
    centre_y: f32,
    axes: &CanvasAxes,
    show_interpolation: bool,
) {
    let canvas = axes.plot;
    let side = key_icon_side_points();
    let reach = side;

    for (position, key) in keys.iter().enumerate() {
        let Some(next) = keys.get(position + 1) else { break };

        let x = axes.x_of_frame(key.frame);
        let next_x = axes.x_of_frame(next.frame);
        if next_x < canvas.x - reach || x > canvas.max_x() + reach {
            continue;
        }
        if key.holds_to_next {
            let height = LONG_KEY_HEIGHT_FACTOR * side;
            let colour = if key.selected && next.selected { long_key_selected_colour() } else { long_key_colour() };

            painter.push_flat_box(PointRect::new(x, centre_y - 0.5 * height, next_x - x, height), colour);
        } else if show_interpolation && let Some(colour) = interpolation_colour_of(key.interpolation) {
            let height = INTERPOLATION_HEIGHT_FACTOR * side;
            painter.push_flat_box(PointRect::new(x, centre_y - 0.5 * height, next_x - x, height), colour);
        }
    }

    for selected_pass in [false, true] {
        for key in keys.iter().filter(|key| key.selected == selected_pass) {
            let x = axes.x_of_frame(key.frame);
            if x < canvas.x - reach || x > canvas.max_x() + reach {
                continue;
            }

            paint_key_mark(painter, key, RegionPoint { x: x.round(), y: centre_y.round() });
        }
    }
}

fn paint_key_mark(painter: &mut EditorPainter<'_>, key: &DiamondKey, centre: RegionPoint) {
    let side = key_icon_side_points() * key_scale_of(key.kind);
    let half = 0.5 * side;
    let fill = key_fill_of(key.kind, key.selected);
    let inner = half - KEY_BORDER_POINTS * std::f32::consts::SQRT_2;
    let clamp_reach = DIAGONAL_SCALE * half;

    match key.handle {
        KeyHandle::AutoClamped => painter.push_disc(centre, CIRCLE_SCALE_AREA.sqrt() * half, fill, key_border_colour()),
        KeyHandle::Auto => {
            painter.push_disc(centre, CIRCLE_SCALE_AREA.sqrt() * half, fill, key_border_colour());
            painter.push_disc(centre, inner_dot_radius_points(side), key_border_colour(), key_border_colour());
        }
        KeyHandle::Vector => painter.push_square(centre, clamp_reach, fill, key_border_colour()),
        KeyHandle::Aligned => {
            painter.push_clipped_diamond(centre, half, clamp_reach, key_border_colour());
            painter.push_clipped_diamond(centre, inner, clamp_reach, fill);
        }
        KeyHandle::Free => {
            painter.push_diamond(centre, half, key_border_colour());
            painter.push_diamond(centre, inner, fill);
        }
    }
}
