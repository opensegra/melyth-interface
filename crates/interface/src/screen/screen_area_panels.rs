use crate::layout::region_frame::RegionType;

use crate::screen::interface_screen::InterfaceScreen;
use crate::screen::screen_area_tree::ScreenEditor;

impl InterfaceScreen {
    pub fn area_editor(&self, area_id: i64) -> Option<&ScreenEditor> {
        self.every_shown_area().find(|area| area.id == area_id).map(|area| &area.editor)
    }

    pub fn toggle_area_region(&mut self, area_id: i64, region: RegionType) -> bool {
        let Some(area) = self.area_mut(area_id) else {
            return false;
        };

        if area.toggle_region(region) {
            if region == RegionType::Hud {
                self.ask_area(area_id);
            }
            if region == RegionType::AssetShelf {
                self.sync_docks();
            }

            return true;
        }

        region == RegionType::Ui && area.region_mut().toggle_sidebar()
    }
}
