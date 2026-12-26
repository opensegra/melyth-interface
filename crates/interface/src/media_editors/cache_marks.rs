use std::collections::HashMap;

use melyth_engine_session::preview_pictures::SequencerCachedFrames;

use crate::media_editors::media_area_settings::{MediaAreaFlag, MediaAreaSettings};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameSpan {
    pub first: i32,
    pub end: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CacheMarks {
    pub composed: Option<Vec<FrameSpan>>,
    pub of_strips: Option<HashMap<String, Vec<FrameSpan>>>,
}

fn add_frame(spans: &mut Vec<FrameSpan>, frame: i32) {
    match spans.last_mut() {
        Some(last) if last.end == frame => last.end = frame + 1,
        _ => spans.push(FrameSpan { first: frame, end: frame + 1 }),
    }
}

impl CacheMarks {
    pub fn of(cached: &SequencerCachedFrames, settings: &MediaAreaSettings<'_>, shows_overlays: bool) -> CacheMarks {
        if !shows_overlays || !settings.shows(MediaAreaFlag::CacheMarks) {
            return CacheMarks::default();
        }

        let composed = settings.shows(MediaAreaFlag::ComposedCache).then(|| {
            let mut spans = Vec::new();

            for frame in &cached.composed {
                add_frame(&mut spans, *frame);
            }

            spans
        });
        let of_strips = settings.shows(MediaAreaFlag::SourceCache).then(|| {
            let mut spans: HashMap<String, Vec<FrameSpan>> = HashMap::new();

            for (strip, frame) in &cached.of_strips {
                add_frame(spans.entry(strip.0.to_string()).or_default(), *frame);
            }

            spans
        });

        CacheMarks { composed, of_strips }
    }

    pub fn shown_to(self, developer: bool) -> CacheMarks {
        CacheMarks { of_strips: self.of_strips.filter(|_| developer), ..self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbouring_frames_share_a_span() {
        let mut spans = Vec::new();

        for frame in [3, 4, 5, 9] {
            add_frame(&mut spans, frame);
        }

        assert_eq!(spans, [FrameSpan { first: 3, end: 6 }, FrameSpan { first: 9, end: 10 }]);
    }

    #[test]
    fn source_marks_are_for_developers() {
        let marks = CacheMarks { composed: Some(Vec::new()), of_strips: Some(HashMap::new()) };

        assert_eq!(marks.clone().shown_to(true), marks);
        assert_eq!(marks.shown_to(false), CacheMarks { composed: Some(Vec::new()), of_strips: None });
    }
}
