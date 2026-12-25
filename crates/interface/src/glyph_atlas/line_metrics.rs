#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineMetrics {
    pub ascent_points: f32,
    pub descent_points: f32,
    pub line_gap_points: f32,
}

impl LineMetrics {
    pub fn scaled_by(&self, size_points: f32) -> Self {
        Self {
            ascent_points: self.ascent_points * size_points,
            descent_points: self.descent_points * size_points,
            line_gap_points: self.line_gap_points * size_points,
        }
    }
}
