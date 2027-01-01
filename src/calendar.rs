//! The proleptic Gregorian calendar as arithmetic on day numbers, without loops or tables.
//! Day 0 is 1900-01-01. Years start in March inside, so that the leap day is the last day.

use crate::leap_seconds::utc_second_60_allowed;

/// Year, month, day, hour, minute, second, nanosecond.
pub(crate) type Gregorian = (i32, u8, u8, u8, u8, u8, u32);

/// 15,000 cycles of 400 years, which makes every year here positive.
const YEAR_SHIFT: i64 = 6_000_000;
const DAYS_PER_CYCLE: u64 = 146_097;
/// From 1 March of the shifted year zero to 1900-01-01.
const DAY_SHIFT: i64 = 693_901 + YEAR_SHIFT / 400 * DAYS_PER_CYCLE as i64;

pub(crate) const fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// The length of a month from 1 to 12.
#[inline]
pub(crate) const fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        2 => 28 + is_leap_year(year) as u8,
        // 31 30 31 30 31 30 31 | 31 30 31 30 31
        _ => 30 | (month ^ (month >> 3)),
    }
}

/// The day number of a date. `year` is within 5,900,000 of zero.
#[inline]
pub(crate) const fn day_number(year: i32, month: u8, day: u8) -> i64 {
    let before_march = (month <= 2) as i64;
    let year = (year as i64 + YEAR_SHIFT - before_march) as u64;
    let month = month as u64 + 12 * before_march as u64;
    let century = year / 100;
    let days = 1461 * year / 4 - century + century / 4 + (979 * month - 2919) / 32 + day as u64;
    days as i64 - 1 - DAY_SHIFT
}

/// The date of a day number that is within the range of a `Duration`.
#[inline]
pub(crate) const fn date(day_number: i64) -> (i32, u8, u8) {
    let quarter_days = 4 * (day_number + DAY_SHIFT) as u64 + 3;
    let century = quarter_days / DAYS_PER_CYCLE;
    let in_century = (quarter_days % DAYS_PER_CYCLE) as u32 | 3;
    let year_of_century = in_century / 1461;
    let day_of_year = in_century % 1461 / 4;
    // 153 days are five months from March on.
    let month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month + 2) / 5 + 1;
    let after_december = month >= 10;
    let year = (100 * century) as i64 + year_of_century as i64 + after_december as i64 - YEAR_SHIFT;
    (year as i32, if after_december { month as u8 - 9 } else { month as u8 + 3 }, day as u8)
}

/// Whether there is such a date and time of day. Hour 24 and nanosecond 1,000,000,000 are allowed,
/// and second 60 at the end of the days before a leap second.
#[inline]
pub const fn is_gregorian_valid(
    year: i32,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    second: u8,
    nanos: u32,
) -> bool {
    if month == 0
        || month > 12
        || day == 0
        || day > days_in_month(year, month)
        || hour > 24
        || minute > 59
        || nanos > 1_000_000_000
    {
        return false;
    }
    second <= 59
        || (second == 60
            && hour == 23
            && minute == 59
            && year.unsigned_abs() < 10_000
            && utc_second_60_allowed(day_number(year, month, day)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every day of 800 years, counted one by one, in both directions.
    #[test]
    fn counts_every_day_of_two_cycles() {
        let mut number = day_number(1600, 1, 1);
        assert_eq!(day_number(1900, 1, 1), 0);
        for year in 1600..2400 {
            for month in 1..=12 {
                for day in 1..=days_in_month(year, month) {
                    assert_eq!(day_number(year, month, day), number);
                    assert_eq!(date(number), (year, month, day));
                    number += 1;
                }
            }
        }
        assert_eq!(number - day_number(1600, 1, 1), 2 * 146_097);
    }

    #[test]
    fn months_have_their_lengths() {
        let lengths: Vec<u8> = (1..=12).map(|month| days_in_month(2023, month)).collect();
        assert_eq!(lengths, [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]);
        assert_eq!(
            [1900, 2000, 2024, -4, 0, -100].map(|y| days_in_month(y, 2)),
            [28, 29, 29, 29, 29, 28]
        );
    }

    #[test]
    fn reaches_the_limits_of_a_duration() {
        assert_eq!(date(-1_196_851_200), (-3_274_968, 9, 18));
        assert_eq!(date(1_196_851_200), (3_278_767, 4, 16));
        for year in [-5_881_616, 5_885_416] {
            assert_eq!(day_number(year + 1, 1, 1) - day_number(year, 12, 31), 1);
        }
    }
}
