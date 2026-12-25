pub type SixteenDotSixteen = i64;
pub type TwentySixDotSix = i64;

pub const FIXED_ONE: SixteenDotSixteen = 0x10000;

fn magnitude_and_sign(signed_number: i64, sign: &mut i32) -> u64 {
    if signed_number < 0 {
        *sign = -*sign;

        0_u64.wrapping_sub(signed_number as u64)
    } else {
        signed_number as u64
    }
}

fn signed(magnitude: u64, sign: i32) -> i64 {
    let unsigned_result = magnitude as i64;

    if sign < 0 { unsigned_result.wrapping_neg() } else { unsigned_result }
}

pub fn multiply_divide(multiplicand: i64, multiplier: i64, divisor: i64) -> i64 {
    let mut sign = 1;
    let multiplicand = magnitude_and_sign(multiplicand, &mut sign);
    let multiplier = magnitude_and_sign(multiplier, &mut sign);
    let divisor = magnitude_and_sign(divisor, &mut sign);
    let quotient =
        multiplicand.wrapping_mul(multiplier).wrapping_add(divisor >> 1).checked_div(divisor).unwrap_or(0x7FFF_FFFF);

    signed(quotient, sign)
}

pub fn multiply_divide_truncated(multiplicand: i64, multiplier: i64, divisor: i64) -> i64 {
    let mut sign = 1;
    let multiplicand = magnitude_and_sign(multiplicand, &mut sign);
    let multiplier = magnitude_and_sign(multiplier, &mut sign);
    let divisor = magnitude_and_sign(divisor, &mut sign);
    let quotient = multiplicand.wrapping_mul(multiplier).checked_div(divisor).unwrap_or(0x7FFF_FFFF);

    signed(quotient, sign)
}

pub fn multiply_fixed(multiplicand: i64, multiplier: i64) -> i64 {
    let product = multiplicand.wrapping_mul(multiplier);
    let bias = 0x8000 - i64::from(product < 0);

    product.wrapping_add(bias) >> 16
}

pub fn divide_fixed(dividend: i64, divisor: i64) -> i64 {
    let mut sign = 1;
    let dividend = magnitude_and_sign(dividend, &mut sign);
    let divisor = magnitude_and_sign(divisor, &mut sign);
    let quotient = (dividend << 16).wrapping_add(divisor >> 1).checked_div(divisor).unwrap_or(0x7FFF_FFFF);

    signed(quotient, sign)
}

pub fn round_fixed(fixed: SixteenDotSixteen) -> SixteenDotSixteen {
    fixed.wrapping_add(0x8000 - i64::from(fixed < 0)) & !0xFFFF
}

pub fn pixel_floor(number: TwentySixDotSix) -> TwentySixDotSix {
    number & !63
}

pub fn pixel_round(number: TwentySixDotSix) -> TwentySixDotSix {
    pixel_floor(number + 32)
}

pub fn pixel_ceil(number: TwentySixDotSix) -> TwentySixDotSix {
    pixel_floor(number + 63)
}

pub fn fixed_from_int(number: i64) -> SixteenDotSixteen {
    number.wrapping_mul(FIXED_ONE)
}

pub fn fixed_to_int_rounded(number: SixteenDotSixteen) -> i64 {
    round_fixed(number) >> 16
}

pub fn fixed_from_f2dot14(number: i16) -> SixteenDotSixteen {
    i64::from(number) * 4
}

pub fn round_twenty_six_dot_six(number: TwentySixDotSix) -> TwentySixDotSix {
    (number + 32 - i64::from(number < 0)) & -64
}
