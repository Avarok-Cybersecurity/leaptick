//! Golden cases of docs/spec/10-scales.md, 11-leap-seconds.md and 12-relativistic.md.
mod common;
use common::*;
use leaptick::{Epoch, TimeScale};

fn at(time_scale: &str, count: &str) -> Epoch {
    Epoch::from_duration(nanos(count), scale(time_scale))
}

fn total(epoch: Epoch) -> String {
    epoch.duration.total_nanoseconds().to_string()
}

#[test]
fn every_pair_of_scales() {
    check("scale-pairs.csv", |row| {
        (total(at(&row[0], &row[1]).to_time_scale(scale(&row[2]))), row[3].clone())
    });
}

#[test]
fn comparison_and_difference() {
    check("scale-compare.csv", |row| {
        let (a, b) = (at(&row[0], &row[1]), at(&row[2], &row[3]));
        let order = a.cmp(&b) as i8;
        let difference = (a - b).total_nanoseconds();
        (format!("{} {} {order} {difference}", a == b, b == a), row[4..].join(" "))
    });
}

#[test]
fn around_every_leap_second() {
    check("leap-boundaries.csv", |row| {
        let from = at(&row[0], &row[1]);
        let (y, m, d, h, min, s, ns) = from.to_gregorian_utc();
        let ours = [
            total(from.to_time_scale(scale(&row[2]))),
            from.leap_seconds_iers().to_string(),
            from.leap_seconds(false).map_or("none".into(), bits),
            format!("{y:04}-{m:02}-{d:02}T{h:02}:{min:02}:{s:02}.{ns:09}"),
        ];
        (ours.join(" "), row[3..].join(" "))
    });
}

fn relativistic(row: &[String]) -> Epoch {
    let count = nanos(&row[2]);
    match row[0].as_str() {
        "from_tai" => Epoch::from_tai_duration(count).to_time_scale(scale(&row[1])),
        "to_tai" => Epoch::from_duration(count, scale(&row[1])).to_time_scale(TimeScale::TAI),
        other => panic!("direction {other}"),
    }
}

#[test]
fn relativistic_scales() {
    check("relativistic.csv", |row| {
        let moved = relativistic(row);
        (format!("{} {}", total(moved), bits(moved.duration.to_seconds())), row[3..].join(" "))
    });
}

/// Where the rounding of the periodic term changes: one wrong bit in the sine shows here.
#[test]
fn relativistic_steps() {
    check("relativistic-steps.csv", |row| (total(relativistic(row)), row[3].clone()));
}
