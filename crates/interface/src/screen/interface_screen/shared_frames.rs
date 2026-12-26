use crate::animation_editors::animation_snapshot::FrameRange;
use crate::screen::interface_screen::InterfaceScreen;

fn moved_range(held: Option<FrameRange>, shown: &[FrameRange]) -> Option<FrameRange> {
    shown.iter().copied().find(|range| Some(*range) != held).or_else(|| shown.first().copied())
}

impl InterfaceScreen {
    pub fn share_visible_frames(&mut self) -> bool {
        let shown: Vec<FrameRange> = self.every_shown_area().filter_map(|area| area.region().shared_frames()).collect();

        self.shared_frames = moved_range(self.shared_frames, &shown);

        let Some(moved) = self.shared_frames else { return false };
        let mut changed = false;

        for area in self.every_shown_area_mut() {
            if area.region().shared_frames().is_some_and(|range| range != moved) {
                area.region_mut().adopt_shared_frames(moved);
                changed = true;
            }
        }

        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HELD: FrameRange = FrameRange { first: 1.0, last: 100.0 };
    const MOVED: FrameRange = FrameRange { first: 20.0, last: 60.0 };

    #[test]
    fn the_area_that_moved_away_from_the_held_range_leads_the_others() {
        assert_eq!(moved_range(Some(HELD), &[HELD, MOVED, HELD]), Some(MOVED));
        assert_eq!(moved_range(Some(HELD), &[HELD, HELD]), Some(HELD));
        assert_eq!(moved_range(None, &[MOVED, HELD]), Some(MOVED));
        assert_eq!(moved_range(Some(HELD), &[]), None);
    }
}
