use melyth_interface_draw::draw_list::{RoundBox, RoundedCorners};
use melyth_interface_draw::frame_ruler::frame_steps::major_step_frames;
use melyth_interface_draw::frame_ruler::playhead_measures::{
    PLAYHEAD_BOX_MARGIN_POINTS, PLAYHEAD_BOX_RADIUS_POINTS, PLAYHEAD_STALK_POINTS, PLAYHEAD_TEXT_DROP_FACTOR,
    playhead_box_height_points, playhead_box_width_points, playhead_stalk_shadow_width_points,
};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::animation_editors::animation_snapshot::FrameRange;
use crate::media_editors::clip_canvas_snapshot::ClipSceneClock;
use crate::media_editors::media_colours::{PLAYHEAD_SHADOW, playhead_colour, playhead_text, scrub_back, scrub_text};
use crate::media_editors::media_geometry::SCRUB_HEIGHT_POINTS;
use crate::media_editors::media_painter::MediaPainter;
use crate::region::frame_clock::FrameClock;
use crate::timeline::frame_view::{FrameView, visible_multiples};
use melyth_foundation::interface_theme::space_colours::SpaceKind;

pub const SMALLEST_GRID_GAP_POINTS: f32 = 45.0;
const RULER_BASELINE_BELOW_CENTRE_POINTS: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimeStrip {
    pub strip: PointRect,
    pub body: PointRect,
    pub frames: FrameView,
    pub clock: FrameClock,
    pub current_frame: f32,
    pub space: SpaceKind,
}

impl TimeStrip {
    pub fn major_step(&self, painter: &mut MediaPainter<'_>) -> i64 {
        let range = self.frames.range;
        let label_width = painter.ruler_label_width(&self.clock, [range.first, range.last]);
        let base = self.clock.frames_per_second.round().max(1.0) as i64;

        major_step_frames(base, self.frames.points_per_frame(), SMALLEST_GRID_GAP_POINTS.max(label_width))
    }
}

pub fn paint_clip_time(
    painter: &mut MediaPainter<'_>,
    body: PointRect,
    frames: [f32; 2],
    held: Option<ClipSceneClock>,
) {
    let [first, last] = frames;
    let Some(ClipSceneClock { clock, current_frame }) = held.filter(|_| last > first) else { return };

    let shown = TimeStrip {
        strip: PointRect::new(body.x, body.y, body.width, SCRUB_HEIGHT_POINTS.min(body.height)),
        body,
        frames: FrameView { range: FrameRange { first, last }, width_points: body.width },
        clock,
        current_frame,
        space: SpaceKind::Clip,
    };
    let major = shown.major_step(painter);

    painter.push_clip(body);
    paint_ruler(painter, &shown, major);
    paint_playhead(painter, &shown);
    painter.pop_clip();
}

pub fn paint_ruler(painter: &mut MediaPainter<'_>, shown: &TimeStrip, major: i64) {
    let strip = shown.strip;
    if strip.height <= 0.0 {
        return;
    }

    let baseline = strip.y + 0.5 * strip.height + RULER_BASELINE_BELOW_CENTRE_POINTS;

    painter.push_flat_box(strip, scrub_back());

    for multiple in visible_multiples(&shown.frames, major) {
        let frame = multiple * major;
        let label = shown.clock.ruler_label(frame, major);
        let width = painter.measure(&label);
        let x = strip.x + shown.frames.x_of_frame(frame as f32) - (0.5 * width).trunc();

        painter.push_text_at(label, RegionPoint { x, y: baseline }, scrub_text());
    }
}

pub fn paint_playhead(painter: &mut MediaPainter<'_>, shown: &TimeStrip) {
    let strip = shown.strip;
    let body = shown.body;
    let x = body.x + shown.frames.x_of_frame(shown.current_frame);
    let label = shown.clock.playhead_label(shown.current_frame);
    let text_width = painter.measure(&label);
    let box_width = playhead_box_width_points(text_width);
    if x + 0.5 * box_width < body.x || x - 0.5 * box_width > body.max_x() {
        return;
    }

    let stalk_x = x.floor() + 0.5;

    painter.push_vertical_line(
        stalk_x,
        strip.max_y(),
        body.max_y(),
        playhead_stalk_shadow_width_points(),
        PLAYHEAD_SHADOW,
    );
    painter.push_vertical_line(stalk_x, strip.max_y(), body.max_y(), PLAYHEAD_STALK_POINTS, playhead_colour());
    painter.push_round_box(RoundBox {
        rect: PointRect::new(
            x - 0.5 * box_width,
            strip.y + PLAYHEAD_BOX_MARGIN_POINTS,
            box_width + 1.0,
            playhead_box_height_points(strip.height),
        ),
        radius_points: PLAYHEAD_BOX_RADIUS_POINTS,
        corners: RoundedCorners::ALL,
        fill_top: playhead_colour(),
        fill_bottom: playhead_colour(),
        outline: PLAYHEAD_SHADOW,
        emboss: None,
    });

    let baseline = strip.y + 0.5 * strip.height + PLAYHEAD_TEXT_DROP_FACTOR * painter.text_size();

    painter.push_text_at(label, RegionPoint { x: x - 0.5 * text_width, y: baseline }, playhead_text(shown.space));
}
