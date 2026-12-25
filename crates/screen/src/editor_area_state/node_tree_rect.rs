use melyth_action_values::screen_rect::ScreenRect;

pub enum NodeTreeRect {}

impl NodeTreeRect {
    pub fn sides(rect: &[f64]) -> [f64; 4] {
        std::array::from_fn(|index| rect.get(index).copied().unwrap_or_default())
    }

    pub fn of(rect: &[f64]) -> ScreenRect {
        let [left, top, width, height] = Self::sides(rect);

        ScreenRect::new(left, top - height, width, height)
    }
}
