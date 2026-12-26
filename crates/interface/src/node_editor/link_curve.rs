use melyth_action_values::node_editor::node_link_curve::NodeLinkCurve;
use melyth_action_values::screen_rect::ScreenPoint;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::node_editor::node_editor_colours::{
    WIRE_INVALID, WIRE_MUTED, WIRE_SELECTED, edge_select, faded, mixed, socket_colour, wire_plain_colour,
    wire_shadow_colour,
};
use crate::node_editor::node_editor_snapshot::DrawnLink;
use crate::node_editor::node_metrics::NodeMetrics;
use crate::node_editor::node_painter::NodePainter;

pub const LINK_SEGMENTS: usize = NodeLinkCurve::RESOLUTION;
const LINK_WIDTH_POINTS: f32 = 2.5;
const FIELD_WIDTH_FACTOR: f32 = 0.7;
const DASH_LENGTH_PIXELS: f32 = 10.0;
const DASH_DRAWN_SHARE: f32 = 0.75;
const DASH_GAP_OPACITY: f32 = 0.5;
const SHADOW_WIDTH_POINTS: f32 = 2.0;
const SMALLEST_DASH_STEP_POINTS: f32 = 0.25;

fn screen_point_of(point: RegionPoint) -> ScreenPoint {
    ScreenPoint::new(f64::from(point.x), f64::from(point.y))
}

fn along_segment(pair: &[RegionPoint], t: f32) -> RegionPoint {
    RegionPoint { x: pair[0].x + (pair[1].x - pair[0].x) * t, y: pair[0].y + (pair[1].y - pair[0].y) * t }
}

pub fn link_points(start: RegionPoint, end: RegionPoint) -> [RegionPoint; LINK_SEGMENTS + 1] {
    let handle = NodeLinkCurve::control_points(screen_point_of(start), screen_point_of(end));

    std::array::from_fn(|step| {
        let sampled = NodeLinkCurve::point_at(&handle, step as f64 / LINK_SEGMENTS as f64);

        RegionPoint { x: sampled.x as f32, y: sampled.y as f32 }
    })
}

pub struct LinkLook {
    pub start_colour: Rgba,
    pub end_colour: Rgba,
    pub width_points: f32,
    pub dash_length_points: f32,
    pub dash_gap_opacity: f32,
}

pub fn link_look(
    link: &DrawnLink,
    zoom: f32,
    shows_wire_colours: bool,
    on_selected_node: bool,
    metrics: NodeMetrics,
) -> LinkLook {
    let plain = |colour: Rgba| (colour, colour);
    let (start_colour, end_colour) = if !link.valid {
        plain(WIRE_INVALID)
    } else if link.muted {
        plain(WIRE_MUTED)
    } else if link.highlighted {
        plain(WIRE_SELECTED)
    } else if shows_wire_colours {
        (socket_colour(&link.from_type), socket_colour(&link.to_type))
    } else {
        plain(wire_plain_colour())
    };
    let (start_colour, end_colour) = if on_selected_node {
        (mixed(start_colour, edge_select(), edge_select().alpha), mixed(end_colour, edge_select(), edge_select().alpha))
    } else {
        (start_colour, end_colour)
    };
    let width_points = LINK_WIDTH_POINTS * zoom.max(1.0) * if link.field { FIELD_WIDTH_FACTOR } else { 1.0 };
    let dash_length_points = if link.field { DASH_LENGTH_PIXELS * metrics.pixel_points() } else { 0.0 };

    LinkLook {
        start_colour,
        end_colour,
        width_points,
        dash_length_points,
        dash_gap_opacity: if link.field { DASH_GAP_OPACITY } else { 1.0 },
    }
}

impl NodePainter<'_> {
    pub fn paint_link(&mut self, start: RegionPoint, end: RegionPoint, look: &LinkLook) {
        let points = link_points(start, end);

        for pair in points.windows(2) {
            self.push_line(pair[0], pair[1], look.width_points + SHADOW_WIDTH_POINTS, wire_shadow_colour());
        }

        if look.dash_length_points <= 0.0 {
            for (index, pair) in points.windows(2).enumerate() {
                let middle = (index as f32 + 0.5) / LINK_SEGMENTS as f32;

                self.push_line(pair[0], pair[1], look.width_points, mixed(look.start_colour, look.end_colour, middle));
            }

            return;
        }

        let lengths: Vec<f32> =
            points.windows(2).map(|pair| (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y)).collect();
        let total: f32 = lengths.iter().sum();
        let period = look.dash_length_points;
        let mut walked = 0.0_f32;

        for (pair, length) in points.windows(2).zip(&lengths) {
            let mut along = 0.0_f32;

            while along < *length {
                let phase = (walked + along) % period;
                let drawn = phase < DASH_DRAWN_SHARE * period;
                let boundary = if drawn { DASH_DRAWN_SHARE * period - phase } else { period - phase };
                let step = boundary.max(SMALLEST_DASH_STEP_POINTS).min(length - along);
                let from = along_segment(pair, along / length);
                let to = along_segment(pair, ((along + step) / length).min(1.0));
                let middle = (walked + along + 0.5 * step) / total.max(f32::EPSILON);
                let colour = mixed(look.start_colour, look.end_colour, middle);

                self.push_line(
                    from,
                    to,
                    look.width_points,
                    if drawn { colour } else { faded(colour, look.dash_gap_opacity) },
                );
                along += step;
            }

            walked += length;
        }
    }
}
