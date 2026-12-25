const LEAST_FACTOR: f32 = -1.0;
const MOST_FACTOR: f32 = 2.0;
const WHEEL_STEP: f32 = 0.01;
const TYPED_CHARACTERS: &str = "0123456789.-";

#[derive(Clone, Debug, PartialEq)]
pub struct InterpolationDrag {
    gesture: u64,
    use_selection: bool,
    starting_factor: f32,
    factor: f32,
    typed: String,
}

impl InterpolationDrag {
    pub fn started(starting_factor: f32, use_selection: bool, gesture: u64) -> InterpolationDrag {
        InterpolationDrag { gesture, use_selection, starting_factor, factor: starting_factor, typed: String::new() }
    }

    pub fn gesture(&self) -> u64 {
        self.gesture
    }

    pub fn use_selection(&self) -> bool {
        self.use_selection
    }

    pub fn shift(&self) -> f32 {
        self.factor - self.starting_factor
    }

    fn take_factor(&mut self, factor: f32) {
        self.factor = factor.clamp(LEAST_FACTOR, MOST_FACTOR);
    }

    pub fn move_to(&mut self, x_pixels: f32, width_pixels: f32) -> bool {
        if !self.typed.is_empty() {
            return false;
        }

        self.take_factor(x_pixels / width_pixels.max(1.0));

        true
    }

    pub fn turn_wheel(&mut self, up: bool) {
        self.take_factor(self.factor + if up { WHEEL_STEP } else { -WHEEL_STEP });
    }

    pub fn type_character(&mut self, character: char) -> bool {
        if !TYPED_CHARACTERS.contains(character) {
            return false;
        }

        self.typed.push(character);
        self.take_typed();

        true
    }

    pub fn erase_character(&mut self) {
        self.typed.pop();
        self.take_typed();
    }

    fn take_typed(&mut self) {
        if let Ok(percent) = self.typed.parse::<f32>() {
            self.take_factor(percent / 100.0);
        }
    }

    pub fn status_text(&self) -> String {
        if !self.typed.is_empty() {
            return format!("Interpolation: {}", self.typed);
        }

        format!("Interpolation: {} %", (self.factor * 100.0) as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pointers_place_across_the_view_is_the_factor() {
        let mut drag = InterpolationDrag::started(0.5, false, 1);

        assert_eq!(drag.shift(), 0.0);
        assert!(drag.move_to(300.0, 400.0));
        assert_eq!(drag.shift(), 0.25);
        assert_eq!(drag.status_text(), "Interpolation: 75 %");
        assert!(drag.move_to(4000.0, 400.0));
        assert_eq!(drag.shift(), 1.5, "at most twice the interval");
    }

    #[test]
    fn a_typed_percentage_holds_against_the_pointer_until_it_is_erased() {
        let mut drag = InterpolationDrag::started(0.5, false, 1);

        assert!(drag.type_character('2') && drag.type_character('5'));
        assert!(!drag.type_character('g'));
        assert_eq!(drag.shift(), -0.25);
        assert!(!drag.move_to(300.0, 400.0));

        drag.erase_character();
        drag.erase_character();
        assert!(drag.move_to(300.0, 400.0));
    }

    #[test]
    fn the_wheel_steps_one_percent() {
        let mut drag = InterpolationDrag::started(0.5, false, 1);

        drag.turn_wheel(true);
        assert!((drag.shift() - 0.01).abs() < 1e-6);
    }
}
