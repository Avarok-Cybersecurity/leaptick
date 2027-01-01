//! `FromStr` of an epoch: the common form first, every other one in `gregorian.rs`.
use core::str::FromStr;

use super::gregorian;
use crate::efmt::Format;
use crate::{Duration, Epoch, HifitimeError, ParsingError, TimeScale};

pub(super) const fn fail(source: ParsingError, details: &'static str) -> HifitimeError {
    HifitimeError::Parse { source, details }
}

impl FromStr for Epoch {
    type Err = HifitimeError;

    /// Reads a date and time such as `2024-02-29T12:30:00.5 TAI`, or a count with its scale:
    /// `JD 2460370.5 UTC`, `MJD 60369 GPS`, `SEC 0.5 TAI`. Without a scale it is UTC. The time of
    /// day, its seconds and an offset such as `+01:00` can be left out.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if let Some(epoch) = usual_form(text.as_bytes()) {
            return Ok(epoch);
        }
        let text = text.trim();
        if text.len() < 7 {
            return Err(fail(ParsingError::UnknownFormat, "less than 7 characters"));
        }
        for (prefix, make) in COUNTS {
            if text.starts_with(prefix) {
                return count(text, prefix.len(), make);
            }
        }
        gregorian::read(text)
    }
}

impl Epoch {
    /// Reads a date and time such as `2024-02-29T12:30:00.5 TAI`. Without a scale it is UTC.
    ///
    /// # Errors
    /// If the text has another form, or if there is no such date.
    pub fn from_gregorian_str(s_in: &str) -> Result<Self, HifitimeError> {
        match usual_form(s_in.as_bytes()) {
            Some(epoch) => Ok(epoch),
            None => gregorian::read(s_in.trim()),
        }
    }
}

impl Epoch {
    /// Reads a text in a [`Format`]: see [`Format::parse`].
    ///
    /// # Errors
    /// If the text has another form, or if there is no such date.
    pub fn from_str_with_format(s_in: &str, format: Format) -> Result<Self, HifitimeError> {
        format.parse(s_in)
    }

    /// Reads a text in the format that `format_str` describes, such as `%d %B %Y`.
    ///
    /// # Errors
    /// If the description is not valid, or the text does not follow it.
    pub fn from_format_str(s_in: &str, format_str: &str) -> Result<Self, HifitimeError> {
        let format: Format =
            format_str.parse().map_err(|source| fail(source, "when using format string"))?;
        format.parse(s_in)
    }
}

/// Two digits, or a number too large for a year even in its last two places.
#[inline]
fn two(text: &[u8], at: usize) -> u32 {
    let (high, low) = (text[at].wrapping_sub(b'0'), text[at + 1].wrapping_sub(b'0'));
    if high > 9 || low > 9 {
        return 10_000;
    }
    u32::from(high) * 10 + u32::from(low)
}

/// `yyyy-mm-ddThh:mm:ss`, then maybe a fraction, then `Z`, a space and a scale, `+hh:mm` or
/// nothing. `None` for everything else, valid or not.
#[inline]
fn usual_form(text: &[u8]) -> Option<Epoch> {
    let (head, mut tail) = text.split_at_checked(19)?;
    let separated = head[4] == b'-'
        && head[7] == b'-'
        && (head[10] == b'T' || head[10] == b' ')
        && head[13] == b':'
        && head[16] == b':';
    let year = two(head, 0) * 100 + two(head, 2);
    let [month, day, hour, minute, second] = [5, 8, 11, 14, 17].map(|at| two(head, at));
    if !separated || year > 9_999 || month > 12 || day > 31 || hour > 23 || minute > 59 {
        return None;
    }
    if second > 60 {
        return None;
    }
    let mut nanoseconds = 0;
    if let [b'.', fraction @ ..] = tail {
        let digits = fraction.iter().take_while(|byte| byte.is_ascii_digit()).count();
        if digits == 0 {
            return None;
        }
        // Nine places: what is missing is zero, and what comes after them is cut off.
        for byte in fraction[..digits].iter().copied().chain([b'0'; 8]).take(9) {
            nanoseconds = nanoseconds * 10 + u32::from(byte - b'0');
        }
        tail = &fraction[digits..];
    }
    let mut offset = Duration::ZERO;
    let scale = match tail {
        [] | [b'Z'] | b" UTC" => TimeScale::UTC,
        [b' ', name @ ..] => TimeScale::of_bytes(name)?,
        [sign @ (b'+' | b'-'), _, _, b':', _, _] => {
            let (hours, minutes) = (two(tail, 1), two(tail, 4));
            if hours > 23 || minutes > 59 {
                return None;
            }
            let size = i64::from(hours * 60 + minutes) * 60_000_000_000;
            offset = Duration::from_truncated_nanoseconds(if *sign == b'+' { -size } else { size });
            TimeScale::UTC
        }
        _ => return None,
    };
    let epoch = Epoch::maybe_from_gregorian(
        year as i32,
        month as u8,
        day as u8,
        hour as u8,
        minute as u8,
        second as u8,
        nanoseconds,
        scale,
    )
    .ok()?;
    Some(if offset == Duration::ZERO { epoch } else { epoch + offset })
}

type Make = fn(f64, TimeScale) -> Result<Epoch, HifitimeError>;

const COUNTS: [(&str, Make); 3] = [("JD", julian), ("MJD", modified_julian), ("SEC", seconds)];

fn seconds(value: f64, scale: TimeScale) -> Result<Epoch, HifitimeError> {
    Ok(Epoch::from_duration(Duration::from_seconds(value), scale))
}

fn modified_julian(days: f64, scale: TimeScale) -> Result<Epoch, HifitimeError> {
    use TimeScale::{BDT, GPST, GST, IRNSST, TAI, UTC};
    match scale {
        TAI | UTC | GPST | GST | BDT | IRNSST => Ok(Epoch::from_mjd_in_time_scale(days, scale)),
        _ => Err(fail(ParsingError::UnsupportedTimeSystem, "for Modified Julian Date")),
    }
}

fn julian(days: f64, scale: TimeScale) -> Result<Epoch, HifitimeError> {
    match scale {
        TimeScale::TAI | TimeScale::UTC => Ok(Epoch::from_jde_in_time_scale(days, scale)),
        TimeScale::ET | TimeScale::TDB => Ok(Epoch::from_jde_et(days)),
        _ => Err(fail(ParsingError::UnsupportedTimeSystem, "for Julian Date")),
    }
}

/// A count: the scale is its last three bytes, and the number ends where hifitime ends it.
fn count(text: &str, prefix: usize, make: Make) -> Result<Epoch, HifitimeError> {
    const BOUNDARY: &str = "invalid character boundary";
    let scale = text
        .get(text.len() - 3..)
        .ok_or_else(|| fail(ParsingError::UnknownFormat, BOUNDARY))?
        .parse()
        .map_err(|_| fail(ParsingError::TimeSystem, "parsing from string"))?;
    let end = text.len()
        - match scale {
            TimeScale::GPST => 4,
            TimeScale::IRNSST => 6,
            _ => 3,
        };
    if !text.is_char_boundary(end) {
        let details = "invalid character boundary for numeric portion";
        return Err(fail(ParsingError::UnknownFormat, details));
    }
    // The scale can leave no room for a number, as in `SEC1IRN`, and the number can be `inf`:
    // hifitime panics for both.
    let value = text
        .get(prefix..end)
        .and_then(|number| number.trim().parse().ok())
        .ok_or_else(|| fail(ParsingError::ValueError, "parsing as JD, MJD, or SEC"))?;
    if !f64::is_finite(value) {
        // An unsupported scale is reported first.
        make(0.0, scale)?;
        return Err(fail(ParsingError::ValueError, "parsing as JD, MJD, or SEC"));
    }
    make(value, scale)
}
