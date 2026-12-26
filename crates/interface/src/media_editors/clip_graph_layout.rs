use crate::hit_path::hit_list::{HitAction, HitTarget, WidgetKind};
use crate::layout::widget_identity::widget_id_of;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::media_editors::clip_canvas_snapshot::{
    ClipCanvas, ClipGraphCanvas, ClipGraphCurve, ClipGraphCurveKind, ClipGraphKnot,
};
use crate::media_editors::media_colours::{clip_back, clip_grid, rgba_of_hex};
use crate::media_editors::media_editor_operators::CLIP_GRAPH_KNOT_PREFIX;
use crate::media_editors::media_painter::MediaPainter;
use crate::media_editors::time_strip::paint_clip_time;

const GRID_STEPS: usize = 10;
const ACTIVE_LINE_WIDTH_POINTS: f32 = 2.0;
const IDLE_LINE_WIDTH_POINTS: f32 = 1.0;
const IDLE_CURVE_ALPHA: f32 = 0.5;
const SINGLE_POINT_SIDE_POINTS: f32 = 3.0;
const HANDLE_VERTEX_SIZE_POINTS: f32 = 5.0;
const KNOT_RADIUS_FRACTION: f32 = 0.7;
const KNOT_SEGMENTS: usize = 8;
const KNOT_HIT_SIDE_POINTS: f32 = 9.0;

fn curve_colour(kind: ClipGraphCurveKind) -> Rgba {
    match kind {
        ClipGraphCurveKind::SpeedX => rgba_of_hex(0xff33_52ff),
        ClipGraphCurveKind::SpeedY => rgba_of_hex(0x8bdc_00ff),
        ClipGraphCurveKind::ReprojectionError => rgba_of_hex(0x2890_ffff),
        ClipGraphCurveKind::FrameError => rgba_of_hex(0x0000_ffff),
    }
}

fn knot_colour(selected: bool) -> Rgba {
    if selected { rgba_of_hex(0xff85_00ff) } else { rgba_of_hex(0x0000_00ff) }
}

fn with_alpha(colour: Rgba, alpha: f32) -> Rgba {
    Rgba::new(colour.red, colour.green, colour.blue, alpha)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraphFrame {
    area: PointRect,
    frame_min: f32,
    frame_span: f32,
    value_min: f32,
    value_span: f32,
}

impl GraphFrame {
    pub fn of(area: PointRect, graph: &ClipGraphCanvas) -> GraphFrame {
        let frame_span = graph.frame_range[1] - graph.frame_range[0];
        let value_span = graph.value_range[1] - graph.value_range[0];

        GraphFrame {
            area,
            frame_min: graph.frame_range[0],
            frame_span: if frame_span.abs() < 1e-6 { 1.0 } else { frame_span },
            value_min: graph.value_range[0],
            value_span: if value_span.abs() < 1e-6 { 1.0 } else { value_span },
        }
    }

    pub fn point_of(&self, frame: f32, height: f32) -> RegionPoint {
        RegionPoint {
            x: self.area.x + (frame - self.frame_min) / self.frame_span * self.area.width,
            y: self.area.max_y() - (height - self.value_min) / self.value_span * self.area.height,
        }
    }

    pub fn position_at(&self, point: RegionPoint) -> [f32; 2] {
        let across = (point.x - self.area.x) / self.area.width.max(1.0);
        let up = (self.area.max_y() - point.y) / self.area.height.max(1.0);

        [self.frame_min + across * self.frame_span, self.value_min + up * self.value_span]
    }
}

fn lay_out_grid(painter: &mut MediaPainter<'_>, frame: &GraphFrame) {
    let colour = clip_grid();

    for step in 0..=GRID_STEPS {
        let along = step as f32 / GRID_STEPS as f32;
        let x = (frame.area.x + along * frame.area.width).round() + 0.5;
        let y = (frame.area.y + along * frame.area.height).round() + 0.5;

        painter.push_vertical_line(x, frame.area.y, frame.area.max_y(), 1.0, colour);
        painter.push_horizontal_line(y, frame.area.x, frame.area.max_x(), colour);
    }
}

fn lay_out_single_knot(painter: &mut MediaPainter<'_>, at: RegionPoint, colour: Rgba) {
    let half = 0.5 * SINGLE_POINT_SIDE_POINTS;

    painter.push_flat_box(
        PointRect::new(at.x - half, at.y - half, SINGLE_POINT_SIDE_POINTS, SINGLE_POINT_SIDE_POINTS),
        colour,
    );
}

fn lay_out_curve(painter: &mut MediaPainter<'_>, frame: &GraphFrame, curve: &ClipGraphCurve) {
    let base = curve_colour(curve.kind);
    let colour = if curve.active { with_alpha(base, 1.0) } else { with_alpha(base, IDLE_CURVE_ALPHA) };
    let width = if curve.active { ACTIVE_LINE_WIDTH_POINTS } else { IDLE_LINE_WIDTH_POINTS };
    let points: Vec<RegionPoint> = curve.knots.iter().map(|knot| frame.point_of(knot.frame, knot.value)).collect();

    if points.len() == 1 {
        lay_out_single_knot(painter, points[0], colour);
        return;
    }

    for pair in points.windows(2) {
        painter.push_line(pair[0], pair[1], width, colour);
    }
}

fn lay_out_knot_ring(painter: &mut MediaPainter<'_>, at: RegionPoint, radius_points: f32, colour: Rgba) {
    let step = std::f32::consts::TAU / KNOT_SEGMENTS as f32;
    let around = |segment: usize| {
        let angle = step * segment as f32;

        RegionPoint { x: at.x + radius_points * angle.cos(), y: at.y + radius_points * angle.sin() }
    };

    for segment in 0..KNOT_SEGMENTS {
        painter.push_line(around(segment), around(segment + 1), 1.0, colour);
    }
}

fn lay_out_knots(painter: &mut MediaPainter<'_>, frame: &GraphFrame, curve: &ClipGraphCurve) {
    if !curve.active || !matches!(curve.kind, ClipGraphCurveKind::SpeedX | ClipGraphCurveKind::SpeedY) {
        return;
    }

    let radius = KNOT_RADIUS_FRACTION * HANDLE_VERTEX_SIZE_POINTS;

    for knot in &curve.knots {
        let at = frame.point_of(knot.frame, knot.value);

        lay_out_knot_ring(painter, at, radius, knot_colour(knot.selected));
        push_knot_hit(painter, at, knot, &curve.track_name);
    }
}

fn push_knot_hit(painter: &mut MediaPainter<'_>, at: RegionPoint, knot: &ClipGraphKnot, track_name: &str) {
    let half = 0.5 * KNOT_HIT_SIDE_POINTS;
    let control_id = format!("{CLIP_GRAPH_KNOT_PREFIX}{}:{}", knot.frame, knot.value);
    let widget = widget_id_of(&control_id);

    painter.push_hit(HitTarget {
        rect: PointRect::new(at.x - half, at.y - half, KNOT_HIT_SIDE_POINTS, KNOT_HIT_SIDE_POINTS),
        widget,
        kind: WidgetKind::Button,
        action: HitAction::ShowTooltip,
        control_id,
        tooltip: Some(format!("{track_name} · frame {} · {:.2} px/frame", knot.frame, knot.value)),
        enabled: true,
        ..HitTarget::default()
    });
}

pub fn lay_out_clip_graph(painter: &mut MediaPainter<'_>, area: PointRect, canvas: &ClipCanvas) {
    painter.push_flat_box(area, clip_back());

    if area.width <= 0.0 || area.height <= 0.0 {
        return;
    }

    let frame = GraphFrame::of(area, &canvas.graph);

    painter.push_clip(area);
    lay_out_grid(painter, &frame);

    for curve in &canvas.graph.curves {
        lay_out_curve(painter, &frame, curve);
    }

    if canvas.graph.shows_knots {
        for curve in &canvas.graph.curves {
            lay_out_knots(painter, &frame, curve);
        }
    }

    painter.pop_clip();
    paint_clip_time(painter, area, canvas.graph.frame_range, canvas.scene_clock);
}
