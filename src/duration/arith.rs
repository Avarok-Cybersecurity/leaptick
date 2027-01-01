//! Integer arithmetic, which stops at the limits.
use core::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

use super::Duration;
use crate::{Unit, NANOSECONDS_PER_CENTURY as CENTURY};

impl Duration {
    #[inline]
    pub(crate) const fn plus(self, rhs: Self) -> Self {
        Self::carry(
            self.centuries as i32 + rhs.centuries as i32,
            self.nanoseconds + rhs.nanoseconds,
        )
    }

    #[inline]
    pub(crate) const fn minus(self, rhs: Self) -> Self {
        let centuries = self.centuries as i32 - rhs.centuries as i32;
        match self.nanoseconds.checked_sub(rhs.nanoseconds) {
            Some(nanoseconds) => Self::carry(centuries, nanoseconds),
            None => Self::carry(centuries - 1, self.nanoseconds + CENTURY - rhs.nanoseconds),
        }
    }
}

impl Add for Duration {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        self.plus(rhs)
    }
}

impl Sub for Duration {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        self.minus(rhs)
    }
}

impl Neg for Duration {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self::ZERO.minus(self)
    }
}

impl Add<Unit> for Duration {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Unit) -> Self {
        self + rhs * 1
    }
}

impl Sub<Unit> for Duration {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Unit) -> Self {
        self - rhs * 1
    }
}

impl AddAssign for Duration {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl SubAssign for Duration {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl AddAssign<Unit> for Duration {
    fn add_assign(&mut self, rhs: Unit) {
        *self = *self + rhs;
    }
}

impl SubAssign<Unit> for Duration {
    fn sub_assign(&mut self, rhs: Unit) {
        *self = *self - rhs;
    }
}

impl Mul<i64> for Duration {
    type Output = Self;
    fn mul(self, rhs: i64) -> Self {
        Self::from_total_nanoseconds(self.total_nanoseconds().saturating_mul(rhs as i128))
    }
}

impl Mul<Duration> for i64 {
    type Output = Duration;
    fn mul(self, rhs: Duration) -> Duration {
        rhs * self
    }
}

impl Div<i64> for Duration {
    type Output = Self;
    /// Cut towards zero.
    ///
    /// # Panics
    /// If `rhs` is zero.
    fn div(self, rhs: i64) -> Self {
        Self::from_total_nanoseconds(self.total_nanoseconds() / rhs as i128)
    }
}
