use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_foundation::interface_theme::space_colours::SpaceKind;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::media_editors::clip_frame_strip::{ClipFrameKind, ClipFrameStrip};
use crate::media_editors::media_colours::{playhead_colour, playhead_text, rgba_of_hex};
use crate::media_editors::media_painter::MediaPainter;

const STRIP_HEIGHT_POINTS: f32 = 8.0;
const TRACK_HEIGHT_POINTS: f32 = 4.0;
const LABEL_PAD_POINTS: f32 = 3.0;
const KEYFRAME_LINE_POINTS: f32 = 2.0;
const STRIP_BACK: Rgba = rgba_of_hex(0x8080_ff40);
const HELD_FRAME: Rgba = rgba_of_hex(0x8080_0060);
const KEYED_FRAME: Rgba = rgba_of_hex(0xffff_00c4);
const TRACKED_FRAME: Rgba = rgba_of_hex(0xffff_0060);
const UNSOLVED_FRAME: Rgba = rgba_of_hex(0xff00_0060);
const SOLVER_KEYFRAME: Rgba = rgba_of_hex(0xafff_00ff);

pub fn paint_frame_strip(painter: &mut MediaPainter<'_>, area: PointRect, strip: &ClipFrameStrip) {
    let scale = reference_scale_roots().ui_scale_factor;
    let points_per_frame = strip.points_per_frame(area);
    let strip_height = STRIP_HEIGHT_POINTS * scale;
    let box_over = |[first, last]: [i32; 2], height: f32| {
        let left = strip.x_of(area, first);

        PointRect::new(left, area.max_y() - height, strip.x_of(area, last + 1) - left, height)
    };

    painter.push_flat_box(PointRect::new(area.x, area.max_y() - strip_height, area.width, strip_height), STRIP_BACK);

    for span in &strip.spans {
        let (height, colour) = match span.kind {
            ClipFrameKind::Held => (TRACK_HEIGHT_POINTS, HELD_FRAME),
            ClipFrameKind::Keyed => (TRACK_HEIGHT_POINTS, KEYED_FRAME),
            ClipFrameKind::Tracked => (TRACK_HEIGHT_POINTS, TRACKED_FRAME),
            ClipFrameKind::Unsolved => (STRIP_HEIGHT_POINTS, UNSOLVED_FRAME),
        };

        painter.push_flat_box(box_over([span.first, span.last], height * scale), colour);
    }

    let shown = box_over([strip.current_frame; 2], strip_height);

    painter.push_flat_box(PointRect::new(shown.x, shown.y, shown.width.ceil(), shown.height), playhead_colour());

    for keyframe in strip.solver_keyframes.into_iter().flatten() {
        let x = strip.x_of(area, keyframe) + 0.5 * points_per_frame;

        painter.push_vertical_line(x, shown.y, area.max_y(), KEYFRAME_LINE_POINTS, SOLVER_KEYFRAME);
    }

    let label = strip.current_frame.to_string();
    let width = painter.measure(&label);
    let height = painter.line_height();
    let centre = shown.x + 0.5 * points_per_frame;
    let left =
        (centre - 0.5 * width).clamp(area.x + LABEL_PAD_POINTS, (area.max_x() - width).max(area.x + LABEL_PAD_POINTS));

    painter.push_flat_box(
        PointRect::new(left - LABEL_PAD_POINTS, shown.y - height, width + 2.0 * LABEL_PAD_POINTS, height),
        playhead_colour(),
    );
    painter.push_text_at(label, RegionPoint { x: left, y: shown.y - LABEL_PAD_POINTS }, playhead_text(SpaceKind::Clip));
}
