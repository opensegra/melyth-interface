use super::*;
use melyth_interface_draw::draw_list::DrawItem;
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
        let Some(panel) = self.panel.as_mut() else { return false };

        let outcome = routed_event(&mut self.melyth, panel, event);
        let mut changed = false;

        for entry in &outcome.preference_sets {
            changed |= self.preferences_state.apply_set(entry);
        }
        for entry in &outcome.preference_sets {
            if let Err(error) = self.chose_interface(entry) {
                println!("the interface was not changed: {error}");
            }
        }

        if changed {
            let values = self.preferences_state.snapshot();

            self.entry.hosts.preferences_values = Some(values.clone());

            if let Some(panel) = self.panel.as_mut() {
                panel.hosts.preferences_values = Some(values);
                panel.screen.forget_painting();
            }

            self.panel_refreshed();
        }

        self.panel.as_ref().is_some_and(|open| open.screen.needs_paint())
    }

    pub fn panel_refreshed(&mut self) {
        let Some(panel) = self.panel.as_mut() else { return };

        refresh_reached_areas(&mut self.melyth, panel);
    }

    pub fn panel_needs_paint(&self) -> bool {
        self.panel.as_ref().is_some_and(|panel| panel.screen.needs_paint())
    }

    pub fn panel_painted(&mut self) -> Result<bool, HostError> {
        let Some(panel) = self.panel.as_mut() else { return Ok(false) };
        if !panel.surface.paints_retained() {
            return Err(HostError::NoPainter);
        }

        let paint = panel.screen.painted_groups(&mut self.atlas);
        let mut wanted = BTreeSet::new();

        for group in &paint.changed {
            wanted.extend(group.items.iter().filter_map(|drawn| match drawn {
                DrawItem::Icon(mark) => Some(mark.icon.clone()),
                _ => None,
            }));
        }

        supply_icons(&mut panel.surface, &mut self.panel_icons, wanted, self.pixels_per_point)?;

        let presented = panel.surface.paint_retained(&paint, PANEL_BACKGROUND);

        panel.screen.note_painted();

        Ok(presented)
    }
}
