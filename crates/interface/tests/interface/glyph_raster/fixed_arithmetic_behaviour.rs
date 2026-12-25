use melyth_interface::glyph_raster::fixed_arithmetic::{
    divide_fixed, fixed_to_int_rounded, multiply_divide, multiply_divide_truncated, multiply_fixed, pixel_round,
    round_twenty_six_dot_six,
};

#[test]
fn multiply_fixed_rounds_half_away_from_zero_as_freetype_does() {
    assert_eq!(multiply_fixed(3 << 16, 0x8000), 0x18000);
    assert_eq!(multiply_fixed(1, 0x8000), 1);
    assert_eq!(multiply_fixed(-1, 0x8000), -1);
    assert_eq!(multiply_fixed(1110, 45056), 763);
}

#[test]
fn multiply_divide_rounds_and_keeps_the_sign() {
    assert_eq!(multiply_divide(7, 3, 2), 11);
    assert_eq!(multiply_divide(-7, 3, 2), -11);
    assert_eq!(multiply_divide(7, 3, 0), 0x7FFF_FFFF);
    assert_eq!(multiply_divide_truncated(7, 3, 2), 10);
}

#[test]
fn divide_fixed_matches_the_size_scale_of_twenty_two_pixels() {
    assert_eq!(divide_fixed(22 * 64, 2048), 45056);
    assert_eq!(divide_fixed(-(22 * 64), 2048), -45056);
}

#[test]
fn rounding_helpers_match_the_macros() {
    assert_eq!(fixed_to_int_rounded(0x18000), 2);
    assert_eq!(fixed_to_int_rounded(-0x18000), -2);
    assert_eq!(pixel_round(95), 64);
    assert_eq!(pixel_round(96), 128);
    assert_eq!(round_twenty_six_dot_six(-32), -64);
    assert_eq!(round_twenty_six_dot_six(-31), 0);
    assert_eq!(round_twenty_six_dot_six(32), 64);
}
