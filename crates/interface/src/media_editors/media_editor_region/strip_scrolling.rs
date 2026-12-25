use crate::hit_path::region_event::RegionReply;
use crate::media_editors::media_editor_snapshot::MediaEditor;
use crate::media_editors::media_geometry::MediaGeometry;
use melyth_interface_draw::point_rect::RegionPoint;

use super::MediaEditorRegion;

impl MediaEditorRegion {
    pub(super) fn scroll(
        &mut self,
        point: RegionPoint,
        delta_x: f32,
        delta_y: f32,
        geometry: &MediaGeometry,
        reply: &mut RegionReply,
    ) {
        if geometry.header.contains(point) {
            if self.header.scrolled(delta_x, delta_y) {
                self.forget_layout();
                reply.redraw = true;
            }

            return;
        }
        if geometry.preview.is_some_and(|area| area.contains(point)) {
            self.pan_preview_by(RegionPoint { x: delta_x, y: delta_y }, geometry, reply);

            return;
        }
        if self.clip_view_at(point).is_some() {
            self.pan_clip_by(RegionPoint { x: delta_x, y: delta_y }, reply);

            return;
        }
        if !self.shows_strips_at(point, geometry) || (delta_x == 0.0 && delta_y == 0.0) {
            return;
        }

        let mut frame_view = self.frame_view(geometry);

        frame_view.pan_by_points(delta_x);
        frame_view.zoom_by_scroll(delta_y, point.x - geometry.rows.x);
        self.frame_range = Some(frame_view.range);
        self.forget_layout();
        reply.redraw = true;
    }

    pub(super) fn shows_strips_at(&self, point: RegionPoint, geometry: &MediaGeometry) -> bool {
        self.snapshot.editor() == MediaEditor::Sequencer && geometry.strip_area.contains(point)
    }

    pub(super) fn zoom(
        &mut self,
        point: RegionPoint,
        zoom_points: f32,
        geometry: &MediaGeometry,
        reply: &mut RegionReply,
    ) {
        if geometry.preview.is_some_and(|area| area.contains(point)) {
            self.zoom_preview(point, zoom_points, geometry, reply);

            return;
        }
        if zoom_points == 0.0 || !zoom_points.is_finite() {
            return;
        }
        if let Some(view) = self.clip_view_at(point) {
            self.zoom_clip_by_scroll(&view, point, zoom_points, reply);

            return;
        }
        if !self.shows_strips_at(point, geometry) {
            return;
        }

        let mut frame_view = self.frame_view(geometry);

        frame_view.zoom_by_scroll(zoom_points, point.x - geometry.rows.x);
        self.frame_range = Some(frame_view.range);
        self.forget_layout();
        reply.redraw = true;
    }

    pub(super) fn scroll_channels(
        &mut self,
        point: RegionPoint,
        delta_y: f32,
        geometry: &MediaGeometry,
        reply: &mut RegionReply,
    ) {
        if !self.shows_strips_at(point, geometry) {
            return;
        }

        let scrolled = (self.channel_scroll_points + delta_y).clamp(0.0, geometry.furthest_channel_scroll());
        if scrolled == self.channel_scroll_points {
            return;
        }

        self.channel_scroll_points = scrolled;
        self.forget_layout();
        reply.redraw = true;
    }
}
