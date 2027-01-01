//! [`TimeSeries`]: epochs at equal distances.
use core::fmt;

use crate::duration::float::magnitude;
use crate::{Duration, Epoch};

/// Epochs from a start to an end in steps, as an iterator. Every epoch is the start plus a whole
/// number of steps, so no error adds up.
///
/// Walk it from one end only: `next` and `next_back` share one counter. Backwards it counts from the
/// end that was given, which is an element of the forward series only if the steps fit exactly.
///
/// ```
/// use leaptick::{Epoch, TimeSeries, Unit};
/// let start = Epoch::from_gregorian_utc_at_midnight(2017, 1, 14);
/// let series = TimeSeries::inclusive(start, start + Unit::Hour * 2, Unit::Hour * 1);
/// assert_eq!(series.map(|epoch| epoch.hours()).collect::<Vec<_>>(), [0, 1, 2]);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimeSeries {
    start: Epoch,
    duration: Duration,
    step: Duration,
    cur: i64,
    incl: bool,
}

impl TimeSeries {
    /// From `start` to the last step **before** `end`.
    pub fn exclusive(start: Epoch, end: Epoch, step: Duration) -> Self {
        Self { start, duration: end - start, step, cur: 0, incl: false }
    }

    /// From `start` to the last step that is not after `end`.
    pub fn inclusive(start: Epoch, end: Epoch, step: Duration) -> Self {
        Self { incl: true, ..Self::exclusive(start, end, step) }
    }

    /// The start.
    pub fn first_epoch(&self) -> Epoch {
        self.start
    }

    /// The end that was given, less one step if the series is exclusive. If the steps do not fit
    /// exactly, this is not the last epoch of the iteration.
    pub fn last_epoch(&self) -> Epoch {
        let end = self.start + self.duration;
        if self.incl {
            end
        } else {
            end - self.step
        }
    }

    /// `count` steps.
    #[inline]
    fn steps(&self, count: i64) -> Duration {
        Duration::from_total_nanoseconds(
            self.step.total_nanoseconds().saturating_mul(i128::from(count)),
        )
    }
}

impl Iterator for TimeSeries {
    type Item = Epoch;

    #[inline]
    fn next(&mut self) -> Option<Epoch> {
        let passed = self.steps(self.cur);
        if passed > self.duration || (!self.incl && passed == self.duration) {
            return None;
        }
        self.cur += 1;
        Some(self.start + passed)
    }

    /// For an inclusive series whose steps fit exactly the lower number is one too small, and the
    /// upper one right.
    fn size_hint(&self) -> (usize, Option<usize>) {
        let length = self.len();
        (length, Some(length.wrapping_add(1)))
    }
}

impl DoubleEndedIterator for TimeSeries {
    #[inline]
    fn next_back(&mut self) -> Option<Epoch> {
        let passed = self.steps(self.cur + i64::from(!self.incl));
        self.cur += 1;
        if passed > self.duration {
            return None;
        }
        Some(self.start + self.duration - passed)
    }
}

impl ExactSizeIterator for TimeSeries {
    /// The steps between start and end, as hifitime counts them: **not** the number of epochs, which
    /// is one more for an inclusive series. It stays the same while the series is walked.
    fn len(&self) -> usize {
        let steps = magnitude(self.duration.to_seconds() / self.step.to_seconds());
        let whole = steps as usize;
        // `ceil` and `floor` of `f64` need `std`.
        if self.incl && steps > whole as f64 {
            whole.saturating_add(1)
        } else {
            whole
        }
    }
}

macro_rules! text {
    ($($trait:ident $form:literal)*) => {$(
        impl fmt::$trait for TimeSeries {
            /// Both ends in the form that [`Epoch`] has for it, and the step.
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                let (first, last) = (self.first_epoch(), self.last_epoch());
                write!(f, concat!("TimeSeries [", $form, " : ", $form, " : {}]"), first, last, self.step)
            }
        }
    )*};
}

text!(Display "{}" LowerHex "{:x}" UpperHex "{:X}" LowerExp "{:e}" UpperExp "{:E}" Octal "{:o}" Pointer "{:p}");
