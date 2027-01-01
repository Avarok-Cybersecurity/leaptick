use core::fmt;
#[cfg(feature = "std")]
use std::string::{String, ToString};

use crate::buffer::Buffer;
use crate::calendar::Gregorian;
use crate::{Epoch, TimeScale};

/// The longest: `-3274873-12-31T23:59:59.999999999 IRNSST`.
type Line = Buffer<48>;

/// `2000-01-01T12:00:00`
#[inline]
fn date_and_time(out: &mut Line, date: Gregorian) {
    let (year, month, day, hour, minute, second, _) = date;
    out.year(year);
    for (separator, part) in
        [(b'-', month), (b'-', day), (b'T', hour), (b':', minute), (b':', second)]
    {
        out.byte(separator);
        out.two(part.into());
    }
}

impl Epoch {
    /// `2000-01-01T12:00:00`, with nine more digits if there is a part of a second.
    #[inline]
    fn line(&self, scale: TimeScale) -> Line {
        let mut out = Line::new();
        let date = self.to_gregorian(scale);
        date_and_time(&mut out, date);
        if date.6 != 0 {
            out.byte(b'.');
            out.nine(date.6);
        }
        out
    }

    #[inline]
    fn line_with_scale(&self, scale: TimeScale) -> Line {
        let mut out = self.line(scale);
        out.byte(b' ');
        out.text(scale.name());
        out
    }

    /// The date and time in this scale, such as `2000-01-01T12:00:00 TT`.
    #[cfg(feature = "std")]
    pub fn to_gregorian_str(&self, time_scale: TimeScale) -> String {
        self.line_with_scale(time_scale).as_str().to_string()
    }

    /// The date and time in UTC as RFC 3339 has it, such as `2000-01-01T11:58:55.816+00:00`.
    #[cfg(feature = "std")]
    pub fn to_rfc3339(&self) -> String {
        let mut out = self.line(TimeScale::UTC);
        out.text("+00:00");
        out.as_str().to_string()
    }

    /// The first 26 characters of the date and time in its own scale: microseconds, cut off. The
    /// scale is not shown.
    #[cfg(feature = "std")]
    pub fn to_isoformat(&self) -> String {
        let mut out = Line::new();
        let date = self.to_gregorian(self.time_scale);
        date_and_time(&mut out, date);
        out.byte(b'.');
        out.nine(date.6);
        out.as_str()[..26].to_string()
    }
}

macro_rules! in_scale {
    ($($trait:ident |$epoch:ident| $scale:expr, $text:literal;)*) => {$(
        impl fmt::$trait for Epoch {
            #[doc = concat!("The date and time in ", $text, ". Width and precision are ignored.")]
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                let $epoch = self;
                self.line_with_scale($scale).write(f)
            }
        }
    )*};
}

in_scale! {
    Display |epoch| epoch.time_scale, "its own scale";
    Debug |_epoch| TimeScale::UTC, "UTC";
    LowerHex |_epoch| TimeScale::TAI, "TAI";
    UpperHex |_epoch| TimeScale::TT, "TT";
    LowerExp |_epoch| TimeScale::TDB, "TDB";
    UpperExp |_epoch| TimeScale::ET, "ET";
}

impl fmt::Octal for Epoch {
    /// Nanoseconds of GPS time.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_gpst_duration().total_nanoseconds())
    }
}

impl fmt::Pointer for Epoch {
    /// Seconds of UNIX time.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_unix_seconds())
    }
}
