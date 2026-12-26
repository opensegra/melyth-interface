use crate::animation_editors::animation_snapshot::FrameRange;
use crate::screen::interface_screen::InterfaceScreen;

fn followed_range(shown: FrameRange, frame: f32, centres: bool) -> Option<FrameRange> {
    if (shown.first..=shown.last).contains(&frame) {
        return None;
    }

    let span = shown.last - shown.first;
    let first = match centres {
        true => frame - 0.5 * span,
        false if frame < shown.first => frame - span,
        false => frame,
    };

    Some(FrameRange { first, last: first + span })
}

impl InterfaceScreen {
    pub fn follow_frame(&mut self, frame: f32, centres: bool, follows: &dyn Fn(i64) -> bool) -> bool {
        let mut moved = false;

        for area in self.every_shown_area_mut().filter(|area| follows(area.id)) {
            let Some(shown) = area.region().visible_frames() else { continue };
            let Some(range) = followed_range(shown, frame, centres) else { continue };

            area.region_mut().adopt_shared_frames(range);
            moved = true;
        }

        moved
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHOWN: FrameRange = FrameRange { first: 0.0, last: 100.0 };

    #[test]
    fn a_frame_in_view_moves_nothing() {
        assert_eq!(followed_range(SHOWN, 100.0, false), None);
        assert_eq!(followed_range(SHOWN, 0.0, true), None);
    }

    #[test]
    fn a_frame_out_of_view_turns_the_page_to_its_edge() {
        assert_eq!(followed_range(SHOWN, 101.0, false), Some(FrameRange { first: 101.0, last: 201.0 }));
        assert_eq!(followed_range(SHOWN, -1.0, false), Some(FrameRange { first: -101.0, last: -1.0 }));
    }

    #[test]
    fn a_jump_out_of_view_centres_the_frame() {
        assert_eq!(followed_range(SHOWN, 300.0, true), Some(FrameRange { first: 250.0, last: 350.0 }));
    }
}
