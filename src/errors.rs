//! What can go wrong. The variants and their texts are those of hifitime 4.3.3.
use core::fmt;
use core::num::ParseIntError;

use crate::Weekday;

/// A duration outside of the range that was asked for.
#[non_exhaustive]
#[derive(Debug, PartialEq)]
pub enum DurationError {
    /// Too long.
    Overflow,
    /// Too far below zero.
    Underflow,
}

/// Any error of this crate.
#[non_exhaustive]
#[derive(Debug, PartialEq)]
pub enum HifitimeError {
    /// There is no such date or time of day.
    InvalidGregorianDate,
    /// A text could not be read.
    Parse {
        /// What was wrong with it.
        source: ParsingError,
        /// Where or why.
        details: &'static str,
    },
    /// The system clock could not be used; also a polynomial conversion into the same scale.
    SystemTimeError,
    /// A count does not fit.
    Duration {
        /// In which direction.
        source: DurationError,
    },
}

/// Why a text could not be read.
#[non_exhaustive]
#[derive(Debug, PartialEq)]
pub enum ParsingError {
    /// A whole number was expected.
    ParseIntError {
        /// The error of `core`.
        err: ParseIntError,
    },
    /// The text is empty.
    NothingToParse,
    /// A value is not a number, or not a possible one.
    ValueError,
    /// Not the name of a time scale.
    TimeSystem,
    /// Not a date and time in ISO 8601.
    ISO8601,
    /// A number could not be read.
    Lexical {
        /// Why not.
        err: NumberError,
    },
    /// The text is in none of the known formats.
    UnknownFormat,
    /// A number without a unit, or with an unknown one.
    UnknownOrMissingUnit,
    /// The time scale cannot be used here.
    UnsupportedTimeSystem,
    /// Not the name of a day.
    UnknownWeekday,
    /// Not the name of a month.
    UnknownMonthName,
    /// A `%` with an unknown letter in a format.
    UnknownToken {
        /// That letter.
        token: char,
    },
    /// Another character than a format asks for.
    UnexpectedCharacter {
        /// The one in the text.
        found: char,
        /// The one that was expected.
        option1: Option<char>,
        /// Or this one.
        option2: Option<char>,
    },
    /// The day of the week is not that of the date.
    WeekdayMismatch {
        /// The one in the text.
        found: Weekday,
        /// The one of the date.
        expected: Weekday,
    },
    /// Not an offset from UTC.
    InvalidTimezone,
    /// A file could not be read.
    #[cfg(feature = "std")]
    InOut {
        /// The kind of the error of `std`.
        err: std::io::ErrorKind,
    },
}

/// Why a number in a text could not be read. hifitime has a type of the lexical-core crate here.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumberError {
    /// No digits up to this position.
    Empty(usize),
    /// The text stops being a number at this position.
    InvalidDigit(usize),
    /// Too large for the field, from this position on.
    Overflow(usize),
}

impl NumberError {
    /// The same error in a text with this many bytes before the digits.
    pub(crate) const fn moved(self, by: usize) -> Self {
        match self {
            Self::Empty(at) => Self::Empty(at + by),
            Self::InvalidDigit(at) => Self::InvalidDigit(at + by),
            Self::Overflow(at) => Self::Overflow(at + by),
        }
    }
}

impl fmt::Display for DurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Overflow => "Overflow",
            Self::Underflow => "Underflow",
        })
    }
}

impl fmt::Display for HifitimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidGregorianDate => f.write_str("InvalidGregorianDate"),
            Self::Parse { source, details } => write!(f, "{source}, {details}"),
            Self::SystemTimeError => f.write_str("epoch initialization from system time failed"),
            Self::Duration { source } => write!(f, "epoch computation failed because {source}"),
        }
    }
}

impl fmt::Display for ParsingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ParseIntError { .. } => "ParseIntError",
            Self::NothingToParse => "NothingToParse",
            Self::ValueError => "ValueError",
            Self::TimeSystem => "TimeSystem",
            Self::ISO8601 => "ISO8601",
            Self::Lexical { .. } => "Lexical",
            Self::UnknownFormat => "UnknownFormat",
            Self::UnknownOrMissingUnit => "UnknownOrMissingUnit",
            Self::UnsupportedTimeSystem => "UnsupportedTimeSystem",
            Self::UnknownWeekday => "UnknownWeekday",
            Self::UnknownMonthName => "UnknownMonthName",
            Self::UnknownToken { .. } => "UnknownToken",
            Self::UnexpectedCharacter { .. } => "UnexpectedCharacter",
            Self::WeekdayMismatch { .. } => "WeekdayMismatch",
            Self::InvalidTimezone => "InvalidTimezone",
            #[cfg(feature = "std")]
            Self::InOut { .. } => "InOut",
        })
    }
}

impl core::error::Error for DurationError {}
impl core::error::Error for ParsingError {}
impl core::error::Error for HifitimeError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Parse { source, .. } => Some(source),
            Self::Duration { source } => Some(source),
            Self::InvalidGregorianDate | Self::SystemTimeError => None,
        }
    }
}
