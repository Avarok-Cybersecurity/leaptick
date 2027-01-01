//! Sums, differences, equality and order.
use core::cmp::Ordering;
use core::hash::{Hash, Hasher};
use core::ops::{Add, AddAssign, Sub, SubAssign};

use super::Epoch;
use crate::{Duration, TimeScale, Unit};

impl Add<Duration> for Epoch {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Duration) -> Self {
        Self::from_duration(self.duration + rhs, self.time_scale)
    }
}

impl Sub<Duration> for Epoch {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Duration) -> Self {
        Self::from_duration(self.duration - rhs, self.time_scale)
    }
}

impl Add<Unit> for Epoch {
    type Output = Self;
    fn add(self, rhs: Unit) -> Self {
        self + rhs * 1
    }
}

impl Sub<Unit> for Epoch {
    type Output = Self;
    fn sub(self, rhs: Unit) -> Self {
        self - rhs * 1
    }
}

impl Add<f64> for Epoch {
    type Output = Self;
    /// Adds seconds.
    ///
    /// # Panics
    /// If `seconds` is not finite.
    fn add(self, seconds: f64) -> Self {
        self + Duration::from_seconds(seconds)
    }
}

impl AddAssign<Duration> for Epoch {
    fn add_assign(&mut self, rhs: Duration) {
        *self = *self + rhs;
    }
}

impl SubAssign<Duration> for Epoch {
    fn sub_assign(&mut self, rhs: Duration) {
        *self = *self - rhs;
    }
}

impl AddAssign<Unit> for Epoch {
    fn add_assign(&mut self, rhs: Unit) {
        *self = *self + rhs;
    }
}

impl SubAssign<Unit> for Epoch {
    fn sub_assign(&mut self, rhs: Unit) {
        *self = *self - rhs;
    }
}

impl Sub for Epoch {
    type Output = Duration;
    /// The time between two moments on the scale of the left one. Between two UTC epochs leap
    /// seconds are not counted.
    #[inline]
    fn sub(self, rhs: Self) -> Duration {
        self.duration - rhs.to_duration_in_time_scale(self.time_scale)
    }
}

impl PartialEq for Epoch {
    /// Compares on the scale of the left side, or of the right side if the left one is UTC.
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        if self.time_scale == TimeScale::UTC {
            self.to_duration_in_time_scale(other.time_scale) == other.duration
        } else {
            self.duration == other.to_duration_in_time_scale(self.time_scale)
        }
    }
}

impl Eq for Epoch {}

impl PartialOrd for Epoch {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Epoch {
    /// Compares on TAI.
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        self.to_tai_duration().cmp(&other.to_tai_duration())
    }
}

impl Hash for Epoch {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.to_tai_duration().hash(state);
    }
}

impl Epoch {
    /// The earlier of the two; this one if they are the same moment.
    pub fn min(&self, other: Self) -> Self {
        if other < *self {
            other
        } else {
            *self
        }
    }

    /// The later of the two; the other one if they are the same moment.
    pub fn max(&self, other: Self) -> Self {
        if *self > other {
            *self
        } else {
            other
        }
    }

    /// Rounded down to a multiple of `duration` since the zero of its scale.
    pub fn floor(&self, duration: Duration) -> Self {
        Self::from_duration(self.duration.floor(duration), self.time_scale)
    }

    /// The multiple of `duration` after [`Epoch::floor`].
    pub fn ceil(&self, duration: Duration) -> Self {
        Self::from_duration(self.duration.ceil(duration), self.time_scale)
    }

    /// Rounded to the nearest multiple of `duration` since the zero of its scale.
    pub fn round(&self, duration: Duration) -> Self {
        Self::from_duration(self.duration.round(duration), self.time_scale)
    }
}
