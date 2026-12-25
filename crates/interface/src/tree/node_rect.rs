#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TreeNodeRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl TreeNodeRect {
    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }

    pub fn inset_by(&self, padding: f32) -> TreeNodeRect {
        TreeNodeRect {
            x: self.x + padding,
            y: self.y + padding,
            width: (self.width - 2.0 * padding).max(0.0),
            height: (self.height - 2.0 * padding).max(0.0),
        }
    }
}
