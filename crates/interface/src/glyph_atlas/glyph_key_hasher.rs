use std::hash::{BuildHasherDefault, Hasher};

const MIXING_MULTIPLIER: u64 = 0x9e37_79b9_7f4a_7c15;

pub type GlyphKeyHashBuilder = BuildHasherDefault<GlyphKeyHasher>;

#[derive(Clone, Copy, Debug, Default)]
pub struct GlyphKeyHasher {
    hash_state: u64,
}

impl GlyphKeyHasher {
    fn mix_word(&mut self, word: u64) {
        self.hash_state = (self.hash_state.rotate_left(5) ^ word).wrapping_mul(MIXING_MULTIPLIER);
    }
}

impl Hasher for GlyphKeyHasher {
    fn finish(&self) -> u64 {
        self.hash_state
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.mix_word(u64::from(*byte));
        }
    }

    fn write_u16(&mut self, word: u16) {
        self.mix_word(u64::from(word));
    }

    fn write_u32(&mut self, word: u32) {
        self.mix_word(u64::from(word));
    }
}
