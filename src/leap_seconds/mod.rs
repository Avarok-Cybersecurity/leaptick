//! Leap seconds: the built-in table, your own table, and the offset between UTC and TAI.
use core::ops::Index;

#[cfg(feature = "std")]
mod file;
mod table;
#[cfg(feature = "std")]
pub use file::LeapSecondsFile;
use table::TABLE;
pub(crate) use table::{tai_minus_utc, utc_second_60_allowed};

/// One step of TAI - UTC.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeapSecond {
    /// When it starts, as seconds of 86,400 s **UTC** days since 1900-01-01. The name is the one
    /// hifitime gave it.
    pub timestamp_tai_s: f64,
    /// TAI - UTC from then on, in seconds.
    pub delta_at: f64,
    /// Whether the IERS announced it: true from 1972 on.
    pub announced_by_iers: bool,
}

impl LeapSecond {
    /// A step at `timestamp` to `delta`.
    pub const fn new(timestamp: f64, delta: f64, announced: bool) -> Self {
        Self { timestamp_tai_s: timestamp, delta_at: delta, announced_by_iers: announced }
    }
}

/// A list of leap seconds, oldest first, that can be walked from both ends.
pub trait LeapSecondProvider: DoubleEndedIterator<Item = LeapSecond> + Index<usize> {}

/// The built-in table: the 28 steps the IERS announced from 1972 to 2017, and the 14 offsets of
/// the years from 1960 before them.
#[derive(Clone, Debug)]
pub struct LatestLeapSeconds {
    front: usize,
    back: usize,
}

impl Default for LatestLeapSeconds {
    fn default() -> Self {
        Self { front: 0, back: TABLE.len() }
    }
}

impl Iterator for LatestLeapSeconds {
    type Item = LeapSecond;

    fn next(&mut self) -> Option<LeapSecond> {
        let row = TABLE[..self.back].get(self.front)?;
        self.front += 1;
        Some(*row)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = self.back - self.front;
        (left, Some(left))
    }
}

impl DoubleEndedIterator for LatestLeapSeconds {
    fn next_back(&mut self) -> Option<LeapSecond> {
        let row = TABLE[self.front..self.back].last()?;
        self.back -= 1;
        Some(*row)
    }
}

impl Index<usize> for LatestLeapSeconds {
    type Output = LeapSecond;
    fn index(&self, index: usize) -> &LeapSecond {
        &TABLE[index]
    }
}

impl LeapSecondProvider for LatestLeapSeconds {}
