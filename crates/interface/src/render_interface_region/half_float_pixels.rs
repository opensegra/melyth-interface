const EXPONENT_BIAS_DIFFERENCE: i32 = 127 - 15;
const BYTE_MAXIMUM: f32 = 255.0;

pub fn single_from_half(bits: u16) -> f32 {
    let sign = u32::from(bits >> 15) << 31;
    let exponent = i32::from((bits >> 10) & 0x1f);
    let mantissa = u32::from(bits & 0x3ff);

    let single_bits = match (exponent, mantissa) {
        (0, 0) => sign,
        (0, _) => {
            let shift = mantissa.leading_zeros() - 21;
            let normalised = (mantissa << shift) & 0x3ff;
            let single_exponent = (EXPONENT_BIAS_DIFFERENCE + 1 - shift as i32) as u32;

            sign | (single_exponent << 23) | (normalised << 13)
        }
        (0x1f, _) => sign | (0xff << 23) | (mantissa << 13),
        _ => sign | (((exponent + EXPONENT_BIAS_DIFFERENCE) as u32) << 23) | (mantissa << 13),
    };

    f32::from_bits(single_bits)
}

pub fn byte_from_half(low: u8, high: u8) -> u8 {
    let encoded = single_from_half(u16::from_le_bytes([low, high]));

    (encoded.clamp(0.0, 1.0) * BYTE_MAXIMUM).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_floats_decode_to_their_single_values() {
        assert_eq!(single_from_half(0x3c00), 1.0);
        assert_eq!(single_from_half(0x3800), 0.5);
        assert_eq!(single_from_half(0xc000), -2.0);
        assert_eq!(single_from_half(0x0001), 2.0_f32.powi(-24), "the smallest subnormal is 2^-24");
        assert_eq!(single_from_half(0x0000), 0.0);
    }

    #[test]
    fn an_encoded_channel_becomes_the_nearest_byte_and_out_of_range_values_clamp() {
        let [low, high] = 0x3800_u16.to_le_bytes();
        let [over_low, over_high] = 0x4000_u16.to_le_bytes();

        assert_eq!(byte_from_half(low, high), 128);
        assert_eq!(byte_from_half(over_low, over_high), 255);
    }
}
