use crate::glyph_raster::fixed_arithmetic::SixteenDotSixteen;

const TRIGONOMETRY_SCALE: u64 = 0xDBD9_5B16;
const TRIGONOMETRY_SAFE_MOST_SIGNIFICANT_BIT: i32 = 29;
const TRIGONOMETRY_MAXIMUM_ITERATIONS: usize = 23;

pub fn vector_length(x: SixteenDotSixteen, y: SixteenDotSixteen) -> SixteenDotSixteen {
    if x == 0 {
        return y.abs();
    }
    if y == 0 {
        return x.abs();
    }

    let (normalized_x, normalized_y, shift) = normalize_for_rotation(x, y);
    let rotated_x = pseudo_polarize_length(normalized_x, normalized_y);
    let length = downscale(rotated_x);

    if shift > 0 {
        return (length + (1_i64 << (shift - 1))) >> shift;
    }

    i64::from((length as u32) << -shift)
}

fn normalize_for_rotation(x: i64, y: i64) -> (i64, i64, i32) {
    let magnitude_bits = (x.unsigned_abs() | y.unsigned_abs()) as u32;
    let most_significant_bit = 31 - magnitude_bits.leading_zeros() as i32;

    if most_significant_bit <= TRIGONOMETRY_SAFE_MOST_SIGNIFICANT_BIT {
        let shift = TRIGONOMETRY_SAFE_MOST_SIGNIFICANT_BIT - most_significant_bit;
        return (((x as u64) << shift) as i64, ((y as u64) << shift) as i64, shift);
    }

    let shift = most_significant_bit - TRIGONOMETRY_SAFE_MOST_SIGNIFICANT_BIT;

    (x >> shift, y >> shift, -shift)
}

fn pseudo_polarize_length(x: i64, y: i64) -> i64 {
    let (mut x, mut y) = if y > x {
        if y > -x { (y, -x) } else { (-x, -y) }
    } else if y < -x {
        (-y, x)
    } else {
        (x, y)
    };

    let mut bias: i64 = 1;

    for shift in 1..TRIGONOMETRY_MAXIMUM_ITERATIONS {
        let rotated_x = if y > 0 { x + ((y + bias) >> shift) } else { x - ((y + bias) >> shift) };

        y = if y > 0 { y - ((x + bias) >> shift) } else { y + ((x + bias) >> shift) };
        x = rotated_x;
        bias <<= 1;
    }

    x
}

fn downscale(scaled_length: i64) -> i64 {
    let magnitude = scaled_length.unsigned_abs();
    let scaled = (magnitude.wrapping_mul(TRIGONOMETRY_SCALE).wrapping_add(0x4000_0000) >> 32) as i64;

    if scaled_length < 0 { -scaled } else { scaled }
}
