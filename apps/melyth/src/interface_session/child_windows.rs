use super::*;
use crate::interface_session::child_window_store::{ChildWindow, ChildWindowChange};
use crate::interface_session::window_focus::SessionWindow;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::screen::window_requests::{WindowLayoutRequest, WindowRole};

const CHILD_WINDOW_BACKGROUND: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.0);

impl InterfaceSession {
    pub fn take_window_requests(&mut self) -> Vec<WindowLayoutRequest> {
        let mut asked = self.entry.screen.take_window_requests();

        if let Some(panel) = self.panel.as_mut() {
            asked.extend(panel.screen.take_window_requests());
        }

        for window in self.child_windows.open.values_mut() {
            asked.extend(window.entry.screen.take_window_requests());
        }

        asked
    }

    pub fn open_child_window(
        &mut self,
        surface: RetainedWindow,
        (width_points, height_points): (f32, f32),
        pixels_per_point: f32,
        request: &WindowLayoutRequest,
    ) -> i64 {
        self.child_windows.opened_count += 1;

        let number = self.child_windows.opened_count;
        let mut screen = InterfaceScreen::new(width_points, height_points, pixels_per_point);

        screen.note_showing_tooltips(true);

        if request.role == WindowRole::Main {
            screen.set_chrome(self.entry.screen.chrome().clone());
        }

        screen.show(&request.workspace, Some(request.placed_in_window(number)));

        let mut window = ChildWindow {
            entry: ScreenEntry {
                screen,
                drawn_theme_revision: 0,
                surface,
                facts: self.entry.facts.clone(),
                hosts: ScreenHosts {
                    preferences_values: Some(self.preferences_state.snapshot()),
                    ..ScreenHosts::default()
                },
                opened_popups: Vec::new(),
                popups_drawn: 0,
                areas_read_through: 0,
            },
            icons: SuppliedIcons::default(),
        };

        if let Some(image) = request.render_image {
            let areas: Vec<i64> = window.entry.screen.shown_areas().iter().map(|area| area.id).collect();

            for area_id in areas {
                window.entry.hosts.shown_images.insert((request.workspace.clone(), area_id), image);
            }

            self.child_windows.render_window = Some(number);
        }

        refresh_reached_areas(&mut self.melyth, &mut window.entry);
        self.child_windows.open.insert(number, window);

        number
    }

    pub fn close_child_window(&mut self, number: i64) {
        self.child_windows.open.remove(&number);
        self.window_focus.forget(SessionWindow::Child(number));

        if self.child_windows.render_window == Some(number) {
            self.child_windows.render_window = None;
        }
    }

    pub fn take_window_changes(&mut self) -> Vec<ChildWindowChange> {
        std::mem::take(&mut self.child_windows.changes)
    }

    pub fn child_window_resized(
        &mut self,
        number: i64,
        (width_points, height_points): (f32, f32),
        pixels_per_point: f32,
    ) {
        let Some(window) = self.child_windows.open.get_mut(&number) else { return };

        let kept = window.entry.surface.resize(width_points, height_points, pixels_per_point);

        window.entry.screen.respond(&RegionEvent::Resized { width_points, height_points, pixels_per_point });

        if !kept {
            window.entry.screen.forget_painting();
        }
    }

    pub fn child_window_responds(&mut self, number: i64, event: &RegionEvent) -> bool {
        let place = SessionWindow::Child(number);

        if matches!(event, RegionEvent::KeyPressed { key, .. } if key == ESCAPE_KEY)
            && !self.window_focus.shows_popups(place)
            && self.child_windows.dismiss_render_window(number)
        {
            return false;
        }

        self.responded_in_window(place, event);

        let Some(window) = self.child_windows.open.get_mut(&number) else { return false };

        refresh_reached_areas(&mut self.melyth, &mut window.entry);

        window.entry.screen.needs_paint()
    }

    pub fn refreshed_child_windows(&mut self) {
        for window in self.child_windows.open.values_mut() {
            refresh_reached_areas(&mut self.melyth, &mut window.entry);
        }
    }

    pub fn child_window_painted(&mut self, number: i64) -> Result<bool, HostError> {
        let place = SessionWindow::Child(number);
        let Some(window) = self.child_windows.open.get(&number) else { return Ok(false) };
        if !window.entry.screen.needs_paint() && !self.window_focus.popups_need_paint(place) {
            return Ok(false);
        }

        self.in_window(place, |session| session.painted_over(CHILD_WINDOW_BACKGROUND)).unwrap_or(Ok(false))
    }
}
