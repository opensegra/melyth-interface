use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::{DrawItem, LineSegment, RoundedCorners};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::viewport_chrome::chrome_canvas::ChromeCanvas;
use crate::viewport_chrome::chrome_colours::overlay_colour;
use crate::viewport_chrome::viewport_guides_snapshot::{
    CursorFacts, FirstPersonFacts, HelplineFacts, HelplineShape, NdofGuideFacts, QuadFacts,
};
use melyth_actions::render_viewport_tools::first_person_navigation::FirstPersonMode;

const ARROW_OFFSET_POINTS: f32 = 5.0;
const ARROW_LENGTH_POINTS: f32 = 10.0;
const ARROW_HEAD_POINTS: f32 = 5.0;
const ARROW_POINTS: f32 = 2.0;
const ARROW_BACKGROUND_POINTS: f32 = 4.0;
const HELPLINE_DASH: DashStyle = DashStyle { dash_points: 4.0, width_points: 0.5 };
const HELPLINE_SHIFT_POINTS: f32 = 1.0;
const HELPLINE_SHADOW: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.5);
const GUIDE_WHITE: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0);
const CROSS_INNER_PIXELS: f32 = 14.0;
const CROSS_OUTER_PIXELS: f32 = 24.0;
const BRACKET_PIXELS: f32 = 5.0;
const NDOF_DOT_PIXELS: f32 = 7.0;
const NDOF_BLUE: Rgba = Rgba::new(0.0, 108.0 / 255.0, 1.0, 1.0);
const NDOF_AXIS_ALPHA: f32 = 0.5;
const NDOF_RING_ALPHA: f32 = 0.25;
const NDOF_FADE_STEPS: usize = 8;
const QUAD_SEPARATOR_POINTS: f32 = 1.0;
const QUAD_SEPARATOR: Rgba = Rgba::new(0.08, 0.08, 0.08, 1.0);
pub const QUAD_HANDLE_POINTS: f32 = 12.0;
pub const QUAD_HANDLE_CONTROL_ID: &str = "viewport.quad.centre";

fn with_alpha(colour: Rgba, alpha: f32) -> Rgba {
    Rgba::new(colour.red, colour.green, colour.blue, alpha)
}

fn push_line(canvas: &mut ChromeCanvas<'_>, from: RegionPoint, to: RegionPoint, width_points: f32, colour: Rgba) {
    canvas.draw.push(DrawItem::Line(LineSegment { from, to, width_points, colour }));
}

fn shifted(point: RegionPoint, by: f32) -> RegionPoint {
    RegionPoint { x: point.x + by, y: point.y + by }
}

fn along(from: RegionPoint, direction: (f32, f32), distance: f32) -> RegionPoint {
    RegionPoint { x: from.x + direction.0 * distance, y: from.y + direction.1 * distance }
}

fn normalized(x: f32, y: f32) -> (f32, f32) {
    let length = x.hypot(y);

    if length > 0.0 { (x / length, y / length) } else { (0.0, 0.0) }
}

fn arrow_strokes(pointer: RegionPoint, direction: (f32, f32)) -> [(RegionPoint, RegionPoint); 3] {
    let tip_distance = ARROW_OFFSET_POINTS + ARROW_LENGTH_POINTS;
    let tip = along(pointer, direction, tip_distance);
    let head_base = along(pointer, direction, tip_distance - ARROW_HEAD_POINTS);
    let across = (-direction.1 * ARROW_HEAD_POINTS, direction.0 * ARROW_HEAD_POINTS);

    [
        (along(pointer, direction, ARROW_OFFSET_POINTS), tip),
        (RegionPoint { x: head_base.x + across.0, y: head_base.y + across.1 }, tip),
        (RegionPoint { x: head_base.x - across.0, y: head_base.y - across.1 }, tip),
    ]
}

fn push_arrow(
    canvas: &mut ChromeCanvas<'_>,
    pointer: RegionPoint,
    direction: (f32, f32),
    colour: Rgba,
    shadow_shift: f32,
) {
    let strokes = arrow_strokes(pointer, direction);

    for (from, to) in strokes {
        push_line(
            canvas,
            shifted(from, shadow_shift),
            shifted(to, shadow_shift),
            ARROW_BACKGROUND_POINTS,
            HELPLINE_SHADOW,
        );
    }

    for (from, to) in strokes {
        push_line(canvas, from, to, ARROW_POINTS, colour);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DashStyle {
    pub dash_points: f32,
    pub width_points: f32,
}

pub fn push_dashed(canvas: &mut ChromeCanvas<'_>, from: RegionPoint, to: RegionPoint, colour: Rgba, style: DashStyle) {
    let length = (to.x - from.x).hypot(to.y - from.y);
    let direction = normalized(to.x - from.x, to.y - from.y);
    let mut start = 0.0;

    while start < length {
        let end = (start + style.dash_points).min(length);

        push_line(canvas, along(from, direction, start), along(from, direction, end), style.width_points, colour);
        start += 2.0 * style.dash_points;
    }
}

fn arrow_directions(helpline: &HelplineFacts) -> Vec<(f32, f32)> {
    let radial = normalized(helpline.pointer.x - helpline.centre.x, helpline.pointer.y - helpline.centre.y);
    let axis = normalized(helpline.axis_direction.0, helpline.axis_direction.1);

    match helpline.shape {
        HelplineShape::Angle => vec![(-radial.1, radial.0), (radial.1, -radial.0)],
        HelplineShape::Spring => vec![radial, (-radial.0, -radial.1)],
        HelplineShape::AxisArrows if axis != (0.0, 0.0) => vec![axis, (-axis.0, -axis.1)],
        HelplineShape::Move
        | HelplineShape::AxisArrows
        | HelplineShape::Trackball
        | HelplineShape::ErrorDash
        | HelplineShape::Error => Vec::new(),
    }
}

pub fn lay_out_helpline(canvas: &mut ChromeCanvas<'_>, helpline: &HelplineFacts) {
    if helpline.shape.draws_dashed_line() {
        push_dashed(canvas, helpline.centre, helpline.pointer, HELPLINE_SHADOW, HELPLINE_DASH);
        push_dashed(
            canvas,
            shifted(helpline.centre, -HELPLINE_SHIFT_POINTS),
            shifted(helpline.pointer, -HELPLINE_SHIFT_POINTS),
            GUIDE_WHITE,
            HELPLINE_DASH,
        );
    }
    if helpline.shape == HelplineShape::Trackball {
        let colours = helpline.arrow_colours.unwrap_or([GUIDE_WHITE, GUIDE_WHITE]);
        let directions =
            [((1.0, 0.0), colours[0]), ((-1.0, 0.0), colours[0]), ((0.0, -1.0), colours[1]), ((0.0, 1.0), colours[1])];

        for (direction, colour) in directions {
            push_arrow(canvas, helpline.pointer, direction, colour, HELPLINE_SHIFT_POINTS);
        }
    }

    for direction in arrow_directions(helpline) {
        push_arrow(canvas, helpline.pointer, direction, GUIDE_WHITE, 0.0);
    }
}

pub fn lay_out_first_person(canvas: &mut ChromeCanvas<'_>, status: &FirstPersonFacts, pixels_per_point: f32) {
    let width = status.high.x - status.low.x;
    let height = status.high.y - status.low.y;
    let scale = pixels_per_point.max(1.0);

    match status.mode {
        FirstPersonMode::Walk => {
            let centre = RegionPoint { x: status.low.x + 0.5 * width, y: status.low.y + 0.5 * height };
            let (inner, outer) = (CROSS_INNER_PIXELS / scale, CROSS_OUTER_PIXELS / scale);

            for direction in [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)] {
                push_line(
                    canvas,
                    along(centre, direction, inner),
                    along(centre, direction, outer),
                    1.0,
                    overlay_colour(),
                );
            }
        }
        FirstPersonMode::Fly => {
            let arm = BRACKET_PIXELS / scale;
            let left = status.low.x + 0.45 * width;
            let right = status.low.x + 0.55 * width;
            let top = status.low.y + 0.45 * height;
            let bottom = status.low.y + 0.55 * height;

            for (x, y, step_x, step_y) in
                [(left, bottom, arm, -arm), (right, top, -arm, arm), (left, top, arm, arm), (right, bottom, -arm, -arm)]
            {
                let corner = RegionPoint { x, y };

                push_line(canvas, RegionPoint { x, y: y + step_y }, corner, 1.0, overlay_colour());
                push_line(canvas, corner, RegionPoint { x: x + step_x, y }, 1.0, overlay_colour());
            }
        }
    }
}

fn push_dot(canvas: &mut ChromeCanvas<'_>, centre: RegionPoint, size_points: f32, colour: Rgba) {
    let rect = PointRect::new(centre.x - 0.5 * size_points, centre.y - 0.5 * size_points, size_points, size_points);

    canvas.push_fill(rect, 0.5 * size_points, RoundedCorners::ALL, colour);
}

pub fn lay_out_ndof_guide(canvas: &mut ChromeCanvas<'_>, guide: &NdofGuideFacts, pixels_per_point: f32) {
    let dot = NDOF_DOT_PIXELS / pixels_per_point.max(1.0);

    if let Some(axis) = &guide.axis {
        for end in &axis.ends {
            for step in 0..NDOF_FADE_STEPS {
                let low = step as f32 / NDOF_FADE_STEPS as f32;
                let high = (step + 1) as f32 / NDOF_FADE_STEPS as f32;
                let point_at = |share: f32| RegionPoint {
                    x: axis.centre.x + (end.x - axis.centre.x) * share,
                    y: axis.centre.y + (end.y - axis.centre.y) * share,
                };

                push_line(
                    canvas,
                    point_at(low),
                    point_at(high),
                    1.0,
                    with_alpha(NDOF_BLUE, NDOF_AXIS_ALPHA * (1.0 - low)),
                );
            }
        }

        for (index, from) in axis.ring.iter().enumerate() {
            if let Some(to) = axis.ring.get((index + 1) % axis.ring.len()) {
                push_line(canvas, *from, *to, 1.0, with_alpha(NDOF_BLUE, NDOF_RING_ALPHA));
            }
        }

        push_dot(canvas, axis.centre, dot, NDOF_BLUE);
    }
    if let Some(centre) = guide.centre {
        push_dot(canvas, centre, dot, NDOF_BLUE);
    }
}

const CURSOR_SEGMENTS: usize = 12;
const CURSOR_RADIUS_POINTS: f32 = 10.0;
const CURSOR_LINE_POINTS: f32 = 1.0;
const CURSOR_RED: Rgba = Rgba::new(1.0, 0.0, 0.0, 1.0);

pub fn lay_out_cursor(canvas: &mut ChromeCanvas<'_>, cursor: &CursorFacts) {
    let point_at = |step: usize| {
        let angle = step as f32 * std::f32::consts::TAU / CURSOR_SEGMENTS as f32;

        along(cursor.centre, (angle.cos(), -angle.sin()), CURSOR_RADIUS_POINTS)
    };

    for step in 0..CURSOR_SEGMENTS {
        let colour = if step % 2 == 0 { GUIDE_WHITE } else { CURSOR_RED };

        push_line(canvas, point_at(step), point_at(step + 1), CURSOR_LINE_POINTS, colour);
    }

    for stroke in &cursor.strokes {
        push_line(canvas, stroke.from, stroke.to, CURSOR_LINE_POINTS, stroke.colour);
    }
}

const CIRCLE_SEGMENTS: usize = 64;

pub fn lay_out_proportional_circle(canvas: &mut ChromeCanvas<'_>, centre: RegionPoint, radius_points: f32) {
    let point_at = |step: usize, radius: f32| {
        let angle = step as f32 * std::f32::consts::TAU / CIRCLE_SEGMENTS as f32;

        RegionPoint { x: centre.x + radius * angle.cos(), y: centre.y + radius * angle.sin() }
    };

    for (radius, colour) in [(radius_points + HELPLINE_SHIFT_POINTS, HELPLINE_SHADOW), (radius_points, GUIDE_WHITE)] {
        for step in 0..CIRCLE_SEGMENTS {
            push_line(canvas, point_at(step, radius), point_at(step + 1, radius), 1.0, colour);
        }
    }
}

pub fn quad_centre_of(quad: &QuadFacts, area: PointRect) -> RegionPoint {
    RegionPoint {
        x: (area.x + area.width * quad.width_share).round(),
        y: (area.y + area.height * (1.0 - quad.height_share_from_bottom)).round(),
    }
}

pub fn quad_handle_rect(quad: &QuadFacts, area: PointRect) -> PointRect {
    let centre = quad_centre_of(quad, area);

    PointRect::new(
        centre.x - 0.5 * QUAD_HANDLE_POINTS,
        centre.y - 0.5 * QUAD_HANDLE_POINTS,
        QUAD_HANDLE_POINTS,
        QUAD_HANDLE_POINTS,
    )
}

pub fn lay_out_quad_separators(canvas: &mut ChromeCanvas<'_>, quad: &QuadFacts, area: PointRect) {
    let centre = quad_centre_of(quad, area);

    push_line(
        canvas,
        RegionPoint { x: centre.x, y: area.y },
        RegionPoint { x: centre.x, y: area.max_y() },
        QUAD_SEPARATOR_POINTS,
        QUAD_SEPARATOR,
    );
    push_line(
        canvas,
        RegionPoint { x: area.x, y: centre.y },
        RegionPoint { x: area.x + area.width, y: centre.y },
        QUAD_SEPARATOR_POINTS,
        QUAD_SEPARATOR,
    );
}
