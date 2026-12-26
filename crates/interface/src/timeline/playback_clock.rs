use melyth_action_values::rigging::anim_data_scene_timing::{PlaybackLoopMode, PlaybackSync, SceneTiming};

use crate::screen::editor_part::EditorPart;
use crate::view_state::melyth_screen_hosts::AreaKey;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlaybackStep {
    pub reverse: bool,
    pub frames: u32,
    pub stops: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaybackOrigin {
    pub part: EditorPart,
    pub area: AreaKey,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlaybackClock {
    running: bool,
    reverse: bool,
    stepped: bool,
    waited_seconds: f32,
    origin: Option<PlaybackOrigin>,
}

impl PlaybackClock {
    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn start(&mut self, reverse: bool) {
        *self = PlaybackClock { running: true, reverse, ..PlaybackClock::default() };
    }

    pub fn origin(&self) -> Option<&PlaybackOrigin> {
        self.origin.as_ref()
    }

    pub fn note_origin(&mut self, origin: PlaybackOrigin) {
        if self.running && !self.stepped && self.origin.is_none() {
            self.origin = Some(origin);
        }
    }

    pub fn follow_engine(&mut self, playing: bool) {
        if playing == self.running {
            return;
        }

        *self = PlaybackClock { running: playing, ..PlaybackClock::default() };
    }

    pub fn step_due(&mut self, elapsed_seconds: f32, timing: &SceneTiming, evaluating: bool) -> Option<PlaybackStep> {
        if !self.running {
            return None;
        }

        self.waited_seconds += elapsed_seconds.max(0.0);

        let frames = self.frames_due(timing, evaluating);
        if frames == 0 {
            return None;
        }

        self.stepped = true;

        let reverse = self.reverse;
        let passes_end = passes_range_end(timing, reverse, frames);
        let stops = passes_end
            && matches!(
                timing.loop_mode,
                PlaybackLoopMode::StopStartFrame | PlaybackLoopMode::StopEndFrame | PlaybackLoopMode::Restore
            );

        if passes_end && timing.loop_mode == PlaybackLoopMode::Bounce {
            self.reverse = !reverse;
        }

        if stops {
            *self = PlaybackClock::default();
        }

        Some(PlaybackStep { reverse, frames, stops })
    }

    fn frames_due(&mut self, timing: &SceneTiming, evaluating: bool) -> u32 {
        let rate = timing.frames_per_second();
        if !rate.is_finite() || rate <= 0.0 {
            return 0;
        }

        let due = (self.waited_seconds * rate).floor();
        if due < 1.0 {
            return 0;
        }

        match timing.sync {
            PlaybackSync::PlayEveryFrame if evaluating => 0,
            PlaybackSync::PlayEveryFrame => {
                self.waited_seconds = (self.waited_seconds - 1.0 / rate).min(1.0 / rate);

                1
            }
            PlaybackSync::FrameDrop | PlaybackSync::Audio => {
                self.waited_seconds -= due / rate;

                due as u32
            }
        }
    }
}

fn passes_range_end(timing: &SceneTiming, reverse: bool, frames: u32) -> bool {
    let [start, end] = timing.playback_range();
    let moved = i32::try_from(frames).unwrap_or(i32::MAX);

    match reverse {
        true => timing.frame_current.saturating_sub(moved) < start,
        false => timing.frame_current.saturating_add(moved) > end,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn timing_at(frame_current: i32, loop_mode: PlaybackLoopMode, sync: PlaybackSync) -> SceneTiming {
        SceneTiming {
            frame_current,
            frame_start: 1,
            frame_end: 10,
            fps: 10,
            fps_base: 1.0,
            loop_mode,
            sync,
            ..SceneTiming::default()
        }
    }

    fn running(reverse: bool) -> PlaybackClock {
        let mut clock = PlaybackClock::default();

        clock.start(reverse);

        clock
    }

    #[test]
    fn a_stopped_clock_steps_nothing() {
        let timing = timing_at(1, PlaybackLoopMode::Infinite, PlaybackSync::PlayEveryFrame);

        assert_eq!(PlaybackClock::default().step_due(5.0, &timing, false), None);
    }

    #[test]
    fn playing_every_frame_never_skips_one_and_waits_for_the_evaluation() {
        let timing = timing_at(1, PlaybackLoopMode::Infinite, PlaybackSync::PlayEveryFrame);
        let mut clock = running(false);

        assert_eq!(clock.step_due(0.05, &timing, false), None);
        assert_eq!(clock.step_due(0.5, &timing, true), None);
        assert_eq!(clock.step_due(0.0, &timing, false), Some(PlaybackStep { reverse: false, frames: 1, stops: false }));
    }

    #[test]
    fn dropping_frames_keeps_to_the_time_that_passed() {
        let timing = timing_at(1, PlaybackLoopMode::Infinite, PlaybackSync::FrameDrop);

        assert_eq!(
            running(false).step_due(0.35, &timing, true),
            Some(PlaybackStep { reverse: false, frames: 3, stops: false })
        );
    }

    #[test]
    fn a_loop_that_stops_ends_the_clock_at_the_range_end() {
        let timing = timing_at(10, PlaybackLoopMode::StopEndFrame, PlaybackSync::PlayEveryFrame);
        let mut clock = running(false);

        assert_eq!(clock.step_due(0.15, &timing, false), Some(PlaybackStep { reverse: false, frames: 1, stops: true }));
        assert!(!clock.is_running());
    }

    #[test]
    fn a_bouncing_loop_turns_round_at_the_range_end() {
        let end = timing_at(10, PlaybackLoopMode::Bounce, PlaybackSync::PlayEveryFrame);
        let before = timing_at(9, PlaybackLoopMode::Bounce, PlaybackSync::PlayEveryFrame);
        let mut clock = running(false);

        assert_eq!(clock.step_due(0.15, &end, false), Some(PlaybackStep { reverse: false, frames: 1, stops: false }));
        assert_eq!(clock.step_due(0.1, &before, false), Some(PlaybackStep { reverse: true, frames: 1, stops: false }));
    }

    #[test]
    fn playback_began_where_it_was_first_noted_before_the_first_step() {
        let timing = timing_at(1, PlaybackLoopMode::Infinite, PlaybackSync::PlayEveryFrame);
        let origin = |area: i64| PlaybackOrigin { part: EditorPart::Timeline, area: ("Layout".to_owned(), area) };
        let mut clock = running(false);
        let mut remote = running(false);

        clock.note_origin(origin(1));
        clock.note_origin(origin(2));
        assert_eq!(clock.origin(), Some(&origin(1)));

        assert!(remote.step_due(0.15, &timing, false).is_some());
        remote.note_origin(origin(1));
        assert_eq!(remote.origin(), None);
    }

    #[test]
    fn the_clock_follows_a_playback_that_began_or_ended_elsewhere() {
        let mut clock = PlaybackClock::default();

        clock.follow_engine(true);
        assert!(clock.is_running());

        clock.follow_engine(false);
        assert!(!clock.is_running());
    }
}
