use melyth_screen_values::smooth_view::{SmoothViewStep, smoothed_view_rect};

use crate::animation_editors::animation_snapshot::FrameRange;
use crate::animation_editors::canvas_axes::ValueRange;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewFlight {
    from: [f32; 4],
    to: [f32; 4],
    elapsed_seconds: f32,
    carries_values: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlownView {
    pub frames: FrameRange,
    pub values: Option<ValueRange>,
    pub done: bool,
}

impl ViewFlight {
    pub fn toward(
        from_frames: FrameRange,
        from_values: Option<ValueRange>,
        to_frames: FrameRange,
        to_values: Option<ValueRange>,
    ) -> Self {
        let standing = ValueRange::OPENING;
        let from_value = from_values.unwrap_or(standing);
        let to_value = to_values.unwrap_or(standing);

        ViewFlight {
            from: [from_frames.first, from_frames.last, from_value.bottom, from_value.top],
            to: [to_frames.first, to_frames.last, to_value.bottom, to_value.top],
            elapsed_seconds: 0.0,
            carries_values: to_values.is_some(),
        }
    }

    pub fn step(&mut self, elapsed_seconds: f32) -> FlownView {
        self.elapsed_seconds += elapsed_seconds.max(0.0);

        self.flown(smoothed_view_rect(self.from, self.to, self.elapsed_seconds, None))
    }

    fn flown(&self, step: SmoothViewStep) -> FlownView {
        let [first, last, bottom, top] = step.view_rect;

        FlownView {
            frames: FrameRange { first, last },
            values: self.carries_values.then_some(ValueRange { bottom, top }),
            done: step.done,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frames(first: f32, last: f32) -> FrameRange {
        FrameRange { first, last }
    }

    #[test]
    fn a_flight_starts_where_the_view_stands() {
        let mut flight = ViewFlight::toward(frames(1.0, 100.0), None, frames(1.0, 50.0), None);
        let flown = flight.step(0.0);

        assert_eq!(flown.frames, frames(1.0, 100.0));
        assert!(!flown.done);
    }

    #[test]
    fn a_flight_arrives_at_the_frames_it_was_aimed_at() {
        let mut flight = ViewFlight::toward(frames(1.0, 100.0), None, frames(1.0, 50.0), None);
        let flown = flight.step(10.0);

        assert_eq!(flown.frames, frames(1.0, 50.0));
        assert!(flown.done);
    }

    #[test]
    fn a_flight_that_carries_values_lands_on_them_too() {
        let wanted = ValueRange { bottom: -4.0, top: 4.0 };
        let mut flight =
            ViewFlight::toward(frames(1.0, 100.0), Some(ValueRange::OPENING), frames(1.0, 50.0), Some(wanted));
        let flown = flight.step(10.0);

        assert_eq!(flown.values, Some(wanted));
    }

    #[test]
    fn a_flight_with_no_values_leaves_them_alone() {
        let mut flight = ViewFlight::toward(frames(1.0, 100.0), Some(ValueRange::OPENING), frames(1.0, 50.0), None);

        assert_eq!(flight.step(10.0).values, None);
    }
}
