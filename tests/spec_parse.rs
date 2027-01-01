//! Golden cases of docs/spec/05-parse.md.
mod common;
use common::*;
use leaptick::{Epoch, MonthName, TimeScale, Weekday};

fn run(row: &[String]) -> String {
    let text = row[1].replace('⇥', "\t").replace('⏎', "\n");
    match row[0].as_str() {
        "eparse" => result(text.parse::<Epoch>(), show_epoch),
        "mparse" => format!("{:?}", text.parse::<MonthName>()),
        "wparse" => format!("{:?}", text.parse::<Weekday>()),
        "tsparse" => format!("{:?}", text.parse::<TimeScale>()),
        "fparse" => result(Epoch::from_format_str(&text, &row[2]), show_epoch),
        "cparse" => result(Epoch::from_str_with_format(&text, format(&row[2])), show_epoch),
        other => panic!("operation {other}"),
    }
}

#[test]
fn epochs_and_names() {
    check("epoch_parse.csv", |row| {
        let (ours, expected) = (outcome(|| run(row)), row.last().unwrap().clone());
        // docs/COMPAT.md: a count without room for its number is an error here, not a panic.
        if expected.starts_with("PANIC byte range") {
            assert!(ours.contains("ValueError"), "{ours}");
            return (expected.clone(), expected);
        }
        (ours, expected)
    });
}

#[test]
fn with_a_format() {
    check("format_parse.csv", |row| {
        let (ours, expected) = (outcome(|| run(row)), row.last().unwrap().clone());
        // docs/COMPAT.md: no text makes this crate panic.
        if expected.starts_with("PANIC") {
            assert!(ours.starts_with("ERR"), "{row:?}: {ours}");
            return (expected.clone(), expected);
        }
        (ours, expected)
    });
}
