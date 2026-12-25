use crate::hit_path::region_event::{KeyModifiers, RegionReply};
use crate::image_editor::image_view_transform::ImageViewTransform;
use crate::media_editors::clip_canvas_snapshot::ClipCanvas;
use crate::media_editors::clip_view_navigation::{ClipViewNavigation, ClipViewPlace};
use crate::media_editors::media_editor_snapshot::MediaContent;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use super::{MediaEditorRegion, PointerGesture};

const ZOOM_PER_SCROLL_POINT: f64 = 0.01;

impl MediaEditorRegion {
    pub(super) fn shown_clip(&self) -> Option<&ClipCanvas> {
        match &self.snapshot.content {
            MediaContent::Clip { clip } => clip.as_ref(),
            MediaContent::Sequencer { .. } => None,
        }
    }

    pub fn clip_view_transform(&self) -> Option<ImageViewTransform> {
        self.clip_view.transform_in(self.geometry().main, self.shown_clip()?, self.pixels_per_point)
    }

    pub fn clip_picture_rect(&self) -> Option<PointRect> {
        self.clip_view_transform().map(|view| view.image_rect())
    }

    pub(super) fn clip_view_at(&self, point: RegionPoint) -> Option<ImageViewTransform> {
        self.clip_view_transform().filter(|view| view.canvas.contains(point))
    }

    pub fn navigate_clip_view(&mut self, navigation: ClipViewNavigation) -> bool {
        let Some(view) = self.clip_view_transform() else { return false };
        let Some(clip) = self.shown_clip() else { return false };
        let Some(placed) = ClipViewPlace::navigated(&view, clip, navigation, self.last_pointer) else { return false };

        self.clip_view = placed;
        self.forget_layout();

        true
    }

    pub(super) fn begin_clip_drag(&mut self, point: RegionPoint, modifiers: KeyModifiers, view: ImageViewTransform) {
        self.gesture = Some(match modifiers.control || modifiers.command {
            true => PointerGesture::ClipZoom { start: point, view },
            false => PointerGesture::ClipPan { last: point },
        });
    }

    pub(super) fn zoom_clip_by_drag(
        &mut self,
        view: &ImageViewTransform,
        start: RegionPoint,
        point: RegionPoint,
        reply: &mut RegionReply,
    ) {
        self.place_clip_view(ClipViewPlace::zoomed_by_drag(view, start, point), reply);
    }

    pub(super) fn pan_clip_by(&mut self, delta: RegionPoint, reply: &mut RegionReply) {
        let Some(view) = self.clip_view_transform() else { return };

        self.place_clip_view(ClipViewPlace::panned(&view, delta), reply);
    }

    pub(super) fn zoom_clip_by_scroll(
        &mut self,
        view: &ImageViewTransform,
        point: RegionPoint,
        zoom_points: f32,
        reply: &mut RegionReply,
    ) {
        let factor = (f64::from(zoom_points) * ZOOM_PER_SCROLL_POINT).exp();

        self.place_clip_view(ClipViewPlace::zoomed(view, view.zoom * factor, Some(point)), reply);
    }

    fn place_clip_view(&mut self, placed: ClipViewPlace, reply: &mut RegionReply) {
        if placed == self.clip_view {
            return;
        }

        self.clip_view = placed;
        self.forget_layout();
        reply.redraw = true;
    }
}
