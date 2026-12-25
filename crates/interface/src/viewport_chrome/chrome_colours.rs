use crate::layout::default_theme::default_theme;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::space_colours::{SpaceKind, space_colours};

pub const fn rgba_from_hex(packed: u32) -> Rgba {
    Rgba::new(
        ((packed >> 24) & 0xff) as f32 / 255.0,
        ((packed >> 16) & 0xff) as f32 / 255.0,
        ((packed >> 8) & 0xff) as f32 / 255.0,
        (packed & 0xff) as f32 / 255.0,
    )
}

pub const TRANSPARENT: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.0);
pub fn tool_backdrop() -> Rgba {
    with_opacity(default_theme().region_background, 0.8)
}
const TEXT_NEAR_BACKGROUND: f32 = 0.5;
const DARKEN_FACTOR: f32 = 0.33;
const BRIGHTEN_FACTOR: f32 = 3.0;
const LIGHT_TEXT_GREY: f32 = 0.4;
const SHADOW_ALPHA: f32 = 0.8;

fn grey_of(colour: Rgba) -> f32 {
    0.2126 * colour.red + 0.7152 * colour.green + 0.0722 * colour.blue
}

pub fn info_text() -> Rgba {
    let drawn = space_colours(SpaceKind::View3d).text_highlighted;
    let back = space_colours(SpaceKind::View3d).back;
    let apart =
        ((drawn.red - back.red).powi(2) + (drawn.green - back.green).powi(2) + (drawn.blue - back.blue).powi(2)).sqrt();

    if apart >= TEXT_NEAR_BACKGROUND {
        return Rgba::new(drawn.red, drawn.green, drawn.blue, 1.0);
    }

    let factor = if grey_of(drawn) > 0.5 { DARKEN_FACTOR } else { BRIGHTEN_FACTOR };

    Rgba::new(
        (drawn.red * factor).clamp(0.0, 1.0),
        (drawn.green * factor).clamp(0.0, 1.0),
        (drawn.blue * factor).clamp(0.0, 1.0),
        1.0,
    )
}

pub fn info_shadow() -> Rgba {
    let level = if grey_of(info_text()) > LIGHT_TEXT_GREY { 0.0 } else { 1.0 };

    Rgba::new(level, level, level, SHADOW_ALPHA)
}
pub const NAVIGATION_BACK: Rgba = rgba_from_hex(0x8080_8033);
pub const NAVIGATION_LIT: Rgba = rgba_from_hex(0xa0a0_a066);
pub const NAVIGATION_PRESSED: Rgba = rgba_from_hex(0x4772_b3cc);
pub fn icon_tint() -> Rgba {
    space_colours(SpaceKind::View3d).text
}

fn with_opacity(colour: Rgba, alpha: f32) -> Rgba {
    Rgba::new(colour.red, colour.green, colour.blue, alpha)
}
