const LARGEST_OFFSET_FRAMES: f32 = 1_048_574.0;

#[derive(Clone, Debug, PartialEq)]
pub struct MarkerDrag {
    area: String,
    points_per_frame: f32,
    start_x_points: Option<f32>,
    dragged_frames: i32,
    typed: String,
    confirms_on_release: bool,
}

impl MarkerDrag {
    pub fn started(area: String, points_per_frame: f32, start_x_points: Option<f32>) -> Self {
        Self {
            area,
            points_per_frame,
            start_x_points,
            dragged_frames: 0,
            typed: String::new(),
            confirms_on_release: false,
        }
    }

    pub fn confirming_on_release(self, confirms_on_release: bool) -> Self {
        Self { confirms_on_release, ..self }
    }

    pub fn confirms_on_release(&self) -> bool {
        self.confirms_on_release
    }

    pub fn area(&self) -> &str {
        &self.area
    }

    pub fn frames(&self) -> i32 {
        if self.typed.is_empty() { self.dragged_frames } else { self.typed.parse().unwrap_or(0) }
    }

    pub fn moved_to(&mut self, x_points: f32) -> bool {
        let before = self.frames();
        let start = *self.start_x_points.get_or_insert(x_points);

        if self.points_per_frame > 0.0 {
            let frames = ((x_points - start) / self.points_per_frame).round();

            self.dragged_frames = frames.clamp(-LARGEST_OFFSET_FRAMES, LARGEST_OFFSET_FRAMES) as i32;
        }

        self.frames() != before
    }

    pub fn typed_key(&mut self, key: &str) -> bool {
        let before = self.frames();

        match key {
            "-" => match self.typed.strip_prefix('-') {
                Some(positive) => self.typed = positive.to_owned(),
                None => self.typed.insert(0, '-'),
            },
            "backspace" => {
                self.typed.pop();
            }
            digit if digit.len() == 1 && digit.chars().all(|letter| letter.is_ascii_digit()) => {
                let longer = format!("{}{digit}", self.typed);

                if longer.parse::<i32>().is_ok_and(|frames| frames.abs() <= LARGEST_OFFSET_FRAMES as i32) {
                    self.typed = longer;
                }
            }
            _ => {}
        }

        self.frames() != before
    }

    pub fn status_text(&self) -> String {
        format!("Marker Offset: {}", self.frames())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drag() -> MarkerDrag {
        MarkerDrag::started("Layout#3.drag".to_owned(), 8.0, Some(100.0))
    }

    #[test]
    fn markers_follow_the_pointer_in_whole_frames() {
        let mut drag = drag();

        assert!(!drag.moved_to(103.0));
        assert!(drag.moved_to(141.0));
        assert_eq!(drag.frames(), 5);
        assert!(drag.moved_to(76.0));
        assert_eq!(drag.frames(), -3);
    }

    #[test]
    fn a_typed_offset_wins_until_it_is_erased() {
        let mut drag = drag();

        drag.moved_to(141.0);
        assert!(drag.typed_key("1"));
        drag.typed_key("2");
        drag.typed_key("-");
        assert_eq!(drag.frames(), -12);
        assert!(!drag.moved_to(180.0));

        for _ in 0..3 {
            drag.typed_key("backspace");
        }

        assert_eq!(drag.frames(), 10);
    }

    #[test]
    fn only_a_drag_from_a_held_button_ends_on_its_release() {
        assert!(!drag().confirms_on_release());
        assert!(drag().confirming_on_release(true).confirms_on_release());
    }

    #[test]
    fn a_drag_without_a_known_pointer_starts_at_the_first_move() {
        let mut drag = MarkerDrag::started(String::new(), 8.0, None);

        assert!(!drag.moved_to(500.0));
        assert!(drag.moved_to(508.0));
        assert_eq!(drag.frames(), 1);
    }
}
