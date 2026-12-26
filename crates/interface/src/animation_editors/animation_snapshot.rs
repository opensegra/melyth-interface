use crate::animation_editors::key_extremes::KeyExtreme;
use crate::panels::header_menu::HeaderMenu;
use crate::region::frame_clock::FrameClock;
use crate::timeline::playback_state::PlaybackState;
use melyth_action_values::animation_core_values::animation_channels::CurveRef;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::cache_strips::cache_strip::{CacheDisplaySettings, CacheStrip};
use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::animation_editors::sidebar_facts::SidebarFacts;

pub const FIRST_DEFAULT_FRAME: i32 = 1;
pub const LAST_DEFAULT_FRAME: i32 = 250;
pub const DEFAULT_FRAMES_PER_SECOND: f32 = 24.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameRange {
    pub first: f32,
    pub last: f32,
}

impl FrameRange {
    pub fn span(&self) -> f32 {
        self.last - self.first
    }

    pub fn contains_range(&self, inner: FrameRange) -> bool {
        inner.first >= self.first && inner.last <= self.last
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyKind {
    #[default]
    Keyframe,
    Breakdown,
    MovingHold,
    Extreme,
    Jitter,
    Generated,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyHandle {
    Free,
    Aligned,
    Vector,
    Auto,
    #[default]
    AutoClamped,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyframeInterpolation {
    Constant,
    Linear,
    #[default]
    Bezier,
    Eased,
}

impl KeyKind {
    pub fn of_name(name: &str) -> Self {
        match name {
            "breakdown" => Self::Breakdown,
            "moving_hold" => Self::MovingHold,
            "extreme" => Self::Extreme,
            "jitter" => Self::Jitter,
            "generated" => Self::Generated,
            _ => Self::Keyframe,
        }
    }
}

impl KeyHandle {
    pub fn of_name(name: &str) -> Self {
        match name {
            "free" => Self::Free,
            "aligned" => Self::Aligned,
            "vector" => Self::Vector,
            "auto" => Self::Auto,
            _ => Self::AutoClamped,
        }
    }
}

impl KeyframeInterpolation {
    pub fn of_name(name: &str) -> Self {
        match name {
            "constant" => Self::Constant,
            "linear" => Self::Linear,
            "bezier" => Self::Bezier,
            _ => Self::Eased,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DiamondKey {
    pub frame: f32,
    pub selected: bool,
    pub kind: KeyKind,
    pub handle: KeyHandle,
    pub interpolation: KeyframeInterpolation,
    pub extreme: KeyExtreme,
    pub holds_to_next: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelLineKind {
    Summary,
    Owner,
    Action,
    Group,
    Curve,
    ShapeKey,
    StrokeData,
    Layer,
    LayerGroup,
    NlaTrack,
    NlaAction,
}

impl ChannelLineKind {
    pub fn of_name(name: &str) -> Self {
        match name {
            "summary" => Self::Summary,
            "owner" => Self::Owner,
            "action" => Self::Action,
            "group" => Self::Group,
            "shape_key" => Self::ShapeKey,
            "layer" => Self::Layer,
            "layer_group" => Self::LayerGroup,
            "nla_track" => Self::NlaTrack,
            "nla_action" => Self::NlaAction,
            _ => Self::Curve,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StripLook {
    #[default]
    Clip,
    Transition,
    Meta,
    Sound,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StripTweak {
    #[default]
    None,
    Tweaked,
    SharesTheTweakedAction,
}

impl StripLook {
    pub fn of_name(name: &str) -> Self {
        match name {
            "transition" => Self::Transition,
            "meta" => Self::Meta,
            "sound" => Self::Sound,
            _ => Self::Clip,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StripBox {
    pub name: String,
    pub start: f32,
    pub end: f32,
    pub selected: bool,
    pub active: bool,
    pub muted: bool,
    pub look: StripLook,
    pub tweak: StripTweak,
    pub influence: Vec<[f32; 2]>,
    pub local_marker_frames: Vec<f32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChannelSlider {
    pub path: String,
    pub shown_value: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChannelLine {
    pub key: String,
    pub name: String,
    pub kind: ChannelLineKind,
    pub depth: u32,
    pub selected: bool,
    pub active: bool,
    pub expanded: bool,
    pub muted: bool,
    pub locked: bool,
    pub hidden: bool,
    pub solo: bool,
    pub tweaked: bool,
    pub owner_has_solo_track: bool,
    pub colour: Option<Rgba>,
    pub group_colour: Option<Rgba>,
    pub error: Option<String>,
    pub keys: Vec<DiamondKey>,
    pub strips: Vec<StripBox>,
    pub slider: Option<ChannelSlider>,
    pub can_push_down: bool,
    pub editable_name: Option<String>,
}

impl ChannelLine {
    pub fn new(key: &str, name: &str, kind: ChannelLineKind) -> Self {
        Self {
            key: key.to_owned(),
            name: name.to_owned(),
            kind,
            depth: 0,
            selected: false,
            active: false,
            expanded: true,
            muted: false,
            locked: false,
            hidden: false,
            solo: false,
            tweaked: false,
            owner_has_solo_track: false,
            colour: None,
            group_colour: None,
            error: None,
            keys: Vec::new(),
            strips: Vec::new(),
            slider: None,
            can_push_down: false,
            editable_name: (!matches!(kind, ChannelLineKind::Summary | ChannelLineKind::Curve))
                .then(|| name.to_owned()),
        }
    }

    pub fn is_expandable(&self) -> bool {
        matches!(
            self.kind,
            ChannelLineKind::Summary
                | ChannelLineKind::Owner
                | ChannelLineKind::StrokeData
                | ChannelLineKind::Action
                | ChannelLineKind::Group
                | ChannelLineKind::LayerGroup
        )
    }

    pub fn shows_track_settings(&self) -> bool {
        !self.tweaked && (!self.owner_has_solo_track || self.solo)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CurvePart {
    #[default]
    Key,
    LeftHandle,
    RightHandle,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CurveKeyPoint {
    pub frame: f32,
    pub key_value: f32,
    pub left: [f32; 2],
    pub right: [f32; 2],
    pub selected: bool,
    pub left_selected: bool,
    pub right_selected: bool,
    pub interpolation: KeyframeInterpolation,
    pub left_handle: KeyHandle,
    pub right_handle: KeyHandle,
}

impl CurveKeyPoint {
    pub fn any_part_selected(&self) -> bool {
        self.selected || self.left_selected || self.right_selected
    }

    pub fn position_of(&self, part: CurvePart) -> [f32; 2] {
        match part {
            CurvePart::Key => [self.frame, self.key_value],
            CurvePart::LeftHandle => self.left,
            CurvePart::RightHandle => self.right,
        }
    }

    pub fn part_selected(&self, part: CurvePart) -> bool {
        match part {
            CurvePart::Key => self.selected,
            CurvePart::LeftHandle => self.left_selected,
            CurvePart::RightHandle => self.right_selected,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CurveLine {
    pub key: String,
    pub name: String,
    pub reference: Option<CurveRef>,
    pub colour: Option<Rgba>,
    pub selected: bool,
    pub locked: bool,
    pub muted: bool,
    pub hidden: bool,
    pub active: bool,
    pub points: Vec<CurveKeyPoint>,
    pub samples: Vec<f32>,
    pub sampled: FrameRange,
    pub baked_ends: Option<[[f32; 2]; 2]>,
}

impl CurveLine {
    pub fn active_key(&self) -> Option<usize> {
        if !self.active {
            return None;
        }

        self.points.iter().position(|point| point.selected)
    }

    pub fn keys_editable(&self, only_selected_curves: bool) -> bool {
        !self.hidden && !self.locked && (!only_selected_curves || self.selected)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GhostLine {
    pub sampled: FrameRange,
    pub samples: Vec<f32>,
    pub colour: Option<Rgba>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MarkerCamera {
    pub name: String,
    pub renders: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MarkerFlag {
    pub name: String,
    pub frame: i32,
    pub selected: bool,
    pub camera: Option<MarkerCamera>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ActionChoice {
    pub current: Option<String>,
    pub current_name: String,
    pub options: Vec<ChoiceOption>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeaderFacts {
    pub menus: Vec<HeaderMenu>,
    pub mode: String,
    pub mode_options: Vec<ChoiceOption>,
    pub only_selected: bool,
    pub show_hidden: bool,
    pub only_errors: bool,
    pub search: String,
    pub show_missing_nla: bool,
    pub only_slot_of_active: bool,
    pub normalize: bool,
    pub auto_normalize: bool,
    pub shows_overlays: bool,
    pub shows_scene_strip_range: bool,
    pub snaps: bool,
    pub proportional: bool,
    pub has_ghosts: bool,
    pub pivot: String,
    pub pivot_options: Vec<ChoiceOption>,
    pub action: Option<ActionChoice>,
}

impl Default for HeaderFacts {
    fn default() -> Self {
        Self {
            menus: Vec::new(),
            mode: String::new(),
            mode_options: Vec::new(),
            only_selected: true,
            show_hidden: false,
            only_errors: false,
            search: String::new(),
            show_missing_nla: true,
            only_slot_of_active: false,
            normalize: false,
            auto_normalize: true,
            shows_overlays: true,
            shows_scene_strip_range: true,
            snaps: true,
            proportional: false,
            has_ghosts: false,
            pivot: String::new(),
            pivot_options: Vec::new(),
            action: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisplayFacts {
    pub clock: FrameClock,
    pub locks_time: bool,
    pub show_extremes: bool,
    pub show_local_markers: bool,
    pub show_sliders: bool,
    pub show_interpolation: bool,
    pub show_markers: bool,
    pub show_handles: bool,
    pub only_selected_key_handles: bool,
    pub show_extrapolation: bool,
    pub show_strip_curves: bool,
    pub show_cursor: bool,
    pub only_selected_curve_keyframes: bool,
    pub unselected_opacity: f32,
    pub auto_lock_axis: bool,
    pub channels_shown: bool,
}

impl Default for DisplayFacts {
    fn default() -> Self {
        Self {
            clock: FrameClock::default(),
            locks_time: false,
            show_extremes: false,
            show_local_markers: true,
            show_sliders: false,
            show_interpolation: false,
            show_markers: true,
            show_handles: true,
            only_selected_key_handles: false,
            show_extrapolation: true,
            show_strip_curves: false,
            show_cursor: true,
            only_selected_curve_keyframes: false,
            unselected_opacity: 0.25,
            auto_lock_axis: false,
            channels_shown: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeySliderFacts {
    pub title: String,
    pub factor: f64,
    pub minimum: f64,
    pub maximum: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AnimationEditorsSnapshot {
    pub current_frame: f32,
    pub frame_start: i32,
    pub frame_end: i32,
    pub frames_per_second: f32,
    pub use_preview_range: bool,
    pub scene_strip_range: Option<[f32; 2]>,
    pub header: HeaderFacts,
    pub display: DisplayFacts,
    pub channels: Vec<ChannelLine>,
    pub curves: Vec<CurveLine>,
    pub ghosts: Vec<GhostLine>,
    pub markers: Vec<MarkerFlag>,
    pub markers_locked: bool,
    pub pose_markers: bool,
    pub cursor_value: f32,
    pub sidebar: SidebarFacts,
    pub key_slider: Option<KeySliderFacts>,
    pub view_range: Option<FrameRange>,
    pub cache_display: CacheDisplaySettings,
    pub cache_strips: Vec<CacheStrip>,
    pub playback: PlaybackState,
}

impl Default for AnimationEditorsSnapshot {
    fn default() -> Self {
        Self {
            current_frame: FIRST_DEFAULT_FRAME as f32,
            frame_start: FIRST_DEFAULT_FRAME,
            frame_end: LAST_DEFAULT_FRAME,
            frames_per_second: DEFAULT_FRAMES_PER_SECOND,
            use_preview_range: false,
            scene_strip_range: None,
            header: HeaderFacts::default(),
            display: DisplayFacts::default(),
            channels: Vec::new(),
            curves: Vec::new(),
            ghosts: Vec::new(),
            markers: Vec::new(),
            markers_locked: false,
            pose_markers: false,
            cursor_value: 0.0,
            sidebar: SidebarFacts::default(),
            key_slider: None,
            view_range: None,
            cache_display: CacheDisplaySettings::default(),
            cache_strips: Vec::new(),
            playback: PlaybackState::default(),
        }
    }
}

impl AnimationEditorsSnapshot {
    pub fn shows_visible_keyframes(&self) -> bool {
        self.curves.iter().any(|curve| !curve.hidden && !curve.points.is_empty())
    }

    pub fn average_selected_key_value(&self) -> Option<f32> {
        let shown = self.curves.iter().filter(|curve| !curve.hidden);
        let selected = shown.flat_map(|curve| &curve.points).filter(|key| key.selected);
        let (sum, count) = selected.fold((0.0, 0_usize), |(sum, count), key| (sum + key.key_value, count + 1));

        (count > 0).then(|| sum / count as f32)
    }

    pub fn has_active_curve(&self) -> bool {
        self.curves.iter().any(|curve| curve.active)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnapshotRequest {
    pub frames: FrameRange,
    pub samples: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn curve(hidden: bool, keys: &[(f32, bool)]) -> CurveLine {
        let points = keys
            .iter()
            .map(|(key_value, selected)| CurveKeyPoint {
                key_value: *key_value,
                selected: *selected,
                left_selected: true,
                ..CurveKeyPoint::default()
            })
            .collect();

        CurveLine {
            key: String::new(),
            name: String::new(),
            reference: None,
            colour: None,
            selected: false,
            locked: false,
            muted: false,
            hidden,
            active: false,
            points,
            samples: Vec::new(),
            sampled: FrameRange { first: 0.0, last: 1.0 },
            baked_ends: None,
        }
    }

    #[test]
    fn the_cursor_snaps_to_the_average_of_the_selected_keys_of_shown_curves() {
        let shown = curve(false, &[(1.0, true), (100.0, false)]);
        let other = curve(false, &[(4.0, true), (7.0, true)]);
        let hidden = curve(true, &[(900.0, true)]);
        let snapshot =
            AnimationEditorsSnapshot { curves: vec![shown, other, hidden], ..AnimationEditorsSnapshot::default() };

        assert_eq!(snapshot.average_selected_key_value(), Some(4.0));
    }

    #[test]
    fn a_selected_handle_alone_gives_no_average() {
        let snapshot = AnimationEditorsSnapshot {
            curves: vec![curve(false, &[(1.0, false)])],
            ..AnimationEditorsSnapshot::default()
        };

        assert_eq!(snapshot.average_selected_key_value(), None);
    }
}
