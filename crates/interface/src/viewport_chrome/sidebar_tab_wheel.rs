use crate::popup::menu_list_region::WHEEL_ROW_STEP_POINTS;
use crate::viewport_chrome::sidebar_tab::SidebarTab;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SidebarTabWheel {
    travel_points: f32,
}

impl SidebarTabWheel {
    pub fn rolled(&mut self, tab: SidebarTab, tabs: &[SidebarTab], delta_y_points: f32) -> Option<SidebarTab> {
        if self.travel_points * delta_y_points < 0.0 {
            self.travel_points = 0.0;
        }

        self.travel_points += delta_y_points;

        if self.travel_points.abs() < WHEEL_ROW_STEP_POINTS {
            return None;
        }

        let downwards = self.travel_points < 0.0;

        self.travel_points = 0.0;

        tab.stepped(downwards, tabs)
    }
}

impl SidebarTab {
    pub fn stepped(self, downwards: bool, tabs: &[SidebarTab]) -> Option<SidebarTab> {
        let index = tabs.iter().position(|tab| *tab == self)?;
        let next = if downwards { index.checked_add(1)? } else { index.checked_sub(1)? };

        tabs.get(next).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_down_moves_to_the_next_tab_and_stops_at_the_last() {
        assert_eq!(SidebarTab::Item.stepped(true, &SidebarTab::shown_tabs(false)), Some(SidebarTab::Tool));
        assert_eq!(SidebarTab::Tool.stepped(false, &SidebarTab::shown_tabs(false)), Some(SidebarTab::Item));
        assert_eq!(
            SidebarTab::Animation.stepped(true, &SidebarTab::shown_tabs(false)),
            None,
            "the wheel does not wrap, as the reference's"
        );
        assert_eq!(SidebarTab::Item.stepped(false, &SidebarTab::shown_tabs(false)), None);
    }

    #[test]
    fn the_wheel_steps_once_per_notch_of_travel() {
        let mut wheel = SidebarTabWheel::default();

        assert_eq!(wheel.rolled(SidebarTab::Item, &SidebarTab::ALL, -0.5 * WHEEL_ROW_STEP_POINTS), None);
        assert_eq!(
            wheel.rolled(SidebarTab::Item, &SidebarTab::ALL, -0.5 * WHEEL_ROW_STEP_POINTS),
            Some(SidebarTab::Tool)
        );
        assert_eq!(wheel.rolled(SidebarTab::Tool, &SidebarTab::ALL, WHEEL_ROW_STEP_POINTS), Some(SidebarTab::Item));
    }
}
