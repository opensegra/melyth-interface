use melyth_interface_draw::draw_list::{RoundBox, RoundedCorners};
use melyth_interface_draw::frame_ruler::frame_steps::{major_step_frames, minor_step_frames};
use melyth_interface_draw::frame_ruler::playhead_measures::{
    PLAYHEAD_BOX_MARGIN_POINTS, PLAYHEAD_BOX_RADIUS_POINTS, PLAYHEAD_STALK_POINTS, PLAYHEAD_TEXT_DROP_FACTOR,
    playhead_box_height_points, playhead_box_width_points, playhead_stalk_shadow_width_points,
};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_snapshot::AnimationEditorsSnapshot;
use crate::animation_editors::canvas_axes::CanvasAxes;
use crate::animation_editors::editor_colours::{
    MARKER_TEXT, OUTSIDE_RANGE, PLAYHEAD_SHADOW, canvas_back, grid_of, marker_colour, marker_selected_colour,
    minor_grid_of, outside_preview_colour, outside_scene_strip_colour, playhead_colour, playhead_text, scrub_back,
    scrub_text,
};
use crate::animation_editors::editor_geometry::{
    EditorGeometry, RULER_BASELINE_BELOW_CENTRE_POINTS, SMALLEST_GRID_GAP_POINTS, SMALLEST_VALUE_GAP_POINTS,
    marker_name_offset_points,
};
use crate::animation_editors::editor_painter::EditorPainter;
use crate::animation_editors::grid_steps::{value_label, value_step};
use crate::region::frame_clock::FrameClock;
use melyth_action_values::sequencer::strip::effect::TextAlignment;

const MINOR_GAP_DIVISOR: f32 = 5.0;
const VALUE_LABEL_INSET_POINTS: f32 = 4.0;
const VALUE_LABEL_HEIGHT_POINTS: f32 = 14.0;
const MARKER_LINE_POINTS: f32 = 1.0;

const LARGEST_GRID_LINES: i64 = 2000;

pub enum XSteps {
    Frames { major: i64, minor: Option<i64> },
    Values { step: f32 },
}

pub fn x_steps_of(
    painter: &mut EditorPainter<'_>,
    editor: AnimationEditorKind,
    snapshot: &AnimationEditorsSnapshot,
    axes: &CanvasAxes,
) -> XSteps {
    let points_per_frame = axes.points_per_frame();
    if editor == AnimationEditorKind::Drivers {
        return XSteps::Values { step: value_step(points_per_frame, SMALLEST_GRID_GAP_POINTS) };
    }

    let label_width = painter.ruler_label_width(&snapshot.display.clock, [axes.frames.first, axes.frames.last]);
    let smallest_gap = SMALLEST_GRID_GAP_POINTS.max(label_width);
    let base = snapshot.frames_per_second.round().max(1.0) as i64;
    let major = major_step_frames(base, points_per_frame, smallest_gap);
    let minor = minor_step_frames(major)
        .filter(|minor| points_per_frame * (*minor as f32) > SMALLEST_GRID_GAP_POINTS / MINOR_GAP_DIVISOR);

    XSteps::Frames { major, minor }
}

fn visible_multiples(first: f32, last: f32, step: f32) -> std::ops::RangeInclusive<i64> {
    let step = if step > 0.0 { step } else { 1.0 };
    let low = (first / step).ceil() as i64;
    let high = ((last / step).floor() as i64).min(low + LARGEST_GRID_LINES);

    low..=high
}

pub fn lay_out_backdrop(
    painter: &mut EditorPainter<'_>,
    geometry: &EditorGeometry,
    editor: AnimationEditorKind,
    snapshot: &AnimationEditorsSnapshot,
    axes: &CanvasAxes,
    steps: &XSteps,
) {
    let canvas = geometry.canvas;
    let back = canvas_back(editor);

    painter.push_flat_box(canvas, back);
    if editor.scrubs_frames() {
        paint_range_shading(painter, geometry, snapshot, axes);
    }
    if snapshot.header.shows_overlays && snapshot.header.shows_scene_strip_range {
        paint_scene_strip_range(painter, geometry, snapshot.scene_strip_range, axes);
    }

    paint_vertical_grid(painter, geometry, editor, axes, steps);

    if editor.uses_values() {
        paint_value_grid(painter, geometry, editor, axes);
    }
}

fn paint_range_shading(
    painter: &mut EditorPainter<'_>,
    geometry: &EditorGeometry,
    snapshot: &AnimationEditorsSnapshot,
    axes: &CanvasAxes,
) {
    let canvas = geometry.canvas;
    let top = geometry.scrub_strip.max_y();
    let height = (canvas.max_y() - top).max(0.0);
    let start_x = axes.x_of_frame(snapshot.frame_start as f32).clamp(canvas.x, canvas.max_x());
    let end_x = axes.x_of_frame(snapshot.frame_end as f32).clamp(canvas.x, canvas.max_x());
    let shade = if snapshot.use_preview_range { outside_preview_colour() } else { OUTSIDE_RANGE };

    if snapshot.frame_start >= snapshot.frame_end {
        painter.push_flat_box(PointRect::new(canvas.x, top, canvas.width, height), shade);
        return;
    }

    painter.push_flat_box(PointRect::new(canvas.x, top, start_x - canvas.x, height), shade);
    painter.push_flat_box(PointRect::new(end_x, top, canvas.max_x() - end_x, height), shade);
}

fn paint_scene_strip_range(
    painter: &mut EditorPainter<'_>,
    geometry: &EditorGeometry,
    range: Option<[f32; 2]>,
    axes: &CanvasAxes,
) {
    let Some([first, last]) = range else { return };

    let canvas = geometry.canvas;
    let top = geometry.scrub_strip.max_y();
    let height = (canvas.max_y() - top).max(0.0);
    let start_x = axes.x_of_frame(first).clamp(canvas.x, canvas.max_x());
    let end_x = axes.x_of_frame(last).clamp(canvas.x, canvas.max_x());
    let shade = outside_scene_strip_colour();

    painter.push_flat_box(PointRect::new(canvas.x, top, start_x - canvas.x, height), shade);
    painter.push_flat_box(PointRect::new(end_x, top, canvas.max_x() - end_x, height), shade);
}

fn paint_vertical_grid(
    painter: &mut EditorPainter<'_>,
    geometry: &EditorGeometry,
    editor: AnimationEditorKind,
    axes: &CanvasAxes,
    steps: &XSteps,
) {
    let major_grid = grid_of(editor);
    let minor_grid = minor_grid_of(editor);
    let top = geometry.scrub_strip.max_y();
    let bottom = geometry.canvas.max_y();

    match *steps {
        XSteps::Frames { major, minor } => {
            if let Some(minor) = minor {
                let every = major / minor.max(1);
                for multiple in visible_multiples(axes.frames.first, axes.frames.last, minor as f32) {
                    if every > 0 && multiple % every == 0 {
                        continue;
                    }

                    let x = axes.x_of_frame((multiple * minor) as f32).floor() + 0.5;

                    painter.push_vertical_line(x, top, bottom, 1.0, minor_grid);
                }
            }

            for multiple in visible_multiples(axes.frames.first, axes.frames.last, major as f32) {
                let x = axes.x_of_frame((multiple * major) as f32).floor() + 0.5;
                painter.push_vertical_line(x, top, bottom, 1.0, major_grid);
            }
        }
        XSteps::Values { step } => {
            for multiple in visible_multiples(axes.frames.first, axes.frames.last, step) {
                let x = axes.x_of_frame(multiple as f32 * step).floor() + 0.5;
                painter.push_vertical_line(x, top, bottom, 1.0, major_grid);
            }
        }
    }
}

fn paint_value_grid(
    painter: &mut EditorPainter<'_>,
    geometry: &EditorGeometry,
    editor: AnimationEditorKind,
    axes: &CanvasAxes,
) {
    let plot = geometry.plot;
    let step = value_step(axes.points_per_value(), SMALLEST_VALUE_GAP_POINTS);

    for multiple in visible_multiples(axes.values.bottom, axes.values.top, step) {
        let shown_value = multiple as f32 * step;
        let y = axes.y_of_value(shown_value).floor() + 0.5;

        painter.push_horizontal_line(y, plot.x, plot.max_x(), 1.0, grid_of(editor));

        let label_rect = PointRect::new(
            plot.x + VALUE_LABEL_INSET_POINTS,
            y - VALUE_LABEL_HEIGHT_POINTS,
            80.0,
            VALUE_LABEL_HEIGHT_POINTS,
        );

        painter.push_text(&value_label(shown_value, step), label_rect, TextAlignment::Left, scrub_text());
    }
}

pub fn lay_out_ruler(
    painter: &mut EditorPainter<'_>,
    geometry: &EditorGeometry,
    clock: &FrameClock,
    axes: &CanvasAxes,
    steps: &XSteps,
) {
    let strip = geometry.scrub_strip;
    if strip.height <= 0.0 {
        return;
    }

    let baseline = strip.y + 0.5 * strip.height + RULER_BASELINE_BELOW_CENTRE_POINTS;

    painter.push_flat_box(strip, scrub_back());

    let labels: Vec<(f32, String)> = match *steps {
        XSteps::Frames { major, .. } => visible_multiples(axes.frames.first, axes.frames.last, major as f32)
            .map(|multiple| ((multiple * major) as f32, clock.ruler_label(multiple * major, major)))
            .collect(),
        XSteps::Values { step } => visible_multiples(axes.frames.first, axes.frames.last, step)
            .map(|multiple| (multiple as f32 * step, value_label(multiple as f32 * step, step)))
            .collect(),
    };

    for (at, label) in labels {
        let width = painter.measure(&label);
        let x = axes.x_of_frame(at) - (0.5 * width).trunc();

        painter.push_text_at(label, RegionPoint { x, y: baseline }, scrub_text());
    }
}

pub fn lay_out_markers(
    painter: &mut EditorPainter<'_>,
    geometry: &EditorGeometry,
    snapshot: &AnimationEditorsSnapshot,
    axes: &CanvasAxes,
) {
    let Some(band) = geometry.marker_band else { return };
    if band.height <= 0.0 {
        return;
    }

    painter.push_flat_box(band, scrub_back());

    for marker in &snapshot.markers {
        let x = axes.x_of_frame(marker.frame as f32).floor() + 0.5;
        if x < band.x || x > band.max_x() {
            continue;
        }

        let colour = if marker.selected { marker_selected_colour() } else { marker_colour() };

        painter.push_vertical_line(x, geometry.scrub_strip.max_y(), band.max_y(), MARKER_LINE_POINTS, colour);

        let text_rect = PointRect::new(x + marker_name_offset_points(), band.y, 120.0, band.height);

        painter.push_clipped_text(
            &marker.name,
            text_rect,
            if marker.selected { marker_selected_colour() } else { MARKER_TEXT },
        );
    }
}

pub fn lay_out_playhead(
    painter: &mut EditorPainter<'_>,
    editor: AnimationEditorKind,
    geometry: &EditorGeometry,
    snapshot: &AnimationEditorsSnapshot,
    axes: &CanvasAxes,
) {
    let canvas = geometry.canvas;
    let strip = geometry.scrub_strip;
    let x = axes.x_of_frame(snapshot.current_frame);
    let label = snapshot.display.clock.playhead_label(snapshot.current_frame);
    let text_width = painter.measure(&label);
    let box_width = playhead_box_width_points(text_width);
    if x + 0.5 * box_width < canvas.x || x - 0.5 * box_width > canvas.max_x() {
        return;
    }

    let stalk_x = x.floor() + 0.5;
    let shadow_width = playhead_stalk_shadow_width_points();

    painter.push_vertical_line(stalk_x, strip.max_y(), canvas.max_y(), shadow_width, PLAYHEAD_SHADOW);
    painter.push_vertical_line(stalk_x, strip.max_y(), canvas.max_y(), PLAYHEAD_STALK_POINTS, playhead_colour());

    let box_rect = PointRect::new(
        x - 0.5 * box_width,
        strip.y + PLAYHEAD_BOX_MARGIN_POINTS,
        box_width + 1.0,
        playhead_box_height_points(strip.height),
    );

    painter.push_round_box(RoundBox {
        rect: box_rect,
        radius_points: PLAYHEAD_BOX_RADIUS_POINTS,
        corners: RoundedCorners::ALL,
        fill_top: playhead_colour(),
        fill_bottom: playhead_colour(),
        outline: PLAYHEAD_SHADOW,
        emboss: None,
    });

    let baseline = strip.y + 0.5 * strip.height + PLAYHEAD_TEXT_DROP_FACTOR * painter.text_size();

    painter.push_text_at(label, RegionPoint { x: x - 0.5 * text_width, y: baseline }, playhead_text(editor));
}
