use melyth_interface_draw::point_rect::RegionPoint;

use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionReply};
use crate::media_editors::media_editor_snapshot::FrameTiming;
use crate::media_editors::media_geometry::MediaGeometry;
use crate::media_editors::media_painter::MediaPainter;
use crate::timeline::marker_band::{MarkerAnswer, MarkerGesture, MarkerPlot};
use crate::timeline::marker_marks::{MarkerRow, lay_out_marker_row};
use crate::timeline::scene_markers::SceneMarkers;

use super::{MediaEditorRegion, PointerGesture, run_operator, timing_of};

impl MediaEditorRegion {
    pub(super) fn marker_plot(&self, geometry: &MediaGeometry) -> Option<MarkerPlot> {
        if self.snapshot.markers.marks.is_empty() || !self.snapshot.sequencer_view().shows_timeline() {
            return None;
        }

        MarkerPlot::below(geometry.rows, geometry.strip_area.height, self.frame_view(geometry))
    }

    pub fn pointer_is_over_markers(&self) -> bool {
        self.timeline_pointer().is_some_and(|point| self.is_over_markers(point, &self.geometry()))
    }

    fn is_over_markers(&self, point: RegionPoint, geometry: &MediaGeometry) -> bool {
        self.marker_plot(geometry).is_some_and(|plot| plot.band.contains(point)) && self.panels_at(point).is_none()
    }

    pub(super) fn holds_marker_box(&self) -> bool {
        matches!(self.gesture, Some(PointerGesture::Markers(MarkerGesture::WaitingBox { .. })))
    }

    pub fn arm_marker_box(&mut self) -> bool {
        if self.marker_plot(&self.geometry()).is_none() {
            return false;
        }

        let corner = self.last_pointer.unwrap_or_default();

        self.gesture = Some(PointerGesture::Markers(MarkerGesture::WaitingBox { corner }));
        self.forget_layout();

        true
    }

    fn adopt_marker_answer(&mut self, answer: MarkerAnswer, reply: &mut RegionReply) {
        self.gesture = answer.gesture.map(PointerGesture::Markers);

        if let Some(operation) = answer.operation {
            run_operator(reply, operation);
        }

        self.forget_layout();
        reply.redraw = true;
    }

    pub(super) fn pressed_markers(
        &mut self,
        (point, button): (RegionPoint, LogicalPointerButton),
        (modifiers, clicks): (KeyModifiers, u8),
        geometry: &MediaGeometry,
        reply: &mut RegionReply,
    ) -> bool {
        if let Some(PointerGesture::Markers(waiting)) = &self.gesture {
            let placed = waiting.placed_at(point, modifiers).filter(|_| button == LogicalPointerButton::Primary);

            self.adopt_marker_answer(MarkerAnswer { gesture: placed, operation: None }, reply);

            return true;
        }

        let is_pressed = button == LogicalPointerButton::Primary
            && !modifiers.option
            && self.gesture.is_none()
            && self.is_over_markers(point, geometry);
        let Some(plot) = self.marker_plot(geometry).filter(|_| is_pressed) else { return false };

        let current_frame = timing_of(&self.snapshot).map_or(0.0, |timing| timing.current_frame);
        let answer = plot.pressed(&self.snapshot.markers, current_frame, (point, modifiers, clicks));

        self.adopt_marker_answer(answer, reply);

        true
    }

    pub(super) fn moved_markers(&mut self, point: RegionPoint, reply: &mut RegionReply) -> bool {
        let Some(PointerGesture::Markers(held)) = &self.gesture else { return false };

        self.adopt_marker_answer(held.clone().moved_to(point), reply);

        true
    }

    pub(super) fn release_markers(&mut self, held: MarkerGesture, reply: &mut RegionReply) {
        let answer = match self.marker_plot(&self.geometry()) {
            Some(plot) => plot.released(held),
            None => MarkerAnswer::default(),
        };

        self.adopt_marker_answer(answer, reply);
    }

    pub(super) fn marker_box_corners(&self) -> Option<[RegionPoint; 2]> {
        match &self.gesture {
            Some(PointerGesture::Markers(held)) => held.box_corners(),
            _ => None,
        }
    }

    pub(super) fn waiting_marker_corner(&self) -> Option<RegionPoint> {
        match &self.gesture {
            Some(PointerGesture::Markers(held)) => held.waiting_corner(),
            _ => None,
        }
    }
}

pub(super) fn lay_out_media_markers(
    painter: &mut MediaPainter<'_>,
    geometry: &MediaGeometry,
    plot: &MarkerPlot,
    (markers, timing): (&SceneMarkers, &FrameTiming),
) {
    let row = MarkerRow {
        markers: &markers.marks,
        are_local: false,
        band: plot.band,
        top: geometry.scrub_strip.max_y(),
        current_frame: timing.current_frame,
        text_size_points: painter.text_size(),
        text_height_points: painter.line_height(),
    };

    lay_out_marker_row(painter.draw, &row, &|frame| plot.band.x + plot.frames.x_of_frame(frame));
}
