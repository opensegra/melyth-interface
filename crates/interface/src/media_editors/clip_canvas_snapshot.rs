use crate::region::frame_clock::FrameClock;
use melyth_engine_session::clip_lens_view::ClipLensView;
use melyth_engine_session::render_slots_view::MetadataBoxes;
use melyth_interface_draw::draw_list::PictureId;

use crate::mask_overlay::mask_canvas_shown::MaskCanvasShown;
use crate::media_editors::clip_frame_strip::ClipFrameStrip;
use melyth_action_values::video_editing::clip_transform_centers::ClipTransformCenters;

const TRACK_CONTROL_PREFIX: &str = "clip.track.";
const PLANE_TRACK_CONTROL_PREFIX: &str = "clip.plane_track.";

pub fn track_control(name: &str) -> String {
    format!("{TRACK_CONTROL_PREFIX}{name}")
}

pub fn plane_track_control(name: &str) -> String {
    format!("{PLANE_TRACK_CONTROL_PREFIX}{name}")
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ClipEditorView {
    #[default]
    Clip,
    Graph,
    DopeSheet,
}

impl ClipEditorView {
    pub const EVERY: [ClipEditorView; 3] = [ClipEditorView::Clip, ClipEditorView::Graph, ClipEditorView::DopeSheet];

    pub const fn identifier(self) -> &'static str {
        match self {
            ClipEditorView::Clip => "CLIP",
            ClipEditorView::Graph => "GRAPH",
            ClipEditorView::DopeSheet => "DOPESHEET",
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            ClipEditorView::Clip => "Clip",
            ClipEditorView::Graph => "Graph",
            ClipEditorView::DopeSheet => "Dope Sheet",
        }
    }

    pub const fn icon(self) -> &'static str {
        match self {
            ClipEditorView::Clip => "SEQUENCE",
            ClipEditorView::Graph => "GRAPH",
            ClipEditorView::DopeSheet => "ACTION",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ClipGraphCurveKind {
    #[default]
    SpeedX,
    SpeedY,
    ReprojectionError,
    FrameError,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClipGraphKnot {
    pub frame: f32,
    pub value: f32,
    pub selected: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipGraphCurve {
    pub track_name: String,
    pub kind: ClipGraphCurveKind,
    pub active: bool,
    pub knots: Vec<ClipGraphKnot>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipGraphCanvas {
    pub curves: Vec<ClipGraphCurve>,
    pub frame_range: [f32; 2],
    pub value_range: [f32; 2],
    pub shows_knots: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClipDopesheetStrip {
    pub start_frame: i32,
    pub end_frame: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipDopesheetChannel {
    pub name: String,
    pub average_error: f32,
    pub selected: bool,
    pub locked: bool,
    pub custom_colour: Option<[f32; 3]>,
    pub strips: Vec<ClipDopesheetStrip>,
    pub keyframe_frames: Vec<i32>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ClipCoverage {
    #[default]
    Bad,
    Acceptable,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClipCoverageBand {
    pub coverage: ClipCoverage,
    pub start_frame: i32,
    pub end_frame: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClipDopesheetDisplayShown {
    pub sort_method: &'static str,
    pub use_invert_sort: bool,
    pub show_only_selected: bool,
    pub show_hidden: bool,
}

pub const DOPESHEET_SORT_METHODS: [(&str, &str); 6] = [
    ("NAME", "Name"),
    ("LONGEST", "Longest"),
    ("TOTAL", "Total"),
    ("AVERAGE_ERROR", "Average Error"),
    ("START", "Start"),
    ("END", "End"),
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipDopesheetCanvas {
    pub channels: Vec<ClipDopesheetChannel>,
    pub coverage_bands: Vec<ClipCoverageBand>,
    pub frame_range: [f32; 2],
    pub display: ClipDopesheetDisplayShown,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClipMarker {
    pub position: [f32; 2],
    pub offset_position: [f32; 2],
    pub pattern_corners: [[f32; 2]; 4],
    pub search_min: [f32; 2],
    pub search_max: [f32; 2],
    pub disabled: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClipPathPoint {
    pub position: [f32; 2],
    pub keyframed: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipTrack {
    pub name: String,
    pub marker: Option<ClipMarker>,
    pub path: Vec<ClipPathPoint>,
    pub path_current_index: usize,
    pub selected: bool,
    pub active: bool,
    pub locked: bool,
    pub custom_colour: Option<[f32; 3]>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipPlaneTrack {
    pub name: String,
    pub corners: [[f32; 2]; 4],
    pub selected: bool,
    pub active: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipMarkerDisplayShown {
    pub show_marker_pattern: bool,
    pub show_marker_search: bool,
    pub show_track_path: bool,
    pub show_tiny_markers: bool,
    pub show_names: bool,
    pub hides_disabled: bool,
}

impl Default for ClipMarkerDisplayShown {
    fn default() -> ClipMarkerDisplayShown {
        ClipMarkerDisplayShown {
            show_marker_pattern: true,
            show_marker_search: false,
            show_track_path: true,
            show_tiny_markers: false,
            show_names: false,
            hides_disabled: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClipGraphDisplayShown {
    pub show_tracks_motion: bool,
    pub show_tracks_error: bool,
    pub show_frames: bool,
    pub show_only_selected: bool,
    pub show_hidden: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClipSceneClock {
    pub clock: FrameClock,
    pub current_frame: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShownTransformCenters {
    pub median: Option<[f32; 2]>,
    pub bounds_middle: Option<[f32; 2]>,
}

impl ShownTransformCenters {
    pub fn of_centers(centers: Option<ClipTransformCenters>) -> Self {
        Self {
            median: centers.map(|found| found.median.to_array()),
            bounds_middle: centers.map(|found| found.bounds_middle.to_array()),
        }
    }

    pub const fn selection(self) -> (Option<[f32; 2]>, Option<[f32; 2]>) {
        (self.median, self.bounds_middle)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipCanvas {
    pub name: String,
    pub picture: Option<PictureId>,
    pub width_pixels: u32,
    pub height_pixels: u32,
    pub display_aspect: Option<[f32; 2]>,
    pub tracks: Vec<ClipTrack>,
    pub plane_tracks: Vec<ClipPlaneTrack>,
    pub cursor: Option<[f32; 2]>,
    pub cursor_place: [f32; 2],
    pub pivot: &'static str,
    pub display: ClipMarkerDisplayShown,
    pub masking: bool,
    pub mask: MaskCanvasShown,
    pub view: ClipEditorView,
    pub graph: ClipGraphCanvas,
    pub dopesheet: ClipDopesheetCanvas,
    pub graph_display: ClipGraphDisplayShown,
    pub solve_error_pixels: Option<f32>,
    pub lens: ClipLensView,
    pub scene_clock: Option<ClipSceneClock>,
    pub metadata: MetadataBoxes,
    pub marker_centers: ShownTransformCenters,
    pub speed_centers: ShownTransformCenters,
    pub frames_before_clip: f32,
    pub frame_strip: ClipFrameStrip,
}

impl ClipCanvas {
    pub fn has_pixels(&self) -> bool {
        self.picture.is_some() && self.width_pixels > 0 && self.height_pixels > 0
    }

    pub fn stable_position(&self, position: [f32; 2]) -> [f32; 2] {
        self.lens.stable_frame.map_or(position, |stable| stable.placed(position))
    }

    pub fn stored_position(&self, shown: [f32; 2]) -> [f32; 2] {
        self.lens.stable_frame.map_or(shown, |stable| stable.stored(shown))
    }
}
