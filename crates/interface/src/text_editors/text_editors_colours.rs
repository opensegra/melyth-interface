use crate::layout::default_theme::default_theme;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::drawn_values::DrawnColour;
use melyth_foundation::interface_theme::space_colours::{SpaceKind, space_colours};
use melyth_foundation::interface_theme::space_theme_colour::SpaceThemeColour;

pub const fn rgba_from_hex(packed: u32) -> Rgba {
    Rgba::new(
        ((packed >> 24) & 0xff) as f32 / 255.0,
        ((packed >> 16) & 0xff) as f32 / 255.0,
        ((packed >> 8) & 0xff) as f32 / 255.0,
        (packed & 0xff) as f32 / 255.0,
    )
}

pub fn shaded(colour: Rgba, steps: f32) -> Rgba {
    let offset = steps / 255.0;

    Rgba::new(
        (colour.red + offset).clamp(0.0, 1.0),
        (colour.green + offset).clamp(0.0, 1.0),
        (colour.blue + offset).clamp(0.0, 1.0),
        colour.alpha,
    )
}

pub const fn with_alpha(colour: Rgba, alpha: f32) -> Rgba {
    Rgba::new(colour.red, colour.green, colour.blue, alpha)
}

pub const TRANSPARENT: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.0);
pub fn header_back() -> Rgba {
    space_colours(SpaceKind::Text).header
}
pub fn header_rule() -> Rgba {
    default_theme().regular.outline
}
pub const DISABLED_ALPHA: f32 = 0.5;

pub fn text_back() -> Rgba {
    space_colours(SpaceKind::Text).back
}
pub fn text_plain() -> Rgba {
    space_colours(SpaceKind::Text).text
}
pub fn text_selection() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Text, "shade2", rgba_from_hex(0x4d4d_4de6));

    HELD.drawn()
}
pub const TEXT_CURRENT_LINE: Rgba = rgba_from_hex(0x4d4d_4d40);
pub fn text_cursor() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Text, "hilite", rgba_from_hex(0x71a8_ffff));

    HELD.drawn()
}
pub fn line_number_back() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Text, "grid", rgba_from_hex(0x1d1d_1dff));

    HELD.drawn()
}
pub fn line_number_text() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Text, "line_numbers", rgba_from_hex(0x7777_77ff));

    HELD.drawn()
}
pub const LINE_NUMBER_CURRENT: Rgba = rgba_from_hex(0xe6e6_e6ff);
pub fn syntax_string() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Text, "syntaxl", rgba_from_hex(0xe6d5_73ff));

    HELD.drawn()
}
pub fn syntax_symbol() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Text, "syntaxs", rgba_from_hex(0xff73_4dff));

    HELD.drawn()
}
pub fn syntax_reserved() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Text, "syntaxr", rgba_from_hex(0xc475_3bff));

    HELD.drawn()
}
pub fn syntax_keyword() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Text, "syntaxb", rgba_from_hex(0xe62e_67ff));

    HELD.drawn()
}
pub fn syntax_number() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Text, "syntaxn", rgba_from_hex(0x48d9_e6ff));

    HELD.drawn()
}
pub fn syntax_special() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Text, "syntaxv", rgba_from_hex(0x689d_06ff));

    HELD.drawn()
}
pub fn syntax_comment() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Text, "syntaxc", rgba_from_hex(0x9393_93ff));

    HELD.drawn()
}
pub fn syntax_decorator() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Text, "syntaxd", rgba_from_hex(0x9c73_e6ff));

    HELD.drawn()
}
pub fn footer_text() -> Rgba {
    default_theme().text_dimmed
}

pub fn console_back() -> Rgba {
    space_colours(SpaceKind::Console).back
}
pub fn console_output_colour() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Console, "console_output", rgba_from_hex(0x71a8_ffff));

    HELD.drawn()
}
pub fn console_input_colour() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Console, "console_input", rgba_from_hex(0xf2f2_f2ff));

    HELD.drawn()
}
pub fn console_info_colour() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Console, "console_info", rgba_from_hex(0x95d6_00ff));

    HELD.drawn()
}
pub fn console_error_colour() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Console, "console_error", rgba_from_hex(0xff4d_84ff));

    HELD.drawn()
}
pub fn console_cursor_colour() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Console, "console_cursor", rgba_from_hex(0x71a8_ffff));

    HELD.drawn()
}
pub fn console_select_colour() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Console, "console_select", rgba_from_hex(0xffff_ff30));

    HELD.drawn()
}

pub fn info_back() -> Rgba {
    space_colours(SpaceKind::Info).back
}
pub fn info_text() -> Rgba {
    space_colours(SpaceKind::Info).text
}
pub fn info_selected_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Info, "info_selected", rgba_from_hex(0x3b56_89ff));

    HELD.drawn()
}
pub fn info_selected_text_colour() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Info, "info_selected_text", rgba_from_hex(0xffff_ffff));

    HELD.drawn()
}
pub fn info_operator_text_colour() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Info, "info_operator_text", rgba_from_hex(0xffff_ffff));

    HELD.drawn()
}
pub fn info_info_text_colour() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Info, "info_info_text", rgba_from_hex(0xffff_ffff));

    HELD.drawn()
}
pub fn info_warning_text_colour() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Info, "info_warning_text", rgba_from_hex(0xffff_ffff));

    HELD.drawn()
}
pub fn info_error_text_colour() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Info, "info_error_text", rgba_from_hex(0xffff_ffff));

    HELD.drawn()
}
pub fn info_operator_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Info, "info_operator", rgba_from_hex(0x2352_66ff));

    HELD.drawn()
}
pub fn info_debug_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Info, "info_debug", rgba_from_hex(0x6b32_93ff));

    HELD.drawn()
}
pub fn info_debug_text_colour() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Info, "info_debug_text", rgba_from_hex(0xffff_ffff));

    HELD.drawn()
}
pub fn info_property_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Info, "info_property", rgba_from_hex(0x2366_66ff));

    HELD.drawn()
}
pub fn info_property_text_colour() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Info, "info_property_text", rgba_from_hex(0xffff_ffff));

    HELD.drawn()
}
static INFO_BACK_OF: [DrawnColour; 3] = [
    DrawnColour::new("user_interface.wcol_state.info"),
    DrawnColour::new("user_interface.wcol_state.warning"),
    DrawnColour::new("user_interface.wcol_state.error"),
];
pub fn info_info_colour() -> Rgba {
    INFO_BACK_OF[0].rgba()
}
pub fn info_warning_colour() -> Rgba {
    INFO_BACK_OF[1].rgba()
}
pub fn info_error_colour() -> Rgba {
    INFO_BACK_OF[2].rgba()
}
pub fn info_empty_text() -> Rgba {
    default_theme().text_dimmed
}
