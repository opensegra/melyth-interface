use std::collections::BTreeMap;

use melyth_hosting::animation_player::rendered_playback::PlayerFootage;
use melyth_interface::view_state::screen_entry::ScreenEntry;

use super::icon_supply::SuppliedIcons;

pub struct ChildWindow {
    pub entry: ScreenEntry,
    pub icons: SuppliedIcons,
}

#[derive(Default)]
pub struct ChildWindows {
    pub open: BTreeMap<i64, ChildWindow>,
    pub opened_count: i64,
    pub render_window: Option<i64>,
    pub player_wanted: Option<PlayerFootage>,
    pub changes: Vec<ChildWindowChange>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChildWindowChange {
    Raise(i64),
    Close(i64),
}

impl ChildWindows {
    pub fn raise_render_window(&mut self) -> bool {
        let Some(number) = self.render_window else { return false };

        self.changes.push(ChildWindowChange::Raise(number));

        true
    }

    pub fn dismiss_render_window(&mut self, number: i64) -> bool {
        let edits_text = self.open.get(&number).is_some_and(|window| window.entry.screen.text_editing_area().is_some());

        if self.render_window != Some(number) || edits_text {
            return false;
        }

        self.changes.push(ChildWindowChange::Close(number));

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_render_window_is_raised_and_dismissed() {
        let mut windows = ChildWindows::default();

        assert!(!windows.raise_render_window());

        windows.render_window = Some(2);

        assert!(windows.raise_render_window());
        assert!(!windows.dismiss_render_window(1));
        assert!(windows.dismiss_render_window(2));
        assert_eq!(windows.changes, vec![ChildWindowChange::Raise(2), ChildWindowChange::Close(2)]);
    }
}
