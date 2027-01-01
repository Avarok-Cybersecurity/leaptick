use core::fmt;
use core::str::FromStr;

use super::TimeScale;
use crate::ParsingError;

impl TimeScale {
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::TAI => "TAI",
            Self::TT => "TT",
            Self::ET => "ET",
            Self::TDB => "TDB",
            Self::UTC => "UTC",
            Self::GPST => "GPST",
            Self::GST => "GST",
            Self::BDT => "BDT",
            Self::QZSST => "QZSST",
            Self::IRNSST => "IRNSST",
            Self::TCG => "TCG",
            Self::TCB => "TCB",
            Self::TL => "TL",
            Self::TCL => "TCL",
        }
    }
}

impl fmt::Display for TimeScale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl fmt::LowerHex for TimeScale {
    /// The name that RINEX uses: the one of the satellite system where there is one.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::GPST => "GPS",
            Self::GST => "GAL",
            Self::BDT => "BDS",
            Self::QZSST => "QZSS",
            Self::IRNSST => "IRN",
            other => other.name(),
        })
    }
}

impl FromStr for TimeScale {
    type Err = ParsingError;

    /// Reads the names that `Display` and `LowerHex` write, in capital letters.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::of_bytes(text.trim().as_bytes()).ok_or(ParsingError::TimeSystem)
    }
}

impl TimeScale {
    #[inline]
    pub(crate) const fn of_bytes(text: &[u8]) -> Option<Self> {
        Some(match text {
            b"UTC" => Self::UTC,
            b"TAI" => Self::TAI,
            b"TT" => Self::TT,
            b"ET" => Self::ET,
            b"TDB" => Self::TDB,
            b"GPST" | b"GPS" => Self::GPST,
            b"GST" | b"GAL" => Self::GST,
            b"BDT" | b"BDS" => Self::BDT,
            b"QZSST" | b"QZSS" => Self::QZSST,
            b"IRNSST" | b"IRNSS" | b"IRN" => Self::IRNSST,
            b"TCG" => Self::TCG,
            b"TCB" => Self::TCB,
            b"TL" => Self::TL,
            b"TCL" => Self::TCL,
            _ => return None,
        })
    }
}
