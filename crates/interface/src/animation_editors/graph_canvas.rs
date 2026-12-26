use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::drawn_values::DrawnNumber;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_snapshot::{
    AnimationEditorsSnapshot, CurveKeyPoint, CurveLine, CurvePart, DisplayFacts, FrameRange, KeyframeInterpolation,
};
use crate::animation_editors::canvas_axes::CanvasAxes;
use crate::animation_editors::editor_colours::{
    CURVE_DEFAULT, LOCAL_VIEW_TEXT, TRANSPARENT, baked_end_colour, cursor_line_colour, handle_vertex_colour,
    handle_vertex_selected_colour, key_handle_colour_of, vertex_active_colour, vertex_colour, vertex_selected_colour,
    with_alpha,
};
use crate::animation_editors::editor_geometry::EditorGeometry;
use crate::animation_editors::editor_painter::EditorPainter;

const CURVE_WIDTH_POINTS: f32 = 1.0;
const SELECTED_CURVE_WIDTH_POINTS: f32 = 1.5;
const FALLBACK_VERTEX_POINTS: f32 = 6.0;
const FALLBACK_HANDLE_VERTEX_POINTS: f32 = 5.0;
const HANDLE_ARM_POINTS: f32 = 1.0;
const GHOST_ALPHA: f32 = 0.4;
const CROSS_REACH: f32 = 0.7;
const CROSS_WIDTH_POINTS: f32 = 1.0;
const MUTED_DASH_SAMPLES: usize = 2;

fn vertex_half_points() -> f32 {
    static HELD: DrawnNumber = DrawnNumber::new("graph_editor.vertex_size", FALLBACK_VERTEX_POINTS);

    0.5 * HELD.drawn()
}

fn handle_radius_points() -> f32 {
    static HELD: DrawnNumber = DrawnNumber::new("common.curves.handle_vertex_size", FALLBACK_HANDLE_VERTEX_POINTS);

    0.5 * HELD.drawn()
}

pub fn sample_frame(sampled: FrameRange, count: usize, sample: usize) -> f32 {
    if count < 2 {
        return sampled.first;
    }

    sampled.first + sampled.span() * sample as f32 / (count - 1) as f32
}

const LOCAL_VIEW_NAME: &str = "Local View";
const LOCAL_VIEW_MARGIN_POINTS: f32 = 25.0;

pub fn handles_shown(curve: &CurveLine, point: &CurveKeyPoint, display: &DisplayFacts) -> bool {
    display.show_handles
        && curve.selected
        && point.interpolation == KeyframeInterpolation::Bezier
        && (!display.only_selected_key_handles || point.any_part_selected())
}

pub fn lay_out_graph(
    painter: &mut EditorPainter<'_>,
    geometry: &EditorGeometry,
    editor: AnimationEditorKind,
    snapshot: &AnimationEditorsSnapshot,
    axes: &CanvasAxes,
) {
    let plot = geometry.plot;
    let display = &snapshot.display;

    painter.push_clip(plot);
    for ghost in &snapshot.ghosts {
        let colour = with_alpha(ghost.colour.unwrap_or(CURVE_DEFAULT), GHOST_ALPHA);
        let stroke = SampleStroke { key_span: None, colour, width_points: CURVE_WIDTH_POINTS, dashed: false };

        paint_samples(painter, axes, &ghost.samples, ghost.sampled, &stroke);
    }

    for curve in snapshot.curves.iter().filter(|curve| !curve.hidden && !curve.selected) {
        paint_curve(painter, axes, curve, display);
    }

    for curve in snapshot.curves.iter().filter(|curve| !curve.hidden && curve.selected) {
        paint_curve(painter, axes, curve, display);
    }

    if editor == AnimationEditorKind::Graph && display.show_cursor {
        let y = axes.y_of_value(snapshot.cursor_value).floor() + 0.5;
        painter.push_horizontal_line(y, plot.x, plot.max_x(), 1.0, cursor_line_colour());
    }

    painter.pop_clip();
}

pub fn lay_out_local_view_name(painter: &mut EditorPainter<'_>, geometry: &EditorGeometry) {
    let baseline_origin =
        RegionPoint { x: geometry.plot.x + LOCAL_VIEW_MARGIN_POINTS, y: geometry.plot.y + LOCAL_VIEW_MARGIN_POINTS };

    painter.push_text_at(LOCAL_VIEW_NAME.to_owned(), baseline_origin, LOCAL_VIEW_TEXT);
}

#[derive(Clone, Copy)]
struct SampleStroke {
    key_span: Option<(f32, f32)>,
    colour: Rgba,
    width_points: f32,
    dashed: bool,
}

fn paint_samples(
    painter: &mut EditorPainter<'_>,
    axes: &CanvasAxes,
    samples: &[f32],
    sampled: FrameRange,
    stroke: &SampleStroke,
) {
    let SampleStroke { key_span, colour, width_points, dashed } = *stroke;
    let count = samples.len();
    let mut previous: Option<RegionPoint> = None;

    for (sample, shown_value) in samples.iter().enumerate() {
        let frame = sample_frame(sampled, count, sample);
        if key_span.is_some_and(|(first, last)| frame < first || frame > last) {
            previous = None;
            continue;
        }

        let point = RegionPoint { x: axes.x_of_frame(frame), y: axes.y_of_value(*shown_value) };

        if let Some(from) = previous
            && (!dashed || (sample / MUTED_DASH_SAMPLES).is_multiple_of(2))
        {
            painter.push_line(from, point, width_points, colour);
        }

        previous = Some(point);
    }
}

fn paint_baked_ends(painter: &mut EditorPainter<'_>, axes: &CanvasAxes, curve: &CurveLine) {
    let Some(ends) = curve.baked_ends.filter(|_| curve.points.is_empty()) else { return };

    let reach = 2.0 * CROSS_REACH * vertex_half_points();
    let colour = baked_end_colour(curve.selected);

    for [frame, height] in ends {
        let (x, y) = (axes.x_of_frame(frame), axes.y_of_value(height));

        for slope in [-reach, reach] {
            painter.push_line(
                RegionPoint { x: x - reach, y: y - slope },
                RegionPoint { x: x + reach, y: y + slope },
                CROSS_WIDTH_POINTS,
                colour,
            );
        }
    }
}

fn paint_curve(painter: &mut EditorPainter<'_>, axes: &CanvasAxes, curve: &CurveLine, display: &DisplayFacts) {
    let base = curve.colour.unwrap_or(CURVE_DEFAULT);
    let colour = if curve.selected { base } else { with_alpha(base, display.unselected_opacity) };
    let width = if curve.selected { SELECTED_CURVE_WIDTH_POINTS } else { CURVE_WIDTH_POINTS };
    let key_span = match (display.show_extrapolation, curve.points.first(), curve.points.last()) {
        (false, Some(first), Some(last)) => Some((first.frame, last.frame)),
        _ => None,
    };

    let stroke = SampleStroke { key_span, colour, width_points: width, dashed: curve.muted };

    paint_samples(painter, axes, &curve.samples, curve.sampled, &stroke);
    if !curve.keys_editable(display.only_selected_curve_keyframes) {
        return;
    }

    paint_baked_ends(painter, axes, curve);

    let plot = axes.plot;
    let vertex_half = vertex_half_points();
    let handle_radius = handle_radius_points();
    let active_key = curve.active_key();

    for (index, point) in curve.points.iter().enumerate() {
        let active = active_key == Some(index);
        let centre = RegionPoint { x: axes.x_of_frame(point.frame), y: axes.y_of_value(point.key_value) };

        if handles_shown(curve, point, display) {
            for (part, handle) in
                [(CurvePart::LeftHandle, point.left_handle), (CurvePart::RightHandle, point.right_handle)]
            {
                let [frame, shown_value] = point.position_of(part);
                let end = RegionPoint { x: axes.x_of_frame(frame), y: axes.y_of_value(shown_value) };
                let picked = point.part_selected(part);

                painter.push_line(centre, end, HANDLE_ARM_POINTS, key_handle_colour_of(handle, picked));

                let fill = match (picked, active) {
                    (true, true) => vertex_active_colour(),
                    (true, false) => handle_vertex_selected_colour(),
                    (false, _) => handle_vertex_colour(),
                };

                painter.push_disc(end, handle_radius, fill, TRANSPARENT);
            }
        }
        if centre.x < plot.x - vertex_half || centre.x > plot.max_x() + vertex_half {
            continue;
        }

        let fill = match (point.selected, active) {
            (true, true) => vertex_active_colour(),
            (true, false) => vertex_selected_colour(),
            (false, _) => vertex_colour(),
        };
        let rect = PointRect::new(centre.x - vertex_half, centre.y - vertex_half, 2.0 * vertex_half, 2.0 * vertex_half);

        painter.push_outlined_box(rect, vertex_half, fill, TRANSPARENT);
    }
}
