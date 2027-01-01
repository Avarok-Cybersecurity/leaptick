//! The periodic terms of ET and TDB: the sine of the Earth's anomaly on its orbit.
//!
//! hifitime evaluates each term three or four times, as a fixed point iteration. The passes before
//! the last one only move the argument by a term that is known well enough after one of them, so
//! one evaluation stands for all of them here, and the last one reuses its reduction of the angle.
use crate::sine::Reduced;
use crate::{Duration, NAIF_EB, NAIF_K, NAIF_M0, NAIF_M1};

/// offset + size * sin(anomaly + eccentricity * sin(anomaly)), anomaly = start + rate * seconds.
struct Term {
    start: f64,
    rate: f64,
    eccentricity: f64,
    size: f64,
}

/// The constants of the NAIF leap second kernel.
const ET: Term = Term { start: NAIF_M0, rate: NAIF_M1, eccentricity: NAIF_EB, size: NAIF_K };
/// The constants of the Navipedia article, in radians and seconds; `rate` is the value hifitime
/// computes with (docs/spec/15 compares it with the published one).
const TDB: Term = Term {
    start: f64::from_bits(0x4018_F5CD_3F42_4640),
    rate: f64::from_bits(0x3E8A_B8B6_F8C6_4266),
    eccentricity: 0.0167,
    size: 0.001658,
};

impl Term {
    #[inline]
    fn anomaly(&self, seconds: f64) -> f64 {
        self.start + self.rate * seconds
    }

    /// The term at `anomaly`, given the reduction of an angle that is `step` smaller.
    #[inline]
    fn value(&self, anomaly: f64, reduced: Reduced, step: f64) -> f64 {
        let eccentric = anomaly + self.eccentricity * reduced.sin_plus(step);
        self.size * reduced.sin_plus(step + (eccentric - anomaly))
    }

    #[inline]
    fn at(&self, seconds: f64) -> f64 {
        let anomaly = self.anomaly(seconds);
        self.value(anomaly, Reduced::new(anomaly), 0.0)
    }

    /// The term at `next(first)`, where `first` is the term at `seconds`.
    #[inline]
    fn then_at(&self, seconds: f64, next: impl Fn(f64) -> f64) -> f64 {
        let anomaly = self.anomaly(seconds);
        let reduced = Reduced::new(anomaly);
        let moved = self.anomaly(next(self.value(anomaly, reduced, 0.0)));
        self.value(moved, reduced, moved - anomaly)
    }
}

/// A difference of less than a minute, cut to whole nanoseconds.
#[inline]
fn short(seconds: f64) -> Duration {
    Duration::from_truncated_nanoseconds((seconds * 1e9) as i64)
}

/// ET - TAI at a time given in ET seconds since J2000.
pub(super) fn et_minus_tai(et: f64) -> Duration {
    short(32.184 + ET.at(et))
}

/// ET - TAI at a time given in TAI seconds since J2000.
pub(super) fn et_minus_tai_at(tai: f64) -> Duration {
    short(32.184 + ET.then_at(tai + 32.184, |term| tai + (32.184 + term)))
}

/// TDB - TT at a time given in TDB seconds since J2000.
pub(super) fn tdb_minus_tt(tdb: f64) -> Duration {
    short(TDB.at(tdb))
}

/// TDB - TT at a time given in TAI seconds since J2000.
pub(super) fn tdb_minus_tt_at(tai: f64) -> Duration {
    short(TDB.then_at(tai, |term| ((tai - term) - term) - term + 32.184))
}
