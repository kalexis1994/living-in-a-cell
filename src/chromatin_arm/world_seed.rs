//! Master seed with independent, reproducible streams for the chromosome.
//! The default preserves the original short arm and its motion.
#[derive(Clone, Copy)]
pub(super) struct WorldSeed(pub u32);

impl WorldSeed {
    pub fn stream(self, domain: u32) -> u32 {
        let mut value = (self.0 ^ 17).wrapping_mul(0x9e3779b9 ^ domain.rotate_left(16));
        value ^= value >> 16;
        value = value.wrapping_mul(0x85ebca6b);
        domain ^ value ^ (value >> 13)
    }
}
