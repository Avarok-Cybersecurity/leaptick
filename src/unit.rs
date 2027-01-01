use core::ops::{Add, Mul, Sub};

use crate::Duration;

/// A unit of time. Multiply it by a number to make a [`Duration`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unit {
    /// 1 ns, the resolution of every [`Duration`].
    Nanosecond,
    /// 1,000 ns
    Microsecond,
    /// 1,000,000 ns
    Millisecond,
    /// The SI second, and the default.
    #[default]
    Second,
    /// 60 s
    Minute,
    /// 3,600 s
    Hour,
    /// 86,400 s
    Day,
    /// 7 days
    Week,
    /// A Julian century: 36,525 days.
    Century,
}

impl Unit {
    /// The length of this unit in nanoseconds.
    pub(crate) const fn nanos(self) -> i64 {
        match self {
            Self::Nanosecond => 1,
            Self::Microsecond => 1_000,
            Self::Millisecond => 1_000_000,
            Self::Second => 1_000_000_000,
            Self::Minute => 60_000_000_000,
            Self::Hour => 3_600_000_000_000,
            Self::Day => 86_400_000_000_000,
            Self::Week => 604_800_000_000_000,
            Self::Century => 3_155_760_000_000_000_000,
        }
    }

    /// The length of this unit in seconds.
    pub const fn in_seconds(&self) -> f64 {
        match self {
            Self::Nanosecond => 1e-9,
            Self::Microsecond => 1e-6,
            Self::Millisecond => 1e-3,
            Self::Second => 1.0,
            Self::Minute => 60.0,
            Self::Hour => 3_600.0,
            Self::Day => 86_400.0,
            Self::Week => 604_800.0,
            Self::Century => 3_155_760_000.0,
        }
    }

    /// How many of this unit make one second: the reciprocal of [`Unit::in_seconds`].
    pub const fn from_seconds(&self) -> f64 {
        1.0 / self.in_seconds()
    }
}

impl From<Unit> for u8 {
    fn from(unit: Unit) -> Self {
        match unit {
            Unit::Second => 0,
            Unit::Nanosecond => 1,
            Unit::Microsecond => 2,
            Unit::Millisecond => 3,
            Unit::Minute => 4,
            Unit::Hour => 5,
            Unit::Day => 6,
            Unit::Week => 7,
            Unit::Century => 8,
        }
    }
}

impl From<&Unit> for u8 {
    fn from(unit: &Unit) -> Self {
        (*unit).into()
    }
}

impl From<u8> for Unit {
    /// The inverse of `u8::from(unit)`; any other number is a [`Unit::Second`].
    fn from(value: u8) -> Self {
        match value {
            1 => Self::Nanosecond,
            2 => Self::Microsecond,
            3 => Self::Millisecond,
            4 => Self::Minute,
            5 => Self::Hour,
            6 => Self::Day,
            7 => Self::Week,
            8 => Self::Century,
            _ => Self::Second,
        }
    }
}

impl Add for Unit {
    type Output = Duration;
    fn add(self, rhs: Self) -> Duration {
        self * 1 + rhs * 1
    }
}

impl Sub for Unit {
    type Output = Duration;
    fn sub(self, rhs: Self) -> Duration {
        self * 1 - rhs * 1
    }
}

impl Mul<i64> for Unit {
    type Output = Duration;
    #[inline]
    fn mul(self, rhs: i64) -> Duration {
        Duration::from_total_nanoseconds(self.nanos() as i128 * rhs as i128)
    }
}

impl Mul<f64> for Unit {
    type Output = Duration;
    /// Cut to whole nanoseconds and to the range of [`Duration`].
    ///
    /// # Panics
    /// If `rhs` is not finite.
    #[inline]
    fn mul(self, rhs: f64) -> Duration {
        Duration::from_unit(rhs, self)
    }
}

impl Mul<Unit> for i64 {
    type Output = Duration;
    #[inline]
    fn mul(self, rhs: Unit) -> Duration {
        rhs * self
    }
}

impl Mul<Unit> for f64 {
    type Output = Duration;
    #[inline]
    fn mul(self, rhs: Unit) -> Duration {
        rhs * self
    }
}

/// `5.minutes()`, `1.5.hours()`: durations from numbers.
pub trait TimeUnits: Copy + Mul<Unit, Output = Duration> {
    /// This many Julian centuries.
    fn centuries(self) -> Duration {
        self * Unit::Century
    }
    /// This many weeks.
    fn weeks(self) -> Duration {
        self * Unit::Week
    }
    /// This many days of 86,400 s.
    fn days(self) -> Duration {
        self * Unit::Day
    }
    /// This many hours.
    fn hours(self) -> Duration {
        self * Unit::Hour
    }
    /// This many minutes.
    fn minutes(self) -> Duration {
        self * Unit::Minute
    }
    /// This many seconds.
    fn seconds(self) -> Duration {
        self * Unit::Second
    }
    /// This many milliseconds.
    fn milliseconds(self) -> Duration {
        self * Unit::Millisecond
    }
    /// This many microseconds.
    fn microseconds(self) -> Duration {
        self * Unit::Microsecond
    }
    /// This many nanoseconds.
    fn nanoseconds(self) -> Duration {
        self * Unit::Nanosecond
    }
}

impl TimeUnits for i64 {}
impl TimeUnits for f64 {}
