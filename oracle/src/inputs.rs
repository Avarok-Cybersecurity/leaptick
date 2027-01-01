//! Random inputs, most of them close to where something changes.
use std::ops::Range;

pub const CENTURY: i128 = 3_155_760_000_000_000_000;
const SECOND: i128 = 1_000_000_000;
const DAY: i128 = 86_400 * SECOND;
/// The widest that a `Duration` holds.
const LIMIT: i128 = 32_768 * CENTURY;

/// xorshift64*
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub fn bits(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn below(&mut self, end: u64) -> u64 {
        self.bits() % end
    }

    pub fn range(&mut self, range: Range<i128>) -> i128 {
        let wide = (u128::from(self.bits()) << 64 | u128::from(self.bits())) >> 1;
        range.start + (wide % (range.end - range.start) as u128) as i128
    }

    pub fn pick<'a, T: ?Sized>(&mut self, from: &[&'a T]) -> &'a T {
        from[self.below(from.len() as u64) as usize]
    }

    pub fn one_in(&mut self, n: u64) -> bool {
        self.below(n) == 0
    }

    /// Nanoseconds: small, human, near a century, near the limits, or anything.
    pub fn nanoseconds(&mut self) -> i128 {
        let sign = if self.one_in(2) { -1 } else { 1 };
        let value = match self.below(10) {
            0 => self.range(0..2_000),
            1 => self.range(0..100 * SECOND),
            2 => self.range(0..1_000 * DAY),
            3 => self.range(0..100_000) * SECOND,
            4 => self.range(0..40_000) * DAY + self.range(-2..3),
            5 => self.range(0..40) * CENTURY + self.range(-2_000..2_000),
            6 => LIMIT - self.range(0..3 * CENTURY),
            7 => LIMIT - self.range(0..100 * DAY),
            8 => self.range(0..2 * CENTURY),
            _ => self.range(0..LIMIT),
        };
        sign * value
    }

    /// A count that is usually of our time, and often within a minute of a leap second, of midnight
    /// or of the zero of a scale.
    pub fn count(&mut self, steps: &[f64]) -> i128 {
        match self.below(8) {
            0 => self.nanoseconds(),
            1 | 2 => {
                let step = steps[self.below(steps.len() as u64) as usize] as i128 * SECOND;
                let near = if self.one_in(2) { 60 * SECOND } else { 20 };
                step + self.range(0..46) * SECOND * i128::from(self.one_in(2))
                    + self.range(-near..near)
            }
            3 => self.range(0..50_000) * DAY + self.range(-20..20),
            4 => {
                let zeros = [
                    0,
                    2_208_988_800,
                    2_429_913_600,
                    2_524_953_619,
                    3_144_268_819,
                    3_155_716_800,
                    3_345_062_433,
                ];
                zeros[self.below(7) as usize] * SECOND + self.range(-100 * SECOND..100 * SECOND)
            }
            _ => self.range(-CENTURY..2 * CENTURY),
        }
    }

    /// Any finite number, or a human one.
    pub fn float(&mut self) -> f64 {
        match self.below(6) {
            0 => loop {
                let value = f64::from_bits(self.bits());
                if value.is_finite() {
                    return value;
                }
            },
            1 => self.range(-100_000..100_000) as f64,
            2 => self.range(-100_000..100_000) as f64 / 8.0,
            3 => self.range(-4_000_000..4_000_000) as f64 / 1_000.0,
            4 => 2_415_020.5 + self.range(-60_000_000..60_000_000) as f64 / 977.0,
            _ => self.range(-(1 << 62)..1 << 62) as f64 / (1_u64 << self.below(63)) as f64,
        }
    }
}
