//! Dates in every form that hifitime accepts, and the error it gives for every other.
use super::read::fail;
use crate::errors::NumberError;
use crate::{Duration, Epoch, HifitimeError, ParsingError, TimeScale, Unit};

/// What the next number is.
#[derive(Clone, Copy, PartialEq)]
enum Field {
    Year,
    Month,
    Day,
    Hour,
    Minute,
    Second,
    Subsecond,
    OffsetHours,
    OffsetMinutes,
    /// Not a number: the rest is the name of the time scale.
    Scale,
}

/// The largest value of a field, the error if something else follows it, and the one if it is too
/// large.
struct Rule {
    largest: u32,
    misplaced: &'static str,
    too_large: &'static str,
}

impl Field {
    const fn rule(self) -> Rule {
        let (largest, misplaced, too_large) = match self {
            Self::Year => (u32::MAX, "invalid year", ""),
            Self::Month => (13, "invalid month", "invalid month"),
            Self::Day => (31, "invalid day", "invalid day"),
            Self::Hour => (23, "invalid hour", "invalid hour"),
            Self::Minute => (59, "invalid minutes", "invalid minutes"),
            Self::Second => (60, "invalid seconds", "invalid seconds"),
            Self::Subsecond => (u32::MAX, "invalid subseconds", ""),
            Self::OffsetHours => (23, "invalid hours offset", "invalid hour"),
            Self::OffsetMinutes => (59, "invalid minutes offset", "invalid minutes"),
            Self::Scale => (0, "", ""),
        };
        Rule { largest, misplaced, too_large }
    }

    const fn after(self, separator: char) -> Option<Self> {
        Some(match (self, separator) {
            (Self::Year, '-') => Self::Month,
            (Self::Month, '-') => Self::Day,
            (Self::Day, 'T' | ' ') => Self::Hour,
            (Self::Hour, ':') => Self::Minute,
            (Self::Minute, ':') => Self::Second,
            (Self::Second, '.') => Self::Subsecond,
            (Self::Second | Self::Subsecond | Self::OffsetMinutes, 'Z' | ' ') => Self::Scale,
            (Self::Second | Self::Subsecond, '+' | '-') => Self::OffsetHours,
            (Self::OffsetHours, ':') => Self::OffsetMinutes,
            _ => return None,
        })
    }
}

/// A whole number of ASCII digits that fits an `i32`.
pub(super) fn whole_number(text: &str) -> Result<u32, NumberError> {
    if text.is_empty() {
        return Err(NumberError::Empty(0));
    }
    let mut value: u32 = 0;
    for (position, byte) in text.bytes().enumerate() {
        if !byte.is_ascii_digit() {
            return Err(NumberError::InvalidDigit(position));
        }
        value = value
            .checked_mul(10)
            .and_then(|value| value.checked_add(u32::from(byte - b'0')))
            .filter(|value| *value <= i32::MAX as u32)
            .ok_or(NumberError::Overflow(position))?;
    }
    Ok(value)
}

/// A whole number with an optional sign.
pub(super) fn signed_number(text: &str) -> Result<i32, NumberError> {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    let signs = text.len() - digits.len();
    let value = whole_number(digits).map_err(|error| error.moved(signs))? as i32;
    Ok(if text.starts_with('-') { -value } else { value })
}

/// The digits after the point as nanoseconds; those after the ninth are cut off.
pub(super) fn nanoseconds(text: &str) -> Result<u32, NumberError> {
    let all_digits = text.bytes().all(|byte| byte.is_ascii_digit());
    let text = if all_digits { &text[..text.len().min(9)] } else { text };
    let value = whole_number(text)?;
    Ok(value * 10_u32.pow(9_usize.saturating_sub(text.len()) as u32))
}

/// Reads a text without blanks around it.
pub(super) fn read(text: &str) -> Result<Epoch, HifitimeError> {
    let mut values = [0; 9];
    let mut field = Field::Year;
    let mut start = 0;
    let mut scale = TimeScale::UTC;
    let mut offset_sign = 1;
    for (at, character) in text.char_indices() {
        let last = at + 1 == text.len();
        let numeric = character.is_numeric();
        if numeric && !last {
            continue;
        }
        if field == Field::Scale {
            if !last {
                let details = "parsing as Gregorian date with time scale";
                scale = text[at..].parse().map_err(|source| fail(source, details))?;
            }
            break;
        }
        let rule = field.rule();
        let next = if numeric {
            field
        } else {
            field
                .after(character)
                .ok_or_else(|| fail(ParsingError::UnknownFormat, rule.misplaced))?
        };
        let digits = if numeric { &text[start..] } else { &text[start..at] };
        let value =
            if field == Field::Subsecond { nanoseconds(digits) } else { whole_number(digits) }
                .map_err(|err| fail(ParsingError::Lexical { err }, "parsing as Gregorian"))?;
        if value > rule.largest {
            return Err(fail(ParsingError::ValueError, rule.too_large));
        }
        values[field as usize] = value;
        if next == Field::OffsetHours && character == '-' {
            offset_sign = -1;
        }
        field = next;
        start = at + character.len_utf8();
    }
    let [year, month, day, hour, minute, second, nanoseconds, offset_hours, offset_minutes] =
        values;
    let epoch = Epoch::maybe_from_gregorian(
        year as i32,
        month as u8,
        day as u8,
        hour as u8,
        minute as u8,
        second as u8,
        nanoseconds,
        scale,
    )?;
    let offset: Duration =
        Unit::Minute * (offset_sign * i64::from(offset_hours * 60 + offset_minutes));
    Ok(epoch - offset)
}
