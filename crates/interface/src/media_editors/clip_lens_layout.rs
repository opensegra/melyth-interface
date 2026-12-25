use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::media_editors::clip_canvas_snapshot::ClipCanvas;
use crate::media_editors::media_colours::{
    LENS_GRID, STABLE_EDGE_DARK, STABLE_EDGE_LIGHT, TRACK_AWAY_FROM_MARKER, TRACK_CLOSE_TO_MARKER,
};
use crate::media_editors::media_painter::MediaPainter;

const LENS_LINE_WIDTH_POINTS: f32 = 1.0;
const REPROJECTED_POINT_SIDE_POINTS: f32 = 3.0;
const STABLE_EDGE_DASH_POINTS: f32 = 6.0;
const MOST_EDGE_DASHES: f32 = 512.0;
const FRAME_CORNERS: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

#[derive(Clone, Copy)]
pub struct ClipPlace<'canvas> {
    pub picture: PointRect,
    pub canvas: &'canvas ClipCanvas,
}

impl ClipPlace<'_> {
    pub fn frame_point(&self, position: [f32; 2]) -> RegionPoint {
        let picture = self.picture;

        RegionPoint { x: picture.x + position[0] * picture.width, y: picture.max_y() - position[1] * picture.height }
    }

    pub fn point_in(&self, position: [f32; 2]) -> RegionPoint {
        self.frame_point(self.canvas.stable_position(position))
    }

    pub fn stable_point(&self, point: RegionPoint) -> RegionPoint {
        let picture = self.picture;

        self.point_in([(point.x - picture.x) / picture.width, (picture.max_y() - point.y) / picture.height])
    }
}

fn paint_dashed_edge(painter: &mut MediaPainter<'_>, from: RegionPoint, to: RegionPoint) {
    let (across, down) = (to.x - from.x, to.y - from.y);
    let dashes = (across.hypot(down) / STABLE_EDGE_DASH_POINTS).ceil().clamp(1.0, MOST_EDGE_DASHES);
    let along = |step: f32| RegionPoint { x: from.x + across * step / dashes, y: from.y + down * step / dashes };

    for dash in 0..dashes as usize {
        let colour = if dash % 2 == 0 { STABLE_EDGE_LIGHT } else { STABLE_EDGE_DARK };

        painter.push_line(along(dash as f32), along(dash as f32 + 1.0), LENS_LINE_WIDTH_POINTS, colour);
    }
}

pub fn paint_stable_edge(painter: &mut MediaPainter<'_>, place: ClipPlace<'_>) {
    if place.canvas.lens.stable_frame.is_none() {
        return;
    }

    let corners = FRAME_CORNERS.map(|corner| place.point_in(corner));

    for index in 0..corners.len() {
        paint_dashed_edge(painter, corners[index], corners[(index + 1) % corners.len()]);
    }
}

pub fn paint_lens_grid(painter: &mut MediaPainter<'_>, place: ClipPlace<'_>) {
    for line in &place.canvas.lens.grid_lines {
        for pair in line.windows(2) {
            painter.push_line(place.point_in(pair[0]), place.point_in(pair[1]), LENS_LINE_WIDTH_POINTS, LENS_GRID);
        }
    }
}

pub fn paint_reprojected_tracks(painter: &mut MediaPainter<'_>, place: ClipPlace<'_>) {
    let side = REPROJECTED_POINT_SIDE_POINTS;

    for track in &place.canvas.lens.reprojected_tracks {
        let centre = place.point_in(track.position);
        let colour = if track.is_close { TRACK_CLOSE_TO_MARKER } else { TRACK_AWAY_FROM_MARKER };

        painter.push_flat_box(PointRect::new(centre.x - 0.5 * side, centre.y - 0.5 * side, side, side), colour);
    }
}
