use super::*;
use crate::interface_session::window_focus::SessionWindow;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::screen::interface_screen::InterfaceScreen;

const PANEL_BACKGROUND: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.0);

impl InterfaceSession {
    pub fn ask_for_panel(&mut self, editor: ScreenEditor) {
        self.panel_wanted = Some(editor);
    }

    pub fn take_panel_request(&mut self) -> Option<ScreenEditor> {
        self.panel_wanted.take()
    }

    pub fn panel_is_open(&self) -> bool {
        self.panel.is_some()
    }

    pub fn open_panel(
        &mut self,
        surface: RetainedWindow,
        width_points: f32,
        height_points: f32,
        pixels_per_point: f32,
        editor: ScreenEditor,
    ) {
        let mut screen = InterfaceScreen::new(width_points, height_points, pixels_per_point);

        screen.note_showing_tooltips(true);
        screen.show(editor.family().name(), Some(ScreenAreaTree::Area { id: 1, editor }));
        screen.hide_area_headers();

        self.panel = Some(ScreenEntry {
            screen,
            drawn_theme_revision: 0,
            surface,
            facts: WindowFacts::default(),
            hosts: ScreenHosts {
                preferences_values: Some(self.preferences_state.snapshot()),
                ..ScreenHosts::default()
            },
            opened_popups: Vec::new(),
            popups_drawn: 0,
            areas_read_through: 0,
        });
        self.panel_icons = SuppliedIcons::default();
        self.panel_refreshed();
    }

    pub fn close_panel(&mut self) {
        self.panel = None;
        self.window_focus.forget(SessionWindow::Panel);
    }

    pub fn panel_resized(&mut self, width_points: f32, height_points: f32, pixels_per_point: f32) {
        let Some(panel) = self.panel.as_mut() else { return };

        let kept = panel.surface.resize(width_points, height_points, pixels_per_point);

        panel.screen.respond(&RegionEvent::Resized { width_points, height_points, pixels_per_point });

        if !kept {
            panel.screen.forget_painting();
        }
    }

    pub fn panel_responds(&mut self, event: &RegionEvent) -> bool {
        self.responded_in_window(SessionWindow::Panel, event);
        self.panel_refreshed();

        self.panel_needs_paint()
    }

    pub fn panel_refreshed(&mut self) {
        let Some(panel) = self.panel.as_mut() else { return };

        refresh_reached_areas(&mut self.melyth, panel);
    }

    pub fn panel_needs_paint(&self) -> bool {
        self.panel.as_ref().is_some_and(|panel| panel.screen.needs_paint())
            || self.window_focus.popups_need_paint(SessionWindow::Panel)
    }

    pub fn panel_shows_popups(&self) -> bool {
        self.window_focus.shows_popups(SessionWindow::Panel)
    }

    pub fn panel_painted(&mut self) -> Result<bool, HostError> {
        self.in_window(SessionWindow::Panel, |session| session.painted_over(PANEL_BACKGROUND)).unwrap_or(Ok(false))
    }
}
