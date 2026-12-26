use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlaybackHold {
    still: BTreeSet<i64>,
    released: BTreeSet<i64>,
    edits_seen: u64,
    settles_edit: bool,
    followed_frame: Option<f32>,
}

impl PlaybackHold {
    pub fn holds_areas(&mut self, playing: bool, edits: u64, evaluating: bool) -> bool {
        let edited = edits != self.edits_seen;

        self.edits_seen = edits;
        self.settles_edit = edited || (self.settles_edit && evaluating);

        playing && !self.settles_edit
    }

    pub fn keep_still(&mut self, still: BTreeSet<i64>) -> BTreeSet<i64> {
        let freed: BTreeSet<i64> = self.still.difference(&still).copied().collect();

        self.still = still;
        self.released.extend(&freed);

        freed
    }

    pub fn is_still(&self, area_id: i64) -> bool {
        self.still.contains(&area_id)
    }

    pub fn take_released(&mut self) -> BTreeSet<i64> {
        std::mem::take(&mut self.released)
    }

    pub fn moved_frame(&mut self, frame: f32) -> Option<f32> {
        let before = self.followed_frame.replace(frame)?;

        (before != frame).then_some(frame - before)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_edit_frees_the_still_areas_until_its_evaluation_is_done() {
        let mut hold = PlaybackHold::default();

        assert!(hold.holds_areas(true, 0, true));
        assert!(!hold.holds_areas(true, 1, true));
        assert!(!hold.holds_areas(true, 1, true));
        assert!(hold.holds_areas(true, 1, false));
        assert!(!hold.holds_areas(false, 1, false));
    }

    #[test]
    fn areas_that_stop_being_still_are_read_and_drawn_again_once() {
        let mut hold = PlaybackHold::default();

        assert!(hold.keep_still(BTreeSet::from([1, 2])).is_empty());
        assert!(hold.is_still(1));
        assert_eq!(hold.keep_still(BTreeSet::from([2])), BTreeSet::from([1]));
        assert_eq!(hold.take_released(), BTreeSet::from([1]));
        assert!(hold.take_released().is_empty());
    }

    #[test]
    fn the_first_frame_seen_is_not_a_move() {
        let mut hold = PlaybackHold::default();

        assert_eq!(hold.moved_frame(5.0), None);
        assert_eq!(hold.moved_frame(5.0), None);
        assert_eq!(hold.moved_frame(9.0), Some(4.0));
    }
}
