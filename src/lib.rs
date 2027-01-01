//! Moments and spans of time, exact to the nanosecond, on the time scales of science and of
//! satellite navigation: UTC, TAI, TT, ET, TDB, TCG, TCB, GPS, Galileo, BeiDou, QZSS and NavIC time.
//!
//! leaptick is a drop-in replacement for the `hifitime` crate 4.3: the same modules, types, methods
//! and results, so a dependent changes one line of its `Cargo.toml`:
//!
//! ```toml
//! hifitime = { package = "leaptick", version = "=0.1.0" }
//! ```
//!
//! An [`Epoch`] is a moment, a [`Duration`] a span of time, and a [`TimeScale`] says which clock
//! counts.
//!
//! ```
//! use leaptick::{Epoch, TimeScale, Unit};
//!
//! let new_year: Epoch = "2017-01-01T00:00:00 UTC".parse()?;
//! let gps = new_year.to_time_scale(TimeScale::GPST);
//! assert_eq!(gps.to_string(), "2017-01-01T00:00:18 GPST");
//! assert_eq!(gps, new_year); // the same moment
//! assert_eq!((new_year + Unit::Day * 1).to_rfc3339(), "2017-01-02T00:00:00+00:00");
//! # Ok::<(), leaptick::HifitimeError>(())
//! ```
//!
//! The difference of two epochs is counted on the scale of the first. UTC repeats or skips nothing
//! in its count, so a leap second between two UTC epochs is **not** part of their difference; count
//! on TAI, or any scale but UTC, to have it:
//!
//! ```
//! # use leaptick::{Epoch, TimeScale, Unit};
//! let minute_before = Epoch::from_gregorian_utc_hms(2016, 12, 31, 23, 59, 0);
//! let new_year = Epoch::from_gregorian_utc_at_midnight(2017, 1, 1);
//! assert_eq!(new_year - minute_before, Unit::Second * 60);
//! assert_eq!(new_year.to_time_scale(TimeScale::TAI) - minute_before, Unit::Second * 61);
//! ```
//!
//! # Features
//!
//! - `std` (default): the system clock, results as `String`, and leap seconds from a file. Without it
//!   the crate is `no_std` and does not allocate.
//! - `serde`: `Serialize` and `Deserialize`. It brings one package, `serde_core`. hifitime has this in
//!   its default features; here it is asked for.
//! - `ut1`: UT1 from earth orientation data.
//!
//! # Precision
//!
//! A [`Duration`] counts whole nanoseconds over 65,536 centuries, and adding never rounds. Functions
//! that take or return `f64` are as good as an `f64`: seconds since 1900 resolve about half a
//! microsecond today. ET, TDB and TCB use the short formulas that hifitime uses; the repository's
//! `docs/COMPAT.md` says how far they are from the published ones.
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

/// The types that most programs need: `use leaptick::prelude::*`.
pub mod prelude {
    pub use crate::efmt::{Format, Formatter};
    pub use crate::{
        Duration, DurationError, Epoch, Freq, Frequencies, HifitimeError, ParsingError, TimeScale,
        TimeSeries, TimeUnits, Unit, Weekday,
    };
}

/// Empty. hifitime has a public module of this name without public items.
pub mod initializers {}
/// Empty. hifitime has a public module of this name without public items.
pub mod ops {}
/// Empty. hifitime has a public module of this name without public items.
pub mod parse {}
