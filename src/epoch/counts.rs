//! Epochs from counts: seconds, days, Julian dates, UNIX and PTP time.
use super::Epoch;
use crate::constants::UNIX_OFFSET;
use crate::{Duration, TimeScale, Unit, MJD_J1900, MJD_OFFSET};

macro_rules! from_count {
    ($($scale:ident $name:literal: $duration:ident $seconds:ident;)*) => {$(
        #[doc = concat!("From the time since the zero of ", $name, ".")]
        pub fn $duration(duration: Duration) -> Self {
            Self::from_duration(duration, TimeScale::$scale)
        }

        #[doc = concat!("From seconds since the zero of ", $name, ".")]
        ///
        /// # Panics
        /// If `seconds` is not finite.
        pub fn $seconds(seconds: f64) -> Self {
            Self::from_duration(Duration::from_seconds(seconds), TimeScale::$scale)
        }
    )*};
}

macro_rules! from_days {
    ($($scale:ident $name:literal: $days:ident $mjd:ident $jde:ident;)*) => {$(
        #[doc = concat!("From days since the zero of ", $name, ".")]
        ///
        /// # Panics
        /// If `days` is not finite.
        pub fn $days(days: f64) -> Self {
            Self::from_duration(Duration::from_days(days), TimeScale::$scale)
        }

        #[doc = concat!("From a modified Julian date in ", $name, ".")]
        ///
        /// # Panics
        /// If `days` is not finite.
        pub fn $mjd(days: f64) -> Self {
            Self::from_mjd_in_time_scale(days, TimeScale::$scale)
        }

        #[doc = concat!("From a Julian date in ", $name, ".")]
        ///
        /// # Panics
        /// If `days` is not finite.
        pub fn $jde(days: f64) -> Self {
            Self::from_jde_in_time_scale(days, TimeScale::$scale)
        }
    )*};
}

macro_rules! from_nanoseconds {
    ($($scale:ident $name:literal: $nanoseconds:ident;)*) => {$(
        #[doc = concat!("From nanoseconds since the zero of ", $name, ".")]
        pub fn $nanoseconds(nanoseconds: u64) -> Self {
            Self::from_duration(Duration::from_parts(0, nanoseconds), TimeScale::$scale)
        }
    )*};
}

/// ET and TDB Julian dates are moved to TAI by this constant instead of the periodic formula.
const JDE_ET_OFFSET: Duration = Duration::from_truncated_nanoseconds(32_184_935_000);
/// The zero of TL and TCL for Julian dates, 32 s after the one of their calendar.
const JDE_LUNAR_OFFSET: Duration = Duration::from_truncated_nanoseconds(2_429_913_632_184_000_000);

fn days_since_1900(julian_date: f64) -> Duration {
    // Two subtractions: one of 2,415,020.5 rounds differently.
    Duration::from_days(julian_date - MJD_J1900 - MJD_OFFSET)
}

impl Epoch {
    from_count! {
        UTC "UTC": from_utc_duration from_utc_seconds;
        TT "TT": from_tt_duration from_tt_seconds;
        ET "ET, which is J2000": from_et_duration from_et_seconds;
        TDB "TDB, which is J2000": from_tdb_duration from_tdb_seconds;
        GPST "GPS time": from_gpst_duration from_gpst_seconds;
        QZSST "QZSS time": from_qzsst_duration from_qzsst_seconds;
        GST "Galileo System Time": from_gst_duration from_gst_seconds;
        BDT "BeiDou Time": from_bdt_duration from_bdt_seconds;
    }

    from_days! {
        TAI "TAI": from_tai_days from_mjd_tai from_jde_tai;
        UTC "UTC": from_utc_days from_mjd_utc from_jde_utc;
        GPST "GPS time": from_gpst_days from_mjd_gpst from_jde_gpst;
        QZSST "QZSS time": from_qzsst_days from_mjd_qzsst from_jde_qzsst;
        GST "Galileo System Time": from_gst_days from_mjd_gst from_jde_gst;
        BDT "BeiDou Time": from_bdt_days from_mjd_bdt from_jde_bdt;
    }

    from_nanoseconds! {
        GPST "GPS time": from_gpst_nanoseconds;
        QZSST "QZSS time": from_qzsst_nanoseconds;
        GST "Galileo System Time": from_gst_nanoseconds;
        BDT "BeiDou Time": from_bdt_nanoseconds;
    }

    /// From seconds since 1900-01-01T00:00:00 TAI.
    ///
    /// # Panics
    /// If `seconds` is not finite.
    pub fn from_tai_seconds(seconds: f64) -> Self {
        Self::from_tai_duration(Duration::from_seconds(seconds))
    }

    /// From centuries and nanoseconds since 1900-01-01T00:00:00 TAI.
    pub fn from_tai_parts(centuries: i16, nanoseconds: u64) -> Self {
        Self::from_tai_duration(Duration::from_parts(centuries, nanoseconds))
    }

    /// From a modified Julian date on any scale. A number of this size has a resolution of about
    /// 0.6 µs.
    ///
    /// # Panics
    /// If `days` is not finite.
    pub fn from_mjd_in_time_scale(days: f64, time_scale: TimeScale) -> Self {
        let since_1900 = Duration::from_days(days - MJD_J1900);
        Self::from_duration(since_1900 - time_scale.calendar_offset(), time_scale)
    }

    /// From a Julian date on any scale. A number of this size has a resolution of about 40 µs.
    ///
    /// # Panics
    /// If `days` is not finite.
    pub fn from_jde_in_time_scale(days: f64, time_scale: TimeScale) -> Self {
        let offset = match time_scale {
            TimeScale::TL | TimeScale::TCL => JDE_LUNAR_OFFSET,
            other => other.calendar_offset(),
        };
        Self::from_duration(days_since_1900(days) - offset, time_scale)
    }

    /// From an ET Julian date, with the constant 32.184935 s for ET - TAI; the result is in TAI.
    /// It is up to about 2.6 ms off. Use [`Epoch::from_jde_in_time_scale`] for the exact moment.
    ///
    /// # Panics
    /// If `days` is not finite.
    pub fn from_jde_et(days: f64) -> Self {
        Self::from_tai_duration(days_since_1900(days) - JDE_ET_OFFSET)
    }

    /// The same as [`Epoch::from_jde_et`], with the same limit.
    ///
    /// # Panics
    /// If `days` is not finite.
    pub fn from_jde_tdb(days: f64) -> Self {
        Self::from_jde_et(days)
    }

    /// From UNIX time. Its days have 86,400 s, as those of UTC have here.
    pub fn from_unix_duration(duration: Duration) -> Self {
        Self::from_utc_duration(duration + UNIX_OFFSET)
    }

    /// From UNIX time in seconds.
    ///
    /// # Panics
    /// If `seconds` is not finite.
    pub fn from_unix_seconds(seconds: f64) -> Self {
        Self::from_unix_duration(Duration::from_seconds(seconds))
    }

    /// From UNIX time in milliseconds.
    ///
    /// # Panics
    /// If `millisecond` is not finite.
    pub fn from_unix_milliseconds(millisecond: f64) -> Self {
        Self::from_unix_duration(millisecond * Unit::Millisecond)
    }

    /// From PTP (IEEE 1588) time: since 1970-01-01T00:00:00 TAI.
    pub fn from_ptp_duration(duration: Duration) -> Self {
        Self::from_tai_duration(duration + UNIX_OFFSET)
    }

    /// From PTP time in seconds.
    ///
    /// # Panics
    /// If `seconds` is not finite.
    pub fn from_ptp_seconds(seconds: f64) -> Self {
        Self::from_ptp_duration(Duration::from_seconds(seconds))
    }

    /// From PTP time in nanoseconds.
    pub fn from_ptp_nanoseconds(nanoseconds: u64) -> Self {
        Self::from_ptp_duration(Duration::from_parts(0, nanoseconds))
    }
}
