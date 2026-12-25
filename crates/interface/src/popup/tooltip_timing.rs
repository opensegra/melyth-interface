use melyth_interface_draw::point_rect::RegionPoint;

use crate::popup::tooltip_metrics::{
    QUICK_DELAY_SECONDS, REOPENS_WITHIN_SECONDS, SETTLED_DELAY_SECONDS, restart_threshold_points,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooltipResting<'control> {
    pub control_id: &'control str,
    pub has_something_to_say: bool,
    pub shows_quick_label_first: bool,
    pub is_tall_label: bool,
    pub is_forced: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TooltipPass {
    QuickLabel,
    Full,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TooltipTiming {
    restart_threshold_points: f32,
    shows_tooltips: bool,
    a_drag_is_running: bool,
    held_until_movement: bool,
    resting_on: Option<String>,
    resting_since_seconds: f64,
    resting_at: RegionPoint,
    waits_seconds: f64,
    shows_quick_label_first: bool,
    skips_the_quick_label: bool,
    is_tall_label: bool,
    shown_pass: Option<TooltipPass>,
    closed_at_seconds: Option<f64>,
}

impl Default for TooltipTiming {
    fn default() -> Self {
        Self {
            restart_threshold_points: restart_threshold_points(),
            shows_tooltips: true,
            a_drag_is_running: false,
            held_until_movement: false,
            resting_on: None,
            resting_since_seconds: 0.0,
            resting_at: RegionPoint::default(),
            waits_seconds: SETTLED_DELAY_SECONDS,
            shows_quick_label_first: false,
            skips_the_quick_label: false,
            is_tall_label: false,
            shown_pass: None,
            closed_at_seconds: None,
        }
    }
}

impl TooltipTiming {
    pub fn shown_pass(&self) -> Option<TooltipPass> {
        self.shown_pass
    }

    pub fn is_showing(&self) -> bool {
        self.shown_pass.is_some()
    }

    pub fn is_armed(&self) -> bool {
        self.resting_on.is_some()
    }

    pub fn note_showing_tooltips(&mut self, shows_tooltips: bool) {
        self.shows_tooltips = shows_tooltips;
    }

    pub fn note_dragging(&mut self, a_drag_is_running: bool) {
        self.a_drag_is_running = a_drag_is_running;
    }

    pub fn hold_until_movement(&mut self, now_seconds: f64) {
        self.held_until_movement = true;
        self.close(now_seconds);
        self.resting_on = None;
    }

    pub fn arms(&self, resting: &TooltipResting) -> bool {
        if !resting.has_something_to_say {
            return false;
        }
        if !self.shows_tooltips && !resting.is_forced {
            return false;
        }
        if self.held_until_movement {
            return false;
        }

        !self.a_drag_is_running
    }

    pub fn enter(&mut self, resting: TooltipResting, pointer: RegionPoint, now_seconds: f64) -> bool {
        if self.resting_on.as_deref() == Some(resting.control_id) {
            return true;
        }

        let was_showing = self.is_showing();

        self.close(now_seconds);

        if !self.arms(&resting) {
            self.resting_on = None;

            return false;
        }

        self.resting_on = Some(resting.control_id.to_owned());
        self.shows_quick_label_first = resting.shows_quick_label_first;
        self.is_tall_label = resting.is_tall_label;
        self.begin_waiting(pointer, now_seconds, was_showing);

        true
    }

    pub fn note_shown(&mut self, pass: TooltipPass, now_seconds: f64) {
        self.shown_pass = Some(pass);
        self.resting_since_seconds = now_seconds;
        self.waits_seconds = match pass {
            TooltipPass::QuickLabel => SETTLED_DELAY_SECONDS - QUICK_DELAY_SECONDS,
            TooltipPass::Full => 0.0,
        };
    }

    pub fn note_closed(&mut self, now_seconds: f64) {
        self.close(now_seconds);
    }

    pub fn leave(&mut self, now_seconds: f64) {
        self.close(now_seconds);
        self.resting_on = None;
    }

    pub fn note_pointer(&mut self, pointer: RegionPoint, now_seconds: f64) -> bool {
        let moved_points = (pointer.x - self.resting_at.x).abs() + (pointer.y - self.resting_at.y).abs();
        let moved_far = moved_points > self.restart_threshold_points;

        if moved_far {
            self.held_until_movement = false;
        }
        if self.resting_on.is_none() || !moved_far {
            return false;
        }
        if self.shown_pass.is_some() && !self.is_tall_label {
            return false;
        }

        let was_showing = self.is_showing();

        self.close(now_seconds);
        self.begin_waiting(pointer, now_seconds, was_showing);

        true
    }

    pub fn settle(&mut self, now_seconds: f64) -> Option<TooltipPass> {
        self.resting_on.as_ref()?;

        if now_seconds - self.resting_since_seconds < self.waits_seconds {
            return self.shown_pass;
        }

        match self.shown_pass {
            None if self.shows_quick_label_first && !self.skips_the_quick_label => {
                self.shown_pass = Some(TooltipPass::QuickLabel);
                self.resting_since_seconds = now_seconds;
                self.waits_seconds = SETTLED_DELAY_SECONDS - QUICK_DELAY_SECONDS;
            }
            None | Some(TooltipPass::QuickLabel) => {
                self.shown_pass = Some(TooltipPass::Full);
                self.waits_seconds = 0.0;
            }
            Some(TooltipPass::Full) => {}
        }

        self.shown_pass
    }

    fn begin_waiting(&mut self, pointer: RegionPoint, now_seconds: f64, was_showing: bool) {
        let quick = self.shows_quick_label_first;
        let reopens_at_once = quick && !was_showing && self.closed_just_now(now_seconds);

        self.resting_at = pointer;
        self.resting_since_seconds = now_seconds;
        self.shown_pass = None;
        self.skips_the_quick_label = quick && was_showing;
        self.waits_seconds = if reopens_at_once {
            0.0
        } else if quick {
            QUICK_DELAY_SECONDS
        } else {
            SETTLED_DELAY_SECONDS
        };
    }

    fn close(&mut self, now_seconds: f64) {
        if self.shown_pass.take().is_some() {
            self.closed_at_seconds = Some(now_seconds);
        }
    }

    fn closed_just_now(&self, now_seconds: f64) -> bool {
        self.closed_at_seconds.is_some_and(|closed| now_seconds - closed < REOPENS_WITHIN_SECONDS)
    }
}
