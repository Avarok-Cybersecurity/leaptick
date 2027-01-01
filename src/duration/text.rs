//! `Display` and `LowerExp`.
use core::fmt;

use super::{float::magnitude, Duration};
use crate::buffer::Buffer;

impl fmt::Display for Duration {
    /// The parts that are not zero, such as `-1 day 2 h 3 min 4 s 5 ms 6 μs 7 ns`. Width and the
    /// other flags have no effect.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if *self == Self::ZERO {
            return f.write_str("0 ns");
        }
        let mut out = Buffer::<80>::new();
        if self.is_negative() {
            out.byte(b'-');
        }
        let (days, rest) = self.abs().days_and_rest();
        let mut separator = false;
        let mut part = |value: u64, label: &str| {
            if value != 0 {
                if separator {
                    out.byte(b' ');
                }
                separator = true;
                out.number(value);
                out.text(label);
            }
        };
        part(days, if days == 1 { " day" } else { " days" });
        let (seconds, fraction) = ((rest / 1_000_000_000) as u32, (rest % 1_000_000_000) as u32);
        if seconds != 0 {
            part((seconds / 3_600).into(), " h");
            part((seconds / 60 % 60).into(), " min");
            part((seconds % 60).into(), " s");
        }
        if fraction != 0 {
            part((fraction / 1_000_000).into(), " ms");
            part((fraction / 1_000 % 1_000).into(), " μs");
            part((fraction % 1_000).into(), " ns");
        }
        out.write(f)
    }
}

impl fmt::LowerExp for Duration {
    /// One number in the unit that suits it, with the precision and width asked for.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let seconds = self.to_seconds();
        let size = magnitude(seconds);
        let (value, label) = if size < 1e-5 {
            (seconds * 1e9, " ns")
        } else if size < 1e-2 {
            (seconds * 1e3, " ms")
        } else if size < 180.0 {
            (seconds, " s")
        } else if size < 3_600.0 {
            (seconds / 60.0, " min")
        } else if size < 86_400.0 {
            (seconds / 3_600.0, " h")
        } else {
            (seconds / 86_400.0, " days")
        };
        fmt::Display::fmt(&value, f)?;
        f.write_str(label)
    }
}
