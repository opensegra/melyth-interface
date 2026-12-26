use melyth_action_values::document::keyframe::{Interpolation, Keyframe};

const EQUAL_VALUES: f32 = 1e-5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyExtreme {
    pub maximum: bool,
    pub minimum: bool,
    pub mixed: bool,
    pub flat: bool,
}

fn neighbour_height(neighbour: Option<&Keyframe>, height: f32) -> f32 {
    neighbour.map(|key| key.point[1]).filter(|beside| (beside - height).abs() > EQUAL_VALUES).unwrap_or(height)
}

impl KeyExtreme {
    pub fn of_key(previous: Option<&Keyframe>, key: &Keyframe, next: Option<&Keyframe>) -> KeyExtreme {
        if previous.is_none() && next.is_none() {
            return KeyExtreme::default();
        }

        let height = key.point[1];
        let before = neighbour_height(previous, height);
        let after = neighbour_height(next, height);

        if before == height && after == height {
            return KeyExtreme { flat: true, ..KeyExtreme::default() };
        }
        if (before < height && after > height) || (before > height && after < height) {
            return KeyExtreme::default();
        }

        let curves_in = previous.is_some_and(|found| found.interpolation == Interpolation::Bezier);
        let curves_out = next.is_some() && key.interpolation == Interpolation::Bezier;
        let left = if curves_in { key.left[1] } else { height };
        let right = if curves_out { key.right[1] } else { height };

        if before < height || after < height {
            return KeyExtreme { maximum: true, mixed: left > height || right > height, ..KeyExtreme::default() };
        }

        KeyExtreme { minimum: true, mixed: left < height || right < height, ..KeyExtreme::default() }
    }

    pub fn joined_with(self, other: KeyExtreme) -> KeyExtreme {
        if self == other || other.flat {
            return self;
        }
        if self.flat {
            return other;
        }

        KeyExtreme {
            maximum: self.maximum || other.maximum,
            minimum: self.minimum || other.minimum,
            mixed: true,
            flat: false,
        }
    }

    pub fn is_drawn(self) -> bool {
        self.maximum || self.minimum
    }
}

#[cfg(test)]
mod tests {
    use melyth_action_values::document::keyframe::HandleType;

    use super::*;

    fn key(frame: f32, height: f32) -> Keyframe {
        Keyframe::at(frame, height, Interpolation::Linear, HandleType::Vector)
    }

    #[test]
    fn a_key_above_both_neighbours_is_a_maximum_and_one_on_a_slope_is_neither() {
        let peak = KeyExtreme::of_key(Some(&key(1.0, 0.0)), &key(5.0, 2.0), Some(&key(9.0, 1.0)));
        let slope = KeyExtreme::of_key(Some(&key(1.0, 0.0)), &key(5.0, 2.0), Some(&key(9.0, 3.0)));
        let held = KeyExtreme::of_key(Some(&key(1.0, 2.0)), &key(5.0, 2.0), None);

        assert_eq!(peak, KeyExtreme { maximum: true, ..KeyExtreme::default() });
        assert_eq!(slope, KeyExtreme::default());
        assert!(held.flat && !held.is_drawn());
    }

    #[test]
    fn keys_of_several_curves_on_one_frame_are_mixed_unless_one_is_flat() {
        let peak = KeyExtreme { maximum: true, ..KeyExtreme::default() };
        let valley = KeyExtreme { minimum: true, ..KeyExtreme::default() };
        let flat = KeyExtreme { flat: true, ..KeyExtreme::default() };

        assert_eq!(peak.joined_with(peak), peak);
        assert_eq!(flat.joined_with(valley), valley);
        assert_eq!(valley.joined_with(flat), valley);
        assert_eq!(peak.joined_with(valley), KeyExtreme { maximum: true, minimum: true, mixed: true, flat: false });
    }
}
