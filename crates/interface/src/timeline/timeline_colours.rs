use crate::layout::default_theme::default_theme;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::named_theme_colour::NamedThemeColour;
use melyth_foundation::interface_theme::space_colours::{SpaceKind, space_colours};
use melyth_foundation::interface_theme::space_theme_colour::SpaceThemeColour;

pub const fn rgba_of_hex(packed: u32) -> Rgba {
    Rgba::new(
        ((packed >> 24) & 0xff) as f32 / 255.0,
        ((packed >> 16) & 0xff) as f32 / 255.0,
        ((packed >> 8) & 0xff) as f32 / 255.0,
        (packed & 0xff) as f32 / 255.0,
    )
}

pub const TRANSPARENT: Rgba = rgba_of_hex(0x0000_0000);
pub fn frame_area_back() -> Rgba {
    space_colours(SpaceKind::DopeSheet).back
}
pub fn scrub_back() -> Rgba {
    default_theme().scrub_back
}
pub fn scrub_text() -> Rgba {
    default_theme().scrub_text
}
pub fn major_grid() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::DopeSheet, "grid", rgba_of_hex(0x1616_16ff));

    HELD.drawn()
}
pub const MINOR_GRID: Rgba = rgba_of_hex(0x2626_26ff);
pub const OUTSIDE_RANGE: Rgba = rgba_of_hex(0x1717_179b);
pub const RANGE_EDGE: Rgba = rgba_of_hex(0x0000_00ff);
pub fn outside_preview_colour() -> Rgba {
    static HELD: NamedThemeColour = NamedThemeColour::new("common.anim.preview_range", rgba_of_hex(0x8834_0048));

    HELD.drawn()
}
pub fn playhead_colour() -> Rgba {
    static HELD: NamedThemeColour = NamedThemeColour::new("common.anim.playhead", rgba_of_hex(0x4772_b3ff));

    HELD.drawn()
}
pub const PLAYHEAD_SHADOW: Rgba = rgba_of_hex(0x1c1c_1cff);
pub fn playhead_text() -> Rgba {
    space_colours(SpaceKind::DopeSheet).header_text_highlighted
}
pub fn key_fill_colour() -> Rgba {
    static HELD: NamedThemeColour = NamedThemeColour::new("common.anim.keyframe", rgba_of_hex(0xbfbf_bfff));

    HELD.drawn()
}
pub fn selected_key_fill_colour() -> Rgba {
    static HELD: NamedThemeColour = NamedThemeColour::new("common.anim.keyframe_selected", rgba_of_hex(0xffbe_33ff));

    HELD.drawn()
}
