//! Small deterministic "dice" utility for reproducible randomness.
//!
//! This is intentionally minimal (no external RNG dependency) and uses a simple LCG
//! so that a seed can be used to get repeatable results across runs.

/// A deterministic pseudo-random generator used for dice rolls.
///
/// This is not meant to be cryptographically secure; it is a simple LCG that is
/// sufficient for game logic where reproducibility is desired.
#[derive(Debug, Clone, Copy)]
pub struct Dice {
    pub seed: u64,
    pub sides: u32,

    
}

impl Dice {
    /// Create a new dice generator with the given seed and number of sides.
    pub fn new(seed: u64, sides: u32) -> Self {
        Self { seed, sides }
    }

    /// Roll a value in the range [0, sides).
    pub fn roll(&mut self) -> u32 {
        // Simple linear congruential generator (LCG) from musl/libc.
        self.seed = self
            .seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.seed % (self.sides as u64)) as u32
    }

    /// Roll a value in the range [0, sides) using a custom side count.
    pub fn roll_sides(&mut self, sides: u32) -> u32 {
        self.sides = sides;
        self.roll()
    }

    /// Roll with weighted categories.
    ///
    /// Given a list of weights, returns the selected index.
    pub fn roll_weighted(&mut self, weights: &[u32]) -> Option<usize> {
        let total: u32 = weights.iter().copied().sum();
        if total == 0 {
            return None;
        }

        let mut pick = self.roll_sides(total);
        for (i, weight) in weights.iter().copied().enumerate() {
            if pick < weight {
                return Some(i);
            }
            pick = pick.saturating_sub(weight);
        }

        // Shouldn't happen, but return last index as fallback.
        weights.len().checked_sub(1)
    }
}
