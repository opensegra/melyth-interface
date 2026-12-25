use super::outline_geometry::{
    DIRECTION_DOWN, DIRECTION_LEFT, DIRECTION_NONE, DIRECTION_RIGHT, DIRECTION_UP, compute_direction,
    has_postscript_orientation, is_corner_flat,
};
use crate::glyph_raster::fixed_arithmetic::multiply_fixed;
use crate::glyph_raster::glyph_outline::{PointKind, RasterGlyphOutline};

pub const POINT_CONIC: u16 = 1;
pub const POINT_CUBIC: u16 = 2;
pub const POINT_CONTROL: u16 = POINT_CONIC | POINT_CUBIC;
pub const POINT_TOUCH_X: u16 = 4;
pub const POINT_TOUCH_Y: u16 = 8;
pub const POINT_WEAK_INTERPOLATION: u16 = 16;

pub const EDGE_ROUND: u8 = 1;
pub const EDGE_DONE: u8 = 4;
pub const EDGE_NEUTRAL: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dimension {
    Horizontal,
    Vertical,
}

impl Dimension {
    pub fn index(self) -> usize {
        match self {
            Self::Horizontal => 0,
            Self::Vertical => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct HintPoint {
    pub flags: u16,
    pub in_direction: i8,
    pub out_direction: i8,
    pub original_x: i64,
    pub original_y: i64,
    pub font_x: i16,
    pub font_y: i16,
    pub x: i64,
    pub y: i64,
    pub scratch_u: i64,
    pub scratch_v: i64,
    pub next: usize,
    pub previous: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct GlyphHintSegment {
    pub flags: u8,
    pub direction: i8,
    pub position: i16,
    pub delta: i16,
    pub min_coordinate: i16,
    pub max_coordinate: i16,
    pub height: i16,
    pub edge: Option<usize>,
    pub edge_next: Option<usize>,
    pub link: Option<usize>,
    pub serif: Option<usize>,
    pub score: i64,
    pub overlap_length: i64,
    pub first: usize,
    pub last: usize,
}

impl GlyphHintSegment {
    pub fn starting_at(point: usize, direction: i8) -> Self {
        Self {
            flags: 0,
            direction,
            position: 0,
            delta: 0,
            min_coordinate: 0,
            max_coordinate: 0,
            height: 0,
            edge: None,
            edge_next: None,
            link: None,
            serif: None,
            score: 32000,
            overlap_length: 0,
            first: point,
            last: point,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GlyphEdge {
    pub font_position: i16,
    pub original_position: i64,
    pub position: i64,
    pub flags: u8,
    pub direction: i8,
    pub interpolation_scale: i64,
    pub blue_edge_fitted: Option<i64>,
    pub link: Option<usize>,
    pub serif: Option<usize>,
    pub first: usize,
    pub last: usize,
}

impl GlyphEdge {
    pub fn for_segment(segment: usize, font_position: i16, direction: i8, scale: i64) -> Self {
        let original_position = multiply_fixed(i64::from(font_position), scale);

        Self {
            font_position,
            original_position,
            position: original_position,
            flags: 0,
            direction,
            interpolation_scale: 0,
            blue_edge_fitted: None,
            link: None,
            serif: None,
            first: segment,
            last: segment,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct AxisHints {
    pub segments: Vec<GlyphHintSegment>,
    pub edges: Vec<GlyphEdge>,
    pub major_direction: i8,
}

impl AxisHints {
    pub fn insert_edge(&mut self, edge: GlyphEdge, top_to_bottom_hinting: bool) {
        let font_position = edge.font_position;
        let mut index = self.edges.len();

        while index > 0 {
            let previous = &self.edges[index - 1];
            let is_beyond = if top_to_bottom_hinting {
                previous.font_position > font_position
            } else {
                previous.font_position < font_position
            };
            if is_beyond {
                break;
            }
            if previous.font_position == font_position && edge.direction == self.major_direction {
                break;
            }

            index -= 1;
        }

        self.edges.insert(index, edge);
    }

    pub fn segment_ring(&self, edge: usize) -> Vec<usize> {
        let first = self.edges[edge].first;
        let mut ring = vec![first];
        let mut segment = self.segments[first].edge_next;

        while let Some(current) = segment {
            if current == first {
                break;
            }

            ring.push(current);
            segment = self.segments[current].edge_next;
        }

        ring
    }
}

#[derive(Clone, Debug, Default)]
pub struct GlyphHints {
    pub x_scale: i64,
    pub y_scale: i64,
    pub points: Vec<HintPoint>,
    pub contour_starts: Vec<usize>,
    pub axes: [AxisHints; 2],
}

fn offset_index(index: usize, delta: i64) -> usize {
    (index as i64 + delta) as usize
}

fn index_delta(from: usize, to: usize) -> i64 {
    to as i64 - from as i64
}

impl GlyphHints {
    pub fn with_scales(x_scale: i64, y_scale: i64) -> Self {
        Self { x_scale, y_scale, ..Self::default() }
    }

    pub fn reload(&mut self, outline: &RasterGlyphOutline, units_per_em: i64) {
        self.points.clear();
        self.contour_starts.clear();
        for axis in &mut self.axes {
            axis.segments.clear();
            axis.edges.clear();
        }

        self.axes[Dimension::Horizontal.index()].major_direction = DIRECTION_UP;
        self.axes[Dimension::Vertical.index()].major_direction = DIRECTION_LEFT;
        if has_postscript_orientation(outline) {
            self.axes[Dimension::Horizontal.index()].major_direction = DIRECTION_DOWN;
            self.axes[Dimension::Vertical.index()].major_direction = DIRECTION_RIGHT;
        }

        let Some(&first_contour_end) = outline.contour_ends.first() else { return };
        if outline.points.is_empty() {
            return;
        }

        let near_limit = 20 * units_per_em / 2048;

        self.load_points(outline, usize::from(first_contour_end));

        let mut start = 0_usize;

        for &contour_end in &outline.contour_ends {
            self.contour_starts.push(start);
            start = usize::from(contour_end) + 1;
        }

        self.compute_point_directions(near_limit);
        self.mark_weak_points();
    }

    fn load_points(&mut self, outline: &RasterGlyphOutline, first_contour_end: usize) {
        self.points = vec![HintPoint::default(); outline.points.len()];

        let mut contour_index = 0_usize;
        let mut end = first_contour_end;
        let mut previous = end;

        for (index, (vector, &tag)) in outline.points.iter().zip(&outline.tags).enumerate() {
            let original_x = multiply_fixed(vector.x, self.x_scale);
            let original_y = multiply_fixed(vector.y, self.y_scale);

            self.points[index] = HintPoint {
                flags: match tag & 3 {
                    0 => POINT_CONIC,
                    2 => POINT_CUBIC,
                    _ => 0,
                },
                in_direction: DIRECTION_NONE,
                out_direction: DIRECTION_NONE,
                original_x,
                original_y,
                font_x: vector.x as i16,
                font_y: vector.y as i16,
                x: original_x,
                y: original_y,
                scratch_u: 0,
                scratch_v: 0,
                next: self.points[index].next,
                previous,
            };

            self.points[previous].next = index;
            previous = index;

            if index == end {
                contour_index += 1;
                if let Some(&next_end) = outline.contour_ends.get(contour_index) {
                    end = usize::from(next_end);
                    previous = end;
                }
            }
        }
    }

    fn font_delta(&self, from: usize, to: usize) -> (i64, i64) {
        (
            i64::from(self.points[to].font_x) - i64::from(self.points[from].font_x),
            i64::from(self.points[to].font_y) - i64::from(self.points[from].font_y),
        )
    }

    fn compute_point_directions(&mut self, near_limit: i64) {
        let near_limit_doubled = 2 * near_limit - 1;
        for contour in 0..self.contour_starts.len() {
            let mut first = self.contour_starts[contour];
            let mut point = first;
            let mut previous = self.points[first].previous;

            while previous != first {
                let (out_x, out_y) = self.font_delta(previous, point);
                if out_x.abs() + out_y.abs() >= near_limit_doubled {
                    break;
                }

                point = previous;
                previous = self.points[previous].previous;
            }

            first = point;

            let mut current = first;

            self.points[current].scratch_u = index_delta(current, first);
            self.points[first].scratch_v = -self.points[current].scratch_u;

            let mut out_x = 0_i64;
            let mut out_y = 0_i64;
            let mut next = first;

            loop {
                let point = next;

                next = self.points[point].next;

                let (step_x, step_y) = self.font_delta(point, next);

                out_x += step_x;
                out_y += step_y;
                if out_x.abs() + out_y.abs() < near_limit {
                    self.points[next].flags |= POINT_WEAK_INTERPOLATION;
                    if next == first {
                        break;
                    }
                    continue;
                }

                self.points[current].scratch_u = index_delta(current, next);
                self.points[next].scratch_v = -self.points[current].scratch_u;

                let out_direction = compute_direction(out_x, out_y);

                self.points[current].out_direction = out_direction;
                current = self.points[current].next;
                while current != next {
                    self.points[current].in_direction = out_direction;
                    self.points[current].out_direction = out_direction;
                    current = self.points[current].next;
                }

                self.points[next].in_direction = out_direction;
                self.points[current].scratch_u = index_delta(current, first);
                self.points[first].scratch_v = -self.points[current].scratch_u;
                out_x = 0;
                out_y = 0;

                if next == first {
                    break;
                }
            }
        }
    }

    fn mark_weak_points(&mut self) {
        for index in 0..self.points.len() {
            let point = self.points[index];
            if point.flags & POINT_WEAK_INTERPOLATION != 0 {
                continue;
            }
            if point.in_direction == DIRECTION_NONE && point.out_direction == DIRECTION_NONE {
                let next_u = offset_index(index, point.scratch_u);
                let previous_v = offset_index(index, point.scratch_v);
                let (in_x, in_y) = self.font_delta(previous_v, index);
                let (out_x, out_y) = self.font_delta(index, next_u);

                if (in_x ^ out_x) >= 0 && (in_y ^ out_y) >= 0 {
                    self.points[index].flags |= POINT_WEAK_INTERPOLATION;
                    self.points[previous_v].scratch_u = index_delta(previous_v, next_u);
                    self.points[next_u].scratch_v = -self.points[previous_v].scratch_u;
                }
            }
        }

        for index in 0..self.points.len() {
            let point = self.points[index];
            if point.flags & POINT_WEAK_INTERPOLATION != 0 {
                continue;
            }

            let is_weak = if point.flags & POINT_CONTROL != 0 {
                true
            } else if point.out_direction == point.in_direction {
                if point.out_direction != DIRECTION_NONE {
                    true
                } else {
                    let next_u = offset_index(index, point.scratch_u);
                    let previous_v = offset_index(index, point.scratch_v);
                    let (in_x, in_y) = self.font_delta(previous_v, index);
                    let (out_x, out_y) = self.font_delta(index, next_u);
                    let is_flat = is_corner_flat(in_x, in_y, out_x, out_y);

                    if is_flat {
                        self.points[previous_v].scratch_u = index_delta(previous_v, next_u);
                        self.points[next_u].scratch_v = -self.points[previous_v].scratch_u;
                    }

                    is_flat
                }
            } else {
                point.in_direction == -point.out_direction
            };

            if is_weak {
                self.points[index].flags |= POINT_WEAK_INTERPOLATION;
            }
        }
    }

    pub fn save(&self, outline: &mut RasterGlyphOutline) {
        for (index, point) in self.points.iter().enumerate() {
            outline.points[index].x = point.x;
            outline.points[index].y = point.y;
            outline.tags[index] = if point.flags & POINT_CONIC != 0 {
                PointKind::QuadraticControl.tag()
            } else if point.flags & POINT_CUBIC != 0 {
                PointKind::CubicControl.tag()
            } else {
                PointKind::OnCurve.tag()
            };
        }
    }
}
