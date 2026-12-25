use crate::glyph_atlas::GlyphAtlas;
use crate::popup::popup_stack::PopupStack;
use crate::view_state::hosted_popover::HostedPopover;
use std::collections::BTreeMap;

pub struct PopupHostEntry {
    pub stack: PopupStack,
    pub drawn_theme_revision: u64,
    pub drawn_in_window: Option<String>,
    pub atlas: GlyphAtlas,
    pub hosted: BTreeMap<u32, HostedPopover>,
}
