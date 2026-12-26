use melyth_action_values::asset_catalog::weak_reference::AssetWeakReference;

const POINTS_PER_WHOLE_BLEND: f32 = 150.0;
const PRECISE_SHARE: f32 = 0.125;

#[derive(Clone, Debug, PartialEq)]
pub struct PoseBlendDrag {
    asset: AssetWeakReference,
    gesture: u64,
    held: bool,
    flipped: bool,
    control: Option<bool>,
    pointer_x_points: Option<f32>,
    travelled: f32,
    overshoots: bool,
    shows_original: bool,
}

impl PoseBlendDrag {
    pub fn started(
        asset: AssetWeakReference,
        flipped: bool,
        held: bool,
        gesture: u64,
        pointer_x_points: Option<f32>,
    ) -> PoseBlendDrag {
        PoseBlendDrag {
            asset,
            gesture,
            held,
            flipped,
            control: None,
            pointer_x_points,
            travelled: 0.0,
            overshoots: false,
            shows_original: false,
        }
    }

    pub fn asset(&self) -> &AssetWeakReference {
        &self.asset
    }

    pub fn gesture(&self) -> u64 {
        self.gesture
    }

    pub fn is_held(&self) -> bool {
        self.held
    }

    pub fn is_flipped(&self) -> bool {
        self.flipped
    }

    pub fn shows_original(&self) -> bool {
        self.shows_original
    }

    pub fn factor(&self) -> f32 {
        if self.overshoots { self.travelled } else { self.travelled.clamp(-1.0, 1.0) }
    }

    pub fn move_to(&mut self, x_points: f32, precise: bool) {
        let last = self.pointer_x_points.replace(x_points).unwrap_or(x_points);
        let moved = (x_points - last) / POINTS_PER_WHOLE_BLEND;

        self.travelled += if precise { moved * PRECISE_SHARE } else { moved };
    }

    pub fn note_control(&mut self, held: bool) {
        if self.control.replace(held).is_some_and(|before| before != held) {
            self.flipped = !self.flipped;
        }
    }

    pub fn toggle_original(&mut self) {
        self.shows_original = !self.shows_original;
    }

    pub fn toggle_overshoot(&mut self) {
        self.overshoots = !self.overshoots;
    }

    pub fn status_text(&self) -> String {
        format!("{} %", (self.factor() * 100.0).round() as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drag() -> PoseBlendDrag {
        PoseBlendDrag::started(AssetWeakReference::default(), false, true, 1, Some(100.0))
    }

    #[test]
    fn the_travel_is_the_factor_and_stops_at_a_whole_blend_until_it_may_overshoot() {
        let mut drag = drag();

        drag.move_to(175.0, false);
        assert_eq!(drag.factor(), 0.5);

        drag.move_to(400.0, false);
        assert_eq!(drag.factor(), 1.0);

        drag.toggle_overshoot();
        assert_eq!(drag.factor(), 2.0);
    }

    #[test]
    fn precision_moves_an_eighth_as_far() {
        let mut drag = drag();

        drag.move_to(220.0, true);

        assert!((drag.factor() - 0.1).abs() < 1.0e-6);
    }

    #[test]
    fn pressing_and_releasing_control_each_turn_the_pose_over() {
        let mut drag = drag();

        drag.note_control(false);
        assert!(!drag.is_flipped());

        drag.note_control(true);
        assert!(drag.is_flipped());

        drag.note_control(true);
        assert!(drag.is_flipped());

        drag.note_control(false);
        assert!(!drag.is_flipped());
    }
}
