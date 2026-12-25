use melyth_interface_draw::draw_list::{DrawItem, LineSegment, RoundedCorners, TextRun};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_foundation::interface_draw_list::rgba::Rgba;

use crate::viewport_chrome::chrome_canvas::ChromeCanvas;
use crate::viewport_chrome::chrome_colours::rgba_from_hex;
use crate::viewport_chrome::viewport_panels_snapshot::{ConstraintLineFacts, MotionPathFacts, ViewportPanelsSnapshot};

const RECEDED_ALPHA: f32 = 0.45;
const OVERLAY_TEXT_ALPHA: f32 = 0.9;
const CURRENT_FRAME_COLOUR: Rgba = rgba_from_hex(0x5399_2eff);
const KEYFRAME_COLOUR: Rgba = rgba_from_hex(0xffbe_33ff);
const CURRENT_DOT_POINTS: f32 = 8.0;
const KEY_DOT_POINTS: f32 = 7.0;
const STEP_DOT_POINTS: f32 = 3.0;
const FRAME_NUMBER_OFFSET_POINTS: f32 = 6.0;
const FRAME_NUMBER_POINTS: f32 = 9.0;
const CONSTRAINT_LINE_POINTS: f32 = 2.0;
const DASHED_LINE_POINTS: f32 = 1.0;
const DASH_POINTS: f32 = 4.0;

fn with_alpha(colour: Rgba, alpha: f32) -> Rgba {
    Rgba::new(colour.red, colour.green, colour.blue, alpha)
}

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
    let base = path.colour.unwrap_or(Rgba::grey(1.0));
    let step = path.frame_step.max(1);

    if path.draws_lines {
        for (index, pair) in path.points.windows(2).enumerate() {
            let (Some(from), Some(to)) = (point_of(pair[0]), point_of(pair[1])) else { continue };

            let frame = path.start_frame + index as i64;
            let alpha = if frame < path.current_frame { RECEDED_ALPHA } else { OVERLAY_TEXT_ALPHA };

            push_line(canvas, from, to, path.line_thickness_points.max(1.0), with_alpha(base, alpha));
        }
    }

    for (index, pixel) in path.points.iter().enumerate() {
        let Some(at) = point_of(*pixel) else { continue };

        let frame = path.start_frame + index as i64;
        let is_key = path.key_frames.contains(&frame);
        let on_step = (frame - path.start_frame) % step == 0;

        if frame == path.current_frame {
            push_dot(canvas, at, CURRENT_DOT_POINTS, CURRENT_FRAME_COLOUR);
        } else if is_key && path.shows_keyframe_highlight {
            push_dot(canvas, at, KEY_DOT_POINTS, KEYFRAME_COLOUR);
        } else if on_step {
            push_dot(canvas, at, STEP_DOT_POINTS, base);
        }

        if (path.shows_frame_numbers && on_step) || (is_key && path.shows_keyframe_numbers) {
            canvas.draw.push(DrawItem::Text(TextRun {
                baseline_origin: RegionPoint {
                    x: at.x + FRAME_NUMBER_OFFSET_POINTS,
                    y: at.y - FRAME_NUMBER_OFFSET_POINTS + 0.5 * FRAME_NUMBER_POINTS,
                },
                text: frame.to_string(),
                size_points: FRAME_NUMBER_POINTS,
                colour: if is_key { KEYFRAME_COLOUR } else { base },
                clip: None,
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
