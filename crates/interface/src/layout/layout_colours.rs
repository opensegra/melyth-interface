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

pub const TRANSPARENT: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.0);
static WIDGET_EMBOSS: DrawnColour = DrawnColour::new("user_interface.widget_emboss");
static ALERT_FILL: DrawnColour = DrawnColour::new("user_interface.wcol_state.error");
pub const DRAG_SHADOW_ALPHA: f32 = 0.22;
pub fn box_inner() -> Rgba {
    drawn_theme().boxed.inner
}
pub fn box_outline() -> Rgba {
    drawn_theme().boxed.outline
}
static EDITOR_BORDER: DrawnColour = DrawnColour::new("user_interface.editor_border");
static EDITOR_OUTLINE: DrawnColour = DrawnColour::new("user_interface.editor_outline");
static ACTIVE_EDITOR_OUTLINE: DrawnColour = DrawnColour::new("user_interface.editor_outline_active");

pub fn editor_border() -> Rgba {
    EDITOR_BORDER.rgba()
}

pub fn editor_outline(is_active: bool) -> Rgba {
    if is_active { ACTIVE_EDITOR_OUTLINE.rgba() } else { EDITOR_OUTLINE.rgba() }
}

pub fn emboss_under(has_neighbour_below: bool, outline: Rgba) -> Option<Rgba> {
    (!has_neighbour_below && outline.alpha != 0.0).then(|| WIDGET_EMBOSS.rgba())
}
pub fn pulldown_item_selected() -> Rgba {
    drawn_theme().menu_item.inner_selected
}
pub fn pulldown_text_selected() -> Rgba {
    drawn_theme().menu_item.text_selected
}

pub fn alert_fill() -> Rgba {
    ALERT_FILL.rgba()
}
