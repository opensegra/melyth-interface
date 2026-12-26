use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{LogicalPointerButton, RegionCommand, RegionReply};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::media_editors::media_editor_operators::MediaEditorOperator;
use crate::media_editors::media_geometry::MediaGeometry;
use crate::media_editors::sequencer_preview_snapshot::SequencerPreview;
use crate::media_editors::sequencer_preview_view::{PreviewBorderPurpose, PreviewView};

use super::MediaEditorRegion;

use super::PointerGesture;

impl MediaEditorRegion {
    pub fn preview_rect(&self) -> Option<PointRect> {
        self.geometry().preview
    }

    pub fn preview_view(&self) -> Option<PreviewView> {
        let preview = self.snapshot.sequencer_preview()?;
        let area = self.geometry().preview?;

        Some(self.preview_view.unwrap_or_else(|| PreviewView::fitted_to(area, preview)))
    }

    pub fn preview_of(&self) -> Option<&SequencerPreview> {
        self.snapshot.sequencer_preview()
    }

    pub fn pointer_is_in_preview(&self, geometry: &MediaGeometry) -> bool {
        let Some(area) = geometry.preview else { return false };

        match self.last_pointer {
            Some(point) => area.contains(point),
            None => !self.snapshot.sequencer_view().shows_timeline(),
        }
    }

    pub fn preview_view_in(&self, area: PointRect) -> PreviewView {
        match (self.preview_view, self.preview_of()) {
            (Some(placed), _) => placed,
            (None, Some(preview)) => PreviewView::fitted_to(area, preview),
            (None, None) => PreviewView::default(),
        }
    }

    pub fn press_in_preview(
        &mut self,
        point: RegionPoint,
        button: LogicalPointerButton,
        geometry: &MediaGeometry,
        reply: &mut RegionReply,
    ) {
        let Some(area) = geometry.preview else { return };

        if button == LogicalPointerButton::Middle {
            self.gesture = Some(PointerGesture::PreviewPan { last: point });

            return;
        }
        if button != LogicalPointerButton::Primary {
            return;
        }

        let placed = self.preview_view_in(area);
        let location = placed.frame_point_at(area, point);

        if self.preview_of().is_some_and(|preview| preview.edits_text) {
            reply.commands.push(RegionCommand::RunOperator {
                operation: crate::hit_path::pressed_operation::PressedOperation::MediaEditor(
                    MediaEditorOperator::SetPreviewTextCursor { location },
                ),
            });
            reply.redraw = true;
        }
    }

    pub fn pan_preview_by(&mut self, delta: RegionPoint, geometry: &MediaGeometry, reply: &mut RegionReply) {
        let Some(area) = geometry.preview else { return };

        let mut placed = self.preview_view_in(area);

        placed.panned_by_points(area, delta);
        self.preview_view = Some(placed);
        self.forget_layout();
        reply.redraw = true;
    }

    pub fn zoom_preview(
        &mut self,
        point: RegionPoint,
        zoom_points: f32,
        geometry: &MediaGeometry,
        reply: &mut RegionReply,
    ) {
        let Some(area) = geometry.preview else { return };
        if zoom_points == 0.0 || !zoom_points.is_finite() {
            return;
        }

        self.preview_view = Some(self.preview_view_in(area).zoomed_by_scroll(area, point, zoom_points));
        self.forget_layout();
        reply.redraw = true;
    }

    pub fn begin_preview_border(
        &mut self,
        geometry: &MediaGeometry,
        purpose: PreviewBorderPurpose,
        reply: &mut RegionReply,
    ) {
        let Some(area) = geometry.preview else { return };

        let placed = self.preview_view_in(area);
        let centre = placed.centre();

        self.gesture = Some(PointerGesture::PreviewBorder { start: None, corner: centre, purpose });
        self.forget_layout();
        reply.redraw = true;
    }

    pub fn start_preview_border(&mut self, purpose: PreviewBorderPurpose) -> bool {
        let geometry = self.geometry();
        let mut reply = RegionReply::default();

        self.begin_preview_border(&geometry, purpose, &mut reply);

        reply.redraw
    }

    pub fn pressed_preview_border(
        &mut self,
        point: RegionPoint,
        button: LogicalPointerButton,
        geometry: &MediaGeometry,
        reply: &mut RegionReply,
    ) -> bool {
        let Some(PointerGesture::PreviewBorder { start: None, purpose, .. }) = self.gesture else { return false };

        let pressed_area = geometry.preview.filter(|area| area.contains(point));

        self.gesture = match (button, pressed_area) {
            (LogicalPointerButton::Primary, Some(area)) => {
                let pressed = self.preview_view_in(area).frame_point_at(area, point);

                Some(PointerGesture::PreviewBorder { start: Some(pressed), corner: pressed, purpose })
            }
            _ => None,
        };
        self.forget_layout();
        reply.redraw = true;

        true
    }

    pub fn finish_preview_border(
        &mut self,
        (start, corner): ([f32; 2], [f32; 2]),
        purpose: PreviewBorderPurpose,
        reply: &mut RegionReply,
    ) {
        self.forget_layout();
        reply.redraw = true;

        if purpose == PreviewBorderPurpose::Zoom {
            if let Some(area) = self.geometry().preview {
                self.preview_view = Some(self.preview_view_in(area).zoomed_to_border(start, corner));
            }

            return;
        }

        let region = [
            start[0].min(corner[0]).clamp(0.0, 1.0),
            start[1].min(corner[1]).clamp(0.0, 1.0),
            start[0].max(corner[0]).clamp(0.0, 1.0),
            start[1].max(corner[1]).clamp(0.0, 1.0),
        ];

        if region[0] < region[2] && region[1] < region[3] {
            let operation = PressedOperation::MediaEditor(MediaEditorOperator::ViewGhostBorder { region });

            reply.commands.push(RegionCommand::RunOperator { operation });
        }
    }

    pub fn zoom_preview_to_ratio(&mut self, geometry: &MediaGeometry, ratio: f32) {
        let (Some(area), Some(preview)) = (geometry.preview, self.preview_of()) else { return };

        let placed = self.preview_view_in(area).zoomed_to_ratio(area, preview, ratio);

        self.preview_view = Some(placed);
    }
}
