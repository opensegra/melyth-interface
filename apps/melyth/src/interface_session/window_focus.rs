use std::collections::BTreeMap;
use std::mem::swap;

use super::*;
use melyth_interface::preferences_editor::engine_preferences::PreferenceGroup;
use melyth_interface::preferences_editor::theme_values::{is_theme_path, write_theme_value};
use melyth_interface::screen::screen_command_outcome::PreferenceSet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum SessionWindow {
    #[default]
    Main,
    Panel,
    Child(i64),
}

pub(super) struct WindowPopups {
    popups: PopupStack,
    openers: PopupOpeners,
    hosted: BTreeMap<u32, HostedPopover>,
    capturing_shortcut: Option<(ShortcutEdit, PopupId)>,
    splash_popup: Option<PopupId>,
    dialogs: SessionDialogs,
    drawn_over: bool,
    pointer: Option<RegionPoint>,
}

impl Default for WindowPopups {
    fn default() -> Self {
        Self {
            popups: PopupStack::new(),
            openers: PopupOpeners::default(),
            hosted: BTreeMap::new(),
            capturing_shortcut: None,
            splash_popup: None,
            dialogs: SessionDialogs::default(),
            drawn_over: false,
            pointer: None,
        }
    }
}

#[derive(Default)]
pub(super) struct WindowFocus {
    focused: SessionWindow,
    gesturing: SessionWindow,
    held: BTreeMap<SessionWindow, WindowPopups>,
}

impl WindowFocus {
    pub(super) fn forget(&mut self, window: SessionWindow) {
        self.held.remove(&window);
    }

    pub(super) fn popups_need_paint(&self, window: SessionWindow) -> bool {
        self.held.get(&window).is_some_and(|held| held.popups.needs_paint())
    }

    pub(super) fn shows_popups(&self, window: SessionWindow) -> bool {
        self.held.get(&window).is_some_and(|held| !held.popups.is_empty())
    }
}

impl InterfaceSession {
    fn swapped_with(&mut self, window: SessionWindow) -> bool {
        let (entry, icons) = match window {
            SessionWindow::Main => return false,
            SessionWindow::Panel => {
                let Some(panel) = self.panel.as_mut() else { return false };

                (panel, &mut self.panel_icons)
            }
            SessionWindow::Child(number) => {
                let Some(child) = self.child_windows.open.get_mut(&number) else { return false };

                (&mut child.entry, &mut child.icons)
            }
        };

        swap(&mut self.entry, entry);
        swap(&mut self.supplied_icons, icons);

        let held = self.window_focus.held.entry(window).or_default();

        swap(&mut self.popups, &mut held.popups);
        swap(&mut self.popup_openers, &mut held.openers);
        swap(&mut self.hosted, &mut held.hosted);
        swap(&mut self.capturing_shortcut, &mut held.capturing_shortcut);
        swap(&mut self.splash_popup, &mut held.splash_popup);
        swap(&mut self.dialogs, &mut held.dialogs);
        swap(&mut self.popups_drawn_over, &mut held.drawn_over);
        swap(&mut self.last_pointer_point, &mut held.pointer);

        true
    }

    pub(super) fn in_window<Answer>(
        &mut self,
        window: SessionWindow,
        act: impl FnOnce(&mut Self) -> Answer,
    ) -> Option<Answer> {
        if self.window_focus.focused != SessionWindow::Main || !self.swapped_with(window) {
            return None;
        }

        self.window_focus.focused = window;

        let answer = act(self);
        let quits = self.quits();

        self.window_focus.focused = SessionWindow::Main;
        self.swapped_with(window);

        if quits {
            self.note_quitting();
        }

        Some(answer)
    }

    pub(super) fn responded_in_window(&mut self, window: SessionWindow, event: &RegionEvent) -> bool {
        if self.is_mid_gesture() && self.window_focus.gesturing != window {
            return false;
        }

        let responded = self.in_window(window, |session| session.respond(event)).unwrap_or(false);

        self.window_focus.gesturing = if self.is_mid_gesture() { window } else { SessionWindow::Main };

        responded
    }

    fn secondary_windows(&self) -> Vec<SessionWindow> {
        let panel = self.panel.as_ref().map(|_| SessionWindow::Panel);

        panel.into_iter().chain(self.child_windows.open.keys().copied().map(SessionWindow::Child)).collect()
    }

    pub(super) fn advanced_popups(&mut self, elapsed_seconds: f32) -> bool {
        advanced_screen(&mut self.melyth, &mut self.entry, elapsed_seconds);
        self.open_requested_popups();

        self.pumped_hosted_popups();

        let reply = self.popups.respond(&PopupEvent::FrameTick, self.seconds(), &mut self.atlas);

        self.adopted_popup_reply(&reply);

        reply.redraw || reply.animating || self.entry.screen.needs_paint()
    }

    pub fn released_key(&mut self, key: &str) -> bool {
        self.held_key = None;

        let mut redraws = self.answered_key_release(key);

        for window in self.secondary_windows() {
            redraws |= self.in_window(window, |session| session.answered_key_release(key)).unwrap_or(false);
        }

        redraws
    }

    pub(super) fn advanced_secondary_windows(&mut self, elapsed_seconds: f32) -> bool {
        let mut redraws = false;

        for window in self.secondary_windows() {
            redraws |= self.in_window(window, |session| session.advanced_popups(elapsed_seconds)).unwrap_or(false);
        }

        redraws
    }

    pub(super) fn secondary_windows_want_frames(&self) -> bool {
        let entries = self.child_windows.open.values().map(|window| &window.entry).chain(self.panel.as_ref());

        self.secondary_windows().into_iter().any(|window| self.window_focus.shows_popups(window))
            || entries
                .into_iter()
                .any(|entry| entry.screen.wants_frames() || entry.screen.text_editing_area().is_some())
    }

    fn repainted_caret(&mut self) -> bool {
        if self.entry.screen.text_editing_area().is_none() && self.popups.is_empty() {
            return false;
        }

        self.repaint_text_editing_region();

        if !self.popups.is_empty() {
            self.popups.forget_painting();
        }

        true
    }

    pub fn blinked_caret(&mut self, seconds: f32) -> bool {
        if !note_caret_phase(seconds) {
            return false;
        }

        let mut repainted = self.repainted_caret();

        for window in self.secondary_windows() {
            repainted |= self.in_window(window, InterfaceSession::repainted_caret).unwrap_or(false);
        }

        repainted
    }

    pub(super) fn adopted_preference_sets(&mut self, sets: &[PreferenceSet]) {
        if sets.is_empty() {
            return;
        }

        for entry in sets {
            if self.changed_keymap_setting(entry) {
                continue;
            }

            if is_theme_path(&entry.path) {
                write_theme_value(&entry.path, &entry.value);

                continue;
            }

            self.preferences_state.apply_set(entry);

            if let Err(error) = self.chose_interface(entry) {
                println!("the interface was not changed: {error}");
            }
        }

        let groups = PreferenceGroup::changed_by(sets.iter().map(|entry| entry.path.as_str()));

        self.sent_preferences(&groups);
        self.adopted_annotate_preferences(sets.iter().map(|entry| entry.path.as_str()));
        self.note_changed_preferences(sets.iter().map(|entry| entry.path.as_str()));
        self.repaint_every_window();
        self.refreshed_areas();
    }
}
