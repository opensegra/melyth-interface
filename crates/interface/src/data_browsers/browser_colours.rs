use crate::layout::default_theme::default_theme;
use melyth_foundation::interface_draw_list::rgba::Rgba;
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

pub const fn with_alpha(colour: Rgba, alpha: f32) -> Rgba {
    Rgba::new(colour.red, colour.green, colour.blue, colour.alpha * alpha)
}

pub const TRANSPARENT: Rgba = rgba_of_hex(0x0000_0000);
pub fn header_back() -> Rgba {
    space_colours(SpaceKind::Spreadsheet).header
}
pub fn header_edge() -> Rgba {
    default_theme().regular.outline
}
pub fn region_back() -> Rgba {
    space_colours(SpaceKind::Spreadsheet).back
}
pub fn side_back() -> Rgba {
    default_theme().panel_back
}
pub const TABLE_SHADE_STEPS: f32 = 11.0;
const SHADE_STEP: f32 = 1.0 / 255.0;
pub fn row_alternate() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Spreadsheet, "row_alternate", rgba_of_hex(0xffff_ff05));

    HELD.drawn()
}
pub fn row_text() -> Rgba {
    space_colours(SpaceKind::Spreadsheet).text
}
pub fn text_dimmed() -> Rgba {
    default_theme().text_dimmed
}
pub fn row_text_highlight() -> Rgba {
    space_colours(SpaceKind::Spreadsheet).text_highlighted
}
pub fn selected_highlight() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Spreadsheet, "selected_highlight", rgba_of_hex(0x334d_80ff));

    HELD.drawn()
}
pub fn active_outline() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Spreadsheet, "active", rgba_of_hex(0x5b75_a8ff));

    HELD.drawn()
}
pub const HOVER_HIGHLIGHT: Rgba = Rgba::new(1.0, 1.0, 1.0, 0.08);
pub const MOVING_COLUMN: Rgba = rgba_of_hex(0x4772_b366);
pub const BOX_SELECT_OUTLINE: Rgba = rgba_of_hex(0xffff_ffb3);
pub const BOX_SELECT_FILL: Rgba = rgba_of_hex(0xffff_ff0d);
pub fn panel_back() -> Rgba {
    default_theme().panel_back
}
pub fn panel_outline() -> Rgba {
    default_theme().panel_outline
}
pub const FOLDER_IMAGE: Rgba = rgba_of_hex(0xccad_63ff);
pub const DOCUMENT_IMAGE: Rgba = rgba_of_hex(0xe6e6_e6ff);
pub const FILE_TYPE_MARK: Rgba = rgba_of_hex(0x0000_0066);

pub fn shaded(colour: Rgba, steps: f32) -> Rgba {
    Rgba::new(
        (colour.red + steps * SHADE_STEP).clamp(0.0, 1.0),
        (colour.green + steps * SHADE_STEP).clamp(0.0, 1.0),
        (colour.blue + steps * SHADE_STEP).clamp(0.0, 1.0),
        colour.alpha,
    )
}

pub fn table_top_row_colour() -> Rgba {
    shaded(region_back(), TABLE_SHADE_STEPS)
}

pub fn table_index_column_colour() -> Rgba {
    shaded(region_back(), TABLE_SHADE_STEPS)
}

pub fn table_line_colour() -> Rgba {
    shaded(region_back(), -TABLE_SHADE_STEPS)
}
