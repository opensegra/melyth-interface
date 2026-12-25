use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::glyph_atlas::GlyphAtlas;

use crate::interface_shot::InterfaceShot;
use crate::ui_shot_error::UiShotError;
use crate::viewport_chrome_shots::{
    HEADER_TOOLTIP, VIEWPORT_HEADER, compose_header_tooltip_shot, compose_viewport_header_shot,
};
use crate::viewport_popover_shots::{
    OBJECT_TYPES_VISIBILITY, TRANSFORM_ORIENTATIONS, TRANSFORM_PIVOT_POINT, compose_popover_shot, popover_of_name,
};
use crate::window_bar_shots::{STATUS_BAR, WORKSPACE_SIDEBAR, compose_status_bar_shot, compose_workspace_sidebar_shot};

pub const SHOT_NAMES: [&str; 7] = [
    VIEWPORT_HEADER,
    TRANSFORM_ORIENTATIONS,
    TRANSFORM_PIVOT_POINT,
    OBJECT_TYPES_VISIBILITY,
    HEADER_TOOLTIP,
    WORKSPACE_SIDEBAR,
    STATUS_BAR,
];

const UNPAINTED_BACK: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.0);

pub fn known_names() -> String {
    SHOT_NAMES.join(", ")
}

fn listed_name(name: &str) -> Result<&'static str, UiShotError> {
    SHOT_NAMES
        .iter()
        .find(|listed| **listed == name)
        .copied()
        .ok_or_else(|| UiShotError::UnknownPiece { name: name.to_owned(), known: known_names() })
}

pub fn composed_shot(name: &str, glyphs: &mut GlyphAtlas) -> Result<InterfaceShot, UiShotError> {
    let mut shot = match name {
        VIEWPORT_HEADER => compose_viewport_header_shot(glyphs)?,
        HEADER_TOOLTIP => compose_header_tooltip_shot(glyphs)?,
        WORKSPACE_SIDEBAR => compose_workspace_sidebar_shot(glyphs),
        STATUS_BAR => compose_status_bar_shot(glyphs),
        popover => {
            let popup = popover_of_name(popover)
                .ok_or_else(|| UiShotError::UnknownPiece { name: name.to_owned(), known: known_names() })?;

            compose_popover_shot(listed_name(popover)?, popup, glyphs)
        }
    };

    if shot.draw.background.is_none() {
        shot.draw.background = Some(UNPAINTED_BACK);
    }

    Ok(shot)
}
