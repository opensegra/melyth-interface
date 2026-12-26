use crate::animation_editors::editor_colours::outside_scene_strip_colour;
use crate::region::frame_clock::FrameClock;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::{RoundBox, RoundedCorners};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::timeline::cache_strip_layout::paint_cache_strips;
use crate::timeline::frame_view::{FrameView, visible_multiples};
use crate::timeline::timeline_colours::{
    MINOR_GRID, OUTSIDE_RANGE, PLAYHEAD_SHADOW, RANGE_EDGE, frame_area_back, key_fill_colour, major_grid,
    outside_preview_colour, playhead_colour, playhead_text, scrub_back, scrub_text, selected_key_fill_colour,
};
use crate::timeline::timeline_geometry::{
    HEADER_HEIGHT_POINTS, KEY_SIDE_POINTS, RULER_BASELINE_BELOW_CENTRE_POINTS, SMALLEST_GRID_GAP_POINTS,
    TimelineGeometry,
};
use crate::timeline::timeline_marker_layout::lay_out_timeline_markers;
use crate::timeline::timeline_operators::{KEY_ICON, SELECTED_KEY_ICON};
use crate::timeline::timeline_painter::TimelinePainter;
use crate::timeline::timeline_snapshot::TimelineSnapshot;
use melyth_interface_draw::frame_ruler::frame_steps::{major_step_frames, minor_step_frames};
use melyth_interface_draw::frame_ruler::playhead_measures::{
    PLAYHEAD_BOX_MARGIN_POINTS, PLAYHEAD_BOX_RADIUS_POINTS, PLAYHEAD_STALK_POINTS, PLAYHEAD_TEXT_DROP_FACTOR,
    PLAYHEAD_TIP_OVERLAP_POINTS, playhead_box_height_points, playhead_box_width_points,
    playhead_stalk_shadow_width_points, playhead_tip_rows,
};

const MINOR_GAP_DIVISOR: f32 = 5.0;
const SHORTEST_STALKED_REGION_HEADERS: f32 = 1.1;

pub struct FrameGridSteps {
    pub major: i64,
    pub minor: Option<i64>,
}

pub fn grid_steps_of(
    painter: &mut TimelinePainter<'_>,
    snapshot: &TimelineSnapshot,
    view: &FrameView,
) -> FrameGridSteps {
    let label_width = painter.ruler_label_width(&snapshot.clock, [view.range.first, view.range.last]);
    let smallest_gap = SMALLEST_GRID_GAP_POINTS.max(label_width);
    let base = snapshot.frames_per_second.round().max(1.0) as i64;
    let points_per_frame = view.points_per_frame();
    let major = major_step_frames(base, points_per_frame, smallest_gap);
    let minor = minor_step_frames(major)
        .filter(|minor| points_per_frame * (*minor as f32) > SMALLEST_GRID_GAP_POINTS / MINOR_GAP_DIVISOR);

    FrameGridSteps { major, minor }
}

pub fn lay_out_frame_area(
    painter: &mut TimelinePainter<'_>,
    geometry: &TimelineGeometry,
    snapshot: &TimelineSnapshot,
    view: &FrameView,
) {
    let area = geometry.frame_area;
    if area.width <= 0.0 || area.height <= 0.0 {
        return;
    }

    let steps = grid_steps_of(painter, snapshot, view);

    painter.push_flat_box(area, frame_area_back());
    painter.push_clip(area);
    paint_range_shading(painter, geometry, snapshot, view);
    paint_scene_strip_range(painter, geometry, snapshot, view);
    paint_grid(painter, geometry, view, &steps);
    paint_ruler(painter, geometry, &snapshot.clock, view, &steps);
    paint_cache_strips(painter, geometry, snapshot, view);
    paint_keys(painter, geometry, snapshot, view);
    lay_out_timeline_markers(painter, geometry, snapshot, view);
    paint_playhead(painter, geometry, snapshot, view);
    painter.pop_clip();
}

fn paint_range_shading(
    painter: &mut TimelinePainter<'_>,
    geometry: &TimelineGeometry,
    snapshot: &TimelineSnapshot,
    view: &FrameView,
) {
    let area = geometry.frame_area;
    let top = geometry.scrub_strip.max_y();
    let height = (area.max_y() - top).max(0.0);
    let start_x = view.x_of_frame(snapshot.frame_start as f32).clamp(0.0, area.width);
    let end_x = view.x_of_frame(snapshot.frame_end as f32).clamp(0.0, area.width);
    let shade = if snapshot.use_preview_range { outside_preview_colour() } else { OUTSIDE_RANGE };

    if snapshot.frame_start >= snapshot.frame_end {
        painter.push_flat_box(PointRect::new(area.x, top, area.width, height), shade);
        return;
    }

    painter.push_flat_box(PointRect::new(area.x, top, start_x, height), shade);
    painter.push_flat_box(PointRect::new(area.x + end_x, top, area.width - end_x, height), shade);

    if !snapshot.use_preview_range {
        painter.push_vertical_line(area.x + start_x + 0.5, top, area.max_y(), 1.0, RANGE_EDGE);
        painter.push_vertical_line(area.x + end_x + 0.5, top, area.max_y(), 1.0, RANGE_EDGE);
    }
}

fn paint_scene_strip_range(
    painter: &mut TimelinePainter<'_>,
    geometry: &TimelineGeometry,
    snapshot: &TimelineSnapshot,
    view: &FrameView,
) {
    let shown = snapshot.shows_overlays && snapshot.shows_scene_strip_range;
    let Some([first, last]) = snapshot.scene_strip_range.filter(|_| shown) else { return };

    let area = geometry.frame_area;
    let top = geometry.scrub_strip.max_y();
    let height = (area.max_y() - top).max(0.0);
    let start_x = view.x_of_frame(first).clamp(0.0, area.width);
    let end_x = view.x_of_frame(last).clamp(0.0, area.width);
    let shade = outside_scene_strip_colour();

    painter.push_flat_box(PointRect::new(area.x, top, start_x, height), shade);
    painter.push_flat_box(PointRect::new(area.x + end_x, top, area.width - end_x, height), shade);
}

fn paint_grid_lines(
    painter: &mut TimelinePainter<'_>,
    geometry: &TimelineGeometry,
    view: &FrameView,
    step: i64,
    skip_every: Option<i64>,
    colour: Rgba,
) {
    let area = geometry.frame_area;
    let top = geometry.scrub_strip.max_y();

    for multiple in visible_multiples(view, step) {
        if skip_every.is_some_and(|every| every > 0 && multiple % every == 0) {
            continue;
        }

        let x = area.x + view.x_of_frame((multiple * step) as f32).floor() + 0.5;

        painter.push_vertical_line(x, top, area.max_y(), 1.0, colour);
    }
}

fn paint_grid(
    painter: &mut TimelinePainter<'_>,
    geometry: &TimelineGeometry,
    view: &FrameView,
    steps: &FrameGridSteps,
) {
    if let Some(minor) = steps.minor {
        paint_grid_lines(painter, geometry, view, minor, Some(steps.major / minor.max(1)), MINOR_GRID);
    }

    paint_grid_lines(painter, geometry, view, steps.major, None, major_grid());
}

fn paint_ruler(
    painter: &mut TimelinePainter<'_>,
    geometry: &TimelineGeometry,
    clock: &FrameClock,
    view: &FrameView,
    steps: &FrameGridSteps,
) {
    let strip = geometry.scrub_strip;
    if strip.height <= 0.0 {
        return;
    }

    let baseline = strip.y + 0.5 * strip.height + RULER_BASELINE_BELOW_CENTRE_POINTS;

    painter.push_flat_box(strip, scrub_back());

    for multiple in visible_multiples(view, steps.major) {
        let frame = multiple * steps.major;
        let label = clock.ruler_label(frame, steps.major);
        let width = painter.measure(&label);
        let x = strip.x + view.x_of_frame(frame as f32) - (0.5 * width).trunc();

        painter.push_text_at(label, RegionPoint { x, y: baseline }, scrub_text());
    }
}

fn paint_keys(
    painter: &mut TimelinePainter<'_>,
    geometry: &TimelineGeometry,
    snapshot: &TimelineSnapshot,
    view: &FrameView,
) {
    let area = geometry.frame_area;
    let centre_y = geometry.key_row_centre_y;
    if centre_y - 0.5 * KEY_SIDE_POINTS > area.max_y() {
        return;
    }

    for selected_pass in [false, true] {
        for key in snapshot.key_frames.iter().filter(|key| key.selected == selected_pass) {
            let x = area.x + view.x_of_frame(key.frame);
            if x < -KEY_SIDE_POINTS || x > area.max_x() + KEY_SIDE_POINTS {
                continue;
            }

            let rect = PointRect::new(
                (x - 0.5 * KEY_SIDE_POINTS).round(),
                (centre_y - 0.5 * KEY_SIDE_POINTS).round(),
                KEY_SIDE_POINTS,
                KEY_SIDE_POINTS,
            );
            let (icon, tint) = if key.selected {
                (SELECTED_KEY_ICON, selected_key_fill_colour())
            } else {
                (KEY_ICON, key_fill_colour())
            };

            painter.push_icon(rect, icon, tint);
        }
    }
}

fn paint_playhead(
    painter: &mut TimelinePainter<'_>,
    geometry: &TimelineGeometry,
    snapshot: &TimelineSnapshot,
    view: &FrameView,
) {
    let area = geometry.frame_area;
    let strip = geometry.scrub_strip;
    let x = area.x + view.x_of_frame(snapshot.current_frame);
    let label = snapshot.clock.playhead_label(snapshot.current_frame);
    let text_width = painter.measure(&label);
    let box_width = playhead_box_width_points(text_width);
    if x + 0.5 * box_width < area.x || x - 0.5 * box_width > area.max_x() {
        return;
    }

    let stalk_x = x.floor() + 0.5;
    let shows_stalk = area.height >= SHORTEST_STALKED_REGION_HEADERS * HEADER_HEIGHT_POINTS;

    if shows_stalk {
        let shadow_width = playhead_stalk_shadow_width_points();

        painter.push_vertical_line(stalk_x, strip.max_y(), area.max_y(), shadow_width, PLAYHEAD_SHADOW);
        painter.push_vertical_line(stalk_x, strip.max_y(), area.max_y(), PLAYHEAD_STALK_POINTS, playhead_colour());
    }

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

    painter.push_text_at(label, RegionPoint { x: x - 0.5 * text_width, y: baseline }, playhead_text());

    if shows_stalk {
        let tip_base_y = strip.max_y() - PLAYHEAD_TIP_OVERLAP_POINTS;

        for row in playhead_tip_rows() {
            let y = tip_base_y + row.above_base_points;

            painter.push_line(
                RegionPoint { x: stalk_x - row.half_width_points, y },
                RegionPoint { x: stalk_x + row.half_width_points, y },
                1.0,
                playhead_colour(),
            );
        }
    }
}
