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

pub fn bar_back() -> Rgba {
    space_colours(SpaceKind::TopBar).back
}
