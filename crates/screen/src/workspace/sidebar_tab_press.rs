use std::collections::BTreeMap;

use melyth_action_values::screen_rect::{ScreenPoint, ScreenRect};

pub struct SidebarTabPress;

impl SidebarTabPress {
    pub fn tab_at(point: ScreenPoint, frames: &BTreeMap<String, ScreenRect>) -> Option<String> {
        frames.iter().find(|(_, frame)| frame.contains(point)).map(|(tab, _)| tab.clone())
    }

    pub fn abbreviation_of(title: &str) -> String {
        title.chars().take(2).collect()
    }

    pub fn clamped_offset(offset: f64, content: f64, visible: f64) -> f64 {
        offset.max(0.0).min((content - visible).max(0.0))
    }

    pub fn offset_showing(tab: ScreenRect, offset: f64, visible: f64) -> f64 {
        let (top, bottom) = (tab.min_y(), tab.max_y());

        if top < offset {
            return top;
        }

        if bottom > offset + visible {
            return bottom - visible;
        }

        offset
    }
}
