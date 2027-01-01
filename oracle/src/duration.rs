//! Durations: arithmetic, rounding, conversion, text.
use crate::both;
use crate::inputs::Random;
use crate::report::Report;

const TEXTS: [&str; 16] = [
    "1 d",
    "-5 h 3 min",
    "1.5 s",
    "10.5 hours 2 μs",
    "+01:30",
    "-0330",
    "02:00",
    "3 days 4 h",
    "1e3 s",
    " 7 ns ",
    "5",
    "1 foo",
    "-1 us 2 ms",
    "0.1 ms",
    "12 h 1 day",
    "",
];

pub fn round(random: &mut Random, report: &mut Report) {
    let (a, b) = (random.nanoseconds(), random.nanoseconds());
    let float = random.float();
    let factor = random.nanoseconds() as i64 >> random.below(64);
    let unit = random.below(10) as u8;
    let input = (a, b);
    both!(report, "duration parts", a, |x| x::Duration::from_total_nanoseconds(a).to_parts());
    both!(report, "duration sum", input, |x| {
        let (a, b) =
            (x::Duration::from_total_nanoseconds(a), x::Duration::from_total_nanoseconds(b));
        ((a + b).to_parts(), (a - b).to_parts(), (-a).to_parts(), a.abs().to_parts())
    });
    both!(report, "duration order", input, |x| {
        let (a, b) =
            (x::Duration::from_total_nanoseconds(a), x::Duration::from_total_nanoseconds(b));
        (a == b, a.cmp(&b), a.partial_cmp(&b), a.min(b).to_parts(), a.max(b).to_parts())
    });
    both!(report, "duration rounding", input, |x| {
        let (a, b) =
            (x::Duration::from_total_nanoseconds(a), x::Duration::from_total_nanoseconds(b));
        (a.floor(b).to_parts(), a.ceil(b).to_parts(), a.round(b).to_parts(), a.approx().to_parts())
    });
    both!(report, "duration product", (a, factor), |x| {
        (x::Duration::from_total_nanoseconds(a) * factor).to_parts()
    });
    both!(report, "duration quotient", (a, factor), |x| {
        (x::Duration::from_total_nanoseconds(a) / factor).to_parts()
    });
    both!(report, "duration product f64", (a, float), |x| {
        (x::Duration::from_total_nanoseconds(a) * float).to_parts()
    });
    both!(report, "duration quotient f64", (a, float), |x| {
        (x::Duration::from_total_nanoseconds(a) / float).to_parts()
    });
    both!(report, "duration as number", (a, unit), |x| {
        let a = x::Duration::from_total_nanoseconds(a);
        let unit = x::Unit::from(unit);
        (
            a.to_seconds().to_bits(),
            a.to_unit(unit).to_bits(),
            a.total_nanoseconds(),
            a.truncated_nanoseconds(),
            a.try_truncated_nanoseconds().ok(),
            a.signum(),
        )
    });
    both!(report, "duration split", (a, unit), |x| {
        let a = x::Duration::from_total_nanoseconds(a);
        (a.decompose(), a.subdivision(x::Unit::from(unit)).map(|part| part.to_parts()))
    });
    both!(report, "duration from a number", (float, unit), |x| {
        (
            (x::Unit::from(unit) * float).to_parts(),
            x::Duration::from_seconds(float).to_parts(),
            x::Duration::from_days(float).to_parts(),
            (x::Freq::KiloHertz * float).to_parts(),
        )
    });
    both!(report, "duration unit times whole", (factor, unit), |x| {
        ((x::Unit::from(unit) * factor).to_parts(), (factor * x::Unit::from(unit)).to_parts())
    });
    let precision = random.below(12) as usize;
    both!(report, "duration text", a, |x| {
        let a = x::Duration::from_total_nanoseconds(a);
        (a.to_string(), format!("{a:?}"), format!("{a:e} {a:.precision$e}"))
    });
    let text = text(random);
    both!(report, "duration from text", text, |x| {
        text.parse::<x::Duration>()
            .map(|duration| duration.to_parts())
            .map_err(|error| format!("{error:?} {error}"))
    });
    both!(report, "duration json", a, |x| {
        let a = x::Duration::from_total_nanoseconds(a);
        let text = serde_json::to_string(&a).unwrap();
        let back: x::Duration = serde_json::from_str(&text).unwrap();
        (text, back.to_parts())
    });
}

fn text(random: &mut Random) -> String {
    if random.one_in(4) {
        return hifitime::Duration::from_total_nanoseconds(random.nanoseconds()).to_string();
    }
    let units = [
        "d", "day", "days", "h", "hour", "hours", "min", "mins", "minute", "s", "sec", "second",
        "seconds", "ms", "us", "μs", "ns", "", "x",
    ];
    let mut text = if random.one_in(3) { "-".into() } else { String::new() };
    for _ in 0..=random.below(3) {
        let size = random.below(40);
        let (whole, fraction) = (random.below(1 << size), random.below(1_000));
        let unit = random.pick(&units);
        match random.below(3) {
            0 => text += &format!("{whole} {unit} "),
            1 => text += &format!("{whole}.{fraction} {unit} "),
            _ => text += random.pick(&TEXTS),
        }
    }
    mutate(random, text)
}

/// Changes, drops or doubles a character now and then.
pub fn mutate(random: &mut Random, text: String) -> String {
    if !random.one_in(4) {
        return text;
    }
    let mut characters: Vec<char> = text.chars().collect();
    let at = random.below(characters.len() as u64 + 1) as usize;
    match random.below(3) {
        0 if at < characters.len() => drop(characters.remove(at)),
        1 if at < characters.len() => {
            characters[at] = random
                .pick(&["0", "9", " ", ":", "-", ".", "T", "Z", "é", "+"])
                .chars()
                .next()
                .unwrap()
        }
        _ => characters.insert(
            at,
            random.pick(&["1", " ", "T", "-", ":", "/", "µ", ","]).chars().next().unwrap(),
        ),
    }
    characters.into_iter().collect()
}
