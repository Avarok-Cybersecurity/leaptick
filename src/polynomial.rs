use core::fmt;

use crate::{Duration, Epoch, HifitimeError, TimeScale};

/// The offset between two clocks as a polynomial of time: constant, drift per second, and change
/// of the drift per second. Navigation messages describe GPST - UTC and the like in this form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Polynomial {
    /// The offset at the reference time.
    pub constant: Duration,
    /// How much it grows each second. The resolution is 1 ns per second.
    pub rate: Duration,
    /// How much the rate grows each second.
    pub accel: Duration,
}

impl Polynomial {
    /// The offset `time_interval` after the reference time, computed in `f64` seconds.
    pub fn correction_duration(&self, time_interval: Duration) -> Duration {
        let (constant, rate, accel) = (*self).into();
        let seconds = time_interval.to_seconds();
        Duration::from_seconds((constant + rate * seconds) + accel * (seconds * seconds))
    }

    /// An offset that does not change.
    pub fn from_constant_offset(constant: Duration) -> Self {
        Self::from_offset_and_rate(constant, Duration::ZERO)
    }

    /// An offset in nanoseconds that does not change.
    pub fn from_constant_offset_nanoseconds(nanos: f64) -> Self {
        Self::from_constant_offset(Duration::from_nanoseconds(nanos))
    }

    /// An offset and a constant drift per second.
    pub fn from_offset_and_rate(constant: Duration, rate: Duration) -> Self {
        Self { constant, rate, accel: Duration::ZERO }
    }

    /// An offset in nanoseconds and a constant drift in nanoseconds per second.
    pub fn from_offset_rate_nanoseconds(offset_ns: f64, drift_ns_s: f64) -> Self {
        Self::from_offset_and_rate(
            Duration::from_nanoseconds(offset_ns),
            Duration::from_nanoseconds(drift_ns_s),
        )
    }
}

impl From<(f64, f64, f64)> for Polynomial {
    /// From seconds, seconds per second, and seconds per second squared.
    fn from((constant, rate, accel): (f64, f64, f64)) -> Self {
        Self {
            constant: Duration::from_seconds(constant),
            rate: Duration::from_seconds(rate),
            accel: Duration::from_seconds(accel),
        }
    }
}

impl From<Polynomial> for (f64, f64, f64) {
    fn from(value: Polynomial) -> Self {
        (value.constant.to_seconds(), value.rate.to_seconds(), value.accel.to_seconds())
    }
}

impl fmt::Display for Polynomial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "offset={} rate={} accel={}", self.constant, self.rate, self.accel)
    }
}

impl Epoch {
    /// This moment on another scale, less (`forward`) or plus the offset that `polynomial` gives
    /// for the time since `reference_epoch`.
    ///
    /// # Errors
    /// [`HifitimeError::SystemTimeError`] if it is on that scale already.
    pub fn precise_timescale_conversion(
        &self,
        forward: bool,
        reference_epoch: Self,
        polynomial: Polynomial,
        target: TimeScale,
    ) -> Result<Self, HifitimeError> {
        if self.time_scale == target {
            return Err(HifitimeError::SystemTimeError);
        }
        let offset = polynomial.correction_duration(*self - reference_epoch);
        let moved = self.to_time_scale(target);
        Ok(if forward { moved - offset } else { moved + offset })
    }
}
