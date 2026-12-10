//! Luck that can be repeated: the same seed gives the same tank, so a test can draw one.

/// SplitMix64. Good enough for fish, never for secrets.
pub struct Chance(u64);

impl Chance {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// From 0 up to, never at, `top`.
    pub fn below(&mut self, top: f32) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        // The top 24 bits are all an f32 holds without rounding up to 1.
        (z >> 40) as f32 / (1u64 << 24) as f32 * top
    }
}
