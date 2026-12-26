use super::*;
use melyth_interface::popup::hosted_key::HostedKey;
use melyth_interface::popup::pose_asset_menu::ASSET_BROWSER_CONTEXT_MENU;
use melyth_interface::region::melyth_region_widgets::paint_mode_of;
use melyth_interface::screen::melyth_popup_hosted::hosted_popover_spec;
use melyth_interface::screen::named_row_menus::list_named_rows;
use melyth_interface::screen::pie_menus::is_pie_menu;
use melyth_interface::screen::stroke_layer_menus::list_stroke_layers;
use melyth_interface::viewport_chrome::paint_context_panels::paint_context_panel_of;
use melyth_interface::viewport_chrome::viewport_popup_kind::ViewportPopup;

impl InterfaceSession {
    pub(super) fn open_viewport_popover_at_pointer(&mut self, popup: ViewportPopup) -> bool {
        let bounds = self.entry.screen.bounds();
        let anchor = match self.last_pointer_point {
            Some(point) => PointRect::new(point.x, point.y, 0.0, 0.0),
            None => bounds,
        };
        let view = viewport_area_of_screen(&self.entry.screen)
            .and_then(|area| self.entry.screen.every_shown_area().find(|shown| shown.id == area))
            .and_then(|shown| shown.bound_view);
        let host = HostedKey::Viewport { view, popup };

        if self.popups.open(hosted_popover_spec(host, anchor, bounds), &mut self.atlas).is_err() {
            return false;
        }

        self.pumped_hosted_popups();

        true
    }

    pub(super) fn open_menu_at(&mut self, menu: &str, anchor: PointRect) -> bool {
        if is_pie_menu(menu) {
            return self.open_pie_menu(menu, anchor, None);
        }

        let Some(mut spec) = reference_menu_popup_spec(menu, anchor, self.entry.screen.bounds(), false) else {
            return false;
        };

        list_recent_files(&mut spec, &self.user_state.recent_files);
        list_app_templates(&mut spec, || self.melyth.engine.installed_app_templates());
        list_stroke_layers(&mut spec, &*self.melyth.engine.published_snapshot());
        list_named_rows(&mut spec, &*self.melyth.engine.published_snapshot());
        self.listed_node_menus(&mut spec);
        if menu == ASSET_BROWSER_CONTEXT_MENU {
            self.listed_pose_rows(&mut spec);
        }
        self.connected_menu_settings(&mut spec);
        self.listed_tool_group(&mut spec);

        self.popups.open(spec, &mut self.atlas).is_ok()
    }

    pub(super) fn open_menu_at_pointer(&mut self, menu: &str, point: RegionPoint) -> bool {
        if let Some(opened) = self.opened_paint_context_panel(menu) {
            return opened;
        }

        self.open_menu_at(menu, PointRect::new(point.x, point.y, 0.0, 0.0))
    }

    pub(super) fn opened_paint_context_panel(&mut self, menu: &str) -> Option<bool> {
        let popup = paint_context_panel_of(paint_mode_of(self.shown_mode())?).popup;

        (popup.panel_id == menu).then(|| self.open_viewport_popover_at_pointer(ViewportPopup::Table(popup)))
    }
}
