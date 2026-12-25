use crate::hit_path::region_event::RegionCommand;
use crate::screen::interface_screen::InterfaceScreen;

impl InterfaceScreen {
    pub fn note_text_editing(&mut self, area_id: i64, command: &RegionCommand) {
        match command {
            RegionCommand::StartTextEditing { .. } => self.text_editing_area = Some(area_id),
            RegionCommand::EndTextEditing if self.text_editing_area == Some(area_id) => self.text_editing_area = None,
            _ => {}
        }
    }
}
