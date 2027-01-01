//! Reads the golden cases of `docs/spec/cases`.
#![allow(dead_code)]

use std::cell::Cell;
use std::sync::Once;

use leaptick::{Duration, Epoch, Freq, TimeScale, Unit};

/// The rows after the header, as fields. Quoted fields may hold commas and doubled quotes.
pub fn rows(name: &str) -> Vec<Vec<String>> {
    let path = format!("{}/docs/spec/cases/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let rows: Vec<_> = text.lines().skip(1).map(fields).collect();
    assert!(rows.len() > 50, "{name} holds only {} cases", rows.len());
    rows
}

fn fields(line: &str) -> Vec<String> {
    let mut fields = vec![String::new()];
    let mut quoted = false;
    let mut characters = line.chars().peekable();
    while let Some(character) = characters.next() {
        match character {
            '"' if quoted && characters.peek() == Some(&'"') => {
                characters.next();
                fields.last_mut().unwrap().push('"');
            }
            '"' => quoted = !quoted,
            ',' if !quoted => fields.push(String::new()),
            other => fields.last_mut().unwrap().push(other),
        }
    }
    fields
}

pub fn nanos(text: &str) -> Duration {
    Duration::from_total_nanoseconds(text.parse().unwrap())
}

pub fn float(bits: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(bits, 16).unwrap())
}

pub fn bits(value: f64) -> String {
    format!("{:016x}", value.to_bits())
}

/// `centuries,nanoseconds`
pub fn duration(text: &str) -> Duration {
    let (centuries, nanoseconds) = text.split_once(',').unwrap();
    Duration::from_parts(centuries.parse().unwrap(), nanoseconds.parse().unwrap())
}

pub fn show(duration: Duration) -> String {
    let (centuries, nanoseconds) = duration.to_parts();
    format!("{centuries},{nanoseconds}")
}

/// `centuries,nanoseconds@SCALE`
pub fn epoch(text: &str) -> Epoch {
    let (count, scale) = text.split_once('@').unwrap();
    Epoch::from_duration(duration(count), scale.parse().unwrap())
}

pub fn show_epoch(epoch: Epoch) -> String {
    format!("{}@{}", show(epoch.duration), epoch.time_scale)
}

pub fn scale(text: &str) -> TimeScale {
    text.parse().unwrap()
}

pub fn unit(text: &str) -> Unit {
    match text {
        "ns" => Unit::Nanosecond,
        "us" => Unit::Microsecond,
        "ms" => Unit::Millisecond,
        "s" => Unit::Second,
        "min" => Unit::Minute,
        "h" => Unit::Hour,
        "d" => Unit::Day,
        "w" => Unit::Week,
        "c" => Unit::Century,
        other => panic!("unit {other}"),
    }
}

pub fn freq(text: &str) -> Freq {
    match text {
        "G" => Freq::GigaHertz,
        "M" => Freq::MegaHertz,
        "k" => Freq::KiloHertz,
        "H" => Freq::Hertz,
        other => panic!("frequency {other}"),
    }
}

thread_local! {
    static QUIET: Cell<bool> = const { Cell::new(false) };
}

/// The cases panic on purpose. The hook belongs to the whole process, so it asks its own thread.
fn silence_expected_panics() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let report = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic| {
            if !QUIET.get() {
                report(panic);
            }
        }));
    });
}

/// The result as the cases write it: a panic is its message, an error both its texts.
pub fn outcome(run: impl FnOnce() -> String) -> String {
    QUIET.set(true);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run));
    QUIET.set(false);
    result.unwrap_or_else(|payload| {
        let message = payload
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| payload.downcast_ref::<&str>().map(ToString::to_string))
            .expect("a message");
        format!("PANIC {message}")
    })
}

pub fn result<T, E: std::fmt::Debug + std::fmt::Display>(
    result: Result<T, E>,
    show: impl FnOnce(T) -> String,
) -> String {
    match result {
        Ok(value) => show(value),
        Err(error) => format!("ERR {error:?} | {error}"),
    }
}

/// Runs every case and reports all that differ, not only the first.
pub fn check(name: &str, run: impl Fn(&[String]) -> (String, String)) {
    silence_expected_panics();
    let mut wrong = Vec::new();
    let rows = rows(name);
    for row in &rows {
        let (ours, expected) = run(row);
        if ours != expected {
            wrong.push(format!("{row:?}\n      ours {ours}\n  expected {expected}"));
        }
    }
    let shown = wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n");
    assert!(wrong.is_empty(), "{name}: {} of {} differ\n{shown}", wrong.len(), rows.len());
}

/// A constant by its name, or a description.
pub fn format(text: &str) -> leaptick::efmt::Format {
    use leaptick::efmt::consts;
    match text {
        "ISO8601" => consts::ISO8601,
        "ISO8601_FLEX" => consts::ISO8601_FLEX,
        "ISO8601_STD" => consts::ISO8601_STD,
        "ISO8601_DATE" => consts::ISO8601_DATE,
        "ISO8601_ORDINAL" => consts::ISO8601_ORDINAL,
        "RFC3339" => consts::RFC3339,
        "RFC3339_FLEX" => consts::RFC3339_FLEX,
        "RFC2822" => consts::RFC2822,
        "RFC2822_LONG" => consts::RFC2822_LONG,
        other => other.parse().unwrap(),
    }
}

/// What reading a text must give. Where hifitime panics, this crate has an error: see
/// docs/COMPAT.md.
#[allow(dead_code)]
pub fn reading(ours: String, row: &[String]) -> (String, String) {
    let expected = row.last().unwrap().clone();
    if expected.starts_with("PANIC") {
        assert!(ours.starts_with("ERR"), "{row:?}: {ours}");
        return (expected.clone(), expected);
    }
    (ours, expected)
}
