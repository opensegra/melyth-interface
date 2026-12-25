use std::cmp::Ordering;

use super::glyph_hints::{
    Dimension, GlyphEdge, GlyphHints, HintPoint, POINT_TOUCH_X, POINT_TOUCH_Y, POINT_WEAK_INTERPOLATION,
};
use crate::glyph_raster::fixed_arithmetic::{divide_fixed, multiply_fixed};

fn touch_flag(dimension: Dimension) -> u16 {
    match dimension {
        Dimension::Horizontal => POINT_TOUCH_X,
        Dimension::Vertical => POINT_TOUCH_Y,
    }
}

pub fn align_edge_points_to_edges(hints: &mut GlyphHints, dimension: Dimension) {
    let GlyphHints { points, axes, .. } = hints;
    let axis = &axes[dimension.index()];
    let flag = touch_flag(dimension);

    for segment in &axis.segments {
        let Some(edge) = segment.edge else { continue };

        let edge_position = axis.edges[edge].position;
        let mut point = segment.first;

        loop {
            match dimension {
                Dimension::Horizontal => points[point].x = edge_position,
                Dimension::Vertical => points[point].y = edge_position,
            }

            points[point].flags |= flag;
            if point == segment.last {
                break;
            }

            point = points[point].next;
        }
    }
}

pub fn align_strong_points(hints: &mut GlyphHints, dimension: Dimension) {
    let GlyphHints { points, axes, .. } = hints;
    let edges = &mut axes[dimension.index()].edges;
    let flag = touch_flag(dimension);
    let Some(last_edge) = edges.len().checked_sub(1) else { return };

    for point in points.iter_mut() {
        if point.flags & flag != 0 || point.flags & POINT_WEAK_INTERPOLATION != 0 {
            continue;
        }

        let (font_coordinate, original_coordinate) = match dimension {
            Dimension::Vertical => (i64::from(point.font_y), point.original_y),
            Dimension::Horizontal => (i64::from(point.font_x), point.original_x),
        };
        let first = edges[0];
        let last = edges[last_edge];
        let hinted = if i64::from(first.font_position) - font_coordinate >= 0 {
            first.position - (first.original_position - original_coordinate)
        } else if font_coordinate - i64::from(last.font_position) >= 0 {
            last.position + (original_coordinate - last.original_position)
        } else {
            interpolate_between_edges(edges, font_coordinate)
        };

        match dimension {
            Dimension::Horizontal => point.x = hinted,
            Dimension::Vertical => point.y = hinted,
        }

        point.flags |= flag;
    }
}

fn interpolate_between_edges(edges: &mut [GlyphEdge], font_coordinate: i64) -> i64 {
    let mut min = 0_usize;
    let mut max = edges.len();

    if max <= 8 {
        let mut index = 0_usize;

        while index < max {
            if i64::from(edges[index].font_position) >= font_coordinate {
                break;
            }

            index += 1;
        }

        if i64::from(edges[index].font_position) == font_coordinate {
            return edges[index].position;
        }

        min = index;
    } else {
        while min < max {
            let middle = (max + min) >> 1;
            match font_coordinate.cmp(&i64::from(edges[middle].font_position)) {
                Ordering::Less => max = middle,
                Ordering::Greater => min = middle + 1,
                Ordering::Equal => return edges[middle].position,
            }
        }
    }

    let after = edges[min];
    let before = &mut edges[min - 1];

    if before.interpolation_scale == 0 {
        before.interpolation_scale = divide_fixed(
            after.position - before.position,
            i64::from(after.font_position) - i64::from(before.font_position),
        );
    }

    before.position + multiply_fixed(font_coordinate - i64::from(before.font_position), before.interpolation_scale)
}

fn shift_untouched_points(points: &mut [HintPoint], first: usize, last: usize, reference: usize) {
    let delta = points[reference].scratch_u - points[reference].scratch_v;
    if delta == 0 {
        return;
    }

    for point in &mut points[first..reference] {
        point.scratch_u = point.scratch_v + delta;
    }

    for point in &mut points[reference + 1..=last] {
        point.scratch_u = point.scratch_v + delta;
    }
}

fn interpolate_untouched_points(
    points: &mut [HintPoint],
    first: usize,
    last: usize,
    reference_a: usize,
    reference_b: usize,
) {
    if first > last {
        return;
    }

    let (low, high) = if points[reference_a].scratch_v > points[reference_b].scratch_v {
        (points[reference_b], points[reference_a])
    } else {
        (points[reference_a], points[reference_b])
    };
    let original_low = low.scratch_v;
    let original_high = high.scratch_v;
    let hinted_low = low.scratch_u;
    let hinted_high = high.scratch_u;
    let delta_low = hinted_low - original_low;
    let delta_high = hinted_high - original_high;
    let scale = if hinted_low == hinted_high || original_low == original_high {
        None
    } else {
        Some(divide_fixed(hinted_high - hinted_low, original_high - original_low))
    };

    for point in &mut points[first..=last] {
        let original = point.scratch_v;
        point.scratch_u = if original <= original_low {
            original + delta_low
        } else if original >= original_high {
            original + delta_high
        } else {
            match scale {
                Some(scale) => hinted_low + multiply_fixed(original - original_low, scale),
                None => hinted_low,
            }
        };
    }
}

pub fn align_weak_points(hints: &mut GlyphHints, dimension: Dimension) {
    let GlyphHints { points, contour_starts, .. } = hints;
    let flag = touch_flag(dimension);

    for point in points.iter_mut() {
        (point.scratch_u, point.scratch_v) = match dimension {
            Dimension::Horizontal => (point.x, point.original_x),
            Dimension::Vertical => (point.y, point.original_y),
        };
    }

    for &contour_start in contour_starts.iter() {
        let end_point = points[contour_start].previous;
        let first_point = contour_start;
        let mut point = contour_start;

        while point <= end_point && points[point].flags & flag == 0 {
            point += 1;
        }

        if point > end_point {
            continue;
        }

        let first_touched = point;
        let mut last_touched;

        loop {
            while point < end_point && points[point + 1].flags & flag != 0 {
                point += 1;
            }

            last_touched = point;
            point += 1;
            while point <= end_point && points[point].flags & flag == 0 {
                point += 1;
            }

            if point > end_point {
                break;
            }

            interpolate_untouched_points(points, last_touched + 1, point - 1, last_touched, point);
        }

        if last_touched == first_touched {
            shift_untouched_points(points, first_point, end_point, first_touched);
        } else {
            if last_touched < end_point {
                interpolate_untouched_points(points, last_touched + 1, end_point, last_touched, first_touched);
            }
            if first_touched > 0 {
                interpolate_untouched_points(points, first_point, first_touched - 1, last_touched, first_touched);
            }
        }
    }

    for point in points.iter_mut() {
        match dimension {
            Dimension::Horizontal => point.x = point.scratch_u,
            Dimension::Vertical => point.y = point.scratch_u,
        }
    }
}
