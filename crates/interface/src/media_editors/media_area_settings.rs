use melyth_action_values::video_editing::clip_editor_state::ClipMarkerDisplay;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::preference_defaults::PreferenceDefaults;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::mask_overlay::mask_pivot::{BOUNDS_PIVOT, CURSOR_PIVOT, MEDIAN_PIVOT, ORIGINS_PIVOT};
use crate::region::clip_editor_rows::choice_row;
use crate::region::live_property::LiveProperty;
use crate::region::text_editor_rows::{settable_row, whole_number_of};

pub const PIVOT_PATH: &str = "SpaceClipEditor.pivot_point";
pub const CLIP_PIVOTS: [(&str, &str, &str); 4] = [
    (BOUNDS_PIVOT, "Bounding Box Center", "PIVOT_BOUNDBOX"),
    (CURSOR_PIVOT, "2D Cursor", "PIVOT_CURSOR"),
    (ORIGINS_PIVOT, "Individual Origins", "PIVOT_INDIVIDUAL"),
    (MEDIAN_PIVOT, "Median Point", "PIVOT_MEDIAN"),
];
const PATH_LENGTH_PATH: &str = "SpaceClipEditor.path_length";
pub const ANNOTATION_SOURCE_PATH: &str = "SpaceClipEditor.annotation_source";
const CLIP_SOURCE: &str = "CLIP";
const TRACK_SOURCE: &str = "TRACK";
const ANNOTATION_SOURCES: [(&str, &str, bool); 2] = [(CLIP_SOURCE, "Clip", false), (TRACK_SOURCE, "Track", true)];
const STANDARD_PATH_LENGTH: i64 = 20;
const LONGEST_PATH: i64 = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MediaAreaFlag {
    MarkerPattern,
    MarkerSearch,
    TrackPath,
    DisabledMarkers,
    MarkerNames,
    TinyMarkers,
    RedChannel,
    GreenChannel,
    BlueChannel,
    GrayscalePreview,
    MutedFootage,
    ClipCursor,
    ClipOverlays,
    ClipAnnotations,
    TimelineGrid,
    StripNames,
    StripSources,
    StripDurations,
    StripColourTags,
    StablePicture,
    LensCalibration,
    DistortionGrid,
    SolvedMarkers,
    CacheMarks,
    ComposedCache,
    SourceCache,
    SequencerTimecode,
    ClipTimecode,
    LockedTime,
    ClampedView,
    ClipMetadata,
    ScrubbingRegion,
    TransformPreview,
}

impl MediaAreaFlag {
    pub const EVERY: [MediaAreaFlag; 33] = [
        MediaAreaFlag::MarkerPattern,
        MediaAreaFlag::MarkerSearch,
        MediaAreaFlag::TrackPath,
        MediaAreaFlag::DisabledMarkers,
        MediaAreaFlag::MarkerNames,
        MediaAreaFlag::TinyMarkers,
        MediaAreaFlag::RedChannel,
        MediaAreaFlag::GreenChannel,
        MediaAreaFlag::BlueChannel,
        MediaAreaFlag::GrayscalePreview,
        MediaAreaFlag::MutedFootage,
        MediaAreaFlag::ClipCursor,
        MediaAreaFlag::ClipOverlays,
        MediaAreaFlag::ClipAnnotations,
        MediaAreaFlag::TimelineGrid,
        MediaAreaFlag::StripNames,
        MediaAreaFlag::StripSources,
        MediaAreaFlag::StripDurations,
        MediaAreaFlag::StripColourTags,
        MediaAreaFlag::StablePicture,
        MediaAreaFlag::LensCalibration,
        MediaAreaFlag::DistortionGrid,
        MediaAreaFlag::SolvedMarkers,
        MediaAreaFlag::CacheMarks,
        MediaAreaFlag::ComposedCache,
        MediaAreaFlag::SourceCache,
        MediaAreaFlag::SequencerTimecode,
        MediaAreaFlag::ClipTimecode,
        MediaAreaFlag::LockedTime,
        MediaAreaFlag::ClampedView,
        MediaAreaFlag::ClipMetadata,
        MediaAreaFlag::ScrubbingRegion,
        MediaAreaFlag::TransformPreview,
    ];

    pub const fn path(self) -> &'static str {
        match self {
            MediaAreaFlag::MarkerPattern => "SpaceClipEditor.show_marker_pattern",
            MediaAreaFlag::MarkerSearch => "SpaceClipEditor.show_marker_search",
            MediaAreaFlag::TrackPath => "SpaceClipEditor.show_track_path",
            MediaAreaFlag::DisabledMarkers => "SpaceClipEditor.show_disabled",
            MediaAreaFlag::MarkerNames => "SpaceClipEditor.show_names",
            MediaAreaFlag::TinyMarkers => "SpaceClipEditor.show_tiny_markers",
            MediaAreaFlag::RedChannel => "SpaceClipEditor.show_red_channel",
            MediaAreaFlag::GreenChannel => "SpaceClipEditor.show_green_channel",
            MediaAreaFlag::BlueChannel => "SpaceClipEditor.show_blue_channel",
            MediaAreaFlag::GrayscalePreview => "SpaceClipEditor.use_grayscale_preview",
            MediaAreaFlag::MutedFootage => "SpaceClipEditor.use_mute_footage",
            MediaAreaFlag::ClipCursor => "SpaceClipOverlay.show_cursor",
            MediaAreaFlag::ClipOverlays => "SpaceClipOverlay.show_overlays",
            MediaAreaFlag::ClipAnnotations => "SpaceClipEditor.show_annotation",
            MediaAreaFlag::TimelineGrid => "SequencerTimelineOverlay.show_grid",
            MediaAreaFlag::StripNames => "SequencerTimelineOverlay.show_strip_name",
            MediaAreaFlag::StripSources => "SequencerTimelineOverlay.show_strip_source",
            MediaAreaFlag::StripDurations => "SequencerTimelineOverlay.show_strip_duration",
            MediaAreaFlag::StripColourTags => "SequencerTimelineOverlay.show_strip_tag_color",
            MediaAreaFlag::StablePicture => "SpaceClipEditor.show_stable",
            MediaAreaFlag::LensCalibration => "SpaceClipEditor.use_manual_calibration",
            MediaAreaFlag::DistortionGrid => "SpaceClipEditor.show_grid",
            MediaAreaFlag::SolvedMarkers => "SpaceClipEditor.show_bundles",
            MediaAreaFlag::CacheMarks => "SequencerCacheOverlay.show_cache",
            MediaAreaFlag::ComposedCache => "SequencerCacheOverlay.show_cache_final_out",
            MediaAreaFlag::SourceCache => "SequencerCacheOverlay.show_cache_raw",
            MediaAreaFlag::SequencerTimecode => "SpaceSequenceEditor.show_seconds",
            MediaAreaFlag::ClipTimecode => "SpaceClipEditor.show_seconds",
            MediaAreaFlag::LockedTime => "Space.show_locked_time",
            MediaAreaFlag::ClampedView => "SpaceSequenceEditor.use_clamp_view",
            MediaAreaFlag::ClipMetadata => "SpaceClipEditor.show_metadata",
            MediaAreaFlag::ScrubbingRegion => "SpaceSequenceEditor.show_scrubbing_region",
            MediaAreaFlag::TransformPreview => "SpaceSequenceEditor.show_transform_preview",
        }
    }

    pub const fn standard(self) -> bool {
        !matches!(
            self,
            MediaAreaFlag::MarkerSearch
                | MediaAreaFlag::MarkerNames
                | MediaAreaFlag::TinyMarkers
                | MediaAreaFlag::GrayscalePreview
                | MediaAreaFlag::MutedFootage
                | MediaAreaFlag::StablePicture
                | MediaAreaFlag::LensCalibration
                | MediaAreaFlag::DistortionGrid
                | MediaAreaFlag::SolvedMarkers
                | MediaAreaFlag::SourceCache
                | MediaAreaFlag::ClipTimecode
                | MediaAreaFlag::LockedTime
                | MediaAreaFlag::ClampedView
                | MediaAreaFlag::ClipMetadata
                | MediaAreaFlag::ScrubbingRegion
        )
    }

    pub fn of_path(path: &str) -> Option<MediaAreaFlag> {
        Self::EVERY.into_iter().find(|flag| flag.path() == path)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ClipPictureLook {
    pub channels: [bool; 3],
    pub grayscale: bool,
    pub muted: bool,
}

impl Default for ClipPictureLook {
    fn default() -> Self {
        Self { channels: [true; 3], grayscale: false, muted: false }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimelineOverlays {
    pub grid: bool,
    pub strip_names: bool,
    pub strip_sources: bool,
    pub strip_durations: bool,
    pub strip_colour_tags: bool,
    pub retiming: bool,
}

impl Default for TimelineOverlays {
    fn default() -> Self {
        Self {
            grid: true,
            strip_names: true,
            strip_sources: true,
            strip_durations: true,
            strip_colour_tags: true,
            retiming: true,
        }
    }
}

#[derive(Clone, Copy)]
pub struct MediaAreaSettings<'read> {
    defaults: &'read PreferenceDefaults,
    area: &'read str,
}

fn pivot_word(stored: &str) -> Option<&'static str> {
    CLIP_PIVOTS.into_iter().map(|(word, ..)| word).find(|word| *word == stored)
}

pub fn changed_area_pivot(area: &str, pivot: &str) -> Option<PreferenceDefaults> {
    let mut changed = PreferenceDefaults::default();

    changed.set(&stored_key(area, PIVOT_PATH), pivot_word(pivot)?);

    Some(changed)
}

fn stored_key(area: &str, path: &str) -> String {
    format!("media.{area}.{path}")
}

impl<'read> MediaAreaSettings<'read> {
    pub fn of(engine: &'read dyn SnapshotReads, area: &'read str) -> Self {
        Self { defaults: &engine.animation_area().defaults, area }
    }

    pub fn shows(&self, flag: MediaAreaFlag) -> bool {
        self.defaults.flag(&stored_key(self.area, flag.path()), flag.standard())
    }

    pub fn path_length(&self) -> i64 {
        self.defaults.whole_number(&stored_key(self.area, PATH_LENGTH_PATH), STANDARD_PATH_LENGTH)
    }

    pub fn annotates_track(&self) -> bool {
        self.defaults.flag(&stored_key(self.area, ANNOTATION_SOURCE_PATH), false)
    }

    pub fn pivot(&self) -> &'static str {
        let stored = self.defaults.text(&stored_key(self.area, PIVOT_PATH));

        stored.and_then(pivot_word).unwrap_or(MEDIAN_PIVOT)
    }

    pub fn marker_display(&self) -> ClipMarkerDisplay {
        ClipMarkerDisplay {
            show_marker_pattern: self.shows(MediaAreaFlag::MarkerPattern),
            show_marker_search: self.shows(MediaAreaFlag::MarkerSearch),
            show_track_path: self.shows(MediaAreaFlag::TrackPath),
            show_tiny_markers: self.shows(MediaAreaFlag::TinyMarkers),
            show_names: self.shows(MediaAreaFlag::MarkerNames),
            hide_disabled: !self.shows(MediaAreaFlag::DisabledMarkers),
            path_length_frames: self.path_length() as i32,
        }
    }

    pub fn picture_look(&self) -> ClipPictureLook {
        ClipPictureLook {
            channels: [MediaAreaFlag::RedChannel, MediaAreaFlag::GreenChannel, MediaAreaFlag::BlueChannel]
                .map(|channel| self.shows(channel)),
            grayscale: self.shows(MediaAreaFlag::GrayscalePreview),
            muted: self.shows(MediaAreaFlag::MutedFootage),
        }
    }

    pub fn timeline_overlays(&self, shows_overlays: bool) -> TimelineOverlays {
        TimelineOverlays {
            grid: shows_overlays && self.shows(MediaAreaFlag::TimelineGrid),
            strip_names: shows_overlays && self.shows(MediaAreaFlag::StripNames),
            strip_sources: shows_overlays && self.shows(MediaAreaFlag::StripSources),
            strip_durations: shows_overlays && self.shows(MediaAreaFlag::StripDurations),
            strip_colour_tags: self.shows(MediaAreaFlag::StripColourTags),
            retiming: shows_overlays,
        }
    }

    pub fn row_at(&self, path: &str) -> Option<LiveProperty> {
        if path == PATH_LENGTH_PATH {
            let control = PropertyControl::Number {
                minimum: 0.0,
                maximum: LONGEST_PATH as f64,
                step: 1.0,
                precision: 0,
                unit: None,
                soft_range: None,
            };

            return Some(settable_row(ShownValue::Whole(self.path_length()), control));
        }

        if path == ANNOTATION_SOURCE_PATH {
            return Some(choice_row(&ANNOTATION_SOURCES, self.annotates_track()));
        }

        if path == PIVOT_PATH {
            let options = CLIP_PIVOTS.map(|(word, label, _)| (word, label, word));

            return Some(choice_row(&options, self.pivot()));
        }

        let flag = MediaAreaFlag::of_path(path)?;

        Some(settable_row(ShownValue::Flag(self.shows(flag)), PropertyControl::Toggle))
    }
}

pub fn changed_area_flag(area: &str, flag: MediaAreaFlag, shown: bool) -> PreferenceDefaults {
    let mut changed = PreferenceDefaults::default();

    changed.set(&stored_key(area, flag.path()), shown);

    changed
}

pub fn changed_area_row(area: &str, path: &str, shown: &ShownValue) -> Option<PreferenceDefaults> {
    if path == PATH_LENGTH_PATH {
        let mut changed = PreferenceDefaults::default();

        changed.set(&stored_key(area, path), whole_number_of(shown)?.clamp(0, LONGEST_PATH));

        return Some(changed);
    }

    if path == ANNOTATION_SOURCE_PATH {
        let ShownValue::Choice(source) = shown else { return None };
        let mut changed = PreferenceDefaults::default();

        changed.set(&stored_key(area, path), source == TRACK_SOURCE);

        return Some(changed);
    }

    if path == PIVOT_PATH {
        let ShownValue::Choice(pivot) = shown else { return None };

        return changed_area_pivot(area, pivot);
    }

    let (Some(flag), ShownValue::Flag(on)) = (MediaAreaFlag::of_path(path), shown) else { return None };

    Some(changed_area_flag(area, flag, *on))
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: &str = "Editing#4";

    fn shown_after(changed: &PreferenceDefaults, area: &str, flag: MediaAreaFlag) -> bool {
        MediaAreaSettings { defaults: changed, area }.shows(flag)
    }

    #[test]
    fn a_changed_row_reaches_only_its_own_area() {
        let changed = changed_area_row(AREA, "SpaceClipEditor.show_names", &ShownValue::Flag(true))
            .unwrap_or_else(|| panic!("the row is a setting of the area"));

        assert!(shown_after(&changed, AREA, MediaAreaFlag::MarkerNames));
        assert!(!shown_after(&changed, "Editing#5", MediaAreaFlag::MarkerNames));
    }

    #[test]
    fn a_new_area_shows_the_reference_s_standard_markers() {
        let stored = PreferenceDefaults::default();
        let settings = MediaAreaSettings { defaults: &stored, area: AREA };

        assert_eq!(settings.marker_display(), ClipMarkerDisplay::default());
        assert_eq!(settings.picture_look(), ClipPictureLook::default());
        assert_eq!(settings.timeline_overlays(true), TimelineOverlays::default());
    }

    #[test]
    fn hidden_overlays_keep_the_colour_tags() {
        let stored = PreferenceDefaults::default();
        let overlays = MediaAreaSettings { defaults: &stored, area: AREA }.timeline_overlays(false);

        assert!(overlays.strip_colour_tags);
        assert!(!overlays.grid && !overlays.strip_names && !overlays.strip_durations);
    }

    #[test]
    fn the_path_length_stays_in_its_range() {
        let changed = changed_area_row(AREA, PATH_LENGTH_PATH, &ShownValue::Whole(90))
            .unwrap_or_else(|| panic!("the row is a setting of the area"));

        assert_eq!(MediaAreaSettings { defaults: &changed, area: AREA }.path_length(), LONGEST_PATH);
    }

    #[test]
    fn the_annotation_source_is_kept_for_each_area() {
        let changed = changed_area_row(AREA, ANNOTATION_SOURCE_PATH, &ShownValue::Choice(TRACK_SOURCE.to_owned()))
            .unwrap_or_else(|| panic!("the row is a setting of the area"));

        assert!(MediaAreaSettings { defaults: &changed, area: AREA }.annotates_track());
        assert!(!MediaAreaSettings { defaults: &changed, area: "Editing#5" }.annotates_track());
    }

    #[test]
    fn the_pivot_is_kept_for_each_area_and_starts_at_the_median() {
        let changed = changed_area_row(AREA, PIVOT_PATH, &ShownValue::Choice(CURSOR_PIVOT.to_owned()))
            .unwrap_or_else(|| panic!("the row is a setting of the area"));

        assert_eq!(MediaAreaSettings { defaults: &changed, area: AREA }.pivot(), CURSOR_PIVOT);
        assert_eq!(MediaAreaSettings { defaults: &changed, area: "Editing#5" }.pivot(), MEDIAN_PIVOT);
        assert!(changed_area_row(AREA, PIVOT_PATH, &ShownValue::Choice("ACTIVE_ELEMENT".to_owned())).is_none());
    }

    #[test]
    fn a_row_of_the_engine_is_left_to_it() {
        assert!(changed_area_row(AREA, "SpaceClipEditor.show_mask_spline", &ShownValue::Flag(true)).is_none());
    }
}
