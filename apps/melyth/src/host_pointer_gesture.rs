use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton};
use melyth_interface::screen::area_family::AreaFamily;
use melyth_interface::screen::melyth_screen_operator::OperatorEventOutcome;
use melyth_interface::screen::melyth_screen_pointer_keys::CLICK_DRAG_VALUE;
use melyth_interface::screen::melyth_screen_pointer_keys::CLICK_VALUE;
use melyth_interface::screen::melyth_screen_pointer_keys::DOUBLE_CLICK_VALUE;
use melyth_interface::screen::melyth_screen_pointer_keys::PRESS_VALUE;

pub const DRAG_THRESHOLD_POINTS: f32 = 3.0;
pub const DOUBLE_CLICK_COUNT: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HostPointerGesture {
    pub button: LogicalPointerButton,
    pub family: AreaFamily,
    pub from: RegionPoint,
    pub modifiers: KeyModifiers,
    pub clicks: u8,
    pub dragged: bool,
    pub checks_click: bool,
    pub checks_drag: bool,
}

impl HostPointerGesture {
    pub fn began(
        button: LogicalPointerButton,
        family: AreaFamily,
        from: RegionPoint,
        modifiers: KeyModifiers,
        clicks: u8,
    ) -> Self {
        Self { button, family, from, modifiers, clicks, dragged: false, checks_click: true, checks_drag: true }
    }

    pub fn pressed_value(&self) -> &'static str {
        match self.clicks >= DOUBLE_CLICK_COUNT {
            true => DOUBLE_CLICK_VALUE,
            false => PRESS_VALUE,
        }
    }

    pub fn took_press(&mut self, outcome: OperatorEventOutcome) {
        self.checks_click &= !outcome.consumes_click();
        self.checks_drag &= !outcome.consumes_drag();
    }

    pub fn dragged_to(&mut self, point: RegionPoint) -> Option<&'static str> {
        if self.dragged || !reaches_drag(self.from, point) {
            return None;
        }

        self.dragged = true;

        self.checks_drag.then_some(CLICK_DRAG_VALUE)
    }

    pub fn released_value(&self) -> Option<&'static str> {
        match self.dragged || !self.checks_click {
            true => None,
            false => Some(CLICK_VALUE),
        }
    }
}

pub fn reaches_drag(from: RegionPoint, to: RegionPoint) -> bool {
    (to.x - from.x).abs().max((to.y - from.y).abs()) > DRAG_THRESHOLD_POINTS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gesture() -> HostPointerGesture {
        HostPointerGesture::began(
            LogicalPointerButton::Primary,
            AreaFamily::Viewport,
            RegionPoint { x: 100.0, y: 100.0 },
            KeyModifiers::default(),
            1,
        )
    }

    #[test]
    fn a_press_that_never_moves_is_a_click_on_release_as_the_reference_reads_it() {
        let mut held = gesture();

        assert_eq!(held.dragged_to(RegionPoint { x: 101.0, y: 101.0 }), None);
        assert_eq!(held.released_value(), Some(CLICK_VALUE));
    }

    #[test]
    fn a_press_that_passes_the_threshold_becomes_a_drag_and_no_click_follows() {
        let mut held = gesture();

        assert_eq!(held.dragged_to(RegionPoint { x: 140.0, y: 100.0 }), Some(CLICK_DRAG_VALUE));
        assert_eq!(held.dragged_to(RegionPoint { x: 180.0, y: 100.0 }), None, "a drag begins once, not every move");
        assert_eq!(held.released_value(), None);
    }

    #[test]
    fn a_second_click_in_the_same_press_is_the_reference_s_double_click() {
        let held = HostPointerGesture::began(
            LogicalPointerButton::Primary,
            AreaFamily::Viewport,
            RegionPoint { x: 10.0, y: 10.0 },
            KeyModifiers::default(),
            DOUBLE_CLICK_COUNT,
        );

        assert_eq!(held.pressed_value(), DOUBLE_CLICK_VALUE);
        assert_eq!(gesture().pressed_value(), PRESS_VALUE);
    }

    #[test]
    fn a_press_an_operator_finished_on_gives_neither_a_click_nor_a_drag() {
        let mut held = gesture();

        held.took_press(OperatorEventOutcome::Finished);

        assert_eq!(held.released_value(), None, "the reference drops the click after a handled press");
        assert_eq!(held.dragged_to(RegionPoint { x: 140.0, y: 100.0 }), None);
    }

    #[test]
    fn a_press_a_select_finished_and_passed_through_keeps_the_drag_but_not_the_click() {
        let mut held = gesture();

        held.took_press(OperatorEventOutcome::FinishedPassingThrough);

        assert_eq!(held.released_value(), None);
        assert_eq!(held.dragged_to(RegionPoint { x: 140.0, y: 100.0 }), Some(CLICK_DRAG_VALUE), "Tweak moves what it selected");
    }

    #[test]
    fn a_press_that_passed_through_keeps_its_click_and_drag() {
        let mut held = gesture();

        held.took_press(OperatorEventOutcome::PassedThrough);
        held.took_press(OperatorEventOutcome::Unrouted);

        assert_eq!(held.released_value(), Some(CLICK_VALUE));
        assert_eq!(held.dragged_to(RegionPoint { x: 140.0, y: 100.0 }), Some(CLICK_DRAG_VALUE));
    }
}
