//! The parts of a date, and replacing the time of day.
use super::calendar::to_date;
use super::Epoch;
use crate::calendar::Gregorian;
use crate::{Duration, MonthName, TimeScale, Unit};

macro_rules! time_of_day {
    ($($name:ident $index:tt $text:literal;)*) => {$(
        #[doc = concat!("The ", $text, " of the time since the zero of its scale, without sign.")]
        ///
        /// That is the time of day only after the zero of a scale that starts at midnight: see
        /// [`Epoch::to_gregorian`] for ET, TDB and earlier moments.
        pub fn $name(&self) -> u64 {
            self.duration.decompose().$index
        }
    )*};
}

impl Epoch {
    /// Year, month, day, hour, minute, second and nanosecond, as the calendar of `time_scale`
    /// shows this moment. The second is never 60.
    #[inline]
    pub fn to_gregorian(&self, time_scale: TimeScale) -> Gregorian {
        to_date(self.to_duration_in_time_scale(time_scale) + time_scale.calendar_offset())
    }

    /// [`Epoch::to_gregorian`] in UTC.
    #[inline]
    pub fn to_gregorian_utc(&self) -> Gregorian {
        self.to_gregorian(TimeScale::UTC)
    }

    /// [`Epoch::to_gregorian`] in TAI.
    #[inline]
    pub fn to_gregorian_tai(&self) -> Gregorian {
        self.to_gregorian(TimeScale::TAI)
    }

    /// The year on its own scale.
    pub fn year(&self) -> i32 {
        self.to_gregorian(self.time_scale).0
    }

    /// The day of the month on its own scale.
    pub fn day_of_month(&self) -> u8 {
        self.to_gregorian(self.time_scale).2
    }

    /// The month on its own scale.
    pub fn month_name(&self) -> MonthName {
        self.to_gregorian(self.time_scale).1.into()
    }

    /// The time since the start of the year, on its own scale.
    pub fn duration_in_year(&self) -> Duration {
        self.year_and_time().1
    }

    /// The day of the year with its fraction, on its own scale. The year starts at 1.0.
    pub fn day_of_year(&self) -> f64 {
        self.year_days_of_year().1
    }

    /// The year and [`Epoch::day_of_year`].
    pub fn year_days_of_year(&self) -> (i32, f64) {
        let (year, time) = self.year_and_time();
        (year, time.to_unit(Unit::Day) + 1.0)
    }

    fn year_and_time(&self) -> (i32, Duration) {
        let year = self.year();
        (year, self.duration - Self::start_of_year(year, self.time_scale).duration)
    }

    /// From a day of the year with its fraction; 1.0 is the start of the year.
    ///
    /// # Panics
    /// If the year is impossible or `days` is not finite.
    pub fn from_day_of_year(year: i32, days: f64, time_scale: TimeScale) -> Self {
        Self::from_gregorian_at_midnight(year, 1, 1, time_scale) + (days - 1.0) * Unit::Day
    }

    time_of_day! {
        hours 2 "hours";
        minutes 3 "minutes";
        seconds 4 "seconds";
        milliseconds 5 "milliseconds";
        microseconds 6 "microseconds";
        nanoseconds 7 "nanoseconds";
    }

    /// This epoch with other hours, minutes and seconds past its last whole day.
    pub fn with_hms(&self, hours: u64, minutes: u64, seconds: u64) -> Self {
        let (.., ms, us, ns) = self.duration.decompose();
        self.with_time([hours, minutes, seconds, ms, us, ns])
    }

    /// [`Epoch::with_hms`] with the part below a second set to zero.
    pub fn with_hms_strict(&self, hours: u64, minutes: u64, seconds: u64) -> Self {
        self.with_time([hours, minutes, seconds, 0, 0, 0])
    }

    /// This epoch with the hours, minutes and seconds of another one.
    pub fn with_hms_from(&self, other: Self) -> Self {
        let (_, _, hours, minutes, seconds, ..) = self.parts_of(other);
        self.with_hms(hours, minutes, seconds)
    }

    /// [`Epoch::with_hms_from`] with the part below a second set to zero.
    pub fn with_hms_strict_from(&self, other: Self) -> Self {
        let (_, _, hours, minutes, seconds, ..) = self.parts_of(other);
        self.with_hms_strict(hours, minutes, seconds)
    }

    /// This epoch with the time past the last whole day of another one.
    pub fn with_time_from(&self, other: Self) -> Self {
        let (_, _, hours, minutes, seconds, ms, us, ns) = self.parts_of(other);
        self.with_time([hours, minutes, seconds, ms, us, ns])
    }

    fn parts_of(&self, other: Self) -> (i8, u64, u64, u64, u64, u64, u64, u64) {
        other.to_duration_in_time_scale(self.time_scale).decompose()
    }

    fn with_time(&self, [hours, minutes, seconds, ms, us, ns]: [u64; 6]) -> Self {
        let (sign, days, ..) = self.duration.decompose();
        Self::from_duration(
            Duration::compose(sign, days, hours, minutes, seconds, ms, us, ns),
            self.time_scale,
        )
    }
}
