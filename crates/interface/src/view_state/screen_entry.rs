use crate::popup::popup_spec::PopupSpec;
use crate::render_interface_region::retained_window::RetainedWindow;
use crate::screen::interface_screen::InterfaceScreen;
use crate::view_state::melyth_screen_hosts::ScreenHosts;
use crate::view_state::window_facts::WindowFacts;

pub struct ScreenEntry {
    pub screen: InterfaceScreen,
    pub drawn_theme_revision: u64,
    pub surface: RetainedWindow,
    pub facts: WindowFacts,
    pub hosts: ScreenHosts,
    pub popups_drawn: usize,
    pub opened_popups: Vec<(String, PopupSpec)>,
    pub areas_read_through: u64,
}
