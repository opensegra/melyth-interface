use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_snapshot::{
    AnimationEditorsSnapshot, ChannelLine, ChannelLineKind, DisplayFacts, StripBox, StripLook, StripTweak,
};
use crate::animation_editors::canvas_axes::CanvasAxes;
use crate::animation_editors::dope_sheet_canvas::{KeyRowMarks, paint_key_row, paint_row_band};
use crate::animation_editors::editor_colours::{
    INFLUENCE_LINE, STRIP_ACTIVE_OUTLINE, STRIP_OUTLINE, STRIP_TEXT, active_action_colour, active_action_unset_colour,
    strip_colour, strip_meta_colour, strip_meta_selected_colour, strip_selected_colour, strip_sound_colour,
    strip_text_muted, strip_transition_colour, strip_transition_selected_colour, strip_tweak_duplicate_colour,
    strip_tweaked_colour, tweaked_action_colour, with_alpha,
};
use crate::animation_editors::editor_geometry::EditorGeometry;
use crate::animation_editors::editor_painter::EditorPainter;

const STRIP_RADIUS_POINTS: f32 = 0.0;
const ACTIVE_ACTION_BAND_INSET_POINTS: f32 = 4.0;
const STRIP_TEXT_INSET_POINTS: f32 = 4.0;
const SMALLEST_LABELLED_STRIP_POINTS: f32 = 30.0;
const GROUP_TINT_ALPHA: f32 = 0.15;
const MUTED_STRIP_ALPHA: f32 = 0.5;
const LOCAL_MARKER_SHADE: f32 = -40.0 / 255.0;
const SELECTED_LOCAL_MARKER_SHADE: f32 = -60.0 / 255.0;
const LOCAL_MARKER_INSET_POINTS: f32 = 1.0;
const LOCAL_MARKER_LINE_POINTS: f32 = 2.0;
const LOCAL_MARKER_DASH_POINTS: f32 = 6.0;

pub fn strip_rect(axes: &CanvasAxes, strip: &StripBox, row_top: f32, row_height_points: f32) -> PointRect {
    let left = axes.x_of_frame(strip.start);
    let right = axes.x_of_frame(strip.end);

    PointRect::new(left, row_top, (right - left).max(1.0), row_height_points)
}

pub fn lay_out_nla(
    painter: &mut EditorPainter<'_>,
    geometry: &EditorGeometry,
    snapshot: &AnimationEditorsSnapshot,
    axes: &CanvasAxes,
    scroll_points: f32,
) {
    let canvas = geometry.canvas;
    let rows_clip = PointRect::new(canvas.x, geometry.rows.y, canvas.width, geometry.rows.height);

    painter.push_clip(rows_clip);
    for index in geometry.visible_rows(snapshot.channels.len(), scroll_points) {
        let line = &snapshot.channels[index];
        let top = geometry.row_top(index, scroll_points);
        let band = PointRect::new(canvas.x, top, canvas.width, geometry.row_height_points);

        paint_row_band(painter, line, band);
        if let Some(colour) = line.group_colour {
            painter.push_flat_box(band, with_alpha(colour, GROUP_TINT_ALPHA));
        }

        let row_band = NlaRow { top, height_points: geometry.row_height_points };

        paint_nla_row(painter, line, row_band, axes, &snapshot.display);
    }

    painter.pop_clip();
}

#[derive(Clone, Copy)]
pub struct NlaRow {
    pub top: f32,
    pub height_points: f32,
}

fn paint_local_markers(painter: &mut EditorPainter<'_>, rect: PointRect, strip: &StripBox, axes: &CanvasAxes) {
    let base = strip_selected_colour();
    let shade = if strip.selected { SELECTED_LOCAL_MARKER_SHADE } else { LOCAL_MARKER_SHADE };
    let shaded = |channel: f32| (channel + shade).clamp(0.0, 1.0);
    let colour = Rgba::new(shaded(base.red), shaded(base.green), shaded(base.blue), base.alpha);
    let bottom = rect.max_y() - LOCAL_MARKER_INSET_POINTS;

    for frame in &strip.local_marker_frames {
        let x = axes.x_of_frame(*frame);
        let mut top = rect.y + LOCAL_MARKER_INSET_POINTS;

        if x < axes.plot.x || x > axes.plot.max_x() {
            continue;
        }

        while top < bottom {
            let dash_end = (top + 0.5 * LOCAL_MARKER_DASH_POINTS).min(bottom);

            painter.push_vertical_line(x, top, dash_end, LOCAL_MARKER_LINE_POINTS, colour);
            top += LOCAL_MARKER_DASH_POINTS;
        }
    }
}

fn action_line_colour(line: &ChannelLine) -> Rgba {
    if line.tweaked {
        return tweaked_action_colour();
    }

    if line.keys.is_empty() { active_action_unset_colour() } else { active_action_colour() }
}

pub fn strip_fill_of(strip: &StripBox) -> Rgba {
    match (strip.look, strip.tweak, strip.selected) {
        (StripLook::Clip, StripTweak::Tweaked, _) => strip_tweaked_colour(),
        (StripLook::Clip, StripTweak::SharesTheTweakedAction, _) => strip_tweak_duplicate_colour(),
        (StripLook::Clip, StripTweak::None, true) => strip_selected_colour(),
        (StripLook::Clip, StripTweak::None, false) => strip_colour(),
        (StripLook::Transition, _, true) => strip_transition_selected_colour(),
        (StripLook::Transition, _, false) => strip_transition_colour(),
        (StripLook::Meta, _, true) => strip_meta_selected_colour(),
        (StripLook::Meta, _, false) => strip_meta_colour(),
        (StripLook::Sound, _, selected) => strip_sound_colour(selected),
    }
}

fn paint_nla_row(
    painter: &mut EditorPainter<'_>,
    line: &ChannelLine,
    row_band: NlaRow,
    axes: &CanvasAxes,
    display: &DisplayFacts,
) {
    let NlaRow { top, height_points } = row_band;

    if line.kind == ChannelLineKind::NlaAction {
        let row = PointRect::new(axes.plot.x, top, axes.plot.width, height_points);

        painter.push_flat_box(row, action_line_colour(line));
        if let (Some(first), Some(last)) = (line.keys.first(), line.keys.last()) {
            let left = axes.x_of_frame(first.frame);
            let right = axes.x_of_frame(last.frame);
            let band = PointRect::new(
                left,
                top + ACTIVE_ACTION_BAND_INSET_POINTS,
                right - left,
                (height_points - 2.0 * ACTIVE_ACTION_BAND_INSET_POINTS).max(0.0),
            );

            painter.push_flat_box(band, action_line_colour(line));
        }

        let marks =
            KeyRowMarks { interpolation: false, extremes: false, editor: AnimationEditorKind::NonlinearAnimation };

        paint_key_row(painter, &line.keys, top + 0.5 * height_points, axes, marks);
    }

    let plot = axes.plot;

    for strip in &line.strips {
        let rect = strip_rect(axes, strip, top, height_points);
        if rect.max_x() < plot.x || rect.x > plot.max_x() {
            continue;
        }

        let fill = strip_fill_of(strip);
        let shown_fill = if strip.muted { with_alpha(fill, MUTED_STRIP_ALPHA) } else { fill };
        let outline = if strip.active { STRIP_ACTIVE_OUTLINE } else { STRIP_OUTLINE };

        painter.push_outlined_box(rect, STRIP_RADIUS_POINTS, shown_fill, outline);

        if display.show_strip_curves && strip.influence.len() > 1 {
            let mut previous: Option<RegionPoint> = None;
            for [frame, weight] in &strip.influence {
                let point =
                    RegionPoint { x: axes.x_of_frame(*frame), y: rect.max_y() - rect.height * weight.clamp(0.0, 1.0) };

                if let Some(from) = previous {
                    painter.push_line(from, point, 1.0, INFLUENCE_LINE);
                }

                previous = Some(point);
            }
        }
        if display.show_local_markers {
            paint_local_markers(painter, rect, strip, axes);
        }
        if rect.width > SMALLEST_LABELLED_STRIP_POINTS {
            let text_rect = PointRect::new(
                rect.x + STRIP_TEXT_INSET_POINTS,
                rect.y,
                rect.width - 2.0 * STRIP_TEXT_INSET_POINTS,
                rect.height,
            );
            painter.push_clipped_text(
                &strip.name,
                text_rect,
                if strip.muted { strip_text_muted() } else { STRIP_TEXT },
            );
        }
    }
}
