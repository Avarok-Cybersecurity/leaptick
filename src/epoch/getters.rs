//! Counts from epochs: the other direction of `counts.rs`.
use super::Epoch;
use crate::constants::UNIX_OFFSET;
use crate::errors::DurationError;
use crate::timescale::J2000;
use crate::{Duration, HifitimeError, TimeScale, Unit};

/// From the zero of the modified Julian date to 1900-01-01.
const MJD: Duration = Duration::from_truncated_nanoseconds(15_020 * 86_400_000_000_000);
/// From the zero of the Julian date to 1900-01-01: 2,415,020.5 days.
const JD: Duration = Duration::from_total_nanoseconds(4_830_041 * 43_200_000_000_000);
/// From the zero of the Julian date to J2000: 2,451,545 days.
const JD_2000: Duration = Duration::from_total_nanoseconds(2_451_545 * 86_400_000_000_000);

macro_rules! getters {
    ($($duration:ident $name:literal = |$epoch:ident| $value:expr;
        { $($unit:ident $as_number:ident)* })*) => {$(
        #[doc = concat!("The ", $name, ".")]
        #[inline]
        pub fn $duration(&self) -> Duration {
            let $epoch = self;
            $value
        }
        $(as_number!($unit $as_number $duration $name);)*
    )*};
}

macro_rules! as_number {
    (Second $name:ident $duration:ident $text:literal) => {
        #[doc = concat!("The ", $text, ", in seconds.")]
        #[inline]
        pub fn $name(&self) -> f64 {
            self.$duration().to_seconds()
        }
    };
    (Any $name:ident $duration:ident $text:literal) => {
        #[doc = concat!("The ", $text, ", in this unit.")]
        pub fn $name(&self, unit: Unit) -> f64 {
            self.$duration().to_unit(unit)
        }
    };
    ($unit:ident $name:ident $duration:ident $text:literal) => {
        #[doc = concat!("The ", $text, ", in units of a ", stringify!($unit), ".")]
        pub fn $name(&self) -> f64 {
            self.$duration().to_unit(Unit::$unit)
        }
    };
}

macro_rules! nanoseconds {
    ($($name:ident $duration:ident $text:literal;)*) => {$(
        #[doc = concat!("The time since the zero of ", $text, " in nanoseconds.")]
        ///
        /// # Errors
        /// Before that zero, and from one century after it on.
        pub fn $name(&self) -> Result<u64, HifitimeError> {
            match self.$duration().to_parts() {
                (0, nanoseconds) => Ok(nanoseconds),
                _ => Err(HifitimeError::Duration { source: DurationError::Overflow }),
            }
        }
    )*};
}

impl Epoch {
    getters! {
        to_utc_duration "time since 1900-01-01T00:00:00 UTC, in days of 86,400 s"
            = |e| e.to_duration_in_time_scale(TimeScale::UTC);
            { Second to_utc_seconds Day to_utc_days Any to_utc }
        to_tt_duration "time since 1900-01-01T00:00:00 TT"
            = |e| e.to_duration_in_time_scale(TimeScale::TT);
            { Second to_tt_seconds Day to_tt_days }
        to_gpst_duration "GPS time"
            = |e| e.to_duration_in_time_scale(TimeScale::GPST);
            { Second to_gpst_seconds Day to_gpst_days }
        to_qzsst_duration "time of QZSS"
            = |e| e.to_duration_in_time_scale(TimeScale::QZSST);
            { Second to_qzsst_seconds }
        to_irnss_duration "time of NavIC (IRNSS)"
            = |e| e.to_duration_in_time_scale(TimeScale::IRNSST);
            { Second to_irnss_seconds Day to_irnss_days }
        to_gst_duration "Galileo System Time"
            = |e| e.to_duration_in_time_scale(TimeScale::GST);
            { Second to_gst_seconds Day to_gst_days }
        // Always by way of TAI, which matters in the last century of the range only.
        to_bdt_duration "BeiDou Time"
            = |e| TimeScale::BDT.of_tai(e.to_tai_duration());
            { Second to_bdt_seconds Day to_bdt_days }
        to_et_duration "ET since J2000"
            = |e| e.to_duration_in_time_scale(TimeScale::ET);
            { Second to_et_seconds Day to_et_days_since_j2000 Century to_et_centuries_since_j2000 }
        to_tdb_duration "TDB since J2000"
            = |e| e.to_duration_in_time_scale(TimeScale::TDB);
            { Second to_tdb_seconds Day to_tdb_days_since_j2000 Century to_tdb_centuries_since_j2000 }
        to_tcg_duration "TCG since 1977"
            = |e| e.to_duration_in_time_scale(TimeScale::TCG);
            { Second to_tcg_seconds }
        to_tcb_duration "TCB since 1977"
            = |e| e.to_duration_in_time_scale(TimeScale::TCB);
            { Second to_tcb_seconds }
        to_unix_duration "UNIX time"
            = |e| e.to_utc_duration() - UNIX_OFFSET;
            { Second to_unix_seconds Day to_unix_days Any to_unix }
        to_mjd_tt_duration "modified Julian date in TT"
            = |e| e.to_tt_duration() + MJD;
            { Day to_mjd_tt_days }
        to_jde_tai_duration "Julian date in TAI"
            = |e| e.to_tai_duration() + JD;
            { Second to_jde_tai_seconds Day to_jde_tai_days Any to_jde_tai }
        to_jde_utc_duration "Julian date in UTC"
            = |e| e.to_utc_duration() + JD;
            { Second to_jde_utc_seconds Day to_jde_utc_days }
        to_jde_tt_duration "Julian date in TT"
            = |e| e.to_tt_duration() + JD;
            { Day to_jde_tt_days }
        to_jde_et_duration "Julian date in ET"
            = |e| e.to_et_duration() + JD_2000;
            { Day to_jde_et_days Any to_jde_et }
        to_jde_tdb_duration "Julian date in TDB"
            = |e| e.to_tdb_duration() + JD_2000;
            { Day to_jde_tdb_days }
        to_tt_since_j2k "TT since J2000"
            = |e| e.to_tt_duration() - J2000;
            { Century to_tt_centuries_j2k }
    }

    nanoseconds! {
        to_gpst_nanoseconds to_gpst_duration "GPS time";
        to_qzsst_nanoseconds to_qzsst_duration "QZSS time";
        to_irnss_nanoseconds to_irnss_duration "NavIC time";
        to_gst_nanoseconds to_gst_duration "Galileo System Time";
        to_bdt_nanoseconds to_bdt_duration "BeiDou Time";
    }

    /// The time since 1900-01-01T00:00:00 TAI, in seconds.
    #[inline]
    pub fn to_tai_seconds(&self) -> f64 {
        self.to_tai_duration().to_seconds()
    }

    /// The time since 1900-01-01T00:00:00 TAI, in days.
    pub fn to_tai_days(&self) -> f64 {
        self.to_tai(Unit::Day)
    }

    /// The time since 1900-01-01T00:00:00 TAI, in this unit.
    pub fn to_tai(&self, unit: Unit) -> f64 {
        self.to_tai_duration().to_unit(unit)
    }

    /// The time since 1900-01-01T00:00:00 TAI, as centuries and nanoseconds.
    pub fn to_tai_parts(&self) -> (i16, u64) {
        self.to_tai_duration().to_parts()
    }

    /// The time of QZSS, in days.
    pub fn to_qzsst_days(&self) -> f64 {
        self.to_gpst_days()
    }

    /// UNIX time in milliseconds.
    pub fn to_unix_milliseconds(&self) -> f64 {
        self.to_unix(Unit::Millisecond)
    }

    /// The modified Julian date in TAI, in this unit.
    pub fn to_mjd_tai(&self, unit: Unit) -> f64 {
        (self.to_tai_duration() + MJD).to_unit(unit)
    }

    /// The modified Julian date in TAI, in days.
    pub fn to_mjd_tai_days(&self) -> f64 {
        self.to_mjd_tai(Unit::Day)
    }

    /// The modified Julian date in TAI, in seconds.
    pub fn to_mjd_tai_seconds(&self) -> f64 {
        self.to_mjd_tai(Unit::Second)
    }

    /// The modified Julian date in UTC, in this unit.
    pub fn to_mjd_utc(&self, unit: Unit) -> f64 {
        (self.to_utc_duration() + MJD).to_unit(unit)
    }

    /// The modified Julian date in UTC, in days.
    pub fn to_mjd_utc_days(&self) -> f64 {
        self.to_mjd_utc(Unit::Day)
    }

    /// The modified Julian date in UTC, in seconds.
    pub fn to_mjd_utc_seconds(&self) -> f64 {
        self.to_mjd_utc(Unit::Second)
    }
}
