use crate::glyph_raster::fixed_arithmetic::{divide_fixed, multiply_fixed};
use crate::glyph_raster::glyph_outline::OutlineVector;

#[derive(Clone, Copy, Debug)]
enum Axis {
    Horizontal,
    Vertical,
}

impl Axis {
    fn coordinate(self, point: &OutlineVector) -> i64 {
        match self {
            Self::Horizontal => point.x,
            Self::Vertical => point.y,
        }
    }

    fn coordinate_mut(self, point: &mut OutlineVector) -> &mut i64 {
        match self {
            Self::Horizontal => &mut point.x,
            Self::Vertical => &mut point.y,
        }
    }
}

pub fn interpolate_missing_deltas(
    contour_ends: &[u16],
    moved_points: &mut [OutlineVector],
    original_points: &[OutlineVector],
    has_delta: &[bool],
) {
    let mut point = 0_usize;

    for &contour_end in contour_ends {
        let end_point = usize::from(contour_end);
        let first_point = point;

        while point <= end_point && !has_delta[point] {
            point += 1;
        }

        if point > end_point {
            continue;
        }

        let first_delta = point;
        let mut current_delta = point;

        point += 1;
        while point <= end_point {
            if has_delta[point] {
                interpolate_range(current_delta + 1, point - 1, current_delta, point, original_points, moved_points);
                current_delta = point;
            }

            point += 1;
        }

        if current_delta == first_delta {
            shift_range(first_point, end_point, current_delta, original_points, moved_points);
        } else {
            interpolate_range(current_delta + 1, end_point, current_delta, first_delta, original_points, moved_points);
            if first_delta > 0 {
                interpolate_range(
                    first_point,
                    first_delta - 1,
                    current_delta,
                    first_delta,
                    original_points,
                    moved_points,
                );
            }
        }
    }
}

fn shift_range(
    first: usize,
    last: usize,
    reference: usize,
    original_points: &[OutlineVector],
    moved_points: &mut [OutlineVector],
) {
    let delta_x = moved_points[reference].x - original_points[reference].x;
    let delta_y = moved_points[reference].y - original_points[reference].y;
    if delta_x == 0 && delta_y == 0 {
        return;
    }

    for (index, point) in moved_points.iter_mut().enumerate().take(last + 1).skip(first) {
        if index == reference {
            continue;
        }

        point.x += delta_x;
        point.y += delta_y;
    }
}

fn interpolate_range(
    first: usize,
    last: usize,
    first_reference: usize,
    second_reference: usize,
    original_points: &[OutlineVector],
    moved_points: &mut [OutlineVector],
) {
    if first > last {
        return;
    }

    for axis in [Axis::Horizontal, Axis::Vertical] {
        let (low_reference, high_reference) = if axis.coordinate(&original_points[first_reference])
            > axis.coordinate(&original_points[second_reference])
        {
            (second_reference, first_reference)
        } else {
            (first_reference, second_reference)
        };
        let original_low = axis.coordinate(&original_points[low_reference]);
        let original_high = axis.coordinate(&original_points[high_reference]);
        let moved_low = axis.coordinate(&moved_points[low_reference]);
        let moved_high = axis.coordinate(&moved_points[high_reference]);
        let delta_low = moved_low - original_low;
        let delta_high = moved_high - original_high;
        if original_low == original_high && moved_low != moved_high {
            continue;
        }

        let scale = if original_low != original_high {
            divide_fixed(moved_high - moved_low, original_high - original_low)
        } else {
            0
        };

        for (original_point, moved_point) in original_points[first..=last].iter().zip(&mut moved_points[first..=last]) {
            let original = axis.coordinate(original_point);
            let moved = if original <= original_low {
                original + delta_low
            } else if original >= original_high {
                original + delta_high
            } else {
                moved_low + multiply_fixed(original - original_low, scale)
            };

            *axis.coordinate_mut(moved_point) = moved;
        }
    }
}
