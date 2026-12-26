use crate::animation_editors::animation_snapshot::FrameRange;
use crate::region::frame_clock::FrameClock;
use crate::timeline::scene_markers::SceneMarkers;
use melyth_action_values::document::keyframe::KeyframeType;
use melyth_interface_draw::cache_strips::cache_strip::{CacheDisplaySettings, CacheStrip};

pub const FIRST_DEFAULT_FRAME: i32 = 1;
pub const LAST_DEFAULT_FRAME: i32 = 250;
pub const DEFAULT_FRAMES_PER_SECOND: f32 = 24.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarkedKey {
    pub frame: f32,
    pub selected: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TimelineSnapshot {
    pub clock: FrameClock,
    pub locks_time: bool,
    pub current_frame: f32,
    pub frame_start: i32,
    pub frame_end: i32,
    pub frames_per_second: f32,
    pub playing: bool,
    pub auto_keying: bool,
    pub snap_playhead: bool,
    pub keyframe_type: KeyframeType,
    pub keying_set: Option<String>,
    pub use_preview_range: bool,
    pub shows_overlays: bool,
    pub shows_scene_strip_range: bool,
    pub scene_strip_range: Option<[f32; 2]>,
    pub shows_markers: bool,
    pub shows_subframe: bool,
    pub shows_keys_from_selected_only: bool,
    pub key_frames: Vec<MarkedKey>,
    pub markers: SceneMarkers,
    pub view_range: Option<FrameRange>,
    pub cache_display: CacheDisplaySettings,
    pub cache_strips: Vec<CacheStrip>,
}

impl Default for TimelineSnapshot {
    fn default() -> Self {
        Self {
            clock: FrameClock::default(),
            locks_time: false,
            current_frame: FIRST_DEFAULT_FRAME as f32,
            frame_start: FIRST_DEFAULT_FRAME,
            frame_end: LAST_DEFAULT_FRAME,
            frames_per_second: DEFAULT_FRAMES_PER_SECOND,
            playing: false,
            auto_keying: false,
            snap_playhead: false,
            keyframe_type: KeyframeType::Keyframe,
            keying_set: None,
            use_preview_range: false,
            shows_overlays: true,
            shows_scene_strip_range: true,
            scene_strip_range: None,
            shows_markers: true,
            shows_subframe: false,
            shows_keys_from_selected_only: true,
            key_frames: Vec::new(),
            markers: SceneMarkers::default(),
            view_range: None,
            cache_display: CacheDisplaySettings::default(),
            cache_strips: Vec::new(),
        }
    }
}

impl TimelineSnapshot {
    pub fn start_path(&self) -> &'static str {
        if self.use_preview_range { "scene.frame_preview_start" } else { "scene.frame_start" }
    }

    pub fn end_path(&self) -> &'static str {
        if self.use_preview_range { "scene.frame_preview_end" } else { "scene.frame_end" }
    }
}
