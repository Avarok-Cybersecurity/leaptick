//! [`Duration`]: a signed count of nanoseconds over 65,536 Julian centuries.
use core::cmp::Ordering;

use crate::errors::DurationError;
use crate::{HifitimeError, Unit, NANOSECONDS_PER_CENTURY as CENTURY};

mod arith;
pub(crate) mod float;
mod parse;
mod parts;
mod round;
mod text;

/// A signed span of time, exact to the nanosecond, up to 32,768 centuries either way.
///
/// It is held as whole centuries, rounded down, and the nanoseconds past them: one nanosecond less
/// than zero is century -1 and the last nanosecond of it. Every operation stops at [`Duration::MIN`]
/// and [`Duration::MAX`] instead of overflowing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Duration {
    centuries: i16,
    nanoseconds: u64,
}

/// A century is a multiple of 2^16 ns, which lets a count of 78 bits be divided as 62 bits.
const SHIFT: u32 = 16;

impl Duration {
    /// No time.
    pub const ZERO: Self = Self { centuries: 0, nanoseconds: 0 };
    /// The longest duration: 32,768 centuries.
    pub const MAX: Self = Self { centuries: i16::MAX, nanoseconds: CENTURY };
    /// The most negative duration: -32,768 centuries.
    pub const MIN: Self = Self { centuries: i16::MIN, nanoseconds: 0 };
    /// One nanosecond.
    pub const EPSILON: Self = Self { centuries: 0, nanoseconds: 1 };
    /// One nanosecond.
    pub const MIN_POSITIVE: Self = Self::EPSILON;
    /// Minus one nanosecond.
    pub const MIN_NEGATIVE: Self = Self { centuries: -1, nanoseconds: CENTURY - 1 };

    const MAX_NS: i128 = 32_768 * CENTURY as i128;

    /// From centuries and nanoseconds, of which there may be more than a century.
    pub const fn from_parts(centuries: i16, nanoseconds: u64) -> Self {
        Self::carry(centuries as i32 + (nanoseconds / CENTURY) as i32, nanoseconds % CENTURY)
    }

    /// From a count of nanoseconds, cut to the range of a duration.
    #[inline]
    pub const fn from_total_nanoseconds(nanos: i128) -> Self {
        if nanos >= Self::MAX_NS {
            return Self::MAX;
        }
        if nanos <= -Self::MAX_NS {
            return Self::MIN;
        }
        let high = (nanos >> SHIFT) as i64;
        let low = nanos as u64 & ((1 << SHIFT) - 1);
        let century = (CENTURY >> SHIFT) as i64;
        Self {
            centuries: high.div_euclid(century) as i16,
            nanoseconds: (high.rem_euclid(century) as u64) << SHIFT | low,
        }
    }

    /// From a count of nanoseconds, which always fits.
    #[inline]
    pub const fn from_truncated_nanoseconds(nanos: i64) -> Self {
        let century = CENTURY as i64;
        if nanos >= 0 && nanos < 2 * century {
            // From 1900 to 2100 for an epoch: no division, and no branch in the year 2000.
            let past_first = (nanos >= century) as i64;
            return Self {
                centuries: past_first as i16,
                nanoseconds: (nanos - past_first * century) as u64,
            };
        }
        Self {
            centuries: nanos.div_euclid(century) as i16,
            nanoseconds: nanos.rem_euclid(century) as u64,
        }
    }

    /// Builds the normal form from any century number and less than two centuries of nanoseconds.
    #[inline]
    pub(crate) const fn carry(mut centuries: i32, mut nanoseconds: u64) -> Self {
        if nanoseconds >= CENTURY {
            centuries += 1;
            nanoseconds -= CENTURY;
        }
        if centuries > i16::MAX as i32 {
            Self::MAX
        } else if centuries < i16::MIN as i32 {
            Self::MIN
        } else {
            Self { centuries: centuries as i16, nanoseconds }
        }
    }

    /// The centuries, rounded down, and the nanoseconds past them.
    #[inline]
    pub const fn to_parts(&self) -> (i16, u64) {
        (self.centuries, self.nanoseconds)
    }

    /// The exact number of nanoseconds.
    #[inline]
    pub const fn total_nanoseconds(&self) -> i128 {
        self.centuries as i128 * CENTURY as i128 + self.nanoseconds as i128
    }

    /// The number of nanoseconds of a duration from two centuries below zero to two above.
    #[inline]
    pub(crate) const fn near_zero(&self) -> Option<i64> {
        match self.centuries {
            -2..=1 => Some(self.centuries as i64 * CENTURY as i64 + self.nanoseconds as i64),
            _ => None,
        }
    }

    /// The number of nanoseconds, if it fits: about 292 years either way.
    ///
    /// # Errors
    /// [`DurationError::Overflow`] or [`DurationError::Underflow`].
    pub const fn try_truncated_nanoseconds(&self) -> Result<i64, HifitimeError> {
        let total = self.total_nanoseconds();
        if total > i64::MAX as i128 {
            Err(HifitimeError::Duration { source: DurationError::Overflow })
        } else if total < i64::MIN as i128 {
            Err(HifitimeError::Duration { source: DurationError::Underflow })
        } else {
            Ok(total as i64)
        }
    }

    /// The number of nanoseconds, or the nearest number that fits.
    pub const fn truncated_nanoseconds(&self) -> i64 {
        match self.try_truncated_nanoseconds() {
            Ok(nanos) => nanos,
            Err(_) if self.is_negative() => i64::MIN,
            Err(_) => i64::MAX,
        }
    }

    /// The length without its sign.
    pub fn abs(&self) -> Self {
        if self.is_negative() {
            -*self
        } else {
            *self
        }
    }

    /// The sign of the century number: -1 below zero, **0 from zero up to one century**, then 1.
    pub const fn signum(&self) -> i8 {
        self.centuries.signum() as i8
    }

    /// Whether this is less than zero.
    pub const fn is_negative(&self) -> bool {
        self.centuries < 0
    }

    /// The shorter, or more negative, of the two.
    pub fn min(self, other: Self) -> Self {
        Ord::min(self, other)
    }

    /// The longer of the two.
    pub fn max(self, other: Self) -> Self {
        Ord::max(self, other)
    }
}

impl PartialEq<Unit> for Duration {
    fn eq(&self, unit: &Unit) -> bool {
        *self == *unit * 1
    }
}

impl PartialOrd<Unit> for Duration {
    fn partial_cmp(&self, unit: &Unit) -> Option<Ordering> {
        self.partial_cmp(&(*unit * 1))
    }
}

impl From<core::time::Duration> for Duration {
    fn from(value: core::time::Duration) -> Self {
        let nanos = value.as_secs() as i128 * 1_000_000_000 + value.subsec_nanos() as i128;
        Self::from_total_nanoseconds(nanos)
    }
}

impl From<Duration> for core::time::Duration {
    /// A negative duration becomes zero.
    fn from(value: Duration) -> Self {
        let nanos = value.total_nanoseconds().max(0);
        Self::new((nanos / 1_000_000_000) as u64, (nanos % 1_000_000_000) as u32)
    }
}
