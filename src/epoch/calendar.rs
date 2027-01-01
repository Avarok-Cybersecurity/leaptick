//! From and to Gregorian dates.
use super::Epoch;
use crate::calendar::{date, day_number, is_gregorian_valid, Gregorian};
use crate::errors::DurationError;
use crate::{Duration, HifitimeError, TimeScale, DAYS_PER_CENTURY_I64, NANOSECONDS_PER_DAY};

/// A `Duration` ends this many days from its middle.
const MAX_DAYS: i64 = 32_768 * DAYS_PER_CENTURY_I64;
/// Years further from 1900 than this are refused.
const MAX_YEARS: u32 = i32::MAX as u32 / 365;

/// Whole days as a duration, cut at the limits.
const fn of_days(days: i64) -> Duration {
    if days >= MAX_DAYS {
        return Duration::MAX;
    }
    if days <= -MAX_DAYS {
        return Duration::MIN;
    }
    let days = (days + MAX_DAYS) as u64;
    let centuries = (days / DAYS_PER_CENTURY_I64 as u64) as i32 - 32_768;
    Duration::carry(centuries, days % DAYS_PER_CENTURY_I64 as u64 * NANOSECONDS_PER_DAY)
}

/// The time from 1900-01-01T00:00:00 to this date, in days of 86,400 s.
#[inline]
fn since_1900(date: Gregorian, scale: TimeScale) -> Result<Duration, HifitimeError> {
    let (year, month, day, hour, minute, second, nanos) = date;
    if !is_gregorian_valid(year, month, day, hour, minute, second, nanos) {
        return Err(HifitimeError::InvalidGregorianDate);
    }
    let Some(years) = year.checked_sub(1900) else {
        return Err(HifitimeError::Duration { source: DurationError::Underflow });
    };
    if years.unsigned_abs() > MAX_YEARS {
        return Err(HifitimeError::Duration { source: DurationError::Overflow });
    }
    if second == 60 && scale as u8 != TimeScale::UTC as u8 {
        return Err(HifitimeError::InvalidGregorianDate);
    }
    // Second 60 has no number of its own: it repeats second 59.
    let second = if second == 60 { 59 } else { second };
    let seconds = hour as u32 * 3_600 + minute as u32 * 60 + second as u32;
    let time_of_day =
        Duration::from_truncated_nanoseconds(seconds as i64 * 1_000_000_000 + nanos as i64);
    let days = day_number(year, month, day);
    if days.abs() < MAX_DAYS - 2 {
        return Ok(of_days(days) + time_of_day);
    }
    // hifitime stops at the limit twice: after the year, and after the day.
    let new_year = day_number(year, 1, 1);
    Ok(of_days(new_year) + (of_days(days - new_year) + time_of_day))
}

/// From the time since 1900-01-01T00:00:00 to the date.
#[inline]
pub(crate) fn to_date(since_1900: Duration) -> Gregorian {
    let (centuries, nanoseconds) = since_1900.to_parts();
    let days =
        i64::from(centuries) * DAYS_PER_CENTURY_I64 + (nanoseconds / NANOSECONDS_PER_DAY) as i64;
    let rest = nanoseconds % NANOSECONDS_PER_DAY;
    let (year, month, day) = date(days);
    let seconds = (rest / 1_000_000_000) as u32;
    let minutes = seconds / 60;
    (
        year,
        month,
        day,
        (minutes / 60) as u8,
        (minutes % 60) as u8,
        (seconds % 60) as u8,
        (rest % 1_000_000_000) as u32,
    )
}

#[cold]
fn refuse(error: &HifitimeError) -> ! {
    panic!("invalid Gregorian date: {error:?}")
}

impl Epoch {
    /// The first moment of a year, cut at the limits of a [`Duration`].
    pub(super) fn start_of_year(year: i32, scale: TimeScale) -> Self {
        let count = of_days(day_number(year, 1, 1)) - scale.calendar_offset();
        Self::from_duration(count, scale)
    }
}

macro_rules! of_one_scale {
    ($($scale:ident: $maybe:ident $full:ident $hms:ident $midnight:ident $noon:ident;)*) => {$(
        #[doc = concat!("From a date and time in ", stringify!($scale), ".")]
        ///
        /// # Errors
        /// As [`Epoch::maybe_from_gregorian`].
        #[allow(clippy::too_many_arguments)]
        pub fn $maybe(
            year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8, nanos: u32,
        ) -> Result<Self, HifitimeError> {
            Self::maybe_from_gregorian(
                year, month, day, hour, minute, second, nanos, TimeScale::$scale,
            )
        }

        #[doc = concat!("From a date and time in ", stringify!($scale), ".")]
        ///
        /// # Panics
        /// If there is no such date.
        #[allow(clippy::too_many_arguments)]
        pub fn $full(
            year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8, nanos: u32,
        ) -> Self {
            Self::from_gregorian(year, month, day, hour, minute, second, nanos, TimeScale::$scale)
        }

        #[doc = concat!("From a date and time in ", stringify!($scale), ", in whole seconds.")]
        ///
        /// # Panics
        /// If there is no such date.
        pub fn $hms(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> Self {
            Self::from_gregorian(year, month, day, hour, minute, second, 0, TimeScale::$scale)
        }

        #[doc = concat!("The start of a day in ", stringify!($scale), ".")]
        ///
        /// # Panics
        /// If there is no such date.
        pub fn $midnight(year: i32, month: u8, day: u8) -> Self {
            Self::from_gregorian(year, month, day, 0, 0, 0, 0, TimeScale::$scale)
        }

        #[doc = concat!("12:00 of a day in ", stringify!($scale), ".")]
        ///
        /// # Panics
        /// If there is no such date.
        pub fn $noon(year: i32, month: u8, day: u8) -> Self {
            Self::from_gregorian(year, month, day, 12, 0, 0, 0, TimeScale::$scale)
        }
    )*};
}

impl Epoch {
    /// From a date and time in the proleptic Gregorian calendar, as `time_scale` shows it.
    ///
    /// # Errors
    /// If there is no such date or time of day ([`is_gregorian_valid`]), if second 60 is used
    /// outside of UTC, or if the year is further than 5,883,516 from 1900. Dates that a
    /// [`Duration`] cannot reach become its limit.
    #[allow(clippy::too_many_arguments)]
    #[inline]
    pub fn maybe_from_gregorian(
        year: i32,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
        nanos: u32,
        time_scale: TimeScale,
    ) -> Result<Self, HifitimeError> {
        let count = since_1900((year, month, day, hour, minute, second, nanos), time_scale)?;
        Ok(Self::from_duration(count - time_scale.calendar_offset(), time_scale))
    }

    /// From a date and time in the proleptic Gregorian calendar, as `time_scale` shows it.
    ///
    /// # Panics
    /// Where [`Epoch::maybe_from_gregorian`] gives an error.
    #[allow(clippy::too_many_arguments)]
    #[inline]
    pub fn from_gregorian(
        year: i32,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
        nanos: u32,
        time_scale: TimeScale,
    ) -> Self {
        match Self::maybe_from_gregorian(year, month, day, hour, minute, second, nanos, time_scale)
        {
            Ok(epoch) => epoch,
            Err(error) => refuse(&error),
        }
    }

    of_one_scale! {
        TAI: maybe_from_gregorian_tai from_gregorian_tai from_gregorian_tai_hms
            from_gregorian_tai_at_midnight from_gregorian_tai_at_noon;
        UTC: maybe_from_gregorian_utc from_gregorian_utc from_gregorian_utc_hms
            from_gregorian_utc_at_midnight from_gregorian_utc_at_noon;
    }

    /// From a date and time in whole seconds.
    ///
    /// # Panics
    /// If there is no such date.
    pub fn from_gregorian_hms(
        year: i32,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
        time_scale: TimeScale,
    ) -> Self {
        Self::from_gregorian(year, month, day, hour, minute, second, 0, time_scale)
    }

    /// The start of a day.
    ///
    /// # Panics
    /// If there is no such date.
    pub fn from_gregorian_at_midnight(
        year: i32,
        month: u8,
        day: u8,
        time_scale: TimeScale,
    ) -> Self {
        Self::from_gregorian(year, month, day, 0, 0, 0, 0, time_scale)
    }

    /// 12:00 of a day.
    ///
    /// # Panics
    /// If there is no such date.
    pub fn from_gregorian_at_noon(year: i32, month: u8, day: u8, time_scale: TimeScale) -> Self {
        Self::from_gregorian(year, month, day, 12, 0, 0, 0, time_scale)
    }
}
