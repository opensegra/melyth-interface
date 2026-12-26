use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::drawn_theme::drawn_theme;
use melyth_foundation::interface_theme::drawn_values::DrawnColour;

pub const fn rgba_from_hex(packed: u32) -> Rgba {
    Rgba::new(
        ((packed >> 24) & 0xff) as f32 / 255.0,
        ((packed >> 16) & 0xff) as f32 / 255.0,
        ((packed >> 8) & 0xff) as f32 / 255.0,
        (packed & 0xff) as f32 / 255.0,
    )
}

pub const fn with_alpha(colour: Rgba, alpha: f32) -> Rgba {
    Rgba::new(colour.red, colour.green, colour.blue, colour.alpha * alpha)
}

pub const SEPARATOR_ALPHA: f32 = 30.0 / 255.0;
pub const SUBMENU_ARROW_ALPHA: f32 = 0.8;

pub fn widget_unit_points() -> f32 {
    drawn_theme().widget_unit_points
}

pub fn menu_back_radius() -> f32 {
    let theme = drawn_theme();

    theme.menu_back.roundness * theme.widget_unit_points
}

pub fn menu_item_radius() -> f32 {
    let theme = drawn_theme();

    theme.menu_item.roundness * theme.widget_unit_points
}

pub const TRANSPARENT: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.0);
pub const PREVIEW_TINT: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0);
pub const SHADOW: Rgba = Rgba::new(0.0, 0.0, 0.0, 1.0);
pub fn menu_back_inner() -> Rgba {
    drawn_theme().menu_back.inner
}
pub fn menu_back_outline() -> Rgba {
    drawn_theme().menu_back.outline
}
pub fn shelf_back() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("regions.asset_shelf.back");

    HELD.rgba()
}
pub fn shelf_header_back() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("regions.asset_shelf.header_back");

    HELD.rgba()
}
pub fn menu_text() -> Rgba {
    drawn_theme().menu_item.text
}
pub fn menu_text_dimmed() -> Rgba {
    drawn_theme().menu_back.text
}
pub fn menu_text_selected() -> Rgba {
    drawn_theme().menu_item.text_selected
}
pub fn menu_item_selected() -> Rgba {
    drawn_theme().menu_item.inner_selected
}
pub fn menu_separator() -> Rgba {
    with_alpha(drawn_theme().menu_item.text, SEPARATOR_ALPHA)
}
pub fn pie_inner() -> Rgba {
    drawn_theme().menu_back.inner
}
pub fn pie_outline() -> Rgba {
    drawn_theme().menu_back.outline
}
pub const PIE_RING: Rgba = rgba_from_hex(0x2828_28ff);
pub const PIE_POINTED: Rgba = rgba_from_hex(0x4772_b3ff);
pub fn bubble_inner() -> Rgba {
    drawn_theme().tooltip.inner
}
pub fn bubble_outline() -> Rgba {
    drawn_theme().tooltip.outline
}
pub fn button_inner() -> Rgba {
    drawn_theme().regular.inner
}
pub const BUTTON_INNER_HOVER: Rgba = rgba_from_hex(0x6464_64ff);
pub fn button_outline() -> Rgba {
    drawn_theme().regular.outline
}
pub fn button_default_inner() -> Rgba {
    drawn_theme().regular.inner_selected
}
pub fn field_inner() -> Rgba {
    drawn_theme().text_field.inner
}
pub fn field_outline() -> Rgba {
    drawn_theme().text_field.outline
}
pub fn field_radius() -> f32 {
    let theme = drawn_theme();

    theme.text_field.roundness * theme.widget_unit_points
}
pub const FIELD_INNER_HOVER: Rgba = rgba_from_hex(0x2a2a_2aff);
pub fn check_mark() -> Rgba {
    drawn_theme().regular.text
}
pub const TILE_OUTLINE_ACTIVE: Rgba = rgba_from_hex(0x4772_b3ff);
pub const DISABLED_ALPHA: f32 = 0.5;
