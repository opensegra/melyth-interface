use crate::layout::default_theme::default_theme;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::drawn_values::DrawnColour;
use melyth_foundation::interface_theme::named_theme_colour::NamedThemeColour;
use melyth_foundation::interface_theme::space_colours::{SpaceKind, space_colours};
use melyth_foundation::interface_theme::space_theme_colour::SpaceThemeColour;

use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_snapshot::{
    ChannelLine, ChannelLineKind, KeyHandle, KeyKind, KeyframeInterpolation,
};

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
pub fn canvas_back(editor: AnimationEditorKind) -> Rgba {
    space_colours(editor.space()).back
}
pub fn playhead_text(editor: AnimationEditorKind) -> Rgba {
    space_colours(editor.space()).header_text_highlighted
}
pub fn channel_list_back() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("regions.channels.back");

    HELD.rgba()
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
pub fn graph_grid_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Graph, "grid", rgba_of_hex(0x1a1a_1aff));

    HELD.drawn()
}
pub fn nla_grid_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Nla, "grid", rgba_of_hex(0x2a2a_2aff));

    HELD.drawn()
}
pub const MINOR_GRID_LIFT: f32 = 16.0 / 255.0;
pub const OUTSIDE_RANGE: Rgba = rgba_of_hex(0x1717_179b);
pub fn outside_preview_colour() -> Rgba {
    static HELD: NamedThemeColour = NamedThemeColour::new("common.anim.preview_range", rgba_of_hex(0xa14d_0066));

    HELD.drawn()
}
fn darker_and_clearer(colour: Rgba) -> Rgba {
    const DARKER: f32 = 25.0 / 255.0;
    const CLEARER: f32 = 30.0 / 255.0;

    Rgba::new(
        (colour.red - DARKER).max(0.0),
        (colour.green - DARKER).max(0.0),
        (colour.blue - DARKER).max(0.0),
        (colour.alpha - CLEARER).max(0.0),
    )
}
pub fn outside_scene_strip_colour() -> Rgba {
    static HELD: NamedThemeColour = NamedThemeColour::new("common.anim.scene_strip_range", rgba_of_hex(0x0000_0080));

    darker_and_clearer(HELD.drawn())
}
pub fn playhead_colour() -> Rgba {
    static HELD: NamedThemeColour = NamedThemeColour::new("common.anim.playhead", rgba_of_hex(0x4772_b3ff));

    HELD.drawn()
}
pub const PLAYHEAD_SHADOW: Rgba = rgba_of_hex(0x1c1c_1cff);
pub fn marker_colour() -> Rgba {
    static HELD: NamedThemeColour = NamedThemeColour::new("regions.scrubbing.time_marker", rgba_of_hex(0xffff_ff80));

    HELD.drawn()
}
pub fn marker_selected_colour() -> Rgba {
    static HELD: NamedThemeColour =
        NamedThemeColour::new("regions.scrubbing.time_marker_selected", rgba_of_hex(0xffff_ffff));

    HELD.drawn()
}
pub const MARKER_TEXT: Rgba = rgba_of_hex(0x8080_80ff);

pub fn summary_row_colour() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::DopeSheet, "anim_active", rgba_of_hex(0x4d27_2766));

    HELD.drawn()
}
pub fn owner_row_colour() -> Rgba {
    static HELD: NamedThemeColour = NamedThemeColour::new("common.anim.channels", rgba_of_hex(0x194e_8080));

    HELD.drawn()
}
pub fn sub_owner_row_colour() -> Rgba {
    static HELD: NamedThemeColour = NamedThemeColour::new("common.anim.channels_sub", rgba_of_hex(0x0f2c_4d80));

    HELD.drawn()
}
pub fn group_row_colour() -> Rgba {
    static HELD: NamedThemeColour = NamedThemeColour::new("common.anim.channel_group", rgba_of_hex(0x1a33_2d37));

    HELD.drawn()
}
pub fn active_group_row_colour() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("common.anim.channel_group_active");

    HELD.rgba()
}
pub fn channel_row_colour() -> Rgba {
    static HELD: NamedThemeColour = NamedThemeColour::new("common.anim.channel", rgba_of_hex(0x1212_1299));

    HELD.drawn()
}
pub fn selected_row_colour() -> Rgba {
    static HELD: NamedThemeColour = NamedThemeColour::new("common.anim.channel_selected", rgba_of_hex(0x60c0_4044));

    HELD.drawn()
}
pub fn channel_text() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("regions.channels.text");

    HELD.rgba()
}
pub fn channel_text_selected() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("regions.channels.text_selected");

    HELD.rgba()
}
pub const CHANNEL_ICON: Rgba = rgba_of_hex(0xb8b8_b8ff);
pub const DISABLED_ALPHA: f32 = 0.5;
pub const ERROR_TEXT: Rgba = rgba_of_hex(0xff00_00ff);

static KEY_BORDER_OF: [DrawnColour; 4] = [
    DrawnColour::new("dopesheet_editor.keyframe_border"),
    DrawnColour::new("dopesheet_editor.keyframe_border_selected"),
    DrawnColour::new("nla_editor.keyframe_border"),
    DrawnColour::new("nla_editor.keyframe_border_selected"),
];

pub fn key_border_colour(editor: AnimationEditorKind, selected: bool) -> Rgba {
    let row = usize::from(editor == AnimationEditorKind::NonlinearAnimation);

    KEY_BORDER_OF[2 * row + usize::from(selected)].rgba()
}
pub fn long_key_colour() -> Rgba {
    static HELD: NamedThemeColour = NamedThemeColour::new("common.anim.long_key", rgba_of_hex(0xffff_ff1f));

    HELD.drawn()
}
pub fn long_key_selected_colour() -> Rgba {
    static HELD: NamedThemeColour = NamedThemeColour::new("common.anim.long_key_selected", rgba_of_hex(0xff8c_0099));

    HELD.drawn()
}
pub fn constant_interpolation_colour() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::DopeSheet, "anim_interpolation_constant", rgba_of_hex(0xe59c_7bcc));

    HELD.drawn()
}
pub fn linear_interpolation_colour() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::DopeSheet, "anim_interpolation_linear", rgba_of_hex(0x94e5_75cc));

    HELD.drawn()
}
pub fn other_interpolation_colour() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::DopeSheet, "anim_interpolation_other", rgba_of_hex(0x5dba_beb3));

    HELD.drawn()
}

pub const CURVE_DEFAULT: Rgba = rgba_of_hex(0xb3b3_b3ff);
pub const LOCAL_VIEW_TEXT: Rgba = rgba_of_hex(0xffff_ffff);
pub fn cursor_line_colour() -> Rgba {
    static HELD: NamedThemeColour = NamedThemeColour::new("common.anim.playhead", rgba_of_hex(0x4772_b3ff));

    HELD.drawn()
}
pub fn baked_end_colour(selected: bool) -> Rgba {
    let colours = space_colours(SpaceKind::Graph);

    if selected { colours.text_highlighted } else { colours.text }
}
pub fn vertex_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Graph, "vertex", rgba_of_hex(0x0000_00ff));

    HELD.drawn()
}
pub fn vertex_selected_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Graph, "vertex_select", rgba_of_hex(0xff85_00ff));

    HELD.drawn()
}
pub fn vertex_active_colour() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("graph_editor.vertex_active");

    HELD.rgba()
}
pub fn handle_vertex_colour() -> Rgba {
    static HELD: NamedThemeColour = NamedThemeColour::new("common.curves.handle_vertex", rgba_of_hex(0x0000_00ff));

    HELD.drawn()
}
pub fn handle_vertex_selected_colour() -> Rgba {
    static HELD: NamedThemeColour =
        NamedThemeColour::new("common.curves.handle_vertex_select", rgba_of_hex(0xff85_00ff));

    HELD.drawn()
}

pub fn strip_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Nla, "strip", rgba_of_hex(0x0d0d_0dff));

    Rgba { alpha: 1.0, ..HELD.drawn() }
}
pub fn strip_selected_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Nla, "strip_select", rgba_of_hex(0xff8c_00ff));

    HELD.drawn()
}
pub fn strip_transition_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Nla, "nla_transition", rgba_of_hex(0x1c26_30ff));

    HELD.drawn()
}
pub fn strip_transition_selected_colour() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Nla, "nla_transition_sel", rgba_of_hex(0x2e75_dbff));

    HELD.drawn()
}
pub fn strip_meta_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Nla, "nla_meta", rgba_of_hex(0x3326_42ff));

    HELD.drawn()
}
pub fn strip_meta_selected_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Nla, "nla_meta_sel", rgba_of_hex(0x6921_96ff));

    HELD.drawn()
}
pub fn strip_sound_colour(selected: bool) -> Rgba {
    static IDLE: DrawnColour = DrawnColour::new("nla_editor.sound_strips");
    static SELECTED: DrawnColour = DrawnColour::new("nla_editor.sound_strips_selected");

    if selected { SELECTED.rgba() } else { IDLE.rgba() }
}
pub fn tweaked_action_colour() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("nla_editor.tweak");

    HELD.rgba()
}
pub fn strip_tweaked_colour() -> Rgba {
    Rgba { alpha: 1.0, ..tweaked_action_colour() }
}
pub fn strip_tweak_duplicate_colour() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("nla_editor.tweak_duplicate");

    HELD.rgba()
}
pub const STRIP_OUTLINE: Rgba = rgba_of_hex(0x0000_00ff);
pub const STRIP_ACTIVE_OUTLINE: Rgba = rgba_of_hex(0xffff_ffff);
pub const STRIP_TEXT: Rgba = rgba_of_hex(0xffff_ffff);
pub fn strip_text_muted() -> Rgba {
    default_theme().text_dimmed
}
pub fn active_action_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Nla, "anim_active", rgba_of_hex(0x9954_1366));

    HELD.drawn()
}
pub fn active_action_unset_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Nla, "anim_non_active", rgba_of_hex(0x4d3b_174d));

    HELD.drawn()
}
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

static KEY_FILL_OF: [NamedThemeColour; 12] = [
    NamedThemeColour::new("common.anim.keyframe", rgba_of_hex(0xbfbf_bfff)),
    NamedThemeColour::new("common.anim.keyframe_selected", rgba_of_hex(0xffbe_33ff)),
    NamedThemeColour::new("common.anim.keyframe_breakdown", rgba_of_hex(0xb3db_e8ff)),
    NamedThemeColour::new("common.anim.keyframe_breakdown_selected", rgba_of_hex(0x54bf_edff)),
    NamedThemeColour::new("common.anim.keyframe_moving_hold", rgba_of_hex(0x8080_80ff)),
    NamedThemeColour::new("common.anim.keyframe_moving_hold_selected", rgba_of_hex(0xffaf_23ff)),
    NamedThemeColour::new("common.anim.keyframe_extreme", rgba_of_hex(0xe8b3_ccff)),
    NamedThemeColour::new("common.anim.keyframe_extreme_selected", rgba_of_hex(0xf280_80ff)),
    NamedThemeColour::new("common.anim.keyframe_jitter", rgba_of_hex(0x94e5_75ff)),
    NamedThemeColour::new("common.anim.keyframe_jitter_selected", rgba_of_hex(0x61c0_42ff)),
    NamedThemeColour::new("common.anim.keyframe_generated", rgba_of_hex(0x5858_58ff)),
    NamedThemeColour::new("common.anim.keyframe_generated_selected", rgba_of_hex(0xa289_62ff)),
];

pub fn key_fill_of(kind: KeyKind, selected: bool) -> Rgba {
    let row = match kind {
        KeyKind::Keyframe => 0,
        KeyKind::Breakdown => 1,
        KeyKind::MovingHold => 2,
        KeyKind::Extreme => 3,
        KeyKind::Jitter => 4,
        KeyKind::Generated => 5,
    };

    KEY_FILL_OF[2 * row + usize::from(selected)].drawn()
}

static KEY_HANDLE_COLOUR_OF: [NamedThemeColour; 10] = [
    NamedThemeColour::new("common.curves.handle_free", rgba_of_hex(0x7459_00ff)),
    NamedThemeColour::new("common.curves.handle_sel_free", rgba_of_hex(0xffc3_00ff)),
    NamedThemeColour::new("common.curves.handle_auto", rgba_of_hex(0x740d_00ff)),
    NamedThemeColour::new("common.curves.handle_sel_auto", rgba_of_hex(0xff19_00ff)),
    NamedThemeColour::new("common.curves.handle_auto_clamped", rgba_of_hex(0x8030_60ff)),
    NamedThemeColour::new("common.curves.handle_sel_auto_clamped", rgba_of_hex(0xf090_a0ff)),
    NamedThemeColour::new("common.curves.handle_vect", rgba_of_hex(0x2323_74ff)),
    NamedThemeColour::new("common.curves.handle_sel_vect", rgba_of_hex(0x4444_ffff)),
    NamedThemeColour::new("common.curves.handle_align", rgba_of_hex(0x1570_00ff)),
    NamedThemeColour::new("common.curves.handle_sel_align", rgba_of_hex(0x72ff_57ff)),
];

pub fn key_handle_colour_of(handle: KeyHandle, selected: bool) -> Rgba {
    let row = match handle {
        KeyHandle::Free => 0,
        KeyHandle::Auto => 1,
        KeyHandle::AutoClamped => 2,
        KeyHandle::Vector => 3,
        KeyHandle::Aligned => 4,
    };

    KEY_HANDLE_COLOUR_OF[2 * row + usize::from(selected)].drawn()
}

pub fn interpolation_colour_of(interpolation: KeyframeInterpolation) -> Option<Rgba> {
    match interpolation {
        KeyframeInterpolation::Bezier => None,
        KeyframeInterpolation::Constant => Some(constant_interpolation_colour()),
        KeyframeInterpolation::Linear => Some(linear_interpolation_colour()),
        KeyframeInterpolation::Eased => Some(other_interpolation_colour()),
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

pub fn row_background_of(line: &ChannelLine) -> Rgba {
    match line.kind {
        ChannelLineKind::Group if line.active => active_group_row_colour(),
        ChannelLineKind::Summary if !line.expanded => header_back(),
        ChannelLineKind::Summary => summary_row_colour(),
        ChannelLineKind::Owner => owner_row_colour(),
        ChannelLineKind::Action
        | ChannelLineKind::StrokeData
        | ChannelLineKind::ShapeKey
        | ChannelLineKind::NlaTrack
        | ChannelLineKind::NlaAction => sub_owner_row_colour(),
        ChannelLineKind::Group | ChannelLineKind::LayerGroup => group_row_colour(),
        ChannelLineKind::Curve | ChannelLineKind::Layer => channel_row_colour(),
    }
}

pub fn grid_of(editor: AnimationEditorKind) -> Rgba {
    match editor {
        AnimationEditorKind::DopeSheet => dope_sheet_grid(),
        AnimationEditorKind::Graph | AnimationEditorKind::Drivers => graph_grid_colour(),
        AnimationEditorKind::NonlinearAnimation => nla_grid_colour(),
    }
}

pub fn minor_grid_of(editor: AnimationEditorKind) -> Rgba {
    lifted(grid_of(editor), MINOR_GRID_LIFT)
}
