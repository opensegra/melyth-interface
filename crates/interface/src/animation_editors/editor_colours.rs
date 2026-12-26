use crate::layout::default_theme::default_theme;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::space_colours::{SpaceKind, space_colours};
use melyth_foundation::interface_theme::space_theme_colour::SpaceThemeColour;

use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_snapshot::{ChannelLineKind, KeyHandle, KeyKind, KeyframeInterpolation};

pub const fn rgba_of_hex(packed: u32) -> Rgba {
    Rgba::new(
        ((packed >> 24) & 0xff) as f32 / 255.0,
        ((packed >> 16) & 0xff) as f32 / 255.0,
        ((packed >> 8) & 0xff) as f32 / 255.0,
        (packed & 0xff) as f32 / 255.0,
    )
}

pub fn with_alpha(colour: Rgba, alpha: f32) -> Rgba {
    Rgba::new(colour.red, colour.green, colour.blue, colour.alpha * alpha)
}

pub fn lifted(colour: Rgba, by: f32) -> Rgba {
    Rgba::new(
        (colour.red + by).clamp(0.0, 1.0),
        (colour.green + by).clamp(0.0, 1.0),
        (colour.blue + by).clamp(0.0, 1.0),
        colour.alpha,
    )
}

pub const TRANSPARENT: Rgba = rgba_of_hex(0x0000_0000);
pub fn header_back() -> Rgba {
    space_colours(SpaceKind::DopeSheet).header
}
pub fn canvas_back() -> Rgba {
    space_colours(SpaceKind::DopeSheet).back
}
pub fn channel_list_back() -> Rgba {
    default_theme().panel_header
}
pub fn region_edge() -> Rgba {
    default_theme().regular.outline
}
pub fn scrub_back() -> Rgba {
    default_theme().scrub_back
}
pub fn scrub_text() -> Rgba {
    default_theme().scrub_text
}
pub fn dope_sheet_grid() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::DopeSheet, "grid", rgba_of_hex(0x1616_16ff));

    HELD.drawn()
}
pub const GRAPH_GRID: Rgba = rgba_of_hex(0x1a1a_1aff);
pub const NLA_GRID: Rgba = rgba_of_hex(0x2a2a_2aff);
pub const MINOR_GRID_LIFT: f32 = 16.0 / 255.0;
pub const OUTSIDE_RANGE: Rgba = rgba_of_hex(0x1717_179b);
pub const OUTSIDE_PREVIEW: Rgba = rgba_of_hex(0xa14d_0066);
pub const PLAYHEAD: Rgba = rgba_of_hex(0x4772_b3ff);
pub const PLAYHEAD_SHADOW: Rgba = rgba_of_hex(0x1c1c_1cff);
pub const PLAYHEAD_TEXT: Rgba = rgba_of_hex(0xffff_ffff);
pub const MARKER: Rgba = rgba_of_hex(0xffff_ff80);
pub const MARKER_SELECTED: Rgba = rgba_of_hex(0xffff_ffff);
pub const MARKER_TEXT: Rgba = rgba_of_hex(0x8080_80ff);

pub const SUMMARY_ROW: Rgba = rgba_of_hex(0x4d27_2766);
pub const OWNER_ROW: Rgba = rgba_of_hex(0x194e_8080);
pub const SUB_OWNER_ROW: Rgba = rgba_of_hex(0x0f2c_4d80);
pub const GROUP_ROW: Rgba = rgba_of_hex(0x1a33_2d37);
pub const CHANNEL_ROW: Rgba = rgba_of_hex(0x1212_1299);
pub const SELECTED_ROW: Rgba = rgba_of_hex(0x60c0_4044);
pub fn channel_text() -> Rgba {
    space_colours(SpaceKind::DopeSheet).text
}
pub const CHANNEL_TEXT_SELECTED: Rgba = rgba_of_hex(0xffaf_23ff);
pub const CHANNEL_ICON: Rgba = rgba_of_hex(0xb8b8_b8ff);
pub const DISABLED_ALPHA: f32 = 0.5;
pub const ERROR_TEXT: Rgba = rgba_of_hex(0xff00_00ff);

pub const KEY_BORDER: Rgba = rgba_of_hex(0x0000_00ff);
pub const LONG_KEY: Rgba = rgba_of_hex(0xffff_ff1f);
pub const LONG_KEY_SELECTED: Rgba = rgba_of_hex(0xff8c_0099);
pub const CONSTANT_INTERPOLATION: Rgba = rgba_of_hex(0xe59c_7bcc);
pub const LINEAR_INTERPOLATION: Rgba = rgba_of_hex(0x94e5_75cc);
pub const OTHER_INTERPOLATION: Rgba = rgba_of_hex(0x5dba_beb3);

pub const CURVE_DEFAULT: Rgba = rgba_of_hex(0xb3b3_b3ff);
pub const LOCAL_VIEW_TEXT: Rgba = rgba_of_hex(0xffff_ffff);
pub const CURSOR_LINE: Rgba = rgba_of_hex(0x4772_b3ff);
pub const VERTEX: Rgba = rgba_of_hex(0x0000_00ff);
pub const VERTEX_SELECTED: Rgba = rgba_of_hex(0xff85_00ff);
pub const HANDLE_VERTEX: Rgba = rgba_of_hex(0x0000_00ff);
pub const HANDLE_VERTEX_SELECTED: Rgba = rgba_of_hex(0xff85_00ff);

pub const STRIP: Rgba = rgba_of_hex(0x0d0d_0dff);
pub const STRIP_SELECTED: Rgba = rgba_of_hex(0xff8c_00ff);
pub const STRIP_TRANSITION: Rgba = rgba_of_hex(0x1c26_30ff);
pub const STRIP_TRANSITION_SELECTED: Rgba = rgba_of_hex(0x2e75_dbff);
pub const STRIP_META: Rgba = rgba_of_hex(0x3326_42ff);
pub const STRIP_META_SELECTED: Rgba = rgba_of_hex(0x6921_96ff);
pub const STRIP_OUTLINE: Rgba = rgba_of_hex(0x0000_00ff);
pub const STRIP_ACTIVE_OUTLINE: Rgba = rgba_of_hex(0xffff_ffff);
pub const STRIP_TEXT: Rgba = rgba_of_hex(0xffff_ffff);
pub fn strip_text_muted() -> Rgba {
    default_theme().text_dimmed
}
pub const ACTIVE_ACTION: Rgba = rgba_of_hex(0x9954_1366);
pub const ACTIVE_ACTION_UNSET: Rgba = rgba_of_hex(0x4d3b_174d);
pub const INFLUENCE_LINE: Rgba = rgba_of_hex(0xffff_ffff);

pub const BOX_SELECT_FILL: Rgba = rgba_of_hex(0xffff_ff14);
pub const BOX_SELECT_EDGE: Rgba = rgba_of_hex(0xffff_ffb0);
pub fn overlay_back() -> Rgba {
    default_theme().panel_back
}
pub fn overlay_edge() -> Rgba {
    default_theme().regular.outline
}
pub fn sidebar_edge() -> Rgba {
    default_theme().regular.outline
}

pub fn key_fill_of(kind: KeyKind, selected: bool) -> Rgba {
    let packed = match (kind, selected) {
        (KeyKind::Keyframe, false) => 0xbfbf_bfff,
        (KeyKind::Keyframe, true) => 0xffbe_33ff,
        (KeyKind::Breakdown, false) => 0xb3db_e8ff,
        (KeyKind::Breakdown, true) => 0x54bf_edff,
        (KeyKind::MovingHold, false) => 0x8080_80ff,
        (KeyKind::MovingHold, true) => 0xffaf_23ff,
        (KeyKind::Extreme, false) => 0xe8b3_ccff,
        (KeyKind::Extreme, true) => 0xf280_80ff,
        (KeyKind::Jitter, false) => 0x94e5_75ff,
        (KeyKind::Jitter, true) => 0x61c0_42ff,
        (KeyKind::Generated, false) => 0x5858_58ff,
        (KeyKind::Generated, true) => 0xa289_62ff,
    };

    rgba_of_hex(packed)
}

pub fn key_handle_colour_of(handle: KeyHandle, selected: bool) -> Rgba {
    let packed = match (handle, selected) {
        (KeyHandle::Free, false) => 0x7459_00ff,
        (KeyHandle::Free, true) => 0xffc3_00ff,
        (KeyHandle::Auto, false) => 0x740d_00ff,
        (KeyHandle::Auto, true) => 0xff19_00ff,
        (KeyHandle::AutoClamped, false) => 0x8030_60ff,
        (KeyHandle::AutoClamped, true) => 0xf090_a0ff,
        (KeyHandle::Vector, false) => 0x2323_74ff,
        (KeyHandle::Vector, true) => 0x4444_ffff,
        (KeyHandle::Aligned, false) => 0x1570_00ff,
        (KeyHandle::Aligned, true) => 0x72ff_57ff,
    };

    rgba_of_hex(packed)
}

pub fn interpolation_colour_of(interpolation: KeyframeInterpolation) -> Option<Rgba> {
    match interpolation {
        KeyframeInterpolation::Bezier => None,
        KeyframeInterpolation::Constant => Some(CONSTANT_INTERPOLATION),
        KeyframeInterpolation::Linear => Some(LINEAR_INTERPOLATION),
        KeyframeInterpolation::Eased => Some(OTHER_INTERPOLATION),
    }
}

pub fn key_scale_of(kind: KeyKind) -> f32 {
    match kind {
        KeyKind::Keyframe => 1.0,
        KeyKind::Breakdown => 0.85,
        KeyKind::MovingHold => 0.925,
        KeyKind::Extreme => 1.2,
        KeyKind::Jitter => 0.8,
        KeyKind::Generated => 0.75,
    }
}

pub fn row_background_of(kind: ChannelLineKind, expanded: bool) -> Rgba {
    match kind {
        ChannelLineKind::Summary if !expanded => header_back(),
        ChannelLineKind::Summary => SUMMARY_ROW,
        ChannelLineKind::Owner => OWNER_ROW,
        ChannelLineKind::Action
        | ChannelLineKind::StrokeData
        | ChannelLineKind::ShapeKey
        | ChannelLineKind::NlaTrack
        | ChannelLineKind::NlaAction => SUB_OWNER_ROW,
        ChannelLineKind::Group | ChannelLineKind::LayerGroup => GROUP_ROW,
        ChannelLineKind::Curve | ChannelLineKind::Layer => CHANNEL_ROW,
    }
}

pub fn grid_of(editor: AnimationEditorKind) -> Rgba {
    match editor {
        AnimationEditorKind::DopeSheet => dope_sheet_grid(),
        AnimationEditorKind::Graph | AnimationEditorKind::Drivers => GRAPH_GRID,
        AnimationEditorKind::NonlinearAnimation => NLA_GRID,
    }
}

pub fn minor_grid_of(editor: AnimationEditorKind) -> Rgba {
    lifted(grid_of(editor), MINOR_GRID_LIFT)
}
