use crate::layout::default_theme::default_theme;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::drawn_values::{DrawnColour, DrawnNumber};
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

pub const fn faded(colour: Rgba, opacity: f32) -> Rgba {
    Rgba::new(colour.red, colour.green, colour.blue, colour.alpha * opacity)
}

pub const TRANSPARENT: Rgba = rgba_of_hex(0x0000_0000);
pub fn header_back() -> Rgba {
    space_colours(SpaceKind::Image).header
}
pub fn header_edge() -> Rgba {
    default_theme().regular.outline
}
pub fn canvas_back() -> Rgba {
    space_colours(SpaceKind::Image).back
}
pub fn sidebar_back() -> Rgba {
    default_theme().sidebar_back
}
pub fn sidebar_edge() -> Rgba {
    default_theme().regular.outline
}
pub fn panel_header() -> Rgba {
    default_theme().panel_header
}
pub fn panel_back() -> Rgba {
    default_theme().panel_back
}
pub fn tab_column_back() -> Rgba {
    default_theme().sidebar_tab_back
}
pub fn grid_line() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("image_editor.grid");

    HELD.rgba()
}
pub fn canvas_text() -> Rgba {
    space_colours(SpaceKind::Image).text
}
pub fn canvas_text_highlighted() -> Rgba {
    space_colours(SpaceKind::Image).text_highlighted
}
pub fn metadata_text_colour() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("image_editor.metadatatext");

    HELD.rgba()
}
pub const GRID_LINE_OPACITY: f32 = 0.075;
pub const GRID_EMPHASIS_OPACITY: f32 = 0.15;
pub const TILE_FRAME: Rgba = rgba_of_hex(0xffff_ff40);
pub fn uv_wire_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Image, "wire_edit", rgba_of_hex(0xc0c0_c0ff));

    HELD.drawn()
}
pub const UV_WIRE_DIMMED_OPACITY: f32 = 128.0 / 255.0;
pub const UV_DASH: Rgba = rgba_of_hex(0x5959_59ff);
pub fn uv_shadow_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Image, "uv_shadow", rgba_of_hex(0x7070_70ff));

    HELD.drawn()
}
pub fn uv_edge_selected_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Image, "edge_select", rgba_of_hex(0xffa0_00ff));

    HELD.drawn()
}
pub fn stitch_face_colour() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("image_editor.preview_stitch_face");

    HELD.rgba()
}
pub fn stitch_edge_colour() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("image_editor.preview_stitch_edge");

    HELD.rgba()
}
pub fn stitch_stitchable_colour() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("image_editor.preview_stitch_stitchable");

    HELD.rgba()
}
pub fn stitch_unstitchable_colour() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("image_editor.preview_stitch_unstitchable");

    HELD.rgba()
}
pub fn stitch_active_colour() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("image_editor.preview_stitch_active");

    HELD.rgba()
}
pub fn uv_vertex_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Image, "vertex", rgba_of_hex(0x0000_00ff));

    HELD.drawn()
}
pub fn uv_vertex_selected_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Image, "vertex_select", rgba_of_hex(0xff7a_00ff));

    HELD.drawn()
}
pub fn uv_face_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Image, "face", rgba_of_hex(0xffff_ff0a));

    HELD.drawn()
}
pub fn uv_face_selected_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Image, "face_select", rgba_of_hex(0xff85_003d));

    HELD.drawn()
}
pub fn uv_face_active_colour() -> Rgba {
    static HELD: SpaceThemeColour =
        SpaceThemeColour::new(SpaceKind::Image, "editmesh_active", rgba_of_hex(0xffff_ff33));

    HELD.drawn()
}
pub fn uv_face_dot_selected_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Image, "face_select", rgba_of_hex(0xff85_003d));

    faded_to_solid(HELD.drawn())
}
const fn faded_to_solid(colour: Rgba) -> Rgba {
    Rgba::new(colour.red, colour.green, colour.blue, 1.0)
}
pub static UV_VERTEX_SIZE: DrawnNumber = DrawnNumber::new("image_editor.vertex_size", 3.0);
pub static UV_FACE_DOT_SIZE: DrawnNumber = DrawnNumber::new("image_editor.facedot_size", 3.0);
pub static UV_EDGE_WIDTH: DrawnNumber = DrawnNumber::new("image_editor.edge_width", 1.0);
pub const UV_PIN: Rgba = rgba_of_hex(0xff00_00ff);
pub const UV_CURSOR_DIAMOND_DASH: Rgba = rgba_of_hex(0xff00_00ff);
pub const UV_CURSOR_DIAMOND_GAP: Rgba = rgba_of_hex(0xffff_ffff);
pub const UV_CURSOR_ARM_DASH: Rgba = rgba_of_hex(0xffff_ffff);
pub const UV_CURSOR_ARM_GAP: Rgba = rgba_of_hex(0x0000_00ff);
pub const READOUT_SWATCH_OUTLINE: Rgba = rgba_of_hex(0x8080_80ff);
pub const BLACK: Rgba = rgba_of_hex(0x0000_00ff);
pub const WHITE: Rgba = rgba_of_hex(0xffff_ffff);
pub const BOX_OUTLINE: Rgba = rgba_of_hex(0xffff_ffff);
pub const GIZMO_BACK: Rgba = rgba_of_hex(0x0000_0033);
pub fn popover_back() -> Rgba {
    default_theme().menu_back.inner
}
pub fn popover_outline() -> Rgba {
    default_theme().menu_back.outline
}
pub const READOUT_BACK: Rgba = rgba_of_hex(0x0000_00a6);
pub fn metadata_back_colour() -> Rgba {
    static HELD: SpaceThemeColour = SpaceThemeColour::new(SpaceKind::Image, "metadatabg", rgba_of_hex(0x0000_00ff));

    HELD.drawn()
}
pub const TOOL_BACKDROP: Rgba = rgba_of_hex(0x1d1d_1dcc);
pub const TOOL_SEPARATOR: Rgba = rgba_of_hex(0x5959_59ff);
pub const TOOL_SETTINGS_BACK: Rgba = rgba_of_hex(0x2b2b_2bff);
pub const BRUSH_RING: Rgba = rgba_of_hex(0xffff_ffff);
