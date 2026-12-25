#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OutlineVector {
    pub x: i64,
    pub y: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointKind {
    OnCurve,
    QuadraticControl,
    CubicControl,
}

impl PointKind {
    pub fn tag(self) -> u8 {
        match self {
            Self::OnCurve => 1,
            Self::QuadraticControl => 0,
            Self::CubicControl => 2,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RasterGlyphOutline {
    pub points: Vec<OutlineVector>,
    pub tags: Vec<u8>,
    pub contour_ends: Vec<u16>,
    pub flags: u32,
}

impl RasterGlyphOutline {
    pub fn point_count(&self) -> usize {
        self.points.len()
    }

    pub fn contour_count(&self) -> usize {
        self.contour_ends.len()
    }

    pub fn translate(&mut self, x_offset: i64, y_offset: i64) {
        if x_offset == 0 && y_offset == 0 {
            return;
        }

        for point in &mut self.points {
            point.x = point.x.wrapping_add(x_offset);
            point.y = point.y.wrapping_add(y_offset);
        }
    }

    pub fn control_box(&self) -> OutlineBox {
        let Some(first) = self.points.first() else { return OutlineBox::default() };

        self.points.iter().fold(
            OutlineBox { x_min: first.x, y_min: first.y, x_max: first.x, y_max: first.y },
            |bounds, point| OutlineBox {
                x_min: bounds.x_min.min(point.x),
                y_min: bounds.y_min.min(point.y),
                x_max: bounds.x_max.max(point.x),
                y_max: bounds.y_max.max(point.y),
            },
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OutlineBox {
    pub x_min: i64,
    pub y_min: i64,
    pub x_max: i64,
    pub y_max: i64,
}
