use melyth_action_values::preference_values::interface_preferences::shows_developer_extras;
use melyth_action_values::sequencer::strip::kind::StripKind;
use melyth_action_values::sequencer::strip::sequence_editor::SequenceEditor;
use melyth_action_values::sequencer::strip::view::CacheOverlaySettings;
use melyth_engine_session::preview_pictures::{CachedFrameRange, SequencerCachedFrames};
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface_draw::point_rect::PointRect;

use crate::media_editors::media_geometry::SCRUB_HEIGHT_POINTS;

pub const FINAL_LINE_HEIGHT_POINTS: f32 = SCRUB_HEIGHT_POINTS / 6.0;
const RAW_LINE_HEIGHT_POINTS: f32 = 4.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameSpan {
    pub first: f32,
    pub end: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RawCacheLine {
    pub strip: String,
    pub kept: Vec<FrameSpan>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SequencerCacheLines {
    pub final_frames: Option<Vec<FrameSpan>>,
    pub raw_lines: Vec<RawCacheLine>,
}

fn spans_from(start: f32, ranges: &[CachedFrameRange]) -> Vec<FrameSpan> {
    ranges
        .iter()
        .map(|range| FrameSpan { first: start + range.first_frame as f32, end: start + range.end_frame as f32 })
        .collect()
}

pub fn raw_line_rect(strip: PointRect) -> PointRect {
    let bottom = strip.max_y() - 0.5 * RAW_LINE_HEIGHT_POINTS;

    PointRect::new(strip.x, bottom - RAW_LINE_HEIGHT_POINTS, strip.width, RAW_LINE_HEIGHT_POINTS)
}

impl SequencerCacheLines {
    pub fn of(engine: &dyn SnapshotReads, shows_overlays: bool) -> Self {
        let Some(editor) = engine.sequence_editor().filter(|_| shows_overlays) else {
            return SequencerCacheLines::default();
        };
        let developer = shows_developer_extras(&engine.animation_area().defaults);

        SequencerCacheLines::shown(editor, engine.sequencer_cached_frames(), developer)
    }

    fn shown(editor: &SequenceEditor, cached: &SequencerCachedFrames, developer: bool) -> Self {
        let CacheOverlaySettings { shows_cache, shows_raw, shows_final } = editor.view.cache_overlay;

        if !shows_cache {
            return SequencerCacheLines::default();
        }

        let kept_of = |strip| cached.raw_strip_frames.iter().find(|(id, _)| *id == strip).map(|(_, ranges)| ranges);
        let raw_lines = editor
            .current_strips()
            .iter()
            .filter(|strip| {
                shows_raw && developer && !matches!(strip.kind, StripKind::Sound | StripKind::SoundHd)
            })
            .map(|strip| RawCacheLine {
                strip: strip.id.0.to_string(),
                kept: kept_of(strip.id).map_or_else(Vec::new, |ranges| spans_from(strip.content_start(), ranges)),
            })
            .collect();

        SequencerCacheLines {
            final_frames: shows_final.then(|| spans_from(0.0, &cached.final_frames)),
            raw_lines,
        }
    }

    pub fn raw_line_of(&self, strip: &str) -> Option<&RawCacheLine> {
        self.raw_lines.iter().find(|line| line.strip == strip)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::sequencer::strip::Strip;
    use melyth_action_values::sequencer::strip::id::StripId;

    fn timeline() -> SequenceEditor {
        SequenceEditor {
            strips: vec![
                Strip::new(StripId(1), StripKind::Movie, 11, 1),
                Strip::new(StripId(2), StripKind::Sound, 1, 2),
            ]
            .into(),
            ..SequenceEditor::default()
        }
    }

    fn cached() -> SequencerCachedFrames {
        SequencerCachedFrames {
            final_frames: vec![CachedFrameRange { first_frame: 3, end_frame: 5 }],
            raw_strip_frames: vec![(StripId(1), vec![CachedFrameRange { first_frame: 0, end_frame: 2 }])],
        }
    }

    #[test]
    fn only_the_final_frames_are_marked_at_first() {
        let lines = SequencerCacheLines::shown(&timeline(), &cached(), true);

        assert_eq!(lines.final_frames, Some(vec![FrameSpan { first: 3.0, end: 5.0 }]));
        assert_eq!(lines.raw_lines, []);
    }

    #[test]
    fn raw_images_are_marked_from_the_start_of_their_strip_for_developers() {
        let mut editor = timeline();

        editor.view.cache_overlay.shows_raw = true;

        let lines = SequencerCacheLines::shown(&editor, &cached(), true);
        let kept = vec![FrameSpan { first: 11.0, end: 13.0 }];

        assert_eq!(lines.raw_lines, [RawCacheLine { strip: "1".to_owned(), kept }], "a sound has no picture");
        assert_eq!(SequencerCacheLines::shown(&editor, &cached(), false).raw_lines, []);
    }

    #[test]
    fn the_cache_switch_hides_every_line() {
        let mut editor = timeline();

        editor.view.cache_overlay.shows_cache = false;

        assert_eq!(SequencerCacheLines::shown(&editor, &cached(), true), SequencerCacheLines::default());
    }
}
