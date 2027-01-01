//! What a text holds, item by item, and the epoch that it makes.
use super::formatted::Field;
use super::gregorian::{nanoseconds, signed_number};
use super::read::fail;
use crate::efmt::format::Token;
use crate::{Duration, Epoch, HifitimeError, MonthName, ParsingError, TimeScale, Unit, Weekday};

const NUMERICAL: &str = "could not parse numerical";

/// What has been read so far.
#[derive(Default)]
pub(super) struct Parts {
    year: i32,
    month: i32,
    day: i32,
    hour: i32,
    minute: i32,
    second: i32,
    nanoseconds: u32,
    day_of_year: Option<f64>,
    weekday: Option<Weekday>,
    offset_hours: i32,
    offset_minutes: i32,
    pub(super) behind: bool,
    pub(super) scale: TimeScale,
}

fn number(text: &str, details: &'static str) -> Result<i32, HifitimeError> {
    signed_number(text).map_err(|err| fail(ParsingError::Lexical { err }, details))
}

fn at_most(text: &str, largest: i32, details: &'static str) -> Result<i32, HifitimeError> {
    let value = number(text, NUMERICAL)?;
    if value > largest {
        return Err(fail(ParsingError::ValueError, details));
    }
    Ok(value)
}

impl Parts {
    /// Nothing read; the scale of a text without one is UTC.
    pub(super) fn in_utc() -> Self {
        Self { scale: TimeScale::UTC, ..Self::default() }
    }

    pub(super) fn set(&mut self, field: Field, text: &str) -> Result<(), HifitimeError> {
        let bad = |details| fail(ParsingError::ValueError, details);
        let token = match field {
            Field::Of(token) => token,
            Field::OffsetMinutes => {
                self.offset_minutes = at_most(text, 59, "invalid minutes")?;
                return Ok(());
            }
        };
        match token {
            Token::Year => self.year = number(text, NUMERICAL)?,
            Token::YearShort => {
                let year = signed_number(text).map_err(|_| bad("could not parse year as i32"))?;
                self.year = year.wrapping_add(2_000);
            }
            Token::Month => self.month = at_most(text, 13, "invalid month")?,
            Token::Day => self.day = at_most(text, 31, "invalid day")?,
            Token::Hour => self.hour = at_most(text, 23, "invalid hour")?,
            Token::Minute => self.minute = at_most(text, 59, "invalid minutes")?,
            Token::Second => self.second = at_most(text, 60, "invalid seconds")?,
            Token::OffsetHours => self.offset_hours = at_most(text, 23, "invalid hour")?,
            Token::Subsecond => {
                self.nanoseconds = nanoseconds(text)
                    .map_err(|err| fail(ParsingError::Lexical { err }, NUMERICAL))?;
            }
            Token::DayOfYearInteger => {
                self.day_of_year = Some(at_most(text, 366, "invalid day of year")?.into());
            }
            Token::DayOfYear => {
                let day = text.parse().map_err(|_| bad("could not parse day of year as f64"))?;
                self.day_of_year = Some(day);
            }
            Token::WeekdayDecimal => {
                let day = number(text, "could not parse weekday decimal")?;
                // 0 is a Sunday, which is the last day of a `Weekday`.
                self.weekday = match day {
                    0..=6 => Some(Weekday::from(((day + 6) % 7) as u8)),
                    _ => return Err(bad("invalid weekday decimal (must be 0-6)")),
                };
            }
            Token::Weekday | Token::WeekdayShort => {
                let unknown = |_| fail(ParsingError::UnknownWeekday, "could not parse weekday");
                self.weekday = Some(text.parse().map_err(unknown)?);
            }
            Token::MonthName | Token::MonthNameShort => {
                let name: MonthName =
                    text.parse().map_err(|_| bad("could not parse month name"))?;
                self.month = name as i32 + 1;
            }
            // Read where its separator is found.
            Token::Timescale => {}
        }
        Ok(())
    }

    pub(super) fn epoch(self) -> Result<Epoch, HifitimeError> {
        let [month, day, hour, minute, second] =
            [self.month, self.day, self.hour, self.minute, self.second].map(|part| part as u8);
        let epoch = match self.day_of_year {
            None => Epoch::maybe_from_gregorian(
                self.year,
                month,
                day,
                hour,
                minute,
                second,
                self.nanoseconds,
                self.scale,
            )?,
            Some(day) => {
                // hifitime panics for a year that it cannot hold.
                Epoch::maybe_from_gregorian(self.year, 1, 1, 0, 0, 0, 0, self.scale)?;
                Epoch::from_day_of_year(self.year, day, self.scale)
                    + Unit::Hour * i64::from(self.hour)
                    + Unit::Minute * i64::from(self.minute)
                    + Unit::Second * i64::from(self.second)
                    + Unit::Nanosecond * i64::from(self.nanoseconds)
            }
        };
        if let Some(found) = self.weekday {
            let expected = epoch.weekday();
            if found != expected {
                let source = ParsingError::WeekdayMismatch { found, expected };
                return Err(fail(source, "weekday and day number do not match"));
            }
        }
        if self.offset_hours == 0 && self.offset_minutes == 0 {
            return Ok(epoch);
        }
        let minutes = i64::from(self.offset_hours) * 60 + i64::from(self.offset_minutes);
        let offset: Duration = Unit::Minute * minutes;
        Ok(if self.behind { epoch + offset } else { epoch - offset })
    }
}
