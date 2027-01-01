//! Epochs: scales, calendar, order, rounding, leap seconds, weeks.
use crate::both;
use crate::inputs::Random;
use crate::report::Report;

/// An epoch of either crate from its scale number and count.
#[macro_export]
macro_rules! epoch {
    ($lib:ident, $at:expr) => {{
        let (scale, count) = $at;
        $lib::Epoch::from_duration(
            $lib::Duration::from_total_nanoseconds(count),
            $lib::TimeScale::from(scale),
        )
    }};
}

/// What both crates must agree on: the parts and the scale.
#[macro_export]
macro_rules! parts {
    ($epoch:expr) => {{
        let epoch = $epoch;
        (epoch.duration.to_parts(), u8::from(epoch.time_scale))
    }};
}

const ET: u8 = 2;
const TDB: u8 = 3;

pub fn steps() -> Vec<f64> {
    hifitime::leap_seconds::LatestLeapSeconds::default().map(|step| step.timestamp_tai_s).collect()
}

pub fn at(random: &mut Random) -> (u8, i128) {
    // Half of them UTC, where the steps are.
    let scale = if random.one_in(2) { 4 } else { random.below(15) as u8 };
    let count = random.count(&steps());
    (scale, count)
}

pub fn round(random: &mut Random, report: &mut Report) {
    let (a, b) = (at(random), at(random));
    convert(random, report, a);
    calendar(random, report, a);
    both!(report, "epoch order", (a, b), |x| {
        let (a, b) = (epoch!(x, a), epoch!(x, b));
        (a == b, b == a, a.cmp(&b), parts!(a.min(b)), parts!(a.max(b)))
    });
    let near = (random.below(15) as u8, a.1 + random.range(-2..3));
    let near_in = (a.0, near.1);
    both!(report, "epoch order, close together", (a, near), |x| {
        let a = epoch!(x, a);
        let b = epoch!(x, near_in).to_time_scale(x::TimeScale::from(near.0));
        (a == b, b == a, a.cmp(&b), b.cmp(&a), (a - b).to_parts(), (b - a).to_parts())
    });
    both!(report, "epoch difference", (a, b), |x| (epoch!(x, a) - epoch!(x, b)).to_parts());
    let step = random.nanoseconds();
    both!(report, "epoch plus duration", (a, step), |x| {
        let (a, step) = (epoch!(x, a), x::Duration::from_total_nanoseconds(step));
        (
            parts!(a + step),
            parts!(a - step),
            parts!(a.floor(step)),
            parts!(a.ceil(step)),
            parts!(a.round(step)),
        )
    });
    both!(report, "leap seconds", a, |x| {
        let a = epoch!(x, a);
        (
            a.leap_seconds_iers(),
            a.leap_seconds(true).map(f64::to_bits),
            a.leap_seconds(false).map(f64::to_bits),
        )
    });
    let day = random.below(7) as u8;
    both!(report, "weeks and weekdays", (a, day), |x| {
        let (a, day) = (epoch!(x, a), x::Weekday::from(day));
        (
            (
                a.to_time_of_week(),
                u8::from(a.weekday()),
                u8::from(a.weekday_utc()),
                u8::from(a.weekday_in_time_scale(a.time_scale)),
            ),
            [
                a.next(day),
                a.previous(day),
                a.next_weekday_at_midnight(day),
                a.next_weekday_at_noon(day),
                a.previous_weekday_at_midnight(day),
                a.previous_weekday_at_noon(day),
            ]
            .map(|e| parts!(e)),
        )
    });
    let (week, nanoseconds) =
        (random.bits() as u32 >> random.below(32), random.bits() >> random.below(64));
    both!(report, "epoch from week", (a.0, week, nanoseconds), |x| {
        parts!(x::Epoch::from_time_of_week(week, nanoseconds, x::TimeScale::from(a.0)))
    });
}

/// Between every pair of scales. ET and TDB contain a sine: hifitime takes that of the platform.
fn convert(random: &mut Random, report: &mut Report, a: (u8, i128)) {
    let target = random.below(15) as u8;
    if !periodic(a.0) && !periodic(target) {
        both!(report, "conversion between scales", (a, target), |x| {
            parts!(epoch!(x, a).to_time_scale(x::TimeScale::from(target)))
        });
        return;
    }
    let ours = epoch!(leaptick, a).to_time_scale(leaptick::TimeScale::from(target));
    let theirs = epoch!(hifitime, a).to_time_scale(hifitime::TimeScale::from(target));
    let (ours, theirs) = (ours.duration.total_nanoseconds(), theirs.duration.total_nanoseconds());
    match (ours - theirs).abs() {
        0 => report.compared("conversion with ET or TDB"),
        1 | 2 => report.named(
            "ET and TDB: 1 or 2 ns, where the sine of the platform ends in another bit",
            || format!("{a:?} to {target}: {ours} {theirs}"),
        ),
        _ => report.same("conversion with ET or TDB", &(a, target), || ours, || theirs),
    }
}

pub fn periodic(scale: u8) -> bool {
    scale == ET || scale == TDB
}

fn calendar(random: &mut Random, report: &mut Report, a: (u8, i128)) {
    both!(report, "date of an epoch", a, |x| {
        let a = epoch!(x, a);
        (
            a.to_gregorian(a.time_scale),
            a.year(),
            a.day_of_month(),
            a.month_name() as u8,
            (
                a.hours(),
                a.minutes(),
                a.seconds(),
                a.milliseconds(),
                a.microseconds(),
                a.nanoseconds(),
            ),
        )
    });
    both!(report, "day of the year", a, |x| {
        let a = epoch!(x, a);
        (
            a.day_of_year().to_bits(),
            a.duration_in_year().to_parts(),
            a.year_days_of_year().1.to_bits(),
        )
    });
    if !periodic(a.0) {
        both!(report, "date in UTC and TAI", a, |x| (
            epoch!(x, a).to_gregorian_utc(),
            epoch!(x, a).to_gregorian_tai()
        ));
    }
    let n = |random: &mut Random, end: u64| {
        if random.one_in(40) {
            random.bits() as u8
        } else {
            random.below(end) as u8
        }
    };
    let year = match random.below(8) {
        0 => random.bits() as i32,
        1 => random.range(-3_300_000..3_300_000) as i32,
        2 => [-3_274_874, 3_278_673, -3_274_873, 3_278_672, 5_885_416, -5_881_616]
            [random.below(6) as usize],
        _ => random.range(1880..2120) as i32,
    };
    let leap = random.one_in(8);
    let (month, day) = if leap {
        [(6, 30), (12, 31), (3, 31)][random.below(3) as usize]
    } else {
        (n(random, 13), n(random, 32))
    };
    let (hour, minute, second) = if leap {
        (23, 59, 58 + random.below(4) as u8)
    } else {
        (n(random, 25), n(random, 60), n(random, 61))
    };
    let nanos = if random.one_in(3) { 0 } else { random.below(1_000_000_010) as u32 };
    let scale = a.0;
    let date = (year, month, day, hour, minute, second, nanos, scale);
    both!(report, "epoch of a date", date, |x| {
        x::Epoch::maybe_from_gregorian(
            year,
            month,
            day,
            hour,
            minute,
            second,
            nanos,
            x::TimeScale::from(scale),
        )
        .map(|epoch| parts!(epoch))
        .map_err(|error| format!("{error:?}"))
    });
    both!(report, "is_gregorian_valid", date, |x| {
        x::is_gregorian_valid(year, month, day, hour, minute, second, nanos)
    });
    let float = random.float();
    both!(report, "epoch of a day of the year", (year, float, scale), |x| {
        parts!(x::Epoch::from_day_of_year(year, float, x::TimeScale::from(scale)))
    });
    let (h, m, s) = (random.bits() >> random.below(64), random.below(100), random.below(100));
    let other = at(random);
    both!(report, "with other time of day", (a, h, m, s), |x| {
        let a = epoch!(x, a);
        (parts!(a.with_hms(h, m, s)), parts!(a.with_hms_strict(h, m, s)))
    });
    if !periodic(a.0) && !periodic(other.0) {
        both!(report, "with the time of another", (a, other), |x| {
            let (a, other) = (epoch!(x, a), epoch!(x, other));
            (
                parts!(a.with_hms_from(other)),
                parts!(a.with_hms_strict_from(other)),
                parts!(a.with_time_from(other)),
            )
        });
    }
}
