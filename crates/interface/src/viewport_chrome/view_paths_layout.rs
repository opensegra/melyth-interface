use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::drawn_values::DrawnColour;
use melyth_foundation::interface_theme::view_theme;
use melyth_interface_draw::draw_list::{DrawItem, LineSegment, RoundedCorners, TextRun, TextStyle};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::viewport_chrome::chrome_canvas::ChromeCanvas;
use crate::viewport_chrome::chrome_colours::theme_rgba;
use crate::viewport_chrome::viewport_panels_snapshot::{ConstraintLineFacts, MotionPathFacts, ViewportPanelsSnapshot};

static CURRENT_FRAME: DrawnColour = DrawnColour::new("common.anim.playhead");
const CURRENT_DOT_POINTS: f32 = 8.0;
const KEY_DOT_POINTS: f32 = 7.0;
const STEP_DOT_POINTS: f32 = 3.0;
const FRAME_NUMBER_OFFSET_POINTS: f32 = 6.0;
const FRAME_NUMBER_POINTS: f32 = 9.0;
const CONSTRAINT_LINE_POINTS: f32 = 2.0;
const DASHED_LINE_POINTS: f32 = 1.0;
const DASH_POINTS: f32 = 4.0;

fn push_line(canvas: &mut ChromeCanvas<'_>, from: RegionPoint, to: RegionPoint, width_points: f32, colour: Rgba) {
    canvas.draw.push(DrawItem::Line(LineSegment { from, to, width_points, colour }));
}

fn push_dot(canvas: &mut ChromeCanvas<'_>, centre: RegionPoint, size_points: f32, colour: Rgba) {
    let rect = PointRect::new(centre.x - 0.5 * size_points, centre.y - 0.5 * size_points, size_points, size_points);

    canvas.push_fill(rect, 0.5 * size_points, RoundedCorners::ALL, colour);
}

fn point_of(pair: Option<(f32, f32)>) -> Option<RegionPoint> {
    pair.map(|(x, y)| RegionPoint { x, y })
}

fn lay_out_motion_path(canvas: &mut ChromeCanvas<'_>, path: &MotionPathFacts) {
    let dot_colour = path.colour.unwrap_or_else(|| theme_rgba(&view_theme::VERTEX));
    let current_colour = theme_rgba(&CURRENT_FRAME);
    let key_colour = theme_rgba(&view_theme::VERTEX_SELECTED);
    let number_colour = theme_rgba(&view_theme::TEXT_HIGHLIGHTED);
    let step = path.frame_step.max(1);

    if path.draws_lines {
        for (index, pair) in path.points.windows(2).enumerate() {
            let (Some(from), Some(to)) = (point_of(pair[0]), point_of(pair[1])) else { continue };

            let frame = path.start_frame + index as i64;
            let half = if frame < path.current_frame { &view_theme::BEFORE_FRAME } else { &view_theme::AFTER_FRAME };
            let line_colour = Rgba { alpha: 1.0, ..path.colour.unwrap_or_else(|| theme_rgba(half)) };

            push_line(canvas, from, to, path.line_thickness_points.max(1.0), line_colour);
        }
    }

    for (index, pixel) in path.points.iter().enumerate() {
        let Some(at) = point_of(*pixel) else { continue };

        let frame = path.start_frame + index as i64;
        let is_key = path.key_frames.contains(&frame);
        let on_step = (frame - path.start_frame) % step == 0;

        if frame == path.current_frame {
            push_dot(canvas, at, CURRENT_DOT_POINTS, current_colour);
        } else if is_key && path.shows_keyframe_highlight {
            push_dot(canvas, at, KEY_DOT_POINTS, key_colour);
        } else if on_step {
            push_dot(canvas, at, STEP_DOT_POINTS, dot_colour);
        }

        if (path.shows_frame_numbers && on_step) || (is_key && path.shows_keyframe_numbers) {
            canvas.draw.push(DrawItem::Text(TextRun {
                baseline_origin: RegionPoint {
                    x: at.x + FRAME_NUMBER_OFFSET_POINTS,
                    y: at.y - FRAME_NUMBER_OFFSET_POINTS + 0.5 * FRAME_NUMBER_POINTS,
                },
                text: frame.to_string(),
                size_points: FRAME_NUMBER_POINTS,
                colour: if is_key && path.shows_keyframe_numbers { key_colour } else { number_colour },
                clip: None,
                style: TextStyle::Plain,
            }));
        }
    }
}

fn lay_out_constraint_line(canvas: &mut ChromeCanvas<'_>, line: &ConstraintLineFacts) {
    let from = RegionPoint { x: line.from.0, y: line.from.1 };
    let to = RegionPoint { x: line.to.0, y: line.to.1 };

    if !line.dashed {
        push_line(canvas, from, to, CONSTRAINT_LINE_POINTS, line.colour);
        return;
    }

    let length = ((to.x - from.x).powi(2) + (to.y - from.y).powi(2)).sqrt();
    if length <= 0.0 {
        return;
    }

    let (along_x, along_y) = ((to.x - from.x) / length, (to.y - from.y) / length);
    let mut travelled = 0.0;

    while travelled < length {
        let end = (travelled + DASH_POINTS).min(length);
        let dash_from = RegionPoint { x: from.x + along_x * travelled, y: from.y + along_y * travelled };
        let dash_to = RegionPoint { x: from.x + along_x * end, y: from.y + along_y * end };

        push_line(canvas, dash_from, dash_to, DASHED_LINE_POINTS, line.colour);
        travelled += 2.0 * DASH_POINTS;
    }
}

pub fn lay_out_view_paths(canvas: &mut ChromeCanvas<'_>, panels: &ViewportPanelsSnapshot) {
    for line in panels.ghost_lines.iter() {
        canvas.draw.push(DrawItem::Line(line.clone()));
    }

    for path in &panels.motion_paths {
        lay_out_motion_path(canvas, path);
    }

    for line in &panels.constraint_lines {
        lay_out_constraint_line(canvas, line);
    }
}
