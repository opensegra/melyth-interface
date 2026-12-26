use crate::layout::default_theme::default_theme;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::drawn_values::DrawnNumber;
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

const FALLBACK_DASH_ALPHA: f32 = 0.5;
const FALLBACK_NOODLE_CURVING: f32 = 4.0;
const FALLBACK_GRID_LEVELS: f32 = 3.0;
pub const TRANSPARENT: Rgba = rgba_of_hex(0x0000_0000);
pub fn canvas_back() -> Rgba {
    space_colours(SpaceKind::Node).back
}
pub fn sidebar_edge() -> Rgba {
    default_theme().regular.outline
}
pub fn grid_dot() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Node, "grid", rgba_of_hex(0x3030_30ff));

    HELD.drawn()
}
pub fn node_backdrop_colour() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Node, "syntaxl", Rgba::new(0.188, 0.188, 0.188, 1.0));

    HELD.drawn()
}
pub fn frame_body_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Node, "movie", Rgba::new(0.16, 0.16, 0.16, 0.8));

    HELD.drawn()
}
pub fn node_outline() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Node, "node_outline", rgba_of_hex(0xffff_ff26));

    HELD.drawn()
}
pub fn socket_outline() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Node, "wire", rgba_of_hex(0x1a1a_1aff));

    HELD.drawn()
}
pub const PREVIEW_OUTLINE: Rgba = rgba_of_hex(0x0000_00ff);
pub const CHECKER_DARK: Rgba = rgba_of_hex(0x6464_64ff);
pub const CHECKER_LIGHT: Rgba = rgba_of_hex(0xa0a0_a0ff);
pub fn node_selected_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Node, "select", rgba_of_hex(0xed57_00ff));

    HELD.drawn()
}
pub fn node_active_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Node, "active", Rgba::new(1.0, 1.0, 1.0, 1.0));

    HELD.drawn()
}
pub fn node_text() -> Rgba {
    space_colours(SpaceKind::Node).text
}
pub fn dash_gap_opacity() -> f32 {
    static HELD: DrawnNumber = DrawnNumber::new("node_editor.dash_alpha", FALLBACK_DASH_ALPHA);

    HELD.drawn()
}
pub fn noodle_curving() -> f64 {
    static HELD: DrawnNumber = DrawnNumber::new("node_editor.noodle_curving", FALLBACK_NOODLE_CURVING);

    f64::from(HELD.drawn())
}
pub fn grid_levels() -> usize {
    static HELD: DrawnNumber = DrawnNumber::new("node_editor.grid_levels", FALLBACK_GRID_LEVELS);

    HELD.drawn().max(0.0) as usize
}
pub fn muted_text() -> Rgba {
    default_theme().text_dimmed
}
pub fn menu_field_back() -> Rgba {
    default_theme().menu.inner
}
pub fn wire_shadow_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Node, "wire", Rgba::new(0.11, 0.11, 0.11, 1.0));

    HELD.drawn()
}
pub fn wire_plain_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Node, "syntaxr", rgba_of_hex(0x8d8d_8dff));

    HELD.drawn()
}
pub const WIRE_SELECTED: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0);
pub fn edge_select() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Node, "edge_select", rgba_of_hex(0xffff_ffb3));

    HELD.drawn()
}
pub const WIRE_INVALID: Rgba = Rgba::new(0.8, 0.1, 0.1, 1.0);
pub const WIRE_MUTED: Rgba = Rgba::new(0.6, 0.2, 0.2, 1.0);
pub const BOX_SELECT_FILL: Rgba = Rgba::new(1.0, 1.0, 1.0, 0.06);
pub const BOX_SELECT_EDGE: Rgba = Rgba::new(1.0, 1.0, 1.0, 0.6);
pub fn notice_text() -> Rgba {
    default_theme().text_dimmed
}
pub const MUTED_HEADER_BLEND: f32 = 0.6;
pub const MUTED_HEADER_FADE: f32 = 0.2;
pub const MUTED_BODY_BLEND: f32 = 0.8;
pub const MUTED_OUTLINE_BLEND: f32 = 0.4;
pub const HEADER_BASE_ALPHA: f32 = 0.55;
pub const HEADER_BODY_ALPHA_SHARE: f32 = 0.45;
pub const SHADE_STEP: f32 = 1.0 / 255.0;

pub fn socket_colour(socket_type: &str) -> Rgba {
    let [red, green, blue] = match socket_type {
        "VALUE" => [0.63, 0.63, 0.63],
        "VECTOR" => [0.39, 0.39, 0.78],
        "RGBA" => [0.78, 0.78, 0.16],
        "SHADER" => [0.39, 0.78, 0.39],
        "BOOLEAN" => [0.80, 0.65, 0.84],
        "INT" => [0.35, 0.55, 0.36],
        "STRING" => [0.44, 0.70, 1.00],
        "OBJECT" => [0.93, 0.62, 0.36],
        "IMAGE" => [0.39, 0.22, 0.39],
        "GEOMETRY" => [0.00, 0.84, 0.64],
        "COLLECTION" => [0.96, 0.96, 0.96],
        "TEXTURE" => [0.62, 0.31, 0.64],
        "MATERIAL" => [0.92, 0.46, 0.51],
        "ROTATION" => [0.65, 0.39, 0.78],
        "MENU" => [0.40, 0.40, 0.40],
        "MATRIX" => [0.72, 0.20, 0.52],
        "BUNDLE" => [0.30, 0.50, 0.50],
        "CLOSURE" => [0.49, 0.49, 0.23],
        "FONT" | "SOUND" => [0.39, 0.34, 0.26],
        "INT_VECTOR" => [0.36, 0.47, 0.61],
        _ => [0.2, 0.2, 0.2],
    };

    Rgba::new(red, green, blue, 1.0)
}

pub fn lifted(colour: Rgba, by: f32) -> Rgba {
    Rgba::new(
        (colour.red + by).clamp(0.0, 1.0),
        (colour.green + by).clamp(0.0, 1.0),
        (colour.blue + by).clamp(0.0, 1.0),
        colour.alpha,
    )
}

pub fn faded(colour: Rgba, opacity: f32) -> Rgba {
    Rgba::new(colour.red, colour.green, colour.blue, colour.alpha * opacity)
}

pub fn mixed(from: Rgba, to: Rgba, t: f32) -> Rgba {
    Rgba::new(
        from.red + (to.red - from.red) * t,
        from.green + (to.green - from.green) * t,
        from.blue + (to.blue - from.blue) * t,
        from.alpha + (to.alpha - from.alpha) * t,
    )
}

pub fn node_header_colour(class_colour: Rgba, body_alpha: f32, muted: bool, selected: bool) -> Rgba {
    let alpha = HEADER_BASE_ALPHA + body_alpha * HEADER_BODY_ALPHA_SHARE;
    let plain = Rgba::new(class_colour.red, class_colour.green, class_colour.blue, alpha.min(1.0));

    if muted {
        let blended = mixed(plain, canvas_back(), MUTED_HEADER_BLEND);

        return Rgba::new(
            blended.red,
            blended.green,
            blended.blue,
            (blended.alpha - MUTED_HEADER_FADE).clamp(0.0, 1.0),
        );
    }

    if selected { Rgba::new(plain.red, plain.green, plain.blue, 1.0) } else { plain }
}

pub fn node_body_colour(body: Rgba, muted: bool, selected: bool) -> Rgba {
    if muted {
        return mixed(body, canvas_back(), MUTED_BODY_BLEND);
    }

    if selected { Rgba::new(body.red, body.green, body.blue, 1.0) } else { body }
}

pub fn muted_collapsed_outline(class_colour: Rgba) -> Rgba {
    let blended = mixed(canvas_back(), class_colour, MUTED_OUTLINE_BLEND);

    lifted(blended, 10.0 * SHADE_STEP)
}
