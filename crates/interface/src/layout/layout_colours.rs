use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::drawn_theme::drawn_theme;

pub const fn rgba_from_hex(packed: u32) -> Rgba {
    Rgba::new(
        ((packed >> 24) & 0xff) as f32 / 255.0,
        ((packed >> 16) & 0xff) as f32 / 255.0,
        ((packed >> 8) & 0xff) as f32 / 255.0,
        (packed & 0xff) as f32 / 255.0,
    )
}

pub const TRANSPARENT: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.0);
pub const WIDGET_EMBOSS: Rgba = rgba_from_hex(0x0000_0026);
pub const PANEL_SUB_BACK: Rgba = rgba_from_hex(0x0000_001f);
pub const DRAG_SHADOW_ALPHA: f32 = 0.22;
pub fn box_inner() -> Rgba {
    drawn_theme().boxed.inner
}
pub fn box_outline() -> Rgba {
    drawn_theme().boxed.outline
}
pub fn emboss_under(has_neighbour_below: bool, outline: Rgba) -> Option<Rgba> {
    (!has_neighbour_below && outline.alpha != 0.0).then_some(WIDGET_EMBOSS)
}
pub fn pulldown_item_selected() -> Rgba {
    drawn_theme().menu_item.inner_selected
}
pub fn pulldown_text_selected() -> Rgba {
    drawn_theme().menu_item.text_selected
}

pub const ALERT_FILL: Rgba = rgba_from_hex(0xb33a_3aff);
