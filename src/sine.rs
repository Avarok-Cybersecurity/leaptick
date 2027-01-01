//! The sine, for the periodic terms of ET and TDB. `core` has none, and the one of `std` is the
//! platform's: with this one the results are the same on every machine.
//!
//! An argument is split into a multiple of pi/2 and the rest as a sum of two numbers; the rest goes
//! into the Taylor series. The error stays below 1 unit in the last place up to 3e7 rad, more than
//! the longest `Duration` needs.

/// pi/2 in three parts. The first two have 28 bits, so that a multiple below 2^25 is exact.
const HALF_PI: [f64; 3] = [
    f64::from_bits(0x3FF9_21FB_5400_0000),
    f64::from_bits(0x3E11_0B46_1000_0000),
    f64::from_bits(0x3C5A_6263_3145_C06E),
];
/// Adding and subtracting 1.5 * 2^52 rounds to a whole number.
const ROUND: f64 = 6_755_399_441_055_744.0;

/// An angle less its nearest multiple of pi/2, `high + low`.
#[derive(Clone, Copy)]
pub(crate) struct Reduced {
    high: f64,
    low: f64,
    quadrant: i64,
}

impl Reduced {
    #[inline]
    pub(crate) fn new(angle: f64) -> Self {
        let turns = (angle * core::f64::consts::FRAC_2_PI + ROUND) - ROUND;
        let first = angle - turns * HALF_PI[0];
        let second = turns * HALF_PI[1];
        let rest = first - second;
        let lost = (first - rest) - second;
        let third = turns * HALF_PI[2];
        let high = rest - third;
        let low = ((rest - high) - third) + lost;
        Self { high, low, quadrant: turns as i64 }
    }

    /// The sine of this angle plus `step`, which is small.
    #[inline]
    pub(crate) fn sin_plus(self, step: f64) -> f64 {
        let high = self.high + step;
        // Exact for any order of size: the part of the sum that `high` lost.
        let back = high - self.high;
        let low = (self.high - (high - back)) + (step - back) + self.low;
        let value =
            if self.quadrant & 1 == 0 { sin_series(high, low) } else { cos_series(high, low) };
        if self.quadrant & 2 == 0 {
            value
        } else {
            -value
        }
    }
}

const fn reciprocal_factorial(n: u32) -> f64 {
    let mut product = 1.0;
    let mut i = 2;
    while i <= n {
        product *= i as f64;
        i += 1;
    }
    1.0 / product
}

const S: [f64; 8] = {
    let mut terms = [0.0; 8];
    let mut i = 0;
    while i < 8 {
        let sign = if i % 2 == 0 { -1.0 } else { 1.0 };
        terms[i] = sign * reciprocal_factorial(2 * i as u32 + 3);
        i += 1;
    }
    terms
};

const C: [f64; 8] = {
    let mut terms = [0.0; 8];
    let mut i = 0;
    while i < 8 {
        let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
        terms[i] = sign * reciprocal_factorial(2 * i as u32 + 4);
        i += 1;
    }
    terms
};

/// c0 + c1 z + ... + c7 z^7, in pairs so that they can be computed side by side.
#[inline]
fn polynomial(c: &[f64; 8], z: f64) -> f64 {
    let z2 = z * z;
    let z4 = z2 * z2;
    let low = (c[0] + c[1] * z) + (c[2] + c[3] * z) * z2;
    let high = (c[4] + c[5] * z) + (c[6] + c[7] * z) * z2;
    low + high * z4
}

/// sin(x + y) for |x| below 0.81 and a tiny y.
#[inline]
fn sin_series(x: f64, y: f64) -> f64 {
    let z = x * x;
    // sin(x + y) = x + (x^3 p(z) + y cos x), and cos x is near 1 - z/2.
    x + (x * z * polynomial(&S, z) + y * (1.0 - 0.5 * z))
}

/// cos(x + y) for |x| below 0.81 and a tiny y.
#[inline]
fn cos_series(x: f64, y: f64) -> f64 {
    let z = x * x;
    let half = 0.5 * z;
    let near = 1.0 - half;
    // What `near` lost of 1 - z/2, then z^2 p(z), then -y sin x.
    near + (((1.0 - near) - half) + (z * z * polynomial(&C, z) - y * x))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn units_apart(a: f64, b: f64) -> u64 {
        a.to_bits().abs_diff(b.to_bits())
    }

    /// Against the sine of the platform, which is within 1 unit of the truth itself.
    #[test]
    fn agrees_with_the_platform() {
        let mut worst = 0;
        for i in 0..2_000_000u32 {
            let angle = (f64::from(i) - 1e6) * 0.317_811_9 * if i % 3 == 0 { 31.7 } else { 0.001 };
            let (ours, theirs) = (Reduced::new(angle).sin_plus(0.0), angle.sin());
            if theirs.abs() > 1e-3 {
                worst = worst.max(units_apart(ours, theirs));
            }
        }
        assert!(worst <= 1, "{worst} units in the last place");
    }

    #[test]
    fn a_step_is_part_of_the_angle() {
        for i in 0..100_000u32 {
            let angle = f64::from(i) * 0.006_283_1;
            let step = 0.0167 * (angle * 3.0).sin();
            let sum = angle + step;
            let (ours, theirs) = (Reduced::new(angle).sin_plus(sum - angle), sum.sin());
            assert!(theirs.abs() < 1e-3 || units_apart(ours, theirs) <= 1, "{angle} {step}");
        }
    }
}
