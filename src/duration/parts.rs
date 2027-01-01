//! Days, hours, minutes and so on.
use super::Duration;
use crate::{Unit, DAYS_PER_CENTURY_U64, NANOSECONDS_PER_DAY};

/// The units of [`Duration::decompose`], in its order.
const PARTS: [Unit; 7] = [
    Unit::Day,
    Unit::Hour,
    Unit::Minute,
    Unit::Second,
    Unit::Millisecond,
    Unit::Microsecond,
    Unit::Nanosecond,
];

impl Duration {
    /// Adds up the parts; they are converted to `f64` first, so only 53 bits of each count.
    #[allow(clippy::too_many_arguments)]
    pub fn compose(
        sign: i8,
        days: u64,
        hours: u64,
        minutes: u64,
        seconds: u64,
        milliseconds: u64,
        microseconds: u64,
        nanoseconds: u64,
    ) -> Self {
        Self::from_slots(
            sign,
            [days, hours, minutes, seconds, milliseconds, microseconds, nanoseconds]
                .map(|part| part as f64),
        )
    }

    /// Adds up the parts, each cut to whole nanoseconds. A negative `sign` negates the sum.
    ///
    /// # Panics
    /// If a part is not finite.
    #[allow(clippy::too_many_arguments)]
    pub fn compose_f64(
        sign: i8,
        days: f64,
        hours: f64,
        minutes: f64,
        seconds: f64,
        milliseconds: f64,
        microseconds: f64,
        nanoseconds: f64,
    ) -> Self {
        Self::from_slots(
            sign,
            [days, hours, minutes, seconds, milliseconds, microseconds, nanoseconds],
        )
    }

    pub(super) fn from_slots(sign: i8, slots: [f64; 7]) -> Self {
        let mut sum = Self::ZERO;
        for (value, unit) in slots.into_iter().zip(PARTS) {
            sum += unit * value;
        }
        if sign < 0 {
            -sum
        } else {
            sum
        }
    }

    /// The offset of a time zone from UTC. The ranges of hours and minutes are not checked.
    pub fn from_tz_offset(sign: i8, hours: i64, minutes: i64) -> Self {
        let offset = Unit::Hour * hours + Unit::Minute * minutes;
        if sign < 0 {
            -offset
        } else {
            offset
        }
    }

    /// Days, hours, minutes, seconds, ms, µs and ns without sign, after [`Duration::signum`].
    pub fn decompose(&self) -> (i8, u64, u64, u64, u64, u64, u64, u64) {
        let (days, rest) = self.abs().days_and_rest();
        let (seconds, fraction) = (rest / 1_000_000_000, rest % 1_000_000_000);
        (
            self.signum(),
            days,
            seconds / 3_600,
            seconds / 60 % 60,
            seconds % 60,
            fraction / 1_000_000,
            fraction / 1_000 % 1_000,
            fraction % 1_000,
        )
    }

    /// Whole days and the nanoseconds of the last one, for a duration that is not negative.
    pub(super) const fn days_and_rest(self) -> (u64, u64) {
        (
            self.centuries as u64 * DAYS_PER_CENTURY_U64 + self.nanoseconds / NANOSECONDS_PER_DAY,
            self.nanoseconds % NANOSECONDS_PER_DAY,
        )
    }

    /// Whole seconds of a duration that is not negative.
    pub(crate) const fn whole_seconds(self) -> u64 {
        let (days, rest) = self.days_and_rest();
        days * 86_400 + rest / 1_000_000_000
    }

    /// One part of [`Duration::decompose`] as a duration, never negative. `None` for weeks and
    /// centuries.
    pub fn subdivision(&self, unit: Unit) -> Option<Duration> {
        let (_, days, hours, minutes, seconds, ms, us, ns) = self.decompose();
        let parts = [days, hours, minutes, seconds, ms, us, ns];
        let index = PARTS.iter().position(|part| *part == unit)?;
        Some(unit * parts[index] as i64)
    }
}
