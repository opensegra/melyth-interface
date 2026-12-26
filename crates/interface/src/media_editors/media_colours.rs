use crate::layout::default_theme::default_theme;
use glam::Vec3;
use melyth_foundation::color_models::{hsv_to_rgb, rgb_to_hsv};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::drawn_values::DrawnColour;
use melyth_foundation::interface_theme::named_theme_colour::NamedThemeColour;
use melyth_foundation::interface_theme::space_colours::{SpaceKind, space_colours};
use melyth_foundation::interface_theme::space_theme_colour::SpaceThemeColour;

use crate::media_editors::media_editor_snapshot::{SequencerStrip, ShownStripKind, StripColourTag};

pub const fn rgba_of_hex(packed: u32) -> Rgba {
    Rgba::new(
        ((packed >> 24) & 0xff) as f32 / 255.0,
        ((packed >> 16) & 0xff) as f32 / 255.0,
        ((packed >> 8) & 0xff) as f32 / 255.0,
        (packed & 0xff) as f32 / 255.0,
    )
}

pub fn clip_metadata_back() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Clip, "metadatabg", rgba_of_hex(0x0000_00ff));

    HELD.drawn()
}

pub const TRANSPARENT: Rgba = rgba_of_hex(0x0000_0000);
pub fn region_edge() -> Rgba {
    default_theme().regular.outline
}
pub const PICTURE_TINT: Rgba = rgba_of_hex(0xffff_ffff);
pub const DISABLED_ALPHA: f32 = 0.5;

pub fn sequencer_back() -> Rgba {
    space_colours(SpaceKind::Sequencer).back
}
pub fn channel_back() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("regions.channels.back");

    HELD.rgba()
}
pub fn channel_text() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("regions.channels.text");

    HELD.rgba()
}
pub fn row_alternate() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Sequencer, "row_alternate", rgba_of_hex(0xffff_ff05));

    HELD.drawn()
}
pub fn scrub_back() -> Rgba {
    default_theme().scrub_back
}
pub fn scrub_text() -> Rgba {
    default_theme().scrub_text
}
pub fn major_grid() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Sequencer, "grid", rgba_of_hex(0x3030_30ff));

    HELD.drawn()
}
pub const MINOR_GRID: Rgba = rgba_of_hex(0x2424_24ff);
pub const COMPOSED_CACHE_BACK: Rgba = rgba_of_hex(0x4e4e_91ff);
pub const COMPOSED_CACHE: Rgba = rgba_of_hex(0x6c6c_d2ff);
pub const SOURCE_CACHE_BACK: Rgba = rgba_of_hex(0xff19_0519);
pub const SOURCE_CACHE: Rgba = rgba_of_hex(0xff19_0564);
pub const OUTSIDE_RANGE: Rgba = rgba_of_hex(0x0000_0040);
pub fn outside_preview_colour() -> Rgba {
    static HELD: NamedThemeColour = NamedThemeColour::new("common.anim.preview_range", rgba_of_hex(0x8834_0048));

    HELD.drawn()
}
pub fn playhead_colour() -> Rgba {
    static HELD: NamedThemeColour = NamedThemeColour::new("common.anim.playhead", rgba_of_hex(0x4772_b3ff));

    HELD.drawn()
}
pub const PLAYHEAD_SHADOW: Rgba = rgba_of_hex(0x1c1c_1cff);
pub fn playhead_text(space: SpaceKind) -> Rgba {
    space_colours(space).header_text_highlighted
}
pub fn active_strip() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Sequencer, "active_strip", rgba_of_hex(0xffff_ffff));

    HELD.drawn()
}
pub fn selected_strip() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Sequencer, "selected_strip", rgba_of_hex(0xff8f_0dff));

    HELD.drawn()
}
pub const RETIMING_SEGMENT: Rgba = rgba_of_hex(0x0000_0019);
pub const RETIMING_SEGMENT_SELECTED: Rgba = rgba_of_hex(0xa67f_33ff);

static RETIMING_KEY_BORDER_OF: [DrawnColour; 2] =
    [DrawnColour::new("sequence_editor.keyframe_border"), DrawnColour::new("sequence_editor.keyframe_border_selected")];

pub fn retiming_key_border(selected: bool) -> Rgba {
    RETIMING_KEY_BORDER_OF[usize::from(selected)].rgba()
}
pub fn preview_metadata_back() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("sequence_editor.metadatabg");

    HELD.rgba()
}
pub fn preview_metadata_text() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("sequence_editor.metadatatext");

    HELD.rgba()
}
pub fn text_strip_cursor() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("sequence_editor.text_strip_cursor");

    HELD.rgba()
}
pub fn text_strip_selection() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("sequence_editor.selected_text");

    HELD.rgba()
}
pub const STRIP_TEXT: Rgba = rgba_of_hex(0xffff_ffff);
pub const STRIP_TEXT_IDLE: Rgba = rgba_of_hex(0x0000_00ff);
pub const STRIP_TEXT_MUTED: Rgba = rgba_of_hex(0xc0c0_c0ff);
pub const MUTED_TEXT_ALPHA: f32 = 0.66;
pub fn notice_text() -> Rgba {
    default_theme().text_dimmed
}
pub fn notice_title() -> Rgba {
    default_theme().text
}

pub fn preview_back() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Sequencer, "preview_back", rgba_of_hex(0x0000_00ff));

    HELD.drawn()
}
pub fn preview_border() -> Rgba {
    space_colours(SpaceKind::Sequencer).back
}
pub fn preview_safe_area() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Sequencer, "preview_safe_area", rgba_of_hex(0x0606_06ff));

    HELD.drawn()
}
pub const PREVIEW_CURSOR_WHITE: Rgba = rgba_of_hex(0xffff_ffff);
pub const PREVIEW_CURSOR_RED: Rgba = rgba_of_hex(0xff00_00ff);

pub fn clip_back() -> Rgba {
    space_colours(SpaceKind::Clip).back
}
pub fn clip_text(highlighted: bool) -> Rgba {
    let drawn = space_colours(SpaceKind::Clip);

    if highlighted { drawn.text_highlighted } else { drawn.text }
}
pub fn clip_header() -> Rgba {
    space_colours(SpaceKind::Clip).header
}
pub fn clip_grid() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("clip_editor.grid");

    HELD.rgba()
}
pub fn clip_metadata_text() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("clip_editor.metadatatext");

    HELD.rgba()
}
static CLIP_ROW_OF: [DrawnColour; 6] = [
    DrawnColour::new("common.anim.channel"),
    DrawnColour::new("common.anim.channel_selected"),
    DrawnColour::new("common.anim.long_key"),
    DrawnColour::new("common.anim.long_key_selected"),
    DrawnColour::new("common.anim.keyframe"),
    DrawnColour::new("common.anim.keyframe_selected"),
];
pub fn clip_channel_back(selected: bool) -> Rgba {
    CLIP_ROW_OF[usize::from(selected)].rgba()
}
pub fn clip_segment_fill(selected: bool) -> Rgba {
    CLIP_ROW_OF[2 + usize::from(selected)].rgba()
}
pub fn clip_keyframe_fill(selected: bool) -> Rgba {
    CLIP_ROW_OF[4 + usize::from(selected)].rgba()
}
pub const CLIP_FRAME_EDGE: Rgba = rgba_of_hex(0x0000_00ff);

pub fn marker_outline() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Clip, "marker_outline", rgba_of_hex(0x0000_00ff));

    HELD.drawn()
}
pub fn idle_marker() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Clip, "marker", rgba_of_hex(0x8080_00ff));

    HELD.drawn()
}
pub fn active_marker() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Clip, "act_marker", rgba_of_hex(0xffff_ffff));

    HELD.drawn()
}
pub fn selected_marker() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Clip, "sel_marker", rgba_of_hex(0xffff_00ff));

    HELD.drawn()
}
pub fn disabled_marker() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Clip, "dis_marker", rgba_of_hex(0x7f00_00ff));

    HELD.drawn()
}
pub fn locked_marker() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Clip, "lock_marker", rgba_of_hex(0x7f7f_7fff));

    HELD.drawn()
}
pub fn path_before() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Clip, "path_before", rgba_of_hex(0xff00_00ff));

    HELD.drawn()
}
pub fn path_after() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Clip, "path_after", rgba_of_hex(0x0000_ffff));

    HELD.drawn()
}
pub fn path_keyframe_before() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Clip, "path_keyframe_before", rgba_of_hex(0xffc4_c4ff));

    HELD.drawn()
}
pub fn path_keyframe_after() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Clip, "path_keyframe_after", rgba_of_hex(0xc4c4_ffff));

    HELD.drawn()
}
pub const LENS_GRID: Rgba = rgba_of_hex(0xff00_00ff);
pub const TRACK_CLOSE_TO_MARKER: Rgba = rgba_of_hex(0x00ff_00ff);
pub const TRACK_AWAY_FROM_MARKER: Rgba = rgba_of_hex(0xff00_00ff);
pub const STABLE_EDGE_LIGHT: Rgba = rgba_of_hex(0xffff_ffff);
pub const STABLE_EDGE_DARK: Rgba = rgba_of_hex(0x0000_00ff);

pub const CURSOR_INNER: Rgba = rgba_of_hex(0xff00_00ff);
pub const CURSOR_OUTER: Rgba = rgba_of_hex(0xffff_ffff);

pub const TOOLBAR_BACK: Rgba = rgba_of_hex(0x2828_28e6);
pub fn tab_strip_back() -> Rgba {
    default_theme().sidebar_tab_back
}

static STRIP_FILLS: [SpaceThemeColour; 11] = [
    SpaceThemeColour::new(SpaceKind::Sequencer, "movie", rgba_of_hex(0x6282_a3ff)),
    SpaceThemeColour::new(SpaceKind::Sequencer, "movieclip", rgba_of_hex(0x8f6e_56ff)),
    SpaceThemeColour::new(SpaceKind::Sequencer, "mask", rgba_of_hex(0x8f56_56ff)),
    SpaceThemeColour::new(SpaceKind::Sequencer, "image", rgba_of_hex(0x8c54_8cff)),
    SpaceThemeColour::new(SpaceKind::Sequencer, "scene", rgba_of_hex(0x9999_99ff)),
    SpaceThemeColour::new(SpaceKind::Sequencer, "audio", rgba_of_hex(0x568f_6dff)),
    SpaceThemeColour::new(SpaceKind::Sequencer, "effect", rgba_of_hex(0x7b5f_80ff)),
    SpaceThemeColour::new(SpaceKind::Sequencer, "transition", rgba_of_hex(0x867a_ccff)),
    SpaceThemeColour::new(SpaceKind::Sequencer, "meta", rgba_of_hex(0x7b99_5cff)),
    SpaceThemeColour::new(SpaceKind::Sequencer, "text_strip", rgba_of_hex(0x9f92_6fff)),
    SpaceThemeColour::new(SpaceKind::Sequencer, "color_strip", rgba_of_hex(0x9999_5cff)),
];

pub fn strip_fill_of(kind: ShownStripKind) -> Rgba {
    let row = match kind {
        ShownStripKind::Movie => 0,
        ShownStripKind::MovieClip => 1,
        ShownStripKind::Mask => 2,
        ShownStripKind::Image => 3,
        ShownStripKind::Scene => 4,
        ShownStripKind::Sound => 5,
        ShownStripKind::Effect => 6,
        ShownStripKind::Transition => 7,
        ShownStripKind::Meta => 8,
        ShownStripKind::Text => 9,
        ShownStripKind::Colour => 10,
    };

    STRIP_FILLS[row].drawn()
}

const CURRENT_SCENE_SHADE: f32 = 20.0 / 255.0;

static STRIP_TAG_FILLS: [NamedThemeColour; 9] = [
    NamedThemeColour::new("strip_color.0.color", rgba_of_hex(0xcc5a_52ff)),
    NamedThemeColour::new("strip_color.1.color", rgba_of_hex(0xcc8a_48ff)),
    NamedThemeColour::new("strip_color.2.color", rgba_of_hex(0xb3a3_3fff)),
    NamedThemeColour::new("strip_color.3.color", rgba_of_hex(0x5c99_5cff)),
    NamedThemeColour::new("strip_color.4.color", rgba_of_hex(0x519f_ccff)),
    NamedThemeColour::new("strip_color.5.color", rgba_of_hex(0x8d59_daff)),
    NamedThemeColour::new("strip_color.6.color", rgba_of_hex(0xc673_b8ff)),
    NamedThemeColour::new("strip_color.7.color", rgba_of_hex(0x9969_52ff)),
    NamedThemeColour::new("strip_color.8.color", rgba_of_hex(0x8080_80ff)),
];

pub fn colour_tag_fill(tag: StripColourTag) -> Option<Rgba> {
    let row = match tag {
        StripColourTag::None => return None,
        StripColourTag::Colour01 => 0,
        StripColourTag::Colour02 => 1,
        StripColourTag::Colour03 => 2,
        StripColourTag::Colour04 => 3,
        StripColourTag::Colour05 => 4,
        StripColourTag::Colour06 => 5,
        StripColourTag::Colour07 => 6,
        StripColourTag::Colour08 => 7,
        StripColourTag::Colour09 => 8,
    };

    Some(STRIP_TAG_FILLS[row].drawn())
}

pub fn hue_offset_applied(colour: Rgba, hue_offset_turns: f32) -> Rgba {
    if hue_offset_turns == 0.0 {
        return colour;
    }

    let mut hsv = rgb_to_hsv(Vec3::new(colour.red, colour.green, colour.blue));

    hsv.x += hue_offset_turns;
    if hsv.x > 1.0 {
        hsv.x -= 1.0;
    } else if hsv.x < 0.0 {
        hsv.x += 1.0;
    }

    let shifted = hsv_to_rgb(hsv);

    Rgba::new(shifted.x, shifted.y, shifted.z, colour.alpha)
}

pub fn strip_colour_of(strip: &SequencerStrip, shows_tags: bool) -> Rgba {
    if let Some(tagged) = colour_tag_fill(strip.colour_tag).filter(|_| shows_tags) {
        return tagged;
    }

    let kind_colour = strip_fill_of(strip.kind);
    let shaded = if strip.shows_the_current_scene { lifted(kind_colour, CURRENT_SCENE_SHADE) } else { kind_colour };

    hue_offset_applied(shaded, strip.hue_offset_turns)
}

pub fn lifted(colour: Rgba, by: f32) -> Rgba {
    Rgba::new(
        (colour.red + by).clamp(0.0, 1.0),
        (colour.green + by).clamp(0.0, 1.0),
        (colour.blue + by).clamp(0.0, 1.0),
        colour.alpha,
    )
}

pub fn faded(colour: Rgba, alpha_factor: f32) -> Rgba {
    Rgba::new(colour.red, colour.green, colour.blue, colour.alpha * alpha_factor)
}
