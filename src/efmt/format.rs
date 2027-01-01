//! [`Format`]: the description of a text form.
use core::fmt;
use core::str::FromStr;

use crate::text::formatted;
use crate::{Epoch, HifitimeError, ParsingError};

/// The most items of a format.
const ITEMS: usize = 16;

/// What one `%` stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Token {
    Year,
    YearShort,
    Month,
    MonthNameShort,
    MonthName,
    Day,
    DayOfYearInteger,
    DayOfYear,
    Weekday,
    WeekdayShort,
    WeekdayDecimal,
    Hour,
    Minute,
    Second,
    Subsecond,
    Timescale,
    OffsetHours,
}

impl Token {
    const fn of(letter: char) -> Option<Self> {
        Some(match letter {
            'Y' => Self::Year,
            'y' => Self::YearShort,
            'm' => Self::Month,
            'b' => Self::MonthNameShort,
            'B' => Self::MonthName,
            'd' => Self::Day,
            'j' => Self::DayOfYearInteger,
            'J' => Self::DayOfYear,
            'A' => Self::Weekday,
            'a' => Self::WeekdayShort,
            'w' => Self::WeekdayDecimal,
            'H' => Self::Hour,
            'M' => Self::Minute,
            'S' => Self::Second,
            'f' => Self::Subsecond,
            'T' => Self::Timescale,
            'z' => Self::OffsetHours,
            _ => return None,
        })
    }
}

/// A token with what follows it.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Item {
    pub(crate) token: Token,
    pub(crate) separators: [Option<char>; 2],
    pub(crate) optional: bool,
}

/// How to write or read an epoch: up to 16 items, each a `%` with a letter and up to two
/// separators. A `?` after the letter makes the item optional: `%f?` is left out if it is zero and
/// `%T?` if it is UTC.
///
/// | | | | |
/// |---|---|---|---|
/// | `%Y` | year, 4 digits | `%H` `%M` `%S` | hour, minute, second |
/// | `%y` | year, last 2 digits | `%f` | nanoseconds, 9 digits |
/// | `%m` `%b` `%B` | month: `02`, `Feb`, `February` | `%T` | time scale |
/// | `%d` | day of the month | `%z` | offset, such as `+01:00` |
/// | `%j` `%J` | day of the year: `060`, `60.5` | `%w` `%a` `%A` | weekday: `2`, `Tue`, `Tuesday` |
///
/// ```
/// use leaptick::efmt::{Format, Formatter};
/// let format: Format = "%d %B %Y, %H:%M".parse()?;
/// let landing = leaptick::Epoch::from_gregorian_utc_hms(1969, 7, 20, 20, 17, 40);
/// assert_eq!(Formatter::new(landing, format).to_string(), "20 July 1969, 20:17");
/// # Ok::<(), leaptick::ParsingError>(())
/// ```
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Format {
    items: [Option<Item>; ITEMS],
    len: usize,
}

impl Format {
    pub(crate) const EMPTY: Self = Self { items: [None; ITEMS], len: 0 };

    /// This format with one more item; `after` is ASCII.
    pub(crate) const fn then(self, token: Token, after: &str) -> Self {
        let after = after.as_bytes();
        let first = if after.is_empty() { None } else { Some(after[0] as char) };
        let second = if after.len() < 2 { None } else { Some(after[1] as char) };
        self.with(token, [first, second])
    }

    const fn with(mut self, token: Token, after: [Option<char>; 2]) -> Self {
        let (separators, optional) = match after {
            [Some('?'), Some('?')] => ([None, None], true),
            [Some('?'), other] | [other, Some('?')] => ([other, None], true),
            other => (other, false),
        };
        self.items[self.len] = Some(Item { token, separators, optional });
        self.len += 1;
        self
    }

    #[inline]
    pub(crate) fn item(&self, index: usize) -> Option<&Item> {
        self.items.get(index)?.as_ref()
    }

    /// Reads an epoch in this format. A separator of an item has to follow it in the text; parts that
    /// are missing at the end are zero, and the scale is UTC if there is no `%T` with a separator
    /// behind it. docs/COMPAT.md lists what else is unusual about it.
    ///
    /// # Errors
    /// If the text has another form, or if there is no such date.
    pub fn parse(&self, s_in: &str) -> Result<Epoch, HifitimeError> {
        formatted::read(s_in, self)
    }

    #[inline]
    pub(crate) fn items(&self) -> impl Iterator<Item = &Item> {
        self.items[..self.len].iter().flatten()
    }
}

impl FromStr for Format {
    type Err = ParsingError;

    /// Reads a description such as `%Y-%m-%d`. Each item can have two separators; further text
    /// before the next `%` is ignored.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut format = Self::EMPTY;
        for piece in text.split('%') {
            let mut characters = piece.chars();
            let Some(letter) = characters.next() else { continue };
            if format.len == ITEMS {
                return Err(ParsingError::UnknownFormat);
            }
            let token = Token::of(letter).ok_or(ParsingError::UnknownToken { token: letter })?;
            format = format.with(token, [characters.next(), characters.next()]);
        }
        Ok(format)
    }
}

impl fmt::Debug for Format {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EpochFormat:`")?;
        for item in self.items() {
            write!(f, "{:?}", item.token)?;
            let [first, second] = item.separators;
            first.map_or(Ok(()), |separator| write!(f, "{separator}"))?;
            f.write_str(if item.optional { "?" } else { "" })?;
            second.map_or(Ok(()), |separator| write!(f, "{separator}"))?;
        }
        f.write_str("`")
    }
}
