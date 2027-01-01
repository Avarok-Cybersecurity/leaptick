//! Well known formats.
use super::format::{Format, Token};

const DATE: Format = Format::EMPTY.then(Token::Year, "-").then(Token::Month, "-");
const TO_SECOND: Format = DATE
    .then(Token::Day, "T")
    .then(Token::Hour, ":")
    .then(Token::Minute, ":")
    .then(Token::Second, ".");

/// `%Y-%m-%dT%H:%M:%S.%f %T`
pub const ISO8601: Format = TO_SECOND.then(Token::Subsecond, " ").then(Token::Timescale, "");
/// `%Y-%m-%dT%H:%M:%S.%f? %T?`: a part of a second of zero, and UTC, are left out.
pub const ISO8601_FLEX: Format = TO_SECOND.then(Token::Subsecond, "? ").then(Token::Timescale, "?");
/// `%Y-%m-%dT%H:%M:%S.%f`
pub const ISO8601_STD: Format = TO_SECOND.then(Token::Subsecond, " ");
/// `%Y-%m-%d`
pub const ISO8601_DATE: Format = DATE.then(Token::Day, "");
/// `%Y-%j`
pub const ISO8601_ORDINAL: Format =
    Format::EMPTY.then(Token::Year, "-").then(Token::DayOfYearInteger, "");
/// `%Y-%m-%dT%H:%M:%S.%f%z`
pub const RFC3339: Format = TO_SECOND.then(Token::Subsecond, "").then(Token::OffsetHours, "");
/// `%Y-%m-%dT%H:%M:%S.%f?%z`: a part of a second of zero is left out.
pub const RFC3339_FLEX: Format = TO_SECOND.then(Token::Subsecond, "?").then(Token::OffsetHours, "");
/// `%a, %d %b %Y %H:%M:%S`
pub const RFC2822: Format = mail(Token::WeekdayShort, Token::MonthNameShort);
/// `%A, %d %B %Y %H:%M:%S`
pub const RFC2822_LONG: Format = mail(Token::Weekday, Token::MonthName);

const fn mail(weekday: Token, month: Token) -> Format {
    Format::EMPTY
        .then(weekday, ", ")
        .then(Token::Day, " ")
        .then(month, " ")
        .then(Token::Year, " ")
        .then(Token::Hour, ":")
        .then(Token::Minute, ":")
        .then(Token::Second, "")
}
