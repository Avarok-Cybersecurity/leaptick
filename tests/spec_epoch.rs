//! Golden cases of docs/spec/03-calendar.md and 13-julian-and-counts.md.
mod common;
use common::*;
use leaptick::{Epoch, Polynomial, TimeScale, Weekday};

type Date = (i32, u8, u8, u8, u8, u8, u32);

fn run(row: &[String]) -> String {
    let n = |i: usize| row[i].parse::<u64>().unwrap();
    let e = || epoch(&row[1]);
    match row[0].as_str() {
        "togregutc" => format!("{:?}", e().to_gregorian_utc()),
        "togregtai" => format!("{:?}", e().to_gregorian_tai()),
        "togreg" => format!("{:?}", e().to_gregorian(scale(&row[2]))),
        "fields" => {
            let e = e();
            format!(
                "{} {} {} {} {} {} {} {} {:?}",
                e.year(),
                e.day_of_month(),
                e.hours(),
                e.minutes(),
                e.seconds(),
                e.milliseconds(),
                e.microseconds(),
                e.nanoseconds(),
                e.month_name()
            )
        }
        "diy" => show(e().duration_in_year()),
        "ydoy" => {
            let (year, day) = e().year_days_of_year();
            assert_eq!(bits(day), bits(e().day_of_year()));
            format!("{year} {}", bits(day))
        }
        "hms" => show_epoch(e().with_hms(n(2), n(3), n(4))),
        "hmss" => show_epoch(e().with_hms_strict(n(2), n(3), n(4))),
        "hmsf" => show_epoch(e().with_hms_from(epoch(&row[2]))),
        "timef" => show_epoch(e().with_time_from(epoch(&row[2]))),
        "ediff" => show(e() - epoch(&row[2])),
        "efloor" => show_epoch(e().floor(duration(&row[2]))),
        "eceil" => show_epoch(e().ceil(duration(&row[2]))),
        "eround" => show_epoch(e().round(duration(&row[2]))),
        "fdoy" => {
            let (year, day) = (row[1].parse().unwrap(), float(&row[2]));
            show_epoch(Epoch::from_day_of_year(year, day, scale(&row[3])))
        }
        "valid" => {
            let (y, m, d, h, min, s, ns) = date(row);
            leaptick::is_gregorian_valid(y, m, d, h, min, s, ns).to_string()
        }
        "greg" => {
            let (y, m, d, h, min, s, ns) = date(row);
            result(Epoch::maybe_from_gregorian(y, m, d, h, min, s, ns, scale(&row[8])), show_epoch)
        }
        other => panic!("operation {other}"),
    }
}

fn date(row: &[String]) -> Date {
    let n = |i: usize| row[i].parse().unwrap();
    (row[1].parse().unwrap(), n(2), n(3), n(4), n(5), n(6), row[7].parse().unwrap())
}

#[test]
fn calendar() {
    check("calendar.csv", |row| (outcome(|| run(row)), row.last().unwrap().clone()));
}

#[test]
fn parts_and_rounding() {
    check("epoch_ops.csv", |row| (outcome(|| run(row)), row.last().unwrap().clone()));
}

macro_rules! by_name {
    ($name:expr, $call:expr; $($method:ident)*) => {
        match $name {
            $(stringify!($method) => $call(Epoch::$method),)*
            other => panic!("constructor {other}"),
        }
    };
}

#[test]
fn from_counts() {
    check("count-constructors.csv", |row| {
        let value = float(&row[1]);
        let epoch = match row[0].split_once('(') {
            Some(("from_mjd_in_time_scale", _)) => {
                Epoch::from_mjd_in_time_scale(value, scale(&row[3]))
            }
            Some(("from_jde_in_time_scale", _)) => {
                Epoch::from_jde_in_time_scale(value, scale(&row[3]))
            }
            Some((other, _)) => panic!("constructor {other}"),
            None => by_name!(row[0].as_str(), |make: fn(f64) -> Epoch| make(value);
                from_tai_days from_utc_days from_gpst_days from_gst_days from_bdt_days
                from_mjd_tai from_mjd_utc from_mjd_gpst from_mjd_gst from_mjd_bdt
                from_jde_tai from_jde_utc from_jde_gpst from_jde_gst from_jde_bdt
                from_jde_et from_jde_tdb from_tai_seconds from_utc_seconds from_tt_seconds
                from_et_seconds from_tdb_seconds from_gpst_seconds from_gst_seconds
                from_unix_seconds from_unix_milliseconds from_ptp_seconds),
        };
        let ours = format!("{} {}", epoch.time_scale, epoch.duration.total_nanoseconds());
        (ours, format!("{} {}", row[3], row[4]))
    });
}

macro_rules! getters {
    ($epoch:expr, $name:expr;
        number $($number:ident)*; duration $($duration:ident)*; count $($count:ident)*) => {
        match $name {
            $(stringify!($number) => bits($epoch.$number()),)*
            $(stringify!($duration) => format!("{}ns", $epoch.$duration().total_nanoseconds()),)*
            $(stringify!($count) => match $epoch.$count() {
                Ok(count) => count.to_string(),
                Err(leaptick::HifitimeError::Duration { source }) => format!("ERR {source:?}"),
                Err(other) => panic!("{other:?}"),
            },)*
            other => panic!("getter {other}"),
        }
    };
}

#[test]
fn to_counts() {
    check("count-getters.csv", |row| {
        let epoch = Epoch::from_duration(nanos(&row[1]), scale(&row[0]));
        let ours = getters!(epoch, row[2].as_str();
            number to_bdt_days to_et_centuries_since_j2000 to_et_days_since_j2000 to_gpst_days
                to_gst_days to_irnss_days to_jde_et_days to_jde_tai_days to_jde_tai_seconds
                to_jde_tdb_days to_jde_tt_days to_jde_utc_days to_jde_utc_seconds to_mjd_tai_days
                to_mjd_tai_seconds to_mjd_tt_days to_mjd_utc_days to_mjd_utc_seconds to_qzsst_days
                to_tai_days to_tai_seconds to_tdb_centuries_since_j2000 to_tdb_days_since_j2000
                to_tt_centuries_j2k to_tt_days to_tt_seconds to_unix_days to_unix_milliseconds
                to_unix_seconds to_utc_days to_utc_seconds;
            duration to_bdt_duration to_gpst_duration to_jde_et_duration to_jde_tai_duration
                to_jde_tdb_duration to_jde_tt_duration to_jde_utc_duration to_mjd_tt_duration
                to_tt_since_j2k to_unix_duration;
            count to_bdt_nanoseconds to_gpst_nanoseconds to_gst_nanoseconds);
        (ours, row[3].clone())
    });
}

#[test]
fn weeks() {
    let days: Vec<(String, Weekday)> =
        (0..7_u8).map(|n| (format!("{:?}", Weekday::from(n)), Weekday::from(n))).collect();
    check("weeks.csv", |row| {
        let time_scale = scale(&row[0]);
        let epoch = Epoch::from_duration(nanos(&row[1]), time_scale);
        let (week, nanoseconds) = epoch.to_time_of_week();
        let day = days.iter().find(|(name, _)| *name == row[7]).unwrap().1;
        let mut ours = vec![week.to_string(), nanoseconds.to_string()];
        for weekday in
            [epoch.weekday(), epoch.weekday_utc(), epoch.weekday_in_time_scale(time_scale), day]
        {
            ours.push(format!("{weekday:?}"));
        }
        for moved in [
            epoch.next(day),
            epoch.previous(day),
            epoch.next_weekday_at_midnight(day),
            epoch.next_weekday_at_noon(day),
            epoch.previous_weekday_at_midnight(day),
            epoch.previous_weekday_at_noon(day),
        ] {
            assert_eq!(moved.time_scale, time_scale);
            ours.push(moved.duration.total_nanoseconds().to_string());
        }
        if epoch.duration >= leaptick::Duration::ZERO {
            assert_eq!(Epoch::from_time_of_week(week, nanoseconds, time_scale), epoch);
        }
        (ours.join(" "), row[2..].join(" "))
    });
}

#[test]
fn polynomials() {
    check("polynomial.csv", |row| {
        let epoch = Epoch::from_duration(nanos(&row[1]), scale(&row[0]));
        let reference = Epoch::from_duration(nanos(&row[3]), scale(&row[2]));
        let polynomial =
            Polynomial { constant: nanos(&row[4]), rate: nanos(&row[5]), accel: nanos(&row[6]) };
        let target = scale(&row[8]);
        let forward = row[7] == "true";
        let moved = epoch.precise_timescale_conversion(forward, reference, polynomial, target);
        let correction = polynomial.correction_duration(epoch - reference);
        let ours = match moved {
            Ok(epoch) => {
                assert_eq!(epoch.time_scale, target);
                epoch.duration.total_nanoseconds().to_string()
            }
            Err(error) => format!("ERR {error:?}"),
        };
        let correction = correction.total_nanoseconds();
        (format!("{ours} {correction}"), format!("{} {}", row[9], row[10]))
    });
}

#[test]
fn the_same_scale_has_no_polynomial_offset() {
    let epoch = Epoch::from_tai_seconds(1.0);
    let same = epoch.precise_timescale_conversion(
        true,
        epoch,
        Polynomial::from_constant_offset_nanoseconds(1.0),
        TimeScale::TAI,
    );
    assert_eq!(same, Err(leaptick::HifitimeError::SystemTimeError));
}
