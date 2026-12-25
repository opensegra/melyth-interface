use crate::layout::default_theme::default_theme;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::space_colours::{SpaceKind, space_colours};

pub const fn rgba_of_hex(packed: u32) -> Rgba {
    Rgba::new(
        ((packed >> 24) & 0xff) as f32 / 255.0,
        ((packed >> 16) & 0xff) as f32 / 255.0,
        ((packed >> 8) & 0xff) as f32 / 255.0,
        (packed & 0xff) as f32 / 255.0,
    )
}

pub const TRANSPARENT: Rgba = rgba_of_hex(0x0000_0000);

pub fn status_back() -> Rgba {
    Rgba { alpha: 1.0, ..space_colours(SpaceKind::StatusBar).header }
}
pub fn status_text() -> Rgba {
    space_colours(SpaceKind::StatusBar).header_text
}
pub fn status_text_bright() -> Rgba {
    space_colours(SpaceKind::StatusBar).header_text_highlighted
}
pub const STATUS_WARNING: Rgba = rgba_of_hex(0xffaf_29ff);

pub fn sidebar_back() -> Rgba {
    default_theme().panel_back
}
pub fn sidebar_edge() -> Rgba {
    default_theme().regular.outline
}
pub fn sidebar_section_text() -> Rgba {
    default_theme().text_dimmed
}
