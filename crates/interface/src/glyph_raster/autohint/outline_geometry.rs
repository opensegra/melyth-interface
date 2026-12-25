use crate::glyph_raster::glyph_outline::RasterGlyphOutline;

pub const DIRECTION_NONE: i8 = 4;
pub const DIRECTION_RIGHT: i8 = 1;
pub const DIRECTION_LEFT: i8 = -1;
pub const DIRECTION_UP: i8 = 2;
pub const DIRECTION_DOWN: i8 = -2;

pub fn compute_direction(delta_x: i64, delta_y: i64) -> i8 {
    let (direction, long_arm, short_arm) = if delta_y >= delta_x {
        if delta_y >= -delta_x { (DIRECTION_UP, delta_y, delta_x) } else { (DIRECTION_LEFT, -delta_x, delta_y) }
    } else if delta_y >= -delta_x {
        (DIRECTION_RIGHT, delta_x, delta_y)
    } else {
        (DIRECTION_DOWN, -delta_y, delta_x)
    };

    if long_arm <= 14 * short_arm.abs() { DIRECTION_NONE } else { direction }
}

fn approximate_hypotenuse(x: i64, y: i64) -> i64 {
    let x = x.abs();
    let y = y.abs();

    if x > y { x + ((3 * y) >> 3) } else { y + ((3 * x) >> 3) }
}

pub fn is_corner_flat(in_x: i64, in_y: i64, out_x: i64, out_y: i64) -> bool {
    let sum_x = in_x + out_x;
    let sum_y = in_y + out_y;
    let in_length = approximate_hypotenuse(in_x, in_y);
    let out_length = approximate_hypotenuse(out_x, out_y);
    let hypotenuse_length = approximate_hypotenuse(sum_x, sum_y);

    (in_length + out_length - hypotenuse_length) < (hypotenuse_length >> 4)
}

fn most_significant_bit(bits: u32) -> i32 {
    31 - bits.leading_zeros() as i32
}

pub fn has_postscript_orientation(outline: &RasterGlyphOutline) -> bool {
    let Some(first_point) = outline.points.first() else { return false };

    let mut x_min = first_point.x;
    let mut x_max = first_point.x;
    let mut y_min = first_point.y;
    let mut y_max = first_point.y;

    for point in &outline.points[1..] {
        x_min = x_min.min(point.x);
        x_max = x_max.max(point.x);
        y_min = y_min.min(point.y);
        y_max = y_max.max(point.y);
    }

    if x_min == x_max || y_min == y_max {
        return false;
    }
    if x_min < -0x0100_0000 || y_min < -0x0100_0000 || x_max > 0x0100_0000 || y_max > 0x0100_0000 {
        return false;
    }

    let x_shift = (most_significant_bit((x_max.abs() | x_min.abs()) as u32) - 14).max(0);
    let y_shift = (most_significant_bit((y_max - y_min) as u32) - 14).max(0);
    let mut area: i64 = 0;
    let mut first = 0_usize;

    for &contour_end in &outline.contour_ends {
        let last = usize::from(contour_end);
        let mut previous_x = outline.points[last].x >> x_shift;
        let mut previous_y = outline.points[last].y >> y_shift;

        for point in &outline.points[first..=last] {
            let current_x = point.x >> x_shift;
            let current_y = point.y >> y_shift;

            area = area.wrapping_add((current_y - previous_y).wrapping_mul(current_x + previous_x));
            previous_x = current_x;
            previous_y = current_y;
        }

        first = last + 1;
    }

    area > 0
}

pub fn is_outline_well_formed(outline: &RasterGlyphOutline) -> bool {
    if outline.tags.len() != outline.points.len() {
        return false;
    }
    if outline.points.is_empty() {
        return true;
    }

    let mut previous_end: i64 = -1;

    for &contour_end in &outline.contour_ends {
        if i64::from(contour_end) <= previous_end {
            return false;
        }

        previous_end = i64::from(contour_end);
    }

    previous_end + 1 == outline.points.len() as i64
}
