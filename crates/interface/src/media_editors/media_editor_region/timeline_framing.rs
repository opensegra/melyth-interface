use crate::animation_editors::animation_snapshot::FrameRange;
use crate::animation_editors::view_framing::with_key_margin;
use crate::media_editors::media_editor_snapshot::{MediaContent, SequencerStrip};
use crate::media_editors::media_geometry::{CHANNEL_HEIGHT_POINTS, MediaGeometry};

use super::{MediaEditorRegion, timing_of};

const FRAME_SELECTED_MARGIN_SECONDS: f32 = 1.0;

impl MediaEditorRegion {
    fn timeline_bounds(&self) -> Option<(f32, f32)> {
        let MediaContent::Sequencer { timing, strips, .. } = &self.snapshot.content else { return None };

        let mut first = timing.frame_start as f32;
        let mut last = timing.frame_end as f32 + 1.0;

        for strip in strips {
            first = first.min(strip.frame_start - 1.0);
            last = last.max(strip.frame_end + 1.0);
        }

        Some((first, last))
    }

    pub(super) fn frame_every_strip(&mut self) {
        let Some((first, last)) = self.timeline_bounds() else { return };

        self.frame_range = Some(FrameRange { first, last: last.max(first + 1.0) });
        self.channel_scroll_points = 0.0;
    }

    pub(super) fn frame_scene_range(&mut self, geometry: &MediaGeometry) {
        let Some(timing) = timing_of(&self.snapshot) else { return };

        let first = timing.frame_start as f32;
        let last = (timing.frame_end as f32).max(first + 1.0);

        self.frame_range = Some(with_key_margin(FrameRange { first, last }, geometry.rows.width));
    }

    pub(super) fn frame_selected_strips(&mut self, geometry: &MediaGeometry) {
        let MediaContent::Sequencer { timing, strips, .. } = &self.snapshot.content else { return };

        let selected: Vec<&SequencerStrip> = strips.iter().filter(|strip| strip.selected).collect();
        if selected.is_empty() {
            return;
        }

        let margin = FRAME_SELECTED_MARGIN_SECONDS * timing.frames_per_second.max(1.0);
        let first = selected.iter().fold(f32::MAX, |low, strip| low.min(strip.frame_start)) - margin;
        let last = selected.iter().fold(f32::MIN, |high, strip| high.max(strip.frame_end)) + margin;
        let lowest_channel = selected.iter().fold(u32::MAX, |low, strip| low.min(strip.channel));

        self.frame_range = Some(FrameRange { first, last: last.max(first + 1.0) });
        self.channel_scroll_points = ((lowest_channel.saturating_sub(1)) as f32 * CHANNEL_HEIGHT_POINTS)
            .clamp(0.0, self.furthest_channel_scroll(geometry));
    }

    pub(super) fn centre_on_current_frame(&mut self, geometry: &MediaGeometry) {
        let Some(timing) = timing_of(&self.snapshot).copied() else { return };

        let view = self.frame_view(geometry);
        let half = 0.5 * view.range.span();

        self.frame_range = Some(FrameRange { first: timing.current_frame - half, last: timing.current_frame + half });
    }
}
