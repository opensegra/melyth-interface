use crate::hit_path::hit_list::{HitAction, HitTarget, WidgetKind};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::header_strip::arrives_tooltip;
use crate::layout::widget_identity::widget_id_of;
use crate::media_editors::media_widget_press::MediaWidgetPress;
use crate::panels::row_look::RowLook;
use crate::timeline::frame_view::FrameView;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::{RoundBox, RoundedCorners};
use melyth_interface_draw::frame_ruler::frame_steps::{major_step_frames, minor_step_frames};
use melyth_interface_draw::frame_ruler::playhead_measures::{
    PLAYHEAD_BOX_MARGIN_POINTS, PLAYHEAD_BOX_RADIUS_POINTS, PLAYHEAD_STALK_POINTS, PLAYHEAD_TEXT_DROP_FACTOR,
    playhead_box_height_points, playhead_box_width_points, playhead_stalk_shadow_width_points,
};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::layout::layout_leaf::LeafNeighbours;
use crate::media_editors::cache_marks::{CacheMarks, FrameSpan};
use crate::media_editors::media_area_settings::TimelineOverlays;
use crate::media_editors::media_colours::{
    COMPOSED_CACHE, COMPOSED_CACHE_BACK, DISABLED_ALPHA, MINOR_GRID, MUTED_TEXT_ALPHA, OUTSIDE_RANGE, PLAYHEAD_SHADOW,
    PLAYHEAD_TEXT, SOURCE_CACHE, SOURCE_CACHE_BACK, STRIP_TEXT, STRIP_TEXT_IDLE, STRIP_TEXT_MUTED, active_strip,
    channel_back, channel_text, faded, lifted, major_grid, outside_preview_colour, playhead_colour, region_edge,
    row_alternate, scrub_back, scrub_text, selected_strip, sequencer_back, strip_colour_of,
};
use crate::media_editors::media_editor_operators::{
    CHANNEL_LOCKED_ICON, CHANNEL_MUTED_ICON, CHANNEL_UNLOCKED_ICON, CHANNEL_UNMUTED_ICON, STRIP_LOCKED_ICON,
};
use crate::media_editors::media_editor_snapshot::{
    FrameTiming, STRIP_TEXT_SEPARATOR, SequencerChannel, SequencerStrip, ShownStripKind,
};
use crate::media_editors::media_geometry::{
    CHANNEL_HEIGHT_POINTS, LARGEST_CHANNEL, MediaGeometry, SCRUB_HEIGHT_POINTS,
};
use crate::media_editors::media_painter::MediaPainter;
use crate::window_bars::bar_cells::BarCell;

const SMALLEST_GRID_GAP_POINTS: f32 = 45.0;
const RULER_BASELINE_BELOW_CENTRE_POINTS: f32 = 4.0;
const MINOR_GAP_DIVISOR: f32 = 5.0;
const CHANNEL_TEXT_INSET_POINTS: f32 = 8.0;
const CHANNEL_WIDGET_POINTS: f32 = 20.0;
const CHANNEL_WIDGET_MARGIN_POINTS: f32 = 4.0;
const OUTLINE_SHADE: f32 = -40.0 / 255.0;
const MOVING_OUTLINE_SHADE: f32 = 70.0 / 255.0;
const STRIP_INSET_FACTOR: f32 = 0.06;
const STRIP_RADIUS_POINTS: f32 = 3.0;
const STRIP_TEXT_INSET_POINTS: f32 = 5.0;
const STRIP_ICON_SIDE_POINTS: f32 = 12.0;
const COMPOSED_CACHE_HEIGHT_POINTS: f32 = SCRUB_HEIGHT_POINTS / 6.0;
const SOURCE_CACHE_HEIGHT_POINTS: f32 = 4.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StripOffset {
    pub pressed_strip: String,
    pub only_pressed: bool,
    pub frames: i64,
    pub channels: i64,
}

impl StripOffset {
    pub fn moves(&self, strip: &SequencerStrip, channels: &[SequencerChannel]) -> bool {
        let pressed = strip.id == self.pressed_strip;

        !is_locked(strip, channels) && (pressed || (!self.only_pressed && strip.selected))
    }
}

pub struct SequencerView<'shown> {
    pub timing: &'shown FrameTiming,
    pub strips: &'shown [SequencerStrip],
    pub channels: &'shown [SequencerChannel],
    pub channel_edits_arrive: Option<&'shown str>,
    pub frames: FrameView,
    pub channel_scroll_points: f32,
    pub offset: Option<&'shown StripOffset>,
    pub overlays: TimelineOverlays,
    pub cache_marks: &'shown CacheMarks,
}

fn channel_in(channels: &[SequencerChannel], index: u32) -> Option<&SequencerChannel> {
    channels.iter().find(|channel| channel.index == index)
}

pub fn channel_name_of(channels: &[SequencerChannel], index: u32) -> String {
    channel_in(channels, index)
        .map(|channel| channel.name.clone())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| format!("Channel {index}"))
}

pub fn is_muted(strip: &SequencerStrip, channels: &[SequencerChannel]) -> bool {
    strip.muted || channel_in(channels, strip.channel).is_some_and(|channel| channel.muted)
}

pub fn is_locked(strip: &SequencerStrip, channels: &[SequencerChannel]) -> bool {
    strip.locked || channel_in(channels, strip.channel).is_some_and(|channel| channel.locked)
}

fn visible_multiples(view: &FrameView, step: i64) -> std::ops::RangeInclusive<i64> {
    let step_frames = step.max(1) as f32;

    (view.range.first / step_frames).ceil() as i64..=(view.range.last / step_frames).floor() as i64
}

fn shown_channel(strip: &SequencerStrip, view: &SequencerView<'_>) -> u32 {
    let moved = view.offset.filter(|offset| offset.moves(strip, view.channels)).map_or(0, |offset| offset.channels);

    (i64::from(strip.channel) + moved).clamp(1, i64::from(LARGEST_CHANNEL)) as u32
}

fn shown_frames(strip: &SequencerStrip, view: &SequencerView<'_>) -> (f32, f32) {
    let moved =
        view.offset.filter(|offset| offset.moves(strip, view.channels)).map_or(0.0, |offset| offset.frames as f32);

    (strip.frame_start + moved, strip.frame_end + moved)
}

pub fn strip_rect_of(geometry: &MediaGeometry, view: &SequencerView<'_>, strip: &SequencerStrip) -> PointRect {
    let (first, last) = shown_frames(strip, view);
    let channel = shown_channel(strip, view);
    let inset = STRIP_INSET_FACTOR * CHANNEL_HEIGHT_POINTS;
    let left = geometry.rows.x + view.frames.x_of_frame(first);
    let right = geometry.rows.x + view.frames.x_of_frame(last);
    let top = geometry.channel_top(channel, view.channel_scroll_points) + inset;

    PointRect::new(left, top, (right - left).max(1.0), CHANNEL_HEIGHT_POINTS - 2.0 * inset)
}

fn visible_channels(geometry: &MediaGeometry, scroll_points: f32) -> std::ops::RangeInclusive<u32> {
    let lowest = geometry.channel_at(geometry.rows.max_y() - 0.5, scroll_points);
    let highest = geometry.channel_at(geometry.rows.y + 0.5, scroll_points);

    lowest..=highest
}

fn place_channel_widget(
    painter: &mut MediaPainter<'_>,
    rect: PointRect,
    press: MediaWidgetPress,
    title: String,
    icon: &str,
    on: bool,
    arrives: Option<&str>,
) {
    let tooltip = match arrives {
        Some(arrives) => arrives_tooltip(&title, arrives),
        None => title,
    };
    let toggle = BarCell {
        cell: "media.toggle",
        press: Some(PressedOperation::MediaWidget(press)),
        icon,
        tooltip: &tooltip,
        look: RowLook::PLAIN.flat().pressed(on),
        disabled: arrives.is_some(),
        ..BarCell::default()
    };

    painter.place_cell(&toggle, rect, LeafNeighbours::default());
}

fn paint_channel_widgets(
    painter: &mut MediaPainter<'_>,
    row: PointRect,
    channel: u32,
    view: &SequencerView<'_>,
) -> f32 {
    let used_width = 2.0 * CHANNEL_WIDGET_POINTS + 2.0 * CHANNEL_WIDGET_MARGIN_POINTS;
    if row.width < used_width + CHANNEL_WIDGET_POINTS {
        return 0.0;
    }

    let held = channel_in(view.channels, channel);
    let muted = held.is_some_and(|channel| channel.muted);
    let locked = held.is_some_and(|channel| channel.locked);
    let arrives = view.channel_edits_arrive;
    let lock_x = row.max_x() - CHANNEL_WIDGET_MARGIN_POINTS - CHANNEL_WIDGET_POINTS;
    let mute_x = lock_x - CHANNEL_WIDGET_POINTS;
    let top = row.y + 0.5 * (row.height - CHANNEL_WIDGET_POINTS);
    let mute_title = if muted { format!("Unmute channel {channel}") } else { format!("Mute channel {channel}") };
    let lock_title = if locked { format!("Unlock channel {channel}") } else { format!("Lock channel {channel}") };

    place_channel_widget(
        painter,
        PointRect::new(mute_x, top, CHANNEL_WIDGET_POINTS, CHANNEL_WIDGET_POINTS),
        MediaWidgetPress::ChannelMute { channel },
        mute_title,
        if muted { CHANNEL_MUTED_ICON } else { CHANNEL_UNMUTED_ICON },
        muted,
        arrives,
    );
    place_channel_widget(
        painter,
        PointRect::new(lock_x, top, CHANNEL_WIDGET_POINTS, CHANNEL_WIDGET_POINTS),
        MediaWidgetPress::ChannelLock { channel },
        lock_title,
        if locked { CHANNEL_LOCKED_ICON } else { CHANNEL_UNLOCKED_ICON },
        locked,
        arrives,
    );

    used_width
}

fn paint_channel_column(painter: &mut MediaPainter<'_>, geometry: &MediaGeometry, view: &SequencerView<'_>) {
    let column = geometry.channel_column;
    if column.width <= 0.0 {
        return;
    }

    let rows_top = geometry.rows.y;

    painter.push_flat_box(column, channel_back());
    painter.push_clip(PointRect::new(column.x, rows_top, column.width, (column.max_y() - rows_top).max(0.0)));
    for channel in visible_channels(geometry, view.channel_scroll_points) {
        let top = geometry.channel_top(channel, view.channel_scroll_points);
        let row = PointRect::new(column.x, top, column.width, CHANNEL_HEIGHT_POINTS);

        if channel % 2 == 0 {
            painter.push_flat_box(row, row_alternate());
        }

        let used_width = paint_channel_widgets(painter, row, channel, view);
        let label_rect = PointRect::new(
            row.x + CHANNEL_TEXT_INSET_POINTS,
            row.y,
            (row.width - CHANNEL_TEXT_INSET_POINTS - used_width).max(0.0),
            row.height,
        );

        if label_rect.width > 0.0 {
            painter.push_clipped_text(channel_name_of(view.channels, channel), label_rect, channel_text());
        }
    }

    painter.pop_clip();
    painter.push_vertical_line(column.max_x() - 0.5, column.y, column.max_y(), 1.0, region_edge());
}

fn paint_rows_and_range(painter: &mut MediaPainter<'_>, geometry: &MediaGeometry, view: &SequencerView<'_>) {
    let rows = geometry.rows;
    let timing = view.timing;

    painter.push_flat_box(geometry.strip_area, sequencer_back());
    for channel in visible_channels(geometry, view.channel_scroll_points).filter(|channel| channel % 2 == 0) {
        let top = geometry.channel_top(channel, view.channel_scroll_points);
        painter.push_flat_box(PointRect::new(rows.x, top, rows.width, CHANNEL_HEIGHT_POINTS), row_alternate());
    }

    let start_x = view.frames.x_of_frame(timing.frame_start as f32).clamp(0.0, rows.width);
    let end_x = view.frames.x_of_frame(timing.frame_end as f32).clamp(0.0, rows.width);
    let shade = if timing.use_preview_range { outside_preview_colour() } else { OUTSIDE_RANGE };
    if timing.frame_start >= timing.frame_end {
        painter.push_flat_box(rows, shade);
        return;
    }

    painter.push_flat_box(PointRect::new(rows.x, rows.y, start_x, rows.height), shade);
    painter.push_flat_box(PointRect::new(rows.x + end_x, rows.y, rows.width - end_x, rows.height), shade);
}

fn paint_grid_and_ruler(painter: &mut MediaPainter<'_>, geometry: &MediaGeometry, view: &SequencerView<'_>) {
    let frames = &view.frames;
    let rows = geometry.rows;
    let strip = geometry.scrub_strip;
    let label_width = painter.ruler_label_width(frames.range.first, frames.range.last);
    let base = view.timing.frames_per_second.round().max(1.0) as i64;
    let points_per_frame = frames.points_per_frame();
    let major = major_step_frames(base, points_per_frame, SMALLEST_GRID_GAP_POINTS.max(label_width));
    let minor = minor_step_frames(major)
        .filter(|minor| points_per_frame * (*minor as f32) > SMALLEST_GRID_GAP_POINTS / MINOR_GAP_DIVISOR);

    if let Some(minor) = minor.filter(|_| view.overlays.grid) {
        let every = major / minor.max(1);
        for multiple in visible_multiples(frames, minor).filter(|multiple| every <= 0 || multiple % every != 0) {
            let x = rows.x + frames.x_of_frame((multiple * minor) as f32).floor() + 0.5;
            painter.push_vertical_line(x, rows.y, rows.max_y(), 1.0, MINOR_GRID);
        }
    }

    if view.overlays.grid {
        for multiple in visible_multiples(frames, major) {
            let x = rows.x + frames.x_of_frame((multiple * major) as f32).floor() + 0.5;
            painter.push_vertical_line(x, rows.y, rows.max_y(), 1.0, major_grid());
        }
    }

    if strip.height <= 0.0 {
        return;
    }

    let baseline = strip.y + 0.5 * strip.height + RULER_BASELINE_BELOW_CENTRE_POINTS;

    painter.push_flat_box(strip, scrub_back());

    for multiple in visible_multiples(frames, major) {
        let label = (multiple * major).to_string();
        let width = painter.measure(&label);
        let x = strip.x + frames.x_of_frame((multiple * major) as f32) - (0.5 * width).trunc();

        painter.push_text_at(label, RegionPoint { x, y: baseline }, scrub_text());
    }
}

fn strip_outline_of(strip: &SequencerStrip, selected: bool, moving: bool) -> Rgba {
    let outline = match (strip.active, selected) {
        (true, true) => active_strip(),
        (true, false) => lifted(active_strip(), OUTLINE_SHADE),
        (false, true) => selected_strip(),
        (false, false) => lifted(sequencer_back(), OUTLINE_SHADE),
    };

    if moving && selected { lifted(outline, MOVING_OUTLINE_SHADE) } else { outline }
}

pub fn strip_text_of(strip: &SequencerStrip, overlays: TimelineOverlays) -> String {
    let duration = (strip.frame_end - strip.frame_start).round() as i64;
    let mut parts = Vec::new();

    if overlays.strip_names {
        parts.push(strip.name.clone());
    }
    if overlays.strip_sources && !strip.source.is_empty() {
        parts.push(strip.source.clone());
    }
    if overlays.strip_durations {
        parts.push(duration.to_string());
    }

    parts.join(STRIP_TEXT_SEPARATOR)
}

fn paint_strip(
    painter: &mut MediaPainter<'_>,
    rect: PointRect,
    strip: &SequencerStrip,
    pressed: bool,
    settings: (bool, bool),
    overlays: TimelineOverlays,
) {
    let (muted, locked) = settings;
    let mut fill = strip_colour_of(strip, overlays.strip_colour_tags);

    if muted {
        fill = faded(fill, DISABLED_ALPHA);
    }

    let shown_selected = strip.selected || pressed;
    let text = if shown_selected || strip.active {
        STRIP_TEXT
    } else if muted {
        faded(STRIP_TEXT_MUTED, MUTED_TEXT_ALPHA)
    } else {
        STRIP_TEXT_IDLE
    };

    let outline = strip_outline_of(strip, shown_selected, pressed);

    painter.push_round_box(RoundBox {
        rect,
        radius_points: STRIP_RADIUS_POINTS,
        corners: RoundedCorners::ALL,
        fill_top: fill,
        fill_bottom: fill,
        outline,
        emboss: None,
    });

    let shown_text = strip_text_of(strip, overlays);
    let text_rect = PointRect::new(
        rect.x + STRIP_TEXT_INSET_POINTS,
        rect.y,
        (rect.width - 2.0 * STRIP_TEXT_INSET_POINTS).max(0.0),
        rect.height,
    );

    if text_rect.width > 0.0 && !shown_text.is_empty() {
        painter.push_clipped_text(shown_text, text_rect, text);
    }
    if locked && rect.width > 2.0 * STRIP_ICON_SIDE_POINTS {
        let icon = PointRect::new(
            rect.max_x() - STRIP_ICON_SIDE_POINTS - 2.0,
            rect.y + 2.0,
            STRIP_ICON_SIDE_POINTS,
            STRIP_ICON_SIDE_POINTS,
        );
        painter.push_icon(icon, STRIP_LOCKED_ICON, text);
    }
}

fn paint_strips(painter: &mut MediaPainter<'_>, geometry: &MediaGeometry, view: &SequencerView<'_>) {
    let rows = geometry.rows;

    for strip in view.strips {
        let rect = strip_rect_of(geometry, view, strip);
        if rect.max_x() < rows.x || rect.x > rows.max_x() || rect.max_y() < rows.y || rect.y > rows.max_y() {
            continue;
        }

        let pressed = view.offset.is_some_and(|offset| offset.moves(strip, view.channels));
        let settings = (is_muted(strip, view.channels), is_locked(strip, view.channels));

        paint_strip(painter, rect, strip, pressed, settings, view.overlays);

        let press = MediaWidgetPress::Strip { strip: strip.id.clone() };
        let control_id = press.control_id();

        painter.push_hit(HitTarget {
            rect,
            widget: widget_id_of(&control_id),
            kind: WidgetKind::Button,
            control_id,
            tooltip: Some(strip.name.clone()),
            action: HitAction::RunOperator { operation: PressedOperation::MediaWidget(press) },
            enabled: true,
            ..HitTarget::default()
        });
    }
}

fn paint_spans(
    painter: &mut MediaPainter<'_>,
    (geometry, view): (&MediaGeometry, &SequencerView<'_>),
    (top, height): (f32, f32),
    (spans, moved_frames): (&[FrameSpan], f32),
    fill: Rgba,
) {
    for span in spans {
        let left = view.frames.x_of_frame(span.first as f32 + moved_frames);
        let right = view.frames.x_of_frame(span.end as f32 + moved_frames);

        painter.push_flat_box(PointRect::new(geometry.rows.x + left, top, right - left, height), fill);
    }
}

fn paint_cache_marks(painter: &mut MediaPainter<'_>, geometry: &MediaGeometry, view: &SequencerView<'_>) {
    let shown = (geometry, view);

    if let Some(composed) = &view.cache_marks.composed {
        let line = (geometry.rows.y, COMPOSED_CACHE_HEIGHT_POINTS);
        let range = FrameSpan { first: view.timing.frame_start, end: view.timing.frame_end };

        paint_spans(painter, shown, line, (&[range], 0.0), COMPOSED_CACHE_BACK);
        paint_spans(painter, shown, line, (composed, 0.0), COMPOSED_CACHE);
    }

    let Some(of_strips) = &view.cache_marks.of_strips else { return };

    for strip in view.strips.iter().filter(|strip| strip.kind != ShownStripKind::Sound) {
        let rect = strip_rect_of(geometry, view, strip);
        let top = rect.max_y() - 1.5 * SOURCE_CACHE_HEIGHT_POINTS;
        let moved_frames = shown_frames(strip, view).0 - strip.frame_start;

        painter.push_flat_box(PointRect::new(rect.x, top, rect.width, SOURCE_CACHE_HEIGHT_POINTS), SOURCE_CACHE_BACK);

        if let Some(spans) = of_strips.get(&strip.id) {
            paint_spans(painter, shown, (top, SOURCE_CACHE_HEIGHT_POINTS), (spans, moved_frames), SOURCE_CACHE);
        }
    }
}

fn paint_playhead(painter: &mut MediaPainter<'_>, geometry: &MediaGeometry, view: &SequencerView<'_>) {
    let strip = geometry.scrub_strip;
    let rows = geometry.rows;
    let x = rows.x + view.frames.x_of_frame(view.timing.current_frame);
    let label = (view.timing.current_frame as i64).to_string();
    let text_width = painter.measure(&label);
    let box_width = playhead_box_width_points(text_width);
    if x + 0.5 * box_width < rows.x || x - 0.5 * box_width > rows.max_x() {
        return;
    }

    let stalk_x = x.floor() + 0.5;

    painter.push_vertical_line(
        stalk_x,
        strip.max_y(),
        rows.max_y(),
        playhead_stalk_shadow_width_points(),
        PLAYHEAD_SHADOW,
    );
    painter.push_vertical_line(stalk_x, strip.max_y(), rows.max_y(), PLAYHEAD_STALK_POINTS, playhead_colour());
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

    painter.push_text_at(label, RegionPoint { x: x - 0.5 * text_width, y: baseline }, PLAYHEAD_TEXT);
}

pub fn lay_out_sequencer(painter: &mut MediaPainter<'_>, geometry: &MediaGeometry, view: &SequencerView<'_>) {
    let area = geometry.strip_area;
    if area.width <= 0.0 || area.height <= 0.0 {
        return;
    }

    paint_channel_column(painter, geometry, view);
    painter.push_clip(area);
    paint_rows_and_range(painter, geometry, view);
    paint_grid_and_ruler(painter, geometry, view);
    painter.push_clip(geometry.rows);
    paint_strips(painter, geometry, view);
    paint_cache_marks(painter, geometry, view);
    painter.pop_clip();
    paint_playhead(painter, geometry, view);
    painter.pop_clip();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn movie_strip() -> SequencerStrip {
        SequencerStrip {
            name: "Shot".to_owned(),
            source: "/film/shot.mp4".to_owned(),
            frame_start: 1.0,
            frame_end: 51.0,
            ..SequencerStrip::default()
        }
    }

    #[test]
    fn a_strip_shows_its_name_source_and_duration() {
        let overlays = TimelineOverlays::default();
        let sourceless = SequencerStrip { source: String::new(), ..movie_strip() };

        assert_eq!(strip_text_of(&movie_strip(), overlays), "Shot | /film/shot.mp4 | 50");
        assert_eq!(strip_text_of(&sourceless, overlays), "Shot | 50");
    }

    #[test]
    fn a_hidden_part_leaves_no_separator() {
        let overlays = TimelineOverlays { strip_names: false, strip_sources: false, ..TimelineOverlays::default() };

        assert_eq!(strip_text_of(&movie_strip(), overlays), "50");
    }
}
