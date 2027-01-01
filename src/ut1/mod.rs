//! UT1, the time that follows the rotation of the Earth, from published tables.
//!
//! The tables are those that the Jet Propulsion Laboratory calls EOP2. This crate does not use the
//! network: fetch the file with the tool of your choice and read it with
//! [`Ut1Provider::from_eop_file`].
use core::ops::Index;
use std::vec::Vec;

use crate::{Duration, Epoch};

mod read;
mod text;

/// TAI - UT1 from one moment on.
#[derive(Clone, Copy, Debug, Default)]
pub struct DeltaTaiUt1 {
    /// The start, in TAI.
    pub epoch: Epoch,
    /// TAI - UT1.
    pub delta_tai_minus_ut1: Duration,
}

/// A table of TAI - UT1, oldest first.
#[derive(Clone, Debug, Default)]
pub struct Ut1Provider {
    data: Vec<DeltaTaiUt1>,
    taken: usize,
}

impl Ut1Provider {
    /// Every record.
    pub fn as_slice(&self) -> &[DeltaTaiUt1] {
        &self.data
    }

    /// The last record at or before `tai`.
    fn offset_at(&self, tai: Duration) -> Option<Duration> {
        let after = self.data.partition_point(|record| record.epoch.to_tai_duration() <= tai);
        Some(self.data[after.checked_sub(1)?].delta_tai_minus_ut1)
    }
}

impl Iterator for Ut1Provider {
    type Item = DeltaTaiUt1;

    /// The records in order. Both ends share one counter: use the iterator from one end only.
    fn next(&mut self) -> Option<DeltaTaiUt1> {
        let record = self.data.get(self.taken)?;
        self.taken += 1;
        Some(*record)
    }
}

impl DoubleEndedIterator for Ut1Provider {
    fn next_back(&mut self) -> Option<DeltaTaiUt1> {
        let record = self.data.iter().rev().nth(self.taken)?;
        self.taken += 1;
        Some(*record)
    }
}

impl<'a> IntoIterator for &'a Ut1Provider {
    type Item = &'a DeltaTaiUt1;
    type IntoIter = core::slice::Iter<'a, DeltaTaiUt1>;
    fn into_iter(self) -> Self::IntoIter {
        self.data.iter()
    }
}

impl Index<usize> for Ut1Provider {
    type Output = DeltaTaiUt1;
    fn index(&self, index: usize) -> &DeltaTaiUt1 {
        &self.data[index]
    }
}

impl Epoch {
    /// From a count of UT1 since 1900-01-01. The offset is looked up at that count taken as TAI.
    pub fn from_ut1_duration(duration: Duration, provider: &Ut1Provider) -> Self {
        let offset = provider.offset_at(duration).unwrap_or_default();
        Self::from_tai_duration(duration + offset)
    }

    /// TAI - UT1 of the last record at or before this moment, without interpolation. `None` before
    /// the first record.
    pub fn ut1_offset(&self, provider: &Ut1Provider) -> Option<Duration> {
        provider.offset_at(self.to_tai_duration())
    }

    /// The count of UT1 since 1900-01-01. Before the first record that is TAI.
    pub fn to_ut1_duration(&self, provider: &Ut1Provider) -> Duration {
        self.to_tai_duration() - self.ut1_offset(provider).unwrap_or_default()
    }

    /// [`Epoch::to_ut1_duration`] as an epoch. Its scale says TAI, as there is none for UT1.
    pub fn to_ut1(&self, provider: &Ut1Provider) -> Self {
        Self::from_tai_duration(self.to_ut1_duration(provider))
    }
}
