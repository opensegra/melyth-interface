use melyth_action_values::preference_values::animation_display_preferences::{TimecodeStyle, timecode_style};
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface_draw::frame_ruler::ruler_labels::label_text_of_widest_reach;

const FULL_TIMECODE: i64 = -1;
const TIMECODE_WITHOUT_FRAMES: i64 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameClock {
    pub shows_timecode: bool,
    pub shows_subframe: bool,
    pub style: TimecodeStyle,
    pub frames_per_second: f32,
}

impl FrameClock {
    pub fn of_scene(engine: &dyn SnapshotReads, shows_timecode: bool) -> FrameClock {
        let Some(timing) = engine.scene_timing() else { return FrameClock::default() };

        FrameClock {
            shows_timecode,
            shows_subframe: timing.show_subframe,
            style: timecode_style(&engine.animation_area().defaults),
            frames_per_second: timing.frames_per_second(),
        }
    }

    fn timecode(&self, frame: f64, brevity: i64) -> String {
        let rate = f64::from(self.frames_per_second.max(1.0));

        self.style.text_of_seconds(frame / rate, rate, brevity)
    }

    pub fn ruler_label(&self, frame: i64, step_frames: i64) -> String {
        if !self.shows_timecode {
            return frame.to_string();
        }

        let marks_seconds = step_frames as f32 >= self.frames_per_second;
        let is_short = self.style == TimecodeStyle::Minimal && marks_seconds;

        self.timecode(frame as f64, if is_short { TIMECODE_WITHOUT_FRAMES } else { FULL_TIMECODE })
    }

    pub fn widest_label(&self, frame: f32) -> String {
        if self.shows_timecode {
            return self.timecode(f64::from(frame), FULL_TIMECODE);
        }

        label_text_of_widest_reach(frame)
    }

    pub fn playhead_label(&self, frame: f32) -> String {
        if self.shows_timecode {
            return self.timecode(f64::from(frame), FULL_TIMECODE);
        }
        if self.shows_subframe {
            return format!("{frame:.2}");
        }

        (frame as i64).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TIMECODE: FrameClock = FrameClock {
        shows_timecode: true,
        shows_subframe: false,
        style: TimecodeStyle::Minimal,
        frames_per_second: 24.0,
    };

    #[test]
    fn a_ruler_that_marks_whole_seconds_leaves_the_frames_out() {
        assert_eq!(TIMECODE.ruler_label(48, 24), "00:02");
        assert_eq!(TIMECODE.ruler_label(30, 6), "00:01+06");
        assert_eq!(TIMECODE.playhead_label(30.0), "00:01+06");
    }

    #[test]
    fn a_clock_without_timecode_shows_frames_and_the_subframe_when_asked() {
        let frames = FrameClock { shows_timecode: false, ..TIMECODE };
        let subframes = FrameClock { shows_subframe: true, ..frames };

        assert_eq!(frames.ruler_label(48, 24), "48");
        assert_eq!(frames.playhead_label(12.5), "12");
        assert_eq!(subframes.playhead_label(12.5), "12.50");
        assert_eq!(FrameClock { shows_subframe: true, ..TIMECODE }.playhead_label(30.0), "00:01+06");
    }
}
