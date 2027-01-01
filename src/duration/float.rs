//! Conversion from and to `f64`. The order of the operations is part of the interface: the last
//! bit of the results depends on it (docs/spec/02-duration.md, sections 5 and 6).
use core::ops::{Div, Mul};

use super::Duration;
use crate::{Unit, SECONDS_PER_CENTURY};

const NOT_FINITE: &str = "Attempted to create a Duration from a non-finite number";
/// From here on every `f64` is a whole number.
const ALL_WHOLE: f64 = 9_007_199_254_740_992.0;

/// 2^63: smaller numbers fit an `i64`, which is faster to convert to than an `i128`.
const I64_END: f64 = 9_223_372_036_854_775_808.0;

macro_rules! from_unit {
    ($($name:ident $unit:ident $text:literal),*) => {$(
        #[doc = concat!("From ", $text, ", cut to whole nanoseconds.")]
        ///
        /// # Panics
        /// If the value is not finite.
        #[inline]
        pub const fn $name(value: f64) -> Self {
            Self::from_unit(value, Unit::$unit)
        }
    )*};
}

impl Duration {
    from_unit!(
        from_days Day "days",
        from_hours Hour "hours",
        from_seconds Second "seconds",
        from_milliseconds Millisecond "milliseconds",
        from_microseconds Microsecond "microseconds",
        from_nanoseconds Nanosecond "nanoseconds"
    );

    #[inline]
    pub(crate) const fn from_unit(value: f64, unit: Unit) -> Self {
        let nanoseconds = value * unit.nanos() as f64;
        if nanoseconds > -I64_END && nanoseconds < I64_END {
            Self::from_truncated_nanoseconds(nanoseconds as i64)
        } else {
            assert!(value.is_finite(), "{}", NOT_FINITE);
            Self::from_total_nanoseconds(nanoseconds as i128)
        }
    }

    /// The length in seconds. Below about 100 ns under zero, digits are lost: see the crate's
    /// notes on precision.
    #[inline]
    pub const fn to_seconds(&self) -> f64 {
        let whole = self.nanoseconds / 1_000_000_000;
        let fraction = self.nanoseconds % 1_000_000_000;
        (self.centuries as f64 * SECONDS_PER_CENTURY + whole as f64) + fraction as f64 * 1e-9
    }

    /// The length in this unit: the seconds times [`Unit::from_seconds`].
    #[inline]
    pub const fn to_unit(&self, unit: Unit) -> f64 {
        self.to_seconds() * unit.from_seconds()
    }
}

/// The value without its sign. `core` has `f64::abs` only from Rust 1.85 on.
pub(crate) const fn magnitude(value: f64) -> f64 {
    f64::from_bits(value.to_bits() & !(1 << 63))
}

fn is_whole(value: f64) -> bool {
    magnitude(value) >= ALL_WHOLE || value as i64 as f64 == value
}

const POWERS: [f64; 20] = [
    1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16,
    1e17, 1e18, 1e19,
];

impl Mul<f64> for Duration {
    type Output = Self;
    /// Exact when `rhs` has at most 19 decimal places, otherwise through `f64`. A factor that is
    /// not finite gives the limit of its sign.
    fn mul(self, rhs: f64) -> Self {
        if !rhs.is_finite() {
            return if rhs.is_sign_negative() { Self::MIN } else { Self::MAX };
        }
        let total = self.total_nanoseconds();
        for power in POWERS {
            let scaled = rhs * power;
            if is_whole(scaled) {
                let product = total.saturating_mul(scaled as i128);
                return Self::from_total_nanoseconds(product / power as i128);
            }
        }
        Self::from_total_nanoseconds((total as f64 * rhs) as i128)
    }
}

impl Mul<Duration> for f64 {
    type Output = Duration;
    fn mul(self, rhs: Duration) -> Duration {
        rhs * self
    }
}

impl Div<f64> for Duration {
    type Output = Self;
    /// Divides by the **whole part** of `rhs`.
    ///
    /// # Panics
    /// If `rhs` is not finite, or if its whole part is zero.
    fn div(self, rhs: f64) -> Self {
        let divisor = Self::from_nanoseconds(rhs).total_nanoseconds();
        Self::from_total_nanoseconds(self.total_nanoseconds() / divisor)
    }
}
