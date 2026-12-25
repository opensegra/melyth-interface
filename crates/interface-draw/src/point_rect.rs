#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PointRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl PointRect {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }

    pub fn contains(&self, point: RegionPoint) -> bool {
        point.x >= self.x && point.x < self.x + self.width && point.y >= self.y && point.y < self.y + self.height
    }

    pub fn centre(&self) -> RegionPoint {
        RegionPoint { x: self.x + self.width * 0.5, y: self.y + self.height * 0.5 }
    }

    pub fn max_x(&self) -> f32 {
        self.x + self.width
    }

    pub fn max_y(&self) -> f32 {
        self.y + self.height
    }

    pub fn union(&self, other: Self) -> Self {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);

        Self { x, y, width: self.max_x().max(other.max_x()) - x, height: self.max_y().max(other.max_y()) - y }
    }

    pub fn clipped_to(&self, frame: Self) -> Option<Self> {
        let x = self.x.max(frame.x);
        let y = self.y.max(frame.y);
        let max_x = self.max_x().min(frame.max_x());
        let max_y = self.max_y().min(frame.max_y());

        if max_x <= x || max_y <= y {
            return None;
        }

        Some(Self::new(x, y, max_x - x, max_y - y))
    }

    pub fn inset(&self, by_points: f32) -> Self {
        Self::new(
            self.x + by_points,
            self.y + by_points,
            (self.width - 2.0 * by_points).max(0.0),
            (self.height - 2.0 * by_points).max(0.0),
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RegionPoint {
    pub x: f32,
    pub y: f32,
}
