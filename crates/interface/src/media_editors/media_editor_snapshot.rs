use crate::region::frame_clock::FrameClock;
use crate::timeline::playback_state::PlaybackState;
use crate::timeline::scene_markers::SceneMarkers;
use crate::timeline::timeline_snapshot::{DEFAULT_FRAMES_PER_SECOND, FIRST_DEFAULT_FRAME, LAST_DEFAULT_FRAME};

use crate::layout::region_frame::PreviewPlacement;
use crate::media_editors::cache_marks::CacheMarks;
use crate::media_editors::clip_canvas_snapshot::{ClipCanvas, ClipEditorView};
use crate::media_editors::media_area_settings::TimelineOverlays;
use crate::media_editors::retiming_keys::StripRetiming;
use crate::media_editors::sequencer_preview_snapshot::{SequencerPreview, SequencerViewShown};
use melyth_action_values::sequencer::strip::strip_drag::HandleLimits;
use melyth_foundation::data_block_store::Store;
use melyth_foundation::data_block_store::StoredBlock;

pub const STRIP_TEXT_SEPARATOR: &str = " | ";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MediaEditor {
    #[default]
    Sequencer,
    Clip,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct MediaHeaderShown {
    pub arrives: String,
    pub has_a_sequencer_scene: bool,
    pub shows_markers: bool,
    pub snaps: bool,
    pub masks_the_clip: bool,
    pub clip_view: ClipEditorView,
    pub clip_pivot: &'static str,
    pub shows_overlays: bool,
    pub display_mode: &'static str,
    pub preview_channels: &'static str,
    pub masks: Vec<(u64, String)>,
    pub active_mask: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolButton {
    pub title: String,
    pub icon: String,
    pub arrives: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SidebarTab {
    pub title: String,
    pub tab: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShownRegions {
    pub header: bool,
    pub toolbar: bool,
    pub sidebar: bool,
    pub footer: bool,
    pub footer_on_top: bool,
    pub header_on_bottom: bool,
    pub scrubbing: bool,
}

impl Default for ShownRegions {
    fn default() -> Self {
        Self {
            header: true,
            toolbar: false,
            sidebar: false,
            footer: false,
            footer_on_top: false,
            header_on_bottom: false,
            scrubbing: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ShownStripKind {
    #[default]
    Movie,
    MovieClip,
    Mask,
    Image,
    Scene,
    Sound,
    Effect,
    Transition,
    Meta,
    Text,
    Colour,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StripColourTag {
    #[default]
    None,
    Colour01,
    Colour02,
    Colour03,
    Colour04,
    Colour05,
    Colour06,
    Colour07,
    Colour08,
    Colour09,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SequencerStrip {
    pub id: String,
    pub name: String,
    pub kind: ShownStripKind,
    pub colour_tag: StripColourTag,
    pub hue_offset_turns: f32,
    pub shows_the_current_scene: bool,
    pub channel: u32,
    pub frame_start: f32,
    pub frame_end: f32,
    pub selected: bool,
    pub takes_handles: bool,
    pub left_handle_selected: bool,
    pub right_handle_selected: bool,
    pub active: bool,
    pub muted: bool,
    pub locked: bool,
    pub source: String,
    pub retiming: Option<StripRetiming>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SequencerChannel {
    pub index: u32,
    pub name: String,
    pub muted: bool,
    pub locked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameTiming {
    pub clock: FrameClock,
    pub locks_time: bool,
    pub clamps_view: bool,
    pub current_frame: f32,
    pub frame_start: i32,
    pub frame_end: i32,
    pub frames_per_second: f32,
    pub use_preview_range: bool,
    pub shows_scrubbing_region: bool,
}

impl Default for FrameTiming {
    fn default() -> Self {
        Self {
            clock: FrameClock::default(),
            locks_time: false,
            clamps_view: false,
            current_frame: FIRST_DEFAULT_FRAME as f32,
            frame_start: FIRST_DEFAULT_FRAME,
            frame_end: LAST_DEFAULT_FRAME,
            frames_per_second: DEFAULT_FRAMES_PER_SECOND,
            use_preview_range: false,
            shows_scrubbing_region: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContentNotice {
    pub title: Option<String>,
    pub body: String,
}

impl StoredBlock for SequencerStrip {
    type Key = String;

    fn store_key(&self) -> String {
        self.id.clone()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MediaContent {
    Sequencer {
        timing: FrameTiming,
        playback: PlaybackState,
        strips: Store<SequencerStrip>,
        channels: Vec<SequencerChannel>,
        channel_edits_arrive: Option<String>,
        view: SequencerViewShown,
        preview: Option<SequencerPreview>,
    },
    Clip {
        clip: Option<ClipCanvas>,
    },
}

impl Default for MediaContent {
    fn default() -> Self {
        Self::Sequencer {
            timing: FrameTiming::default(),
            playback: PlaybackState::default(),
            strips: Store::new(),
            channels: Vec::new(),
            channel_edits_arrive: None,
            view: SequencerViewShown::default(),
            preview: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MediaEditorSnapshot {
    pub regions: ShownRegions,
    pub editor_icon: String,
    pub header: MediaHeaderShown,
    pub tools: Vec<ToolButton>,
    pub sidebar_tabs: Vec<SidebarTab>,
    pub toolbar_tabs: Vec<SidebarTab>,
    pub notice: Option<ContentNotice>,
    pub content: MediaContent,
    pub timeline_overlays: TimelineOverlays,
    pub cache_marks: CacheMarks,
    pub markers: SceneMarkers,
    pub handle_limits: Option<HandleLimits>,
}

impl MediaEditorSnapshot {
    pub fn sequencer_view(&self) -> SequencerViewShown {
        match &self.content {
            MediaContent::Sequencer { view, .. } => *view,
            MediaContent::Clip { .. } => SequencerViewShown::default(),
        }
    }

    pub fn sequencer_preview(&self) -> Option<&SequencerPreview> {
        match &self.content {
            MediaContent::Sequencer { preview, .. } => preview.as_ref(),
            MediaContent::Clip { .. } => None,
        }
    }

    pub fn preview_placement(&self) -> PreviewPlacement {
        match &self.content {
            MediaContent::Sequencer { view: SequencerViewShown::Timeline, .. } => PreviewPlacement::Hidden,
            MediaContent::Sequencer { view: SequencerViewShown::Preview, .. } => PreviewPlacement::Whole,
            MediaContent::Sequencer { view: SequencerViewShown::TimelineAndPreview, .. } => PreviewPlacement::AboveMain,
            MediaContent::Clip { clip } => match clip.as_ref().map(|canvas| canvas.view) {
                Some(ClipEditorView::Graph | ClipEditorView::DopeSheet) => PreviewPlacement::Whole,
                Some(ClipEditorView::Clip) | None => PreviewPlacement::Hidden,
            },
        }
    }

    pub fn editor(&self) -> MediaEditor {
        match self.content {
            MediaContent::Sequencer { .. } => MediaEditor::Sequencer,
            MediaContent::Clip { .. } => MediaEditor::Clip,
        }
    }
}
