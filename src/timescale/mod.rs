//! [`TimeScale`]: the clocks an epoch can be counted on.
use crate::{Duration, Epoch};

mod convert;
mod periodic;
mod text;
pub(crate) use convert::J2000;

/// A time scale: a clock with its own zero, and for some its own rate.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TimeScale {
    /// International Atomic Time, the default.
    #[default]
    TAI,
    /// Terrestrial Time: TAI + 32.184 s.
    TT,
    /// Ephemeris Time as the SPICE toolkit computes it, from the constants of its leap second
    /// kernel.
    ET,
    /// Barycentric Dynamical Time, with the periodic term as the Navipedia of ESA gives it.
    TDB,
    /// Coordinated Universal Time.
    UTC,
    /// GPS time, from 1980-01-06.
    GPST,
    /// Galileo System Time, from 1999-08-22.
    GST,
    /// BeiDou Time, from 2006-01-01.
    BDT,
    /// The time of the Quasi-Zenith Satellite System, equal to GPS time here.
    QZSST,
    /// The time of NavIC (IRNSS), equal to Galileo System Time here.
    IRNSST,
    /// Geocentric Coordinate Time.
    TCG,
    /// Barycentric Coordinate Time.
    TCB,
    /// Lunar Time with no drift against TT (experimental).
    TL,
    /// Mean Lunar Coordinate Time: only the constant rate against TT (experimental).
    TCL,
}

impl TimeScale {
    /// Every scale, where its index is its number: `u8::from(scale)`.
    const NUMBERED: [Self; 14] = [
        Self::TAI,
        Self::TT,
        Self::ET,
        Self::TDB,
        Self::UTC,
        Self::GPST,
        Self::GST,
        Self::BDT,
        Self::QZSST,
        Self::TCG,
        Self::TCB,
        Self::TL,
        Self::TCL,
        Self::IRNSST,
    ];

    /// Whether this is the time of a satellite navigation system.
    pub const fn is_gnss(&self) -> bool {
        matches!(self, Self::GPST | Self::GST | Self::BDT | Self::QZSST | Self::IRNSST)
    }

    /// Whether the scale is defined by a rate against TT: TCG, TCB, TL and TCL.
    pub const fn is_relativistic(&self) -> bool {
        matches!(self, Self::TCG | Self::TCB | Self::TL | Self::TCL)
    }

    /// Whether the scale has leap seconds. Only UTC has.
    pub const fn uses_leap_seconds(&self) -> bool {
        matches!(self, Self::UTC)
    }

    /// The zero of this scale, in this scale.
    pub const fn reference_epoch(self) -> Epoch {
        Epoch { duration: Duration::ZERO, time_scale: self }
    }

    /// The nominal zero of this scale, in TAI.
    pub const fn reference_epoch_tai(self) -> Epoch {
        Epoch { duration: self.zero_tai(), time_scale: Self::TAI }
    }

    const fn zero_tai(self) -> Duration {
        Duration::from_truncated_nanoseconds(match self {
            Self::TAI | Self::TT | Self::UTC => 0,
            Self::ET | Self::TDB => 3_155_716_800_000_000_000,
            Self::GPST | Self::QZSST => 2_524_953_619_000_000_000,
            Self::GST | Self::IRNSST => 3_144_268_819_000_000_000,
            Self::BDT => 3_345_062_433_000_000_000,
            Self::TCG | Self::TL | Self::TCL => 2_429_913_632_184_000_000,
            Self::TCB => 2_429_913_632_184_065_500,
        })
    }

    /// What the calendar shows at the zero of this scale, counted from 1900-01-01T00:00:00.
    pub(crate) const fn calendar_offset(self) -> Duration {
        Duration::from_truncated_nanoseconds(match self {
            Self::TAI | Self::TT | Self::UTC => 0,
            Self::ET | Self::TDB => 3_155_716_800_000_000_000,
            Self::GPST | Self::QZSST => 2_524_953_600_000_000_000,
            Self::GST | Self::IRNSST => 3_144_268_800_000_000_000,
            Self::BDT => 3_345_062_400_000_000_000,
            Self::TCG => 2_429_913_632_184_000_000,
            Self::TCB => 2_429_913_632_184_065_500,
            Self::TL | Self::TCL => 2_429_913_600_184_000_000,
        })
    }
}

impl From<TimeScale> for u8 {
    fn from(scale: TimeScale) -> Self {
        match scale {
            TimeScale::TAI => 0,
            TimeScale::TT => 1,
            TimeScale::ET => 2,
            TimeScale::TDB => 3,
            TimeScale::UTC => 4,
            TimeScale::GPST => 5,
            TimeScale::GST => 6,
            TimeScale::BDT => 7,
            TimeScale::QZSST => 8,
            TimeScale::TCG => 9,
            TimeScale::TCB => 10,
            TimeScale::TL => 11,
            TimeScale::TCL => 12,
            TimeScale::IRNSST => 13,
        }
    }
}

impl From<u8> for TimeScale {
    /// The inverse of `u8::from(scale)`; any other number is [`TimeScale::TAI`].
    fn from(number: u8) -> Self {
        Self::NUMBERED.get(usize::from(number)).copied().unwrap_or_default()
    }
}
