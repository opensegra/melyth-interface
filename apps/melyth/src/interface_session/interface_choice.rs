use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_theme::drawn_theme::drawn_revision;
use melyth_interface::app_windows::preferences_pages::interface_page::{ICON_SET_PATH, INTERFACE_STYLE_PATH};
use melyth_interface::region::properties_editor::PropertiesEditor;
use melyth_interface::screen::preferences_area::PreferencesArea;
use melyth_interface::screen::screen_command_outcome::PreferenceSet;
use melyth_interface::viewport_chrome::viewport_chrome_region::ViewportChromeRegion;
use melyth_render_core::interface_icons::icon_set::{draw_icon_set, drawn_icon_set};
use melyth_screen_values::workspace::Workspace;

use super::InterfaceSession;
use crate::host_application::workspace_screens;
use crate::host_error::HostError;
use crate::interface_style::{ICON_SET_ARGUMENT, INTERFACE_STYLE_ARGUMENT, InterfaceStyle, argument_after};
use crate::user_state::write_default_user_state;

impl InterfaceSession {
    pub fn interface_style(&self) -> InterfaceStyle {
        self.interface_style
    }

    pub fn open_with_chosen_interface(&mut self, arguments: &[String]) -> Result<(), HostError> {
        let asked_style = argument_after(arguments, INTERFACE_STYLE_ARGUMENT);
        let kept_style = self.user_state.interface_style.as_deref();
        let style = asked_style.or(kept_style).and_then(InterfaceStyle::named).unwrap_or_default();
        let kept_icons = if asked_style.is_some() { None } else { self.user_state.icon_set.as_deref() };
        let icon_set_id = argument_after(arguments, ICON_SET_ARGUMENT).or(kept_icons).map(str::to_owned);

        self.show_interface_style(style)?;

        if let Some(id) = icon_set_id
            && let Err(refusal) = draw_icon_set(&id)
        {
            println!("the icon set stays {}: {refusal}", drawn_icon_set()?.title);
        }

        self.note_drawn_interface()
    }

    pub(super) fn chose_interface(&mut self, chosen: &PreferenceSet) -> Result<bool, HostError> {
        let (ShownValue::Choice(named) | ShownValue::Text(named)) = &chosen.value else { return Ok(false) };

        match chosen.path.as_str() {
            INTERFACE_STYLE_PATH => {
                let Some(style) = InterfaceStyle::named(named) else { return Ok(false) };

                self.show_interface_style(style)?;
                self.user_state.interface_style = Some(style.id().to_owned());
                self.user_state.icon_set = None;
            }
            ICON_SET_PATH => {
                draw_icon_set(named)?;
                self.user_state.icon_set = Some(named.to_owned());
            }
            _ => return Ok(false),
        }

        if let Err(error) = write_default_user_state(&self.user_state) {
            println!("the interface choice was not kept: {error}");
        }

        self.note_drawn_interface()?;

        Ok(true)
    }

    fn show_interface_style(&mut self, style: InterfaceStyle) -> Result<(), HostError> {
        draw_icon_set(style.icon_set_id())?;
        self.interface_style = style;

        let listed: Vec<String> = style.workspaces().iter().map(|workspace| workspace.id.clone()).collect();

        for (id, layout, uses_inspector) in workspace_screens(style.workspaces()) {
            if !self.known_workspaces.contains_key(&id) {
                self.adopt_workspace(&id, layout, uses_inspector);
            }
        }

        self.workspace_order.retain(|id| Workspace::named(id).is_none() || listed.contains(id));

        for id in listed {
            if self.known_workspaces.contains_key(&id) && !self.workspace_order.contains(&id) {
                self.workspace_order.push(id);
            }
        }

        let shown = self.shown_workspace();

        if shown.is_some_and(|id| !self.workspace_order.contains(&id))
            && let Some(first) = self.workspace_order.first().cloned()
        {
            self.shown_screen_again(&first);
        }

        Ok(())
    }

    pub(super) fn note_drawn_interface(&mut self) -> Result<(), HostError> {
        self.preferences_state.show_interface_choice(self.interface_style)?;
        self.repaint_every_window();

        Ok(())
    }

    pub(super) fn repainted_changed_theme(&mut self) {
        let revision = drawn_revision();

        if self.entry.drawn_theme_revision == revision {
            return;
        }

        self.entry.drawn_theme_revision = revision;
        self.repaint_every_window();
        self.popups.forget_painting();
    }

    pub(super) fn repaint_every_window(&mut self) {
        let values = self.preferences_state.snapshot();
        let windows = self.child_windows.open.values_mut().map(|window| &mut window.entry);

        for entry in std::iter::once(&mut self.entry).chain(self.panel.as_mut()).chain(windows) {
            entry.hosts.preferences_values = Some(values.clone());

            for area in entry.screen.every_shown_area_mut() {
                area.region_mut().forget_painting();
            }

            entry.screen.forget_painting();
            entry.screen.ask_areas_holding::<PreferencesArea>();
            entry.screen.ask_areas_holding::<PropertiesEditor>();
            entry.screen.ask_areas_holding::<ViewportChromeRegion>();
        }
    }
}
