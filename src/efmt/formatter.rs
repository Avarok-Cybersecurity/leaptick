//! [`Formatter`]: an epoch in a format.
use core::fmt::{self, Write};

use super::format::{Format, Token};
use crate::buffer::Buffer;
use crate::calendar::Gregorian;
use crate::{Duration, Epoch, MonthName, TimeScale, Unit};

/// Writes an epoch in a [`Format`] through `Display`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Formatter {
    epoch: Epoch,
    offset: Duration,
    format: Format,
}

/// Longer than any one item with its separators: `%z` of the longest duration has 21 characters.
const LONGEST_ITEM: usize = 40;

impl Formatter {
    /// The epoch in its own scale.
    pub fn new(epoch: Epoch, format: Format) -> Self {
        Self { epoch, offset: Duration::ZERO, format }
    }

    /// The epoch as a clock shows it that is `offset` ahead.
    pub fn with_timezone(epoch: Epoch, offset: Duration, format: Format) -> Self {
        Self { epoch: epoch + offset, offset, format }
    }

    /// The epoch in another scale.
    pub fn to_time_scale(epoch: Epoch, format: Format, time_scale: TimeScale) -> Self {
        Self::new(epoch.to_time_scale(time_scale), format)
    }

    /// Changes what `%z` shows, but **not** the date and time: see [`Formatter::with_timezone`].
    pub fn set_timezone(&mut self, offset: Duration) {
        self.offset = offset;
    }

    fn value(&self, token: Token, date: Gregorian, out: &mut Buffer<128>) -> fmt::Result {
        let (year, month, day, hour, minute, second, nanosecond) = date;
        match token {
            Token::Year => out.year(year),
            Token::YearShort => out.two(year.rem_euclid(100) as u32),
            Token::Month => out.two(month.into()),
            Token::MonthNameShort => out.text(MonthName::from(month).short_name()),
            Token::MonthName => out.text(MonthName::from(month).name()),
            Token::Day => out.two(day.into()),
            Token::DayOfYearInteger => out.padded(self.epoch.day_of_year_number(), 3),
            Token::DayOfYear => return write!(out, "{}", self.epoch.day_of_year()),
            Token::Weekday => out.text(self.epoch.weekday().name()),
            Token::WeekdayShort => out.text(self.epoch.weekday().short_name()),
            Token::WeekdayDecimal => out.number(u64::from(u8::from(self.epoch.weekday() + 1))),
            Token::Hour => out.two(hour.into()),
            Token::Minute => out.two(minute.into()),
            Token::Second => out.two(second.into()),
            Token::Subsecond => out.nine(nanosecond),
            Token::Timescale => out.text(self.epoch.time_scale.name()),
            Token::OffsetHours => self.offset_text(out),
        }
        Ok(())
    }

    fn offset_text(&self, out: &mut Buffer<128>) {
        out.byte(if self.offset.is_negative() { b'-' } else { b'+' });
        let seconds = self.offset.abs().whole_seconds();
        out.padded(seconds / 3_600, 2);
        out.byte(b':');
        out.two((seconds / 60 % 60) as u32);
        if seconds % 60 != 0 {
            out.two((seconds % 60) as u32);
        }
    }
}

fn separate(out: &mut Buffer<128>, separators: [Option<char>; 2]) -> fmt::Result {
    separators.into_iter().flatten().try_for_each(|separator| out.write_char(separator))
}

impl fmt::Display for Formatter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let date = self.epoch.to_gregorian(self.epoch.time_scale);
        // hifitime writes a second separator if the format asks for none of the parts of a date.
        let without_date = self.format.items().all(|item| {
            matches!(
                item.token,
                Token::DayOfYearInteger
                    | Token::DayOfYear
                    | Token::Timescale
                    | Token::WeekdayDecimal
            )
        });
        let mut out = Buffer::<128>::new();
        let mut before = [None; 2];
        for item in self.format.items() {
            let skipped = item.optional
                && match item.token {
                    Token::Subsecond => date.6 == 0,
                    Token::Timescale => self.epoch.time_scale == TimeScale::UTC,
                    _ => false,
                };
            if out.room() < LONGEST_ITEM {
                out.flush(f)?;
            }
            if !skipped {
                separate(&mut out, before)?;
                self.value(item.token, date, &mut out)?;
            }
            before = item.separators;
            if without_date {
                separate(&mut out, [before[0], None])?;
            }
        }
        out.write(f)
    }
}

impl Epoch {
    /// The day of the year from 1 to 366.
    fn day_of_year_number(&self) -> u64 {
        self.duration_in_year().floor(Unit::Day * 1).whole_seconds() / 86_400 + 1
    }
}
