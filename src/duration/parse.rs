//! `FromStr`: a clock offset such as `-05:30`, or pairs of a number and a unit.
use core::str::FromStr;

use super::Duration;
use crate::errors::{HifitimeError, ParsingError};
use crate::Unit;

impl FromStr for Duration {
    type Err = HifitimeError;

    /// Reads `1 day 2 h 3.5 min` (units by their first letters, each at most once: a later one
    /// replaces an earlier one) and the offsets `+hh`, `+hhmm`, `+hh:mm`, `+hhmmss`, `+hh:mm:ss`.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.trim();
        let first = *text
            .as_bytes()
            .first()
            .ok_or_else(|| fail(ParsingError::NothingToParse, "input string is empty"))?;
        if first == b'+' || first == b'-' {
            if let Some(offset) = clock_offset(text) {
                return Ok(offset);
            }
        }
        match text.strip_prefix('-') {
            Some("") => Ok(Self::ZERO),
            Some(rest) => pairs(-1, rest),
            None => pairs(1, text),
        }
    }
}

const fn fail(source: ParsingError, details: &'static str) -> HifitimeError {
    HifitimeError::Parse { source, details }
}

/// Where the hours, minutes and seconds are, by the length of the text with its sign.
fn clock_offset(text: &str) -> Option<Duration> {
    let fields: &[(usize, usize)] = match text.len() {
        3 | 4 => &[(1, 3)],
        5 => &[(1, 3), (3, 5)],
        6 => &[(1, 3), (4, 6)],
        7 => &[(1, 3), (3, 5), (5, 7)],
        9 => &[(1, 3), (4, 6), (7, 9)],
        _ => return None,
    };
    let mut seconds = 0;
    for (index, (start, end)) in fields.iter().enumerate() {
        let Some(field) = text.get(*start..*end) else {
            // A field that cuts through a character ends the reading, unless it is the hours.
            if index == 0 {
                return None;
            }
            break;
        };
        seconds += i64::from(field.parse::<i32>().ok()?) * [3_600, 60, 1][index];
    }
    let sign = if text.starts_with('-') { -1 } else { 1 };
    Some(Unit::Second * (sign * seconds))
}

fn pairs(sign: i8, text: &str) -> Result<Duration, HifitimeError> {
    const NO_UNIT: HifitimeError =
        fail(ParsingError::UnknownOrMissingUnit, "expect a unit after a numeric");
    let mut slots = [0.0; 7];
    let mut rest = text;
    let mut first = true;
    loop {
        let Some((number, after)) = rest.split_once(' ') else {
            if rest.is_empty() {
                return Ok(Duration::from_slots(sign, slots));
            }
            return Err(fail(
                ParsingError::UnknownOrMissingUnit,
                "expect a unit after the last numeric",
            ));
        };
        if number.is_empty() {
            if first {
                return Err(NO_UNIT);
            }
            rest = after;
            continue;
        }
        first = false;
        let value = number_of(number).ok_or_else(|| {
            fail(ParsingError::ValueError, "could not parse what precedes the space")
        })?;
        let (unit, after) = after.split_once(' ').unwrap_or((after, ""));
        let slot = slot_of(unit)
            .ok_or_else(|| fail(ParsingError::UnknownOrMissingUnit, "unknown unit"))?;
        slots[slot] = value;
        rest = after;
    }
}

fn number_of(text: &str) -> Option<f64> {
    let bytes = text.as_bytes();
    if bytes.len() <= 15 && bytes.iter().all(u8::is_ascii_digit) {
        let whole = bytes.iter().fold(0, |value: i64, digit| value * 10 + i64::from(digit - b'0'));
        return Some(whole as f64);
    }
    // hifitime panics later for a number that is not finite.
    text.parse().ok().filter(|value: &f64| value.is_finite())
}

/// The position of the unit in [`Duration::decompose`], without the sign.
fn slot_of(unit: &str) -> Option<usize> {
    const PREFIXES: [(&str, usize); 11] = [
        ("d", 0),
        ("h", 1),
        ("min", 2),
        ("s", 3),
        ("ms", 4),
        ("millisecond", 4),
        ("us", 5),
        ("μs", 5),
        ("microsecond", 5),
        ("ns", 6),
        ("nanosecond", 6),
    ];
    PREFIXES.iter().find(|(prefix, _)| unit.starts_with(prefix)).map(|(_, slot)| *slot)
}
