use melyth_engine_view::engine_view_core::xr_capture_review::XrCaptureReview;

use crate::ffi_view::view::view_core::View;
use melyth_render::view_engine_session::ViewEngineSession;

impl View {
    pub fn toggle_capture_review(&mut self, session: &dyn ViewEngineSession) -> bool {
        if let Some(review) = self.capture_review.take() {
            self.camera = review.previous_camera();
            self.synced_revision = None;

            return true;
        }

        let Some((capture, placed)) = session.reviewed_capture_camera(self.camera) else { return false };

        self.capture_review = Some(XrCaptureReview::reviewing(&capture, self.camera));
        self.camera = placed;
        self.synced_revision = None;

        true
    }

    pub fn follow_capture_review(&mut self, session: &dyn ViewEngineSession) -> bool {
        let Some(review) = self.capture_review.as_ref() else { return false };

        let kept = review.previous_camera();
        let Some((capture, placed)) = session.reviewed_capture_camera(kept) else { return false };

        if review.reviews(&capture) {
            return false;
        }

        self.capture_review = Some(XrCaptureReview::reviewing(&capture, kept));
        self.camera = placed;
        self.synced_revision = None;

        true
    }
}
