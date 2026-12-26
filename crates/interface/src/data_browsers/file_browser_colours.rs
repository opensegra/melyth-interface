use crate::data_browsers::browser_colours::{TABLE_SHADE_STEPS, shaded};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::drawn_values::DrawnColour;
use melyth_foundation::interface_theme::space_colours::{SpaceKind, space_colours};

const HOVERED_FILE_SHADE_STEPS: f32 = 35.0;

pub fn header_back() -> Rgba {
    space_colours(SpaceKind::FileBrowser).header
}

pub fn region_back() -> Rgba {
    space_colours(SpaceKind::FileBrowser).back
}

pub fn row_text() -> Rgba {
    space_colours(SpaceKind::FileBrowser).text
}

pub fn row_text_highlight() -> Rgba {
    space_colours(SpaceKind::FileBrowser).text_highlighted
}

pub fn row_alternate() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("file_browser.row_alternate");

    HELD.rgba()
}

pub fn selected_highlight() -> Rgba {
    static HELD: DrawnColour = DrawnColour::new("file_browser.selected_file");

    HELD.rgba()
}

pub fn hovered_selected_highlight() -> Rgba {
    shaded(selected_highlight(), HOVERED_FILE_SHADE_STEPS)
}

pub fn table_top_row_colour() -> Rgba {
    shaded(region_back(), TABLE_SHADE_STEPS)
}
