//! Constants with the names and values of hifitime 4.3.3.
use crate::{Duration, Epoch, TimeScale};

macro_rules! constants {
    ($($(#[$doc:meta])* $name:ident: $type:ty = $value:expr;)*) => {
        $($(#[$doc])* pub const $name: $type = $value;)*
    };
}

constants! {
    /// Days of a Julian century.
    DAYS_PER_CENTURY: f64 = 36_525.0;
    /// Days of a Julian century.
    DAYS_PER_CENTURY_I64: i64 = 36_525;
    /// Days of a Julian century.
    DAYS_PER_CENTURY_U64: u64 = 36_525;
    /// Days of a week.
    DAYS_PER_WEEK: f64 = 7.0;
    /// Days of a week.
    DAYS_PER_WEEK_I64: i64 = 7;
    /// Days of a Julian year.
    DAYS_PER_YEAR: f64 = 365.25;
    /// Days of a year without a leap day.
    DAYS_PER_YEAR_NLD: f64 = 365.0;
    /// Seconds of a minute.
    SECONDS_PER_MINUTE: f64 = 60.0;
    /// Seconds of an hour.
    SECONDS_PER_HOUR: f64 = 3_600.0;
    /// Seconds of a day.
    SECONDS_PER_DAY: f64 = 86_400.0;
    /// Seconds of a day.
    SECONDS_PER_DAY_I64: i64 = 86_400;
    /// Seconds of a Julian year.
    SECONDS_PER_YEAR: f64 = 31_557_600.0;
    /// Seconds of a Julian year.
    SECONDS_PER_YEAR_I64: i64 = 31_557_600;
    /// Seconds of a Julian century.
    SECONDS_PER_CENTURY: f64 = 3_155_760_000.0;
    /// Seconds of a sidereal year, rounded to 10 s.
    SECONDS_PER_SIDEREAL_YEAR: f64 = 31_558_150.0;
    /// Seconds of a tropical year.
    SECONDS_PER_TROPICAL_YEAR: f64 = 31_556_925.974_7;
    /// Nanoseconds of a microsecond.
    NANOSECONDS_PER_MICROSECOND: u64 = 1_000;
    /// Nanoseconds of a millisecond.
    NANOSECONDS_PER_MILLISECOND: u64 = 1_000_000;
    /// Nanoseconds of a second.
    NANOSECONDS_PER_SECOND: u64 = 1_000_000_000;
    /// Nanoseconds of a minute.
    NANOSECONDS_PER_MINUTE: u64 = 60_000_000_000;
    /// Nanoseconds of an hour.
    NANOSECONDS_PER_HOUR: u64 = 3_600_000_000_000;
    /// Nanoseconds of a day.
    NANOSECONDS_PER_DAY: u64 = 86_400_000_000_000;
    /// Nanoseconds of a Julian century.
    NANOSECONDS_PER_CENTURY: u64 = 3_155_760_000_000_000_000;

    /// The Julian date at which the modified Julian date is zero: 1858-11-17T00:00:00.
    MJD_OFFSET: f64 = 2_400_000.5;
    /// The modified Julian date of 1900-01-01T00:00:00.
    MJD_J1900: f64 = 15_020.0;
    /// The modified Julian date of 2000-01-01T12:00:00.
    MJD_J2000: f64 = 51_544.5;
    /// The Julian date of 1899-12-31T12:00:00.
    JD_J1900: f64 = 2_415_020.0;
    /// The Julian date of 1900-01-01T00:00:00.
    JD_J1900_NOON: f64 = 2_415_020.5;
    /// The Julian date of 2000-01-01T12:00:00.
    JD_J2000: f64 = 2_451_545.0;
    /// Seconds from 1900-01-01T00:00:00 to 2000-01-01T12:00:00.
    ET_EPOCH_S: i64 = 3_155_716_800;

    /// The zero of GPS time, in TAI seconds since 1900.
    SECONDS_GPS_TAI_OFFSET: f64 = 2_524_953_619.0;
    /// The zero of GPS time, in TAI seconds since 1900.
    SECONDS_GPS_TAI_OFFSET_I64: i64 = 2_524_953_619;
    /// The zero of GPS time, in TAI days since 1900.
    DAYS_GPS_TAI_OFFSET: f64 = SECONDS_GPS_TAI_OFFSET / SECONDS_PER_DAY;
    /// The zero of Galileo System Time, in TAI seconds since 1900.
    SECONDS_GST_TAI_OFFSET: f64 = 3_144_268_819.0;
    /// The zero of Galileo System Time, in TAI seconds since 1900.
    SECONDS_GST_TAI_OFFSET_I64: i64 = 3_144_268_819;
    /// The zero of BeiDou Time, in TAI seconds since 1900.
    SECONDS_BDT_TAI_OFFSET: f64 = 3_345_062_433.0;
    /// The zero of BeiDou Time, in TAI seconds since 1900.
    SECONDS_BDT_TAI_OFFSET_I64: i64 = 3_345_062_433;

    /// The amplitude of ET - TT in the NAIF leap second kernel, in seconds.
    NAIF_K: f64 = 1.657e-3;
    /// The eccentricity of the orbit of the Earth in the NAIF leap second kernel.
    NAIF_EB: f64 = 1.671e-2;
    /// The mean anomaly at J2000 in the NAIF leap second kernel, in radians.
    NAIF_M0: f64 = 6.239996;
    /// The rate of the mean anomaly in the NAIF leap second kernel, in radians per second.
    NAIF_M1: f64 = 1.99096871e-7;
    /// L_G = 1 - d(TT)/d(TCG)
    LG: f64 = 6.969_290_134e-10;
    /// L_B = 1 - d(TDB)/d(TCB)
    LB: f64 = 1.550_519_768e-8;
    /// L_B / (1 - L_B)
    ELB: f64 = LB / (1.0 - LB);
    /// TDB_0, in seconds.
    TDB0_S: f64 = -6.55e-5;

    /// 1899-12-31T12:00:00 TT
    J1900_REF_EPOCH: Epoch = tt(-43_200_000_000_000);
    /// 2000-01-01T12:00:00 TT
    J2000_REF_EPOCH: Epoch = tt(3_155_716_800_000_000_000);
    /// 1970-01-01T00:00:00 TAI
    UNIX_REF_EPOCH: Epoch = Epoch::from_tai_duration(UNIX_OFFSET);
    /// 1980-01-06T00:00:00 GPST, in TAI
    GPST_REF_EPOCH: Epoch = TimeScale::GPST.reference_epoch_tai();
    /// 1980-01-06T00:00:00 QZSST, in TAI
    QZSST_REF_EPOCH: Epoch = TimeScale::QZSST.reference_epoch_tai();
    /// 1999-08-22T00:00:00 GST, in TAI
    GST_REF_EPOCH: Epoch = TimeScale::GST.reference_epoch_tai();
    /// 2006-01-01T00:00:00 BDT, in TAI
    BDT_REF_EPOCH: Epoch = TimeScale::BDT.reference_epoch_tai();
}

/// From 1900-01-01 to 1970-01-01 in days of 86,400 s.
pub(crate) const UNIX_OFFSET: Duration =
    Duration::from_truncated_nanoseconds(2_208_988_800_000_000_000);

const fn tt(nanoseconds: i64) -> Epoch {
    Epoch::from_duration(Duration::from_truncated_nanoseconds(nanoseconds), TimeScale::TT)
}
