//! Between the count on any scale and the count on TAI.
//!
//! The formulas and the order of their operations are docs/spec/10-scales.md and
//! 12-relativistic.md. Every sum stops at the limits of a `Duration`, and each of those stops is
//! visible close to them.
use super::{periodic, TimeScale};
use crate::leap_seconds::tai_minus_utc;
use crate::{Duration, ELB, NANOSECONDS_PER_CENTURY};

/// TT - TAI: 32.184 s.
const TT_OFFSET: Duration = nanos(32_184_000_000);
/// 2000-01-01T12:00:00, counted from 1900.
pub(crate) const J2000: Duration = nanos(3_155_716_800_000_000_000);
/// 1977-01-01T00:00:32.184, where TCG, TCB and TDB meet TT.
const T1977: Duration = nanos(2_429_913_632_184_000_000);
/// -TDB0: the 65.5 µs that TDB is behind TCB at that instant.
const TDB0: Duration = nanos(65_500);

/// L_G and L_B as whole fractions, and the experimental rate of TCL against TT.
const LG_RATIO: (i128, i128) = (6_969_290_134, 10_000_000_000_000_000_000);
const LB_RATIO: (i128, i128) = (1_550_519_768, 100_000_000_000_000_000);
const TCL_RATIO: (i128, i128) = (68, 100_000_000_000);
const TCL_RATE: f64 = 6.8e-10 / (1.0 + 6.8e-10);

const fn nanos(count: i64) -> Duration {
    Duration::from_truncated_nanoseconds(count)
}

/// The product with a rate, through `f64`.
fn drift(count: Duration, rate: f64) -> Duration {
    Duration::from_total_nanoseconds((count.as_f64() * rate) as i128)
}

/// The product with an exact fraction.
fn exact_drift(count: Duration, (numerator, denominator): (i128, i128)) -> Duration {
    Duration::from_total_nanoseconds(count.total_nanoseconds() * numerator / denominator)
}

impl Duration {
    /// The nanoseconds, rounded once.
    fn as_f64(self) -> f64 {
        match self.to_parts() {
            (centuries @ -2..=1, nanoseconds) => {
                (i64::from(centuries) * NANOSECONDS_PER_CENTURY as i64 + nanoseconds as i64) as f64
            }
            _ => self.total_nanoseconds() as f64,
        }
    }
}

impl TimeScale {
    /// From a count on this scale to the count on TAI.
    #[inline]
    pub(crate) fn to_tai(self, count: Duration) -> Duration {
        match self {
            Self::TAI => count,
            Self::UTC => count + tai_minus_utc(count),
            Self::GPST | Self::QZSST | Self::GST | Self::IRNSST | Self::BDT => {
                count + self.zero_tai()
            }
            Self::TT => count - TT_OFFSET,
            _ => self.curved_to_tai(count),
        }
    }

    /// From a count on TAI to the count on this scale.
    #[inline]
    pub(crate) fn of_tai(self, tai: Duration) -> Duration {
        match self {
            Self::TAI => tai,
            Self::UTC => tai - tai_minus_utc(tai),
            Self::GPST | Self::QZSST | Self::GST | Self::IRNSST | Self::BDT => {
                tai - self.zero_tai()
            }
            Self::TT => tai + TT_OFFSET,
            _ => self.curved_of_tai(tai),
        }
    }

    fn curved_to_tai(self, count: Duration) -> Duration {
        match self {
            Self::ET => count - periodic::et_minus_tai(count.to_seconds()) + J2000,
            Self::TDB => count - periodic::tdb_minus_tt(count.to_seconds()) - TT_OFFSET + J2000,
            Self::TCG => count - exact_drift(count, LG_RATIO) + T1977 - TT_OFFSET,
            Self::TCB => {
                let tcb = count - TDB0;
                let tdb = tcb - exact_drift(tcb, LB_RATIO) + TDB0;
                let since_2000 = tdb - (J2000 - T1977);
                tdb - periodic::tdb_minus_tt(since_2000.to_seconds()) - TT_OFFSET + T1977
            }
            Self::TCL => count - drift(count, TCL_RATE) + T1977 - TT_OFFSET,
            Self::TL => Self::TCL.curved_to_tai(count + exact_drift(count, TCL_RATIO)),
            _ => self.to_tai(count),
        }
    }

    fn curved_of_tai(self, tai: Duration) -> Duration {
        match self {
            Self::ET => tai + periodic::et_minus_tai_at((tai - J2000).to_seconds()) - J2000,
            Self::TDB => tdb_since_1900(tai) - J2000,
            Self::TCG => {
                let tt = tai + TT_OFFSET;
                tt + drift(tt - T1977, crate::LG / (1.0 - crate::LG)) - T1977
            }
            Self::TCB => {
                let tdb = tdb_since_1900(tai) - (T1977 + TDB0);
                tdb + drift(tdb + TDB0, ELB) + TDB0
            }
            Self::TCL => {
                let tt = tai + TT_OFFSET - T1977;
                tt + exact_drift(tt, TCL_RATIO)
            }
            Self::TL => {
                let tcl = Self::TCL.curved_of_tai(tai);
                tcl - drift(tcl, TCL_RATE)
            }
            _ => self.of_tai(tai),
        }
    }
}

fn tdb_since_1900(tai: Duration) -> Duration {
    tai + periodic::tdb_minus_tt_at((tai - J2000).to_seconds()) + TT_OFFSET
}
