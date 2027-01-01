//! Moments and spans of time, exact to the nanosecond, on the time scales of science and of
//! satellite navigation.
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod buffer;
mod calendar;
mod constants;
mod duration;
pub mod efmt;
mod epoch;
pub mod errors;
mod freq;
pub mod leap_seconds;
mod month;
mod polynomial;
#[cfg(feature = "serde")]
mod serialize;
mod series;
mod sine;
mod text;
mod timescale;
mod unit;
#[cfg(feature = "ut1")]
pub mod ut1;
mod weekday;

pub use calendar::is_gregorian_valid;
pub use constants::*;
pub use duration::Duration;
pub use epoch::Epoch;
pub use errors::{DurationError, HifitimeError, ParsingError};
pub use freq::{Freq, Frequencies};
pub use month::MonthName;
pub use polynomial::Polynomial;
pub use series::TimeSeries;
pub use timescale::TimeScale;
pub use unit::{TimeUnits, Unit};
pub use weekday::Weekday;
