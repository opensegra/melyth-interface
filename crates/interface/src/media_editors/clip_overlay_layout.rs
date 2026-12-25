use crate::hit_path::hit_list::{HitAction, HitTarget, WidgetKind};
use crate::layout::widget_identity::widget_id_of;
use crate::mask_overlay::mask_overlay_picture::mask_overlay_mark;
use crate::mask_overlay::mask_spline_drawing::{mask_point_in, mask_spline_items};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::media_editors::clip_canvas_snapshot::{
    ClipCanvas, ClipMarker, ClipPathPoint, ClipPlaneTrack, ClipTrack, plane_track_control, track_control,
};
use crate::media_editors::clip_lens_layout::{ClipPlace, paint_lens_grid, paint_reprojected_tracks, paint_stable_edge};
use crate::media_editors::media_colours::{
    CURSOR_INNER, CURSOR_OUTER, active_marker, disabled_marker, idle_marker, lifted, locked_marker, marker_outline,
    path_after, path_before, path_keyframe_after, path_keyframe_before, selected_marker,
};
use crate::media_editors::media_painter::MediaPainter;

const POSITION_DASH_INNER_POINTS: f32 = 3.0;
const POSITION_DASH_OUTER_POINTS: f32 = 7.0;
const POSITION_POINT_SIDE_POINTS: f32 = 2.0;
const TINY_POSITION_POINT_SIDE_POINTS: f32 = 1.0;
const PATH_POINT_SIDE_POINTS: f32 = 3.0;
const PATH_KEYFRAME_POINT_SIDE_POINTS: f32 = 5.0;
const PATH_OUTLINE_WIDTH_POINTS: f32 = 3.0;
const PATH_LINE_WIDTH_POINTS: f32 = 1.0;
const SELECTED_SHADE: f32 = 64.0 / 255.0;
const DISABLED_SELECTED_SHADE: f32 = 128.0 / 255.0;
const MARKER_NAME_DROP_POINTS: f32 = 12.0;
const CURSOR_ARM_POINTS: f32 = 13.0;
const CURSOR_INNER_POINTS: f32 = 5.0;

fn marker_point(place: ClipPlace<'_>, anchor: [f32; 2], corner: [f32; 2]) -> RegionPoint {
    place.point_in([anchor[0] + corner[0], anchor[1] + corner[1]])
}

fn track_colours(track: &ClipTrack) -> (Rgba, Rgba) {
    let Some(custom) = track.custom_colour else {
        let selected = if track.active { active_marker() } else { selected_marker() };

        return (idle_marker(), selected);
    };

    let own = Rgba::new(custom[0], custom[1], custom[2], 1.0);
    let selected = if track.active { active_marker() } else { own };

    (Rgba::new(0.5 * custom[0], 0.5 * custom[1], 0.5 * custom[2], 1.0), selected)
}

fn marker_area_colour(track: &ClipTrack, marker: &ClipMarker, area_selected: bool) -> Rgba {
    let (idle, selected) = track_colours(track);

    if track.locked {
        return match (track.active, area_selected) {
            (true, _) => active_marker(),
            (false, true) => lifted(locked_marker(), SELECTED_SHADE),
            (false, false) => locked_marker(),
        };
    }
    if marker.disabled {
        return match (track.active, area_selected) {
            (true, _) => active_marker(),
            (false, true) => lifted(disabled_marker(), DISABLED_SELECTED_SHADE),
            (false, false) => disabled_marker(),
        };
    }

    if area_selected { selected } else { idle }
}

fn inside_quad(point: [f32; 2], corners: &[[f32; 2]; 4]) -> bool {
    let mut inside = false;

    for index in 0..4 {
        let (first, second) = (corners[index], corners[(index + 1) % 4]);
        let crosses = (first[1] > point[1]) != (second[1] > point[1]);

        if !crosses {
            continue;
        }

        let slope = (second[0] - first[0]) / (second[1] - first[1]);

        if point[0] < first[0] + (point[1] - first[1]) * slope {
            inside = !inside;
        }
    }

    inside
}

fn push_point(painter: &mut MediaPainter<'_>, centre: RegionPoint, side_points: f32, colour: Rgba) {
    let half = 0.5 * side_points;

    painter.push_flat_box(PointRect::new(centre.x - half, centre.y - half, side_points, side_points), colour);
}

fn push_quad_outline(painter: &mut MediaPainter<'_>, corners: [RegionPoint; 4], width_points: f32, colour: Rgba) {
    for index in 0..4 {
        painter.push_line(corners[index], corners[(index + 1) % 4], width_points, colour);
    }
}

fn paint_marker_position(painter: &mut MediaPainter<'_>, place: ClipPlace<'_>, track: &ClipTrack) {
    let Some(marker) = &track.marker else { return };
    if marker.disabled {
        return;
    }

    let colour = marker_area_colour(track, marker, track.selected || track.active);
    let offset_from_anchor =
        [marker.offset_position[0] - marker.position[0], marker.offset_position[1] - marker.position[1]];
    let drawn = place.point_in(marker.offset_position);

    if inside_quad(offset_from_anchor, &marker.pattern_corners) {
        let side = if place.canvas.display.show_tiny_markers {
            TINY_POSITION_POINT_SIDE_POINTS
        } else {
            POSITION_POINT_SIDE_POINTS
        };

        push_point(painter, drawn, side, colour);

        return;
    }

    for (step_x, step_y) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let from = RegionPoint {
            x: drawn.x + step_x * POSITION_DASH_INNER_POINTS,
            y: drawn.y + step_y * POSITION_DASH_INNER_POINTS,
        };
        let to = RegionPoint {
            x: drawn.x + step_x * POSITION_DASH_OUTER_POINTS,
            y: drawn.y + step_y * POSITION_DASH_OUTER_POINTS,
        };

        painter.push_line(from, to, PATH_LINE_WIDTH_POINTS, colour);
    }

    painter.push_line(drawn, place.point_in(marker.position), PATH_LINE_WIDTH_POINTS, colour);
}

fn paint_marker_areas(painter: &mut MediaPainter<'_>, place: ClipPlace<'_>, track: &ClipTrack) {
    let Some(marker) = &track.marker else { return };

    let anchor = marker.position;
    let area_selected = track.selected || track.active;

    if place.canvas.display.show_marker_pattern {
        let corners = [
            marker_point(place, anchor, marker.pattern_corners[0]),
            marker_point(place, anchor, marker.pattern_corners[1]),
            marker_point(place, anchor, marker.pattern_corners[2]),
            marker_point(place, anchor, marker.pattern_corners[3]),
        ];

        push_quad_outline(painter, corners, PATH_LINE_WIDTH_POINTS, marker_area_colour(track, marker, area_selected));
    }

    let shows_search = area_selected && (!marker.disabled || !place.canvas.display.show_marker_pattern);

    if place.canvas.display.show_marker_search && shows_search {
        let (lowest, highest) = (marker.search_min, marker.search_max);
        let corners = [
            marker_point(place, anchor, lowest),
            marker_point(place, anchor, [highest[0], lowest[1]]),
            marker_point(place, anchor, highest),
            marker_point(place, anchor, [lowest[0], highest[1]]),
        ];

        push_quad_outline(painter, corners, PATH_LINE_WIDTH_POINTS, marker_area_colour(track, marker, area_selected));
    }
}

fn paint_path_segment(
    painter: &mut MediaPainter<'_>,
    place: ClipPlace<'_>,
    segment: &[ClipPathPoint],
    colours: (Rgba, Rgba),
) {
    let (line_colour, keyframe_colour) = colours;
    let drawn: Vec<RegionPoint> = segment.iter().map(|point| place.point_in(point.position)).collect();

    for pair in drawn.windows(2) {
        painter.push_line(pair[0], pair[1], PATH_OUTLINE_WIDTH_POINTS, marker_outline());
    }

    for pair in drawn.windows(2) {
        painter.push_line(pair[0], pair[1], PATH_LINE_WIDTH_POINTS, line_colour);
    }

    for (point, drawn_at) in segment.iter().zip(&drawn) {
        push_point(painter, *drawn_at, PATH_POINT_SIDE_POINTS, line_colour);

        if point.keyframed {
            push_point(painter, *drawn_at, PATH_KEYFRAME_POINT_SIDE_POINTS, keyframe_colour);
        }
    }
}

fn paint_track_path(painter: &mut MediaPainter<'_>, place: ClipPlace<'_>, track: &ClipTrack) {
    if !place.canvas.display.show_track_path || track.path.len() < 2 {
        return;
    }

    let split = track.path_current_index.min(track.path.len() - 1);

    paint_path_segment(painter, place, &track.path[..=split], (path_before(), path_keyframe_before()));
    paint_path_segment(painter, place, &track.path[split..], (path_after(), path_keyframe_after()));
}

fn push_name_target(
    painter: &mut MediaPainter<'_>,
    canvas: PointRect,
    rect: PointRect,
    control_id: String,
    name: &str,
) {
    let Some(rect) = rect.clipped_to(canvas) else { return };

    painter.push_hit(HitTarget {
        rect,
        widget: widget_id_of(&control_id),
        kind: WidgetKind::Button,
        control_id,
        tooltip: Some(name.to_owned()),
        action: HitAction::ShowTooltip,
        enabled: true,
        ..HitTarget::default()
    });
}

fn paint_plane_track(
    painter: &mut MediaPainter<'_>,
    canvas: PointRect,
    place: ClipPlace<'_>,
    plane_track: &ClipPlaneTrack,
) {
    let corners = [
        place.point_in(plane_track.corners[0]),
        place.point_in(plane_track.corners[1]),
        place.point_in(plane_track.corners[2]),
        place.point_in(plane_track.corners[3]),
    ];
    let colour = match (plane_track.active, plane_track.selected) {
        (true, _) => active_marker(),
        (false, true) => selected_marker(),
        (false, false) => idle_marker(),
    };

    push_quad_outline(painter, corners, PATH_LINE_WIDTH_POINTS, colour);

    let lowest_x = corners.iter().fold(f32::MAX, |bound, corner| bound.min(corner.x));
    let lowest_y = corners.iter().fold(f32::MAX, |bound, corner| bound.min(corner.y));
    let highest_x = corners.iter().fold(f32::MIN, |bound, corner| bound.max(corner.x));
    let highest_y = corners.iter().fold(f32::MIN, |bound, corner| bound.max(corner.y));

    let covered = PointRect::new(lowest_x, lowest_y, highest_x - lowest_x, highest_y - lowest_y);

    push_name_target(painter, canvas, covered, plane_track_control(&plane_track.name), &plane_track.name);
}

fn paint_cursor(painter: &mut MediaPainter<'_>, place: ClipPlace<'_>) {
    let Some(cursor) = place.canvas.cursor else { return };

    let centre = place.frame_point(cursor);
    let inner = [
        RegionPoint { x: centre.x - CURSOR_INNER_POINTS, y: centre.y },
        RegionPoint { x: centre.x, y: centre.y - CURSOR_INNER_POINTS },
        RegionPoint { x: centre.x + CURSOR_INNER_POINTS, y: centre.y },
        RegionPoint { x: centre.x, y: centre.y + CURSOR_INNER_POINTS },
    ];

    push_quad_outline(painter, inner, PATH_LINE_WIDTH_POINTS, CURSOR_INNER);

    for (step_x, step_y) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let from =
            RegionPoint { x: centre.x + step_x * CURSOR_INNER_POINTS, y: centre.y + step_y * CURSOR_INNER_POINTS };
        let to = RegionPoint { x: centre.x + step_x * CURSOR_ARM_POINTS, y: centre.y + step_y * CURSOR_ARM_POINTS };

        painter.push_line(from, to, PATH_LINE_WIDTH_POINTS, CURSOR_OUTER);
    }
}

fn paint_marker_name(painter: &mut MediaPainter<'_>, place: ClipPlace<'_>, track: &ClipTrack) {
    let Some(marker) = &track.marker else { return };
    if !place.canvas.display.show_names {
        return;
    }

    let anchor = place.point_in(marker.offset_position);
    let colour = marker_area_colour(track, marker, track.selected || track.active);

    painter.push_text_at(
        track.name.clone(),
        RegionPoint { x: anchor.x + POSITION_DASH_OUTER_POINTS, y: anchor.y + MARKER_NAME_DROP_POINTS },
        colour,
    );
}

fn paint_mask(painter: &mut MediaPainter<'_>, place: ClipPlace<'_>) {
    let ClipPlace { picture, canvas } = place;

    if !canvas.masking {
        return;
    }

    let scale = reference_scale_roots().ui_scale_factor;
    let mask_place = |position: [f32; 2]| place.stable_point(mask_point_in(picture, position));
    let overlay = mask_overlay_mark(&canvas.mask, picture);

    for drawn in overlay.into_iter().chain(mask_spline_items(&canvas.mask, scale, &mask_place)) {
        painter.push_item(drawn);
    }
}

pub fn lay_out_clip_overlays(painter: &mut MediaPainter<'_>, area: PointRect, picture: PointRect, canvas: &ClipCanvas) {
    let place = ClipPlace { picture, canvas };

    paint_stable_edge(painter, place);

    for plane_track in &canvas.plane_tracks {
        paint_plane_track(painter, area, place, plane_track);
    }

    for track in &canvas.tracks {
        paint_track_path(painter, place, track);
    }

    for track in &canvas.tracks {
        paint_marker_areas(painter, place, track);
        paint_marker_position(painter, place, track);
        paint_marker_name(painter, place, track);

        let Some(marker) = &track.marker else { continue };

        let centre = place.point_in(marker.offset_position);
        let reach = POSITION_DASH_OUTER_POINTS;
        let side = 2.0 * reach;

        let covered = PointRect::new(centre.x - reach, centre.y - reach, side, side);

        push_name_target(painter, area, covered, track_control(&track.name), &track.name);
    }

    paint_reprojected_tracks(painter, place);
    paint_lens_grid(painter, place);
    paint_mask(painter, place);
    paint_cursor(painter, place);
}
