//! Epochs, names and formats as text, in both directions.
use crate::duration::mutate;
use crate::epoch::{at, periodic};
use crate::inputs::Random;
use crate::report::Report;
use crate::{both, epoch, parts};

const SCALES: [&str; 20] = [
    "UTC", "TAI", "TT", "ET", "TDB", "GPST", "GPS", "GST", "GAL", "BDT", "BDS", "QZSST", "QZSS",
    "IRNSST", "IRN", "TCG", "TCB", "TL", "TCL", "utc",
];

pub fn round(random: &mut Random, report: &mut Report) {
    let a = at(random);
    if !periodic(a.0) {
        both!(report, "epoch as text", a, |x| {
            let e = epoch!(x, a);
            (
                e.to_string(),
                format!("{e:?} {e:x} {e:X} {e:o} {e:p}"),
                e.to_rfc3339(),
                e.to_isoformat(),
            )
        });
        both!(report, "epoch as json", a, |x| {
            let text = serde_json::to_string(&epoch!(x, a)).unwrap();
            let back = serde_json::from_str::<x::Epoch>(&text);
            (text, back.map(|epoch| parts!(epoch)).map_err(|error| error.to_string()))
        });
    }
    let text = date_text(random, a);
    both!(report, "epoch from text", text, |x| {
        (
            text.parse::<x::Epoch>()
                .map(|epoch| parts!(epoch))
                .map_err(|error| describe(&error, &format!("{error:?}"))),
            x::Epoch::from_gregorian_str(&text)
                .map(|epoch| parts!(epoch))
                .map_err(|error| error.to_string()),
        )
    });
    count_text(random, report);
    names(random, report);
    let format = format_text(random);
    let offset = random.nanoseconds() >> random.below(100);
    if !periodic(a.0) {
        both!(report, "epoch in a format", (a, &format, offset), |x| {
            let format: x::efmt::Format = match format.parse() {
                Ok(format) => format,
                Err(error) => return format!("{error:?}"),
            };
            let offset = x::Duration::from_total_nanoseconds(offset);
            let formatter = x::efmt::Formatter::with_timezone(epoch!(x, a), offset, format);
            format!("{formatter} {format:?} {}", formatter.to_string().len())
        });
    }
}

/// hifitime's text for errors, where the number error of another crate is spelled the same.
fn describe(error: &dyn std::fmt::Display, debug: &str) -> String {
    format!("{error} {debug}")
}

fn date_text(random: &mut Random, a: (u8, i128)) -> String {
    let scale = random.pick(&SCALES);
    let e = epoch!(leaptick, a);
    let text = match random.below(8) {
        0 => e.to_string(),
        1 => e.to_rfc3339(),
        2 => format!(
            "{}{}",
            e.to_isoformat(),
            random.pick(&["", "Z", " UTC", "+01:30", "-11:00 TAI", "+5", " "])
        ),
        3 => format!("{}-{}-{}", random.below(3_000), random.below(14), random.below(33)),
        4 => format!(
            "{}-{}-{}T{}:{}:{} {scale}",
            random.below(3_000),
            random.below(14),
            random.below(33),
            random.below(26),
            random.below(61),
            random.below(62)
        ),
        5 => format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{} {scale}",
            random.below(3_000),
            1 + random.below(12),
            1 + random.below(28),
            random.below(24),
            random.below(60),
            random.below(60),
            random.bits() >> random.below(64)
        ),
        6 => [
            "2016-12-31T23:59:60Z",
            "2016-12-31T23:59:60 TAI",
            "2015-06-30T23:59:60.5",
            "2024-02-30T00:00:00",
            "2023-02-29",
            "1900-02-29T00:00:00Z",
        ][random.below(6) as usize]
            .into(),
        _ => format!("{}T{:02}", random.below(99_999), random.below(99)),
    };
    let text = mutate(random, text);
    if random.one_in(3) {
        mutate(random, text)
    } else {
        text
    }
}

fn count_text(random: &mut Random, report: &mut Report) {
    let blanks = random.pick(&["", " ", "   "]);
    let number = match random.below(4) {
        0 => format!("{}", random.float()),
        1 => format!("{:e}", random.float()),
        2 => format!("{}.{}", random.below(3_000_000), random.below(1_000)),
        _ => format!("{}", random.below(3_000_000)),
    };
    let text = format!(
        "{}{}{number}{blanks}{}",
        random.pick(&["JD", "MJD", "SEC", "JDE", "sec"]),
        random.pick(&[" ", ""]),
        random.pick(&SCALES)
    );
    let text = mutate(random, text);
    let ours = std::panic::catch_unwind(|| {
        text.parse::<leaptick::Epoch>().map(|epoch| parts!(epoch)).map_err(|e| e.to_string())
    });
    let theirs = std::panic::catch_unwind(|| {
        text.parse::<hifitime::Epoch>().map(|epoch| parts!(epoch)).map_err(|e| e.to_string())
    });
    match (&ours, &theirs) {
        (Ok(ours), Ok(theirs)) => {
            report.same("epoch from a count as text", &text, || ours.clone(), || theirs.clone())
        }
        (Err(_), Err(_)) => report.compared("epoch from a count as text"),
        (Ok(Err(_)), Err(_)) => report
            .named("a count without room for its number: an error here, a panic there", || {
                format!("{text:?}")
            }),
        _ => report.same("epoch from a count as text", &text, || ours.is_ok(), || theirs.is_ok()),
    }
}

fn names(random: &mut Random, report: &mut Report) {
    let all = [
        "Monday", "tue", " Wed ", "THURSDAY", "Fri", "saturday", "Sun", "May", "sept", "Sep",
        "march", "Dec", "January", "Thurs", "GPS", "IRN", " TAI",
    ];
    let picked = random.pick(&all).to_string();
    let text = mutate(random, picked);
    both!(report, "names", text, |x| {
        (
            text.parse::<x::Weekday>()
                .map(|day| format!("{day} {day:x}"))
                .map_err(|error| error.to_string()),
            text.parse::<x::MonthName>()
                .map(|month| format!("{month} {month:x}"))
                .map_err(|error| error.to_string()),
            text.parse::<x::TimeScale>()
                .map(|scale| format!("{scale} {scale:x}"))
                .map_err(|error| error.to_string()),
        )
    });
    let (day, other, by) = (random.below(7) as u8, random.below(7) as u8, random.below(120) as u8);
    both!(report, "weekday arithmetic", (day, other, by), |x| {
        let (day, other) = (x::Weekday::from(day), x::Weekday::from(other));
        ((day - other).to_parts(), u8::from(day + other), u8::from(day + by), u8::from(day - by))
    });
}

/// A format of random items, sometimes with an unknown one.
pub fn format_text(random: &mut Random) -> String {
    if random.one_in(8) {
        return [
            "%Y-%m-%dT%H:%M:%S.%f %T",
            "%Y-%m-%dT%H:%M:%S.%f? %T?",
            "%a, %d %b %Y %H:%M:%S",
            "%Y-%j",
            "%Y-%m-%dT%H:%M:%S.%f%z",
        ][random.below(5) as usize]
            .into();
    }
    let items = [
        "Y", "y", "m", "b", "B", "d", "j", "J", "A", "a", "w", "H", "M", "S", "f", "T", "z", "q",
        "",
    ];
    let after = ["", "-", ":", " ", "?", "? ", "T", ", ", ".", "é", "-?", "abc"];
    let length = if random.one_in(20) { 17 } else { 1 + random.below(8) };
    (0..length)
        .map(|_| {
            let known = if random.one_in(30) { items.len() } else { items.len() - 2 };
            format!("%{}{}", items[random.below(known as u64) as usize], random.pick(&after))
        })
        .collect()
}
