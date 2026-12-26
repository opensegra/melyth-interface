use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::animation_editors::editor_colours::{BOX_SELECT_EDGE, BOX_SELECT_FILL};
use crate::timeline::frame_view::FrameView;
use crate::timeline::marker_band::{MarkerGesture, MarkerPlot};
use crate::timeline::marker_marks::{MarkerRow, lay_out_marker_row};
use crate::timeline::timeline_geometry::TimelineGeometry;
use crate::timeline::timeline_painter::TimelinePainter;
use crate::timeline::timeline_snapshot::TimelineSnapshot;

const BOX_EDGE_POINTS: f32 = 1.0;

pub fn marker_plot_of(
    snapshot: &TimelineSnapshot,
    geometry: &TimelineGeometry,
    frame_view: FrameView,
) -> Option<MarkerPlot> {
    if snapshot.markers.marks.is_empty() {
        return None;
    }

    MarkerPlot::below(geometry.frame_area, geometry.frame_area.height, frame_view)
}

pub fn lay_out_timeline_markers(
    painter: &mut TimelinePainter<'_>,
    geometry: &TimelineGeometry,
    snapshot: &TimelineSnapshot,
    frame_view: &FrameView,
) {
    let Some(plot) = marker_plot_of(snapshot, geometry, *frame_view) else { return };

    let row = MarkerRow {
        markers: &snapshot.markers.marks,
        are_local: false,
        band: plot.band,
        top: geometry.scrub_strip.max_y(),
        current_frame: snapshot.current_frame,
        text_size_points: painter.text_size(),
        text_height_points: painter.text_height(),
    };

    lay_out_marker_row(painter.draw, &row, &|frame| plot.band.x + frame_view.x_of_frame(frame));
}

pub fn lay_out_marker_gesture(painter: &mut TimelinePainter<'_>, area: PointRect, held: &MarkerGesture) {
    painter.push_clip(area);

    if let Some([start, reached]) = held.box_corners() {
        let (left, top) = (start.x.min(reached.x), start.y.min(reached.y));
        let (right, bottom) = (start.x.max(reached.x), start.y.max(reached.y));

        painter.push_flat_box(PointRect::new(left, top, right - left, bottom - top), BOX_SELECT_FILL);

        for y in [top, bottom] {
            let ends = [RegionPoint { x: left, y }, RegionPoint { x: right, y }];

            painter.push_line(ends[0], ends[1], BOX_EDGE_POINTS, BOX_SELECT_EDGE);
        }
        for x in [left, right] {
            painter.push_vertical_line(x, top, bottom, BOX_EDGE_POINTS, BOX_SELECT_EDGE);
        }
    }
    if let Some(corner) = held.waiting_corner() {
        let ends = [RegionPoint { x: area.x, y: corner.y }, RegionPoint { x: area.max_x(), y: corner.y }];

        painter.push_line(ends[0], ends[1], BOX_EDGE_POINTS, BOX_SELECT_EDGE);
        painter.push_vertical_line(corner.x, area.y, area.max_y(), BOX_EDGE_POINTS, BOX_SELECT_EDGE);
    }

    painter.pop_clip();
}
