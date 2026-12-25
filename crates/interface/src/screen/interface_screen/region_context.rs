use melyth_interface_draw::point_rect::RegionPoint;

use super::InterfaceScreen;
use crate::hit_path::pressed_operation::OperationChoice;
use crate::layout::region_frame::{RegionAlignment, RegionType};
use crate::popup::popup_spec::PopupSpec;
use crate::screen::region_context_menu::{RegionMenuFacts, button_context_popup_spec, region_context_popup_spec};

impl InterfaceScreen {
    pub fn region_menu_facts(&self, area_id: i64, region: RegionType) -> Option<RegionMenuFacts> {
        let area = self.shown_area(area_id)?;
        let shown = |region: RegionType| area.is_region_shown(region);

        Some(RegionMenuFacts {
            area: area_id,
            region,
            alignment: area.region_alignment(region).unwrap_or(RegionAlignment::Top),
            top_bar: area.editor.is_top_bar(),
            global: area.editor.is_global(),
            header_shown: shown(RegionType::Header),
            tool_header_shown: area.region_alignment(RegionType::ToolHeader).map(|_| shown(RegionType::ToolHeader)),
            footer_shown: shown(RegionType::Footer),
            shows_menus: area.shows_menus(),
            file_browser: area.editor.is_file_browser(),
            maximized: self.shown_screen().is_some_and(|screen| screen.is_maximized()),
            visible_tabs: area.region().visible_tabs(),
        })
    }

    pub fn region_context_popup(&self, area_id: i64, region: RegionType, at: RegionPoint) -> Option<PopupSpec> {
        let facts = self.region_menu_facts(area_id, region)?;

        region_context_popup_spec(&facts, at, self.bounds())
    }

    pub fn button_context_popup(
        &self,
        area_id: i64,
        region: RegionType,
        at: RegionPoint,
        choices: &[OperationChoice],
    ) -> Option<PopupSpec> {
        let facts = self.region_menu_facts(area_id, region)?;

        button_context_popup_spec(&facts, choices, at, self.bounds())
    }

    pub fn flip_area_region(&mut self, area_id: i64, region: RegionType) -> bool {
        if self.shown_area(area_id).is_some_and(|area| area.editor.is_top_bar()) {
            return false;
        }

        let flipped = self.area_mut(area_id).is_some_and(|area| area.flip_region(region));

        if flipped {
            self.note_window_changed();
        }

        flipped
    }
}
