use crate::region::properties_editor::PropertiesEditor;
use crate::render_interface_region::retained_window::RetainedWindow;
use crate::view_state::properties_subject::PropertiesSubject;

pub struct RegionEntry {
    pub editor: PropertiesEditor,
    pub surface: RetainedWindow,
    pub subject: Option<PropertiesSubject>,
    pub whole_editor: bool,
    pub navigation_revision: Option<u64>,
    pub drawn_theme_revision: u64,
}

impl RegionEntry {
    pub fn surface_mut(&mut self) -> &mut RetainedWindow {
        &mut self.surface
    }
}
