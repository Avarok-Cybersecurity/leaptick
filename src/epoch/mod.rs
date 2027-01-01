//! [`Epoch`]: a moment, as the time since the zero of a time scale.
use crate::leap_seconds::{LatestLeapSeconds, LeapSecondProvider};
use crate::{Duration, TimeScale};

mod arith;
mod calendar;
#[cfg(feature = "std")]
mod clock;
mod counts;
mod fields;
mod getters;
mod week;

/// A moment in time, exact to the nanosecond.
///
/// It is the time that has passed on `time_scale` since the zero of that scale. In UTC that is a
/// count of days of 86,400 s: an inserted leap second has no place of its own in it.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Epoch {
    /// The time since the zero of the time scale.
    pub duration: Duration,
    /// The scale on which it is counted.
    pub time_scale: TimeScale,
}

impl Epoch {
    /// The moment `duration` after the zero of `ts`.
    #[inline]
    pub const fn from_duration(duration: Duration, ts: TimeScale) -> Self {
        Self { duration, time_scale: ts }
    }

    /// The moment `duration` after 1900-01-01T00:00:00 TAI.
    #[inline]
    pub const fn from_tai_duration(duration: Duration) -> Self {
        Self::from_duration(duration, TimeScale::TAI)
    }

    /// The same moment on another scale. Nothing changes if it is on that one already.
    #[inline]
    pub fn to_time_scale(&self, ts: TimeScale) -> Self {
        Self::from_duration(self.to_duration_in_time_scale(ts), ts)
    }

    /// The time since the zero of `ts`, counted on `ts`.
    #[inline]
    pub fn to_duration_in_time_scale(&self, ts: TimeScale) -> Duration {
        if ts as u8 == self.time_scale as u8 {
            self.duration
        } else {
            ts.of_tai(self.to_tai_duration())
        }
    }

    /// The time since 1900-01-01T00:00:00 TAI, counted on TAI.
    #[inline]
    pub fn to_tai_duration(&self) -> Duration {
        self.time_scale.to_tai(self.duration)
    }

    /// The same as [`Epoch::to_tai_duration`].
    pub fn to_duration_since_j1900(&self) -> Duration {
        self.to_tai_duration()
    }

    /// TAI - UTC in whole seconds as the IERS announced it, and zero before 1972.
    pub fn leap_seconds_iers(&self) -> i32 {
        crate::leap_seconds::tai_minus_utc(self.to_tai_duration()).to_seconds() as i32
    }

    /// TAI - UTC in seconds. Without `iers_only` also the offsets from 1960 to 1972, which had
    /// fractions. `None` before the first of them.
    pub fn leap_seconds(&self, iers_only: bool) -> Option<f64> {
        self.leap_seconds_with(iers_only, LatestLeapSeconds::default())
    }

    /// TAI - UTC in seconds from your own list, which is searched from its end.
    pub fn leap_seconds_with<L: LeapSecondProvider>(
        &self,
        iers_only: bool,
        provider: L,
    ) -> Option<f64> {
        let tai = self.to_tai_duration();
        provider
            .rev()
            .find(|step| {
                tai >= Duration::from_seconds(step.timestamp_tai_s)
                    && (!iers_only || step.announced_by_iers)
            })
            .map(|step| step.delta_at)
    }
}
