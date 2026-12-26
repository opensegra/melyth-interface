use crate::layout::default_theme::default_theme;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::named_theme_colour::NamedThemeColour;
use melyth_foundation::interface_theme::space_colours::{SpaceKind, space_colours};
use melyth_foundation::interface_theme::space_theme_colour::SpaceThemeColour;
use melyth_foundation::names::name_words::words_after;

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

pub const TRANSPARENT: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.0);
pub fn background() -> Rgba {
    space_colours(SpaceKind::Outliner).back
}
pub fn row_alternate() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Outliner, "row_alternate", rgba_from_hex(0xffff_ff04));

    HELD.drawn()
}
pub fn text() -> Rgba {
    space_colours(SpaceKind::Outliner).text
}
pub fn text_highlight() -> Rgba {
    space_colours(SpaceKind::Outliner).text_highlighted
}
pub fn selected_highlight() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Outliner, "selected_highlight", rgba_from_hex(0x1d31_4dff));

    HELD.drawn()
}
pub fn active_highlight() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Outliner, "active", rgba_from_hex(0x334d_80ff));

    HELD.drawn()
}
pub const ACTIVE_HIGHLIGHT_OUTLINE: Rgba = rgba_from_hex(0x5b75_a8ff);
pub const HOVER_HIGHLIGHT: Rgba = Rgba::new(1.0, 1.0, 1.0, 0.13);
pub fn selected_object_text() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Outliner, "selected_object", rgba_from_hex(0xe96a_00ff));

    HELD.drawn()
}
pub fn active_object_text() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Outliner, "active_object", rgba_from_hex(0xffaf_29ff));

    HELD.drawn()
}
pub fn active_icon_back() -> Rgba {
    with_alpha(text(), 0.4)
}
pub fn active_icon_border() -> Rgba {
    with_alpha(text(), 0.2)
}
pub fn hierarchy_line() -> Rgba {
    let back = background();
    let front = text();

    Rgba::new(
        back.red * 0.6 + front.red * 0.4,
        back.green * 0.6 + front.green * 0.4,
        back.blue * 0.6 + front.blue * 0.4,
        1.0,
    )
}
pub fn icon_scene() -> Rgba {
    space_colours(SpaceKind::Outliner).text
}
pub fn icon_collection() -> Rgba {
    space_colours(SpaceKind::Outliner).text_highlighted
}
pub const ICON_OBJECT: Rgba = rgba_from_hex(0xe196_58ff);
pub const ICON_OBJECT_DATA: Rgba = rgba_from_hex(0x00d4_a3ff);
pub const FADED_ALPHA: f32 = 0.5;
pub fn field_inner() -> Rgba {
    default_theme().text_field.inner
}
pub fn field_outline() -> Rgba {
    default_theme().text_field.outline
}
pub fn button_inner() -> Rgba {
    default_theme().regular.inner
}
pub const BUTTON_HOVER: Rgba = Rgba::new(1.0, 1.0, 1.0, 0.08);
pub const TEXT_SELECTION: Rgba = rgba_from_hex(0x4772_b380);
pub fn text_dimmed() -> Rgba {
    default_theme().text_dimmed
}
pub fn popover_back() -> Rgba {
    default_theme().menu_back.inner
}
pub const POPOVER_OUTLINE: Rgba = rgba_from_hex(0x0000_0080);
pub const SEARCH_MATCH_ALPHA: f32 = 0.5;
pub fn search_match() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Outliner, "match", Rgba::new(0.2, 0.498, 0.2, 0.3));

    Rgba { alpha: SEARCH_MATCH_ALPHA, ..HELD.drawn() }
}
pub const ACTIVE_MEMBER_BORDER_ALPHA: f32 = 0.3;
pub const DROP_MARK: Rgba = rgba_from_hex(0x4772_b3ff);
pub const BOX_FILL: Rgba = Rgba::new(0.278, 0.447, 0.702, 0.15);
pub const ALERT: Rgba = rgba_from_hex(0xcc4c_4cff);
pub fn active_member_back() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Outliner, "edited_object", rgba_from_hex(0x0080_6266));

    HELD.drawn()
}
pub fn active_member_border() -> Rgba {
    with_alpha(text(), ACTIVE_MEMBER_BORDER_ALPHA)
}

static COLLECTION_TAG_COLOURS: [NamedThemeColour; 8] = [
    NamedThemeColour::new("collection_color.0.color", rgba_from_hex(0xe260_5bff)),
    NamedThemeColour::new("collection_color.1.color", rgba_from_hex(0xf1a3_55ff)),
    NamedThemeColour::new("collection_color.2.color", rgba_from_hex(0xf1dc_55ff)),
    NamedThemeColour::new("collection_color.3.color", rgba_from_hex(0x7bcc_7bff)),
    NamedThemeColour::new("collection_color.4.color", rgba_from_hex(0x5db6_eaff)),
    NamedThemeColour::new("collection_color.5.color", rgba_from_hex(0x8d59_daff)),
    NamedThemeColour::new("collection_color.6.color", rgba_from_hex(0xc673_b8ff)),
    NamedThemeColour::new("collection_color.7.color", rgba_from_hex(0x7a54_41ff)),
];

pub fn collection_tag_colour(icon: &str) -> Option<Rgba> {
    let number: usize = words_after(icon, &["COLLECTION", "COLOR"], '_')?.parse().ok()?;

    COLLECTION_TAG_COLOURS.get(number.checked_sub(1)?).map(NamedThemeColour::drawn)
}
