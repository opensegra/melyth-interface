use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_snapshot::{AnimationEditorsSnapshot, ChannelLine, DiamondKey, KeyHandle};
use crate::animation_editors::canvas_axes::CanvasAxes;
use crate::animation_editors::editor_colours::{
    interpolation_colour_of, key_border_colour, key_fill_of, key_scale_of, long_key_colour, long_key_selected_colour,
    row_background_of, selected_row_colour, with_alpha,
};
use crate::animation_editors::editor_geometry::{EditorGeometry, key_icon_side_points, plain_key_icon_side_points};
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
const EXTREME_ROW_POINTS: f32 = 0.5;
const EXTREME_ARROW_SLOPE: f32 = 0.7;
const EXTREME_ALPHA: f32 = 0.85;
const MIXED_EXTREME_ALPHA: f32 = 0.55;

fn inner_dot_radius_points(side_points: f32) -> f32 {
    let half_width = KEY_OUTLINE_BASE_POINTS + (side_points - KEY_OUTLINE_SIZE_ORIGIN_POINTS) * KEY_OUTLINE_SIZE_SLOPE;

    (half_width + KEY_LINE_FALLOFF_POINTS) * INNER_DOT_LINE_FACTOR
}

pub fn paint_row_band(painter: &mut EditorPainter<'_>, line: &ChannelLine, band: PointRect) {
    painter.push_flat_box(band, row_background_of(line));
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
        let marks = KeyRowMarks {
            interpolation: snapshot.display.show_interpolation,
            extremes: snapshot.display.show_extremes,
            editor: AnimationEditorKind::DopeSheet,
        };

        paint_key_row(painter, &line.keys, top + 0.5 * row_height, axes, marks);
    }

    painter.pop_clip();
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyRowMarks {
    pub interpolation: bool,
    pub extremes: bool,
    pub editor: AnimationEditorKind,
}

impl KeyRowMarks {
    pub fn key_side_points(self) -> f32 {
        match self.editor {
            AnimationEditorKind::NonlinearAnimation => plain_key_icon_side_points(),
            _ => key_icon_side_points(),
        }
    }
}

pub fn paint_key_row(
    painter: &mut EditorPainter<'_>,
    keys: &[DiamondKey],
    centre_y: f32,
    axes: &CanvasAxes,
    marks: KeyRowMarks,
) {
    let canvas = axes.plot;
    let side = marks.key_side_points();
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
        } else if marks.interpolation
            && let Some(colour) = interpolation_colour_of(key.interpolation)
        {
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

            let centre = RegionPoint { x: x.round(), y: centre_y.round() };

            paint_key_mark(painter, key, centre, marks);

            if marks.extremes && key.extreme.is_drawn() {
                paint_extreme(painter, key, centre, marks);
            }
        }
    }
}

fn half_width_at(handle: KeyHandle, half: f32, away: f32) -> f32 {
    let clamp_reach = DIAGONAL_SCALE * half;

    match handle {
        KeyHandle::AutoClamped | KeyHandle::Auto => (CIRCLE_SCALE_AREA * half * half - away * away).max(0.0).sqrt(),
        KeyHandle::Vector if away > clamp_reach => 0.0,
        KeyHandle::Vector => clamp_reach,
        KeyHandle::Aligned if away > clamp_reach => 0.0,
        KeyHandle::Aligned | KeyHandle::Free => (half - away).max(0.0),
    }
}

fn paint_extreme(painter: &mut EditorPainter<'_>, key: &DiamondKey, centre: RegionPoint, marks: KeyRowMarks) {
    let half = 0.5 * marks.key_side_points() * key_scale_of(key.kind);
    let shade = with_alpha(
        key_border_colour(marks.editor, key.selected),
        if key.extreme.mixed { MIXED_EXTREME_ALPHA } else { EXTREME_ALPHA },
    );
    let rows = (half / EXTREME_ROW_POINTS).ceil() as usize;

    for row in 0..rows {
        let away = (row as f32 + 0.5) * EXTREME_ROW_POINTS;
        let arrow = (away + KEY_LINE_FALLOFF_POINTS) / EXTREME_ARROW_SLOPE;
        let reach = half_width_at(key.handle, half, away).min(arrow);

        if reach <= 0.0 {
            break;
        }

        for (shown, top) in [
            (key.extreme.maximum, centre.y + away - 0.5 * EXTREME_ROW_POINTS),
            (key.extreme.minimum, centre.y - away - 0.5 * EXTREME_ROW_POINTS),
        ] {
            if shown {
                painter.push_flat_box(PointRect::new(centre.x - reach, top, 2.0 * reach, EXTREME_ROW_POINTS), shade);
            }
        }
    }
}

fn paint_key_mark(painter: &mut EditorPainter<'_>, key: &DiamondKey, centre: RegionPoint, marks: KeyRowMarks) {
    let border = key_border_colour(marks.editor, key.selected);
    let side = marks.key_side_points() * key_scale_of(key.kind);
    let half = 0.5 * side;
    let fill = key_fill_of(key.kind, key.selected);
    let inner = half - KEY_BORDER_POINTS * std::f32::consts::SQRT_2;
    let clamp_reach = DIAGONAL_SCALE * half;

    match key.handle {
        KeyHandle::AutoClamped => painter.push_disc(centre, CIRCLE_SCALE_AREA.sqrt() * half, fill, border),
        KeyHandle::Auto => {
            painter.push_disc(centre, CIRCLE_SCALE_AREA.sqrt() * half, fill, border);
            painter.push_disc(centre, inner_dot_radius_points(side), border, border);
        }
        KeyHandle::Vector => painter.push_square(centre, clamp_reach, fill, border),
        KeyHandle::Aligned => {
            painter.push_clipped_diamond(centre, half, clamp_reach, border);
            painter.push_clipped_diamond(centre, inner, clamp_reach, fill);
        }
        KeyHandle::Free => {
            painter.push_diamond(centre, half, border);
            painter.push_diamond(centre, inner, fill);
        }
    }
}
