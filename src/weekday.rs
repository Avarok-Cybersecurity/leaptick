use core::ops::{Add, AddAssign, Sub, SubAssign};

use crate::{Duration, Unit};

/// A day of the week. Arithmetic with it goes round: Sunday + 1 is Monday.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
#[allow(missing_docs)]
pub enum Weekday {
    #[default]
    Monday = 0,
    Tuesday = 1,
    Wednesday = 2,
    Thursday = 3,
    Friday = 4,
    Saturday = 5,
    Sunday = 6,
}

impl From<u8> for Weekday {
    /// The number modulo 7; 0 is Monday.
    fn from(number: u8) -> Self {
        Self::ALL[usize::from(number % 7)]
    }
}

impl From<i8> for Weekday {
    /// The number modulo 7; 0 is Monday and -1 is Sunday.
    fn from(number: i8) -> Self {
        Self::from(number.rem_euclid(7) as u8)
    }
}

impl From<Weekday> for u8 {
    fn from(day: Weekday) -> Self {
        day as Self
    }
}

impl Weekday {
    pub(crate) const ALL: [Self; 7] = [
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
        Self::Sunday,
    ];

    /// The full English name.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Monday => "Monday",
            Self::Tuesday => "Tuesday",
            Self::Wednesday => "Wednesday",
            Self::Thursday => "Thursday",
            Self::Friday => "Friday",
            Self::Saturday => "Saturday",
            Self::Sunday => "Sunday",
        }
    }
}

impl Add for Weekday {
    type Output = Self;
    /// The sum of both numbers modulo 7.
    fn add(self, rhs: Self) -> Self {
        self + rhs as u8
    }
}

impl Add<u8> for Weekday {
    type Output = Self;
    /// So many days later. The sum is taken in a `u8`: from about 250 days on it wraps.
    fn add(self, days: u8) -> Self {
        Self::from((self as u8).wrapping_add(days))
    }
}

impl Sub<u8> for Weekday {
    type Output = Self;
    /// So many days earlier, up to 127.
    fn sub(self, days: u8) -> Self {
        Self::from((self as i8).wrapping_sub(days as i8))
    }
}

impl Sub for Weekday {
    type Output = Duration;
    /// The time **from** the left day **to** the next such right day, 0 to 6 days: Monday - Tuesday
    /// is one day.
    fn sub(self, rhs: Self) -> Duration {
        Unit::Day * i64::from((rhs as i8 - self as i8).rem_euclid(7))
    }
}

impl AddAssign<u8> for Weekday {
    fn add_assign(&mut self, days: u8) {
        *self = *self + days;
    }
}

impl SubAssign<u8> for Weekday {
    fn sub_assign(&mut self, days: u8) {
        *self = *self - days;
    }
}
