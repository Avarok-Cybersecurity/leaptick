//! Reading an epoch with a [`Format`]. The order of the rules is that of docs/spec/05b-format-parse.md,
//! because it decides what an unusual text means.
use core::ops::Range;

use super::parts::Parts;
use super::read::fail;
use crate::efmt::format::{Format, Item, Token};
use crate::{Epoch, HifitimeError, ParsingError};

/// What the next piece of text is. The minutes of an offset have no item of their own.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Field {
    Of(Token),
    OffsetMinutes,
}

impl Field {
    const fn is_name(self) -> bool {
        use Token::{MonthName, MonthNameShort, Weekday, WeekdayShort};
        matches!(self, Self::Of(Weekday | WeekdayShort | MonthName | MonthNameShort))
    }

    const fn is_scale(self) -> bool {
        matches!(self, Self::Of(Token::Timescale))
    }

    /// Whether it is not a number.
    const fn is_word(self) -> bool {
        self.is_name() || self.is_scale()
    }

    /// The number of digits of a field that no separator ends.
    const fn width(self) -> usize {
        use Token::*;
        match self {
            Self::Of(Year) => 4,
            Self::Of(Month | Day | Hour | Minute | Second | YearShort | OffsetHours)
            | Self::OffsetMinutes => 2,
            Self::Of(DayOfYearInteger) => 3,
            Self::Of(WeekdayDecimal) => 1,
            _ => usize::MAX,
        }
    }
}

/// A piece of the text. hifitime panics if it starts after its end, which `%S%z` can lead to.
fn piece(text: &str, range: Range<usize>) -> Result<&str, HifitimeError> {
    text.get(range).ok_or_else(|| fail(ParsingError::ISO8601, "invalid character boundary"))
}

/// The character that starts there.
#[inline]
fn character(text: &str, at: usize) -> Option<char> {
    match text.as_bytes().get(at)? {
        byte @ 0..=127 => Some(char::from(*byte)),
        _ => text[at..].chars().next(),
    }
}

pub(crate) fn read(text: &str, format: &Format) -> Result<Epoch, HifitimeError> {
    let text = text.trim();
    let Some(mut item) = format.item(0) else {
        return Err(fail(ParsingError::NothingToParse, "format string contains no tokens"));
    };
    let mut parts = Parts::in_utc();
    let mut field = Field::Of(item.token);
    let mut before: &Item = item;
    let mut next = format.item(1);
    let mut following = 2;
    let mut word = field.is_word();
    let mut start = 0;
    let mut position = 0;
    while position < text.len() {
        let [first, second] = item.separators;
        // Only its width ends such a field.
        let fixed = first.is_none() && !item.optional;
        if !fixed {
            // Nothing below applies to what is inside of a field, except for the last character.
            let inside = |byte: u8| {
                (byte.is_ascii_digit() || word && byte.is_ascii_alphabetic())
                    && first != Some(char::from(byte))
            };
            let rest = &text.as_bytes()[position..text.len() - 1];
            position += rest.iter().take_while(|byte| inside(**byte)).count();
        }
        let at = position;
        let Some(found) = character(text, at) else { break };
        position += found.len_utf8();
        let last = at + 1 == text.len();
        let full = fixed && found != 'Z' && (at + 1).checked_sub(start) == Some(field.width());
        let end = if full {
            at + 1
        } else {
            let numeric = found.is_ascii_digit() || found.is_numeric();
            if numeric && !last {
                continue;
            }
            let skipped = at == start && before.separators[1].is_none_or(|other| other == found);
            if skipped && last && field.is_name() {
                break;
            }
            let leading = match field {
                Field::Of(Token::WeekdayDecimal) => !fixed,
                _ if word => first == Some(found),
                _ => true,
            };
            if skipped && !numeric && leading {
                start += 1;
                continue;
            }
            if word && !last && first != Some(found) {
                continue;
            }
            if last && field.is_scale() {
                break;
            }
            if numeric {
                text.len()
            } else {
                if found != 'Z' {
                    if first.is_some() && first != Some(found) && second != Some(found) {
                        let source = ParsingError::UnexpectedCharacter {
                            found,
                            option1: first,
                            option2: second,
                        };
                        return Err(fail(source, "when parsing from format string"));
                    }
                    if next.is_none() && !field.is_scale() {
                        break;
                    }
                }
                at
            }
        };
        if field.is_scale() {
            let unknown = |_| fail(ParsingError::TimeSystem, "when parsing from format string");
            parts.scale = text[at..].parse().map_err(unknown)?;
            break;
        }
        parts.set(field, piece(text, start..end)?)?;
        if found == 'Z' {
            break;
        }
        before = item;
        start = at + 1;
        let advanced = next.is_some();
        item = next.unwrap_or(item);
        next = format.item(following);
        following += 1;
        if field == Field::Of(Token::OffsetHours) {
            field = Field::OffsetMinutes;
            word = false;
        } else if advanced {
            field = Field::Of(item.token);
            word = field.is_word();
            if item.token == Token::OffsetHours {
                let sign = if full { at + 1 } else { at };
                start += usize::from(full);
                parts.behind |= text.as_bytes().get(sign) == Some(&b'-');
            }
        }
    }
    parts.epoch()
}
