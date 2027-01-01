//! Weeks and days of the week.
use super::Epoch;
use crate::{Duration, TimeScale, Unit, Weekday, NANOSECONDS_PER_DAY};

const WEEK: i128 = 7 * NANOSECONDS_PER_DAY as i128;

impl Epoch {
    /// The moment in this week, and this many nanoseconds into it, since the zero of the scale.
    pub fn from_time_of_week(week: u32, nanoseconds: u64, time_scale: TimeScale) -> Self {
        let count = i128::from(week) * WEEK + i128::from(nanoseconds);
        Self::from_duration(Duration::from_total_nanoseconds(count), time_scale)
    }

    /// [`Epoch::from_time_of_week`] in UTC.
    pub fn from_time_of_week_utc(week: u32, nanoseconds: u64) -> Self {
        Self::from_time_of_week(week, nanoseconds, TimeScale::UTC)
    }

    /// The week since the zero of its scale and the nanoseconds into it. The count of weeks does
    /// not roll over as the one in a GPS signal does. Before the zero both are 0.
    pub fn to_time_of_week(&self) -> (u32, u64) {
        match self.duration.to_parts() {
            (0, nanoseconds) => ((nanoseconds / WEEK as u64) as u32, nanoseconds % WEEK as u64),
            (centuries, _) if centuries < 0 => (0, 0),
            _ => {
                let total = self.duration.total_nanoseconds();
                ((total / WEEK) as u32, (total % WEEK) as u64)
            }
        }
    }

    /// The day of the week of its count on `time_scale`. That is the day of the calendar only if
    /// the scale starts on a Monday, as TAI, TT and UTC do.
    pub fn weekday_in_time_scale(&self, time_scale: TimeScale) -> Weekday {
        weekday(self.to_duration_in_time_scale(time_scale))
    }

    /// The day of the week in TAI, whatever its own scale is.
    pub fn weekday(&self) -> Weekday {
        weekday(self.to_tai_duration())
    }

    /// The day of the week in UTC.
    pub fn weekday_utc(&self) -> Weekday {
        weekday(self.to_utc_duration())
    }

    /// 1 to 7 whole days later, on the next such day of the week in TAI.
    pub fn next(&self, weekday: Weekday) -> Self {
        *self + Unit::Day * days_between(self.weekday(), weekday)
    }

    /// 1 to 7 whole days earlier, on the last such day of the week in TAI.
    pub fn previous(&self, weekday: Weekday) -> Self {
        *self - Unit::Day * days_between(weekday, self.weekday())
    }

    /// [`Epoch::next`], at the start of its day.
    pub fn next_weekday_at_midnight(&self, weekday: Weekday) -> Self {
        self.next(weekday).with_hms_strict(0, 0, 0)
    }

    /// [`Epoch::next`], at 12:00 of its day.
    pub fn next_weekday_at_noon(&self, weekday: Weekday) -> Self {
        self.next(weekday).with_hms_strict(12, 0, 0)
    }

    /// [`Epoch::previous`], at the start of its day.
    pub fn previous_weekday_at_midnight(&self, weekday: Weekday) -> Self {
        self.previous(weekday).with_hms_strict(0, 0, 0)
    }

    /// [`Epoch::previous`], at 12:00 of its day.
    pub fn previous_weekday_at_noon(&self, weekday: Weekday) -> Self {
        self.previous(weekday).with_hms_strict(12, 0, 0)
    }
}

fn weekday(count: Duration) -> Weekday {
    let (centuries, nanoseconds) = count.to_parts();
    // A century is 5,217 weeks and 6 days.
    let days = i64::from(centuries) * 6 + (nanoseconds / NANOSECONDS_PER_DAY) as i64;
    Weekday::from(days.rem_euclid(7) as u8)
}

/// From one day of the week to the next such other day: 1 to 7.
fn days_between(from: Weekday, to: Weekday) -> i64 {
    match (i64::from(u8::from(to)) - i64::from(u8::from(from))).rem_euclid(7) {
        0 => 7,
        days => days,
    }
}
