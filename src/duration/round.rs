//! Rounding to a step.
use super::{Duration, CENTURY};
use crate::Unit;

impl Duration {
    /// The multiples of `step` at or below, and above, this duration.
    fn neighbours(self, step: Self) -> (Self, Self) {
        let step = step.abs().total_nanoseconds();
        if step == 0 {
            return (Self::ZERO, Self::ZERO);
        }
        let below = self.total_nanoseconds().div_euclid(step) * step;
        (Self::from_total_nanoseconds(below), Self::from_total_nanoseconds(below + step))
    }

    /// The largest multiple of `duration` that is not above this one. Zero if `duration` is zero.
    pub fn floor(&self, duration: Self) -> Self {
        self.neighbours(duration).0
    }

    /// The multiple of `duration` after [`Duration::floor`]: an exact multiple moves up one step.
    pub fn ceil(&self, duration: Self) -> Self {
        self.neighbours(duration).1
    }

    /// The nearest multiple of `duration`; halfway goes up.
    pub fn round(&self, duration: Self) -> Self {
        if let (Some(count), 0, step @ 1..) =
            (self.near_zero(), duration.centuries, duration.nanoseconds)
        {
            // Every number below stays under 2 centuries and a quarter, and so fits.
            if step < CENTURY / 4 {
                let over = count.rem_euclid(step as i64) as u64;
                let up = if over < step - over { 0 } else { step as i64 };
                return Self::from_truncated_nanoseconds(count - over as i64 + up);
            }
        }
        let (below, above) = self.neighbours(duration);
        if *self - below < (above - *self).abs() {
            below
        } else {
            above
        }
    }

    /// Rounded to the largest unit, from nanoseconds to days, that fits into it.
    pub fn approx(&self) -> Self {
        let length = self.abs();
        let units = [
            Unit::Day,
            Unit::Hour,
            Unit::Minute,
            Unit::Second,
            Unit::Millisecond,
            Unit::Microsecond,
            Unit::Nanosecond,
        ];
        for unit in units {
            if length >= unit {
                return self.round(unit * 1);
            }
        }
        Self::ZERO
    }
}
