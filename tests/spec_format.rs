//! Golden cases of docs/spec/04-format.md.
mod common;
use common::*;
use leaptick::efmt::{consts, Format, Formatter};
use leaptick::{MonthName, TimeScale, Weekday};

fn format(text: &str) -> Format {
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

fn run(row: &[String]) -> String {
    let e = || epoch(&row[1]);
    match row[0].as_str() {
        "fdbg" => result(row[1].parse::<Format>(), |format| format!("{format:?}")),
        "fmt" => Formatter::new(e(), format(&row[2])).to_string(),
        "fmttz" => Formatter::with_timezone(e(), duration(&row[2]), format(&row[3])).to_string(),
        "gstr" => e().to_gregorian_str(scale(&row[2])),
        "iso" => e().to_isoformat(),
        "rfc" => e().to_rfc3339(),
        "edisp" => {
            let e = e();
            [
                e.to_string(),
                format!("{e:?}"),
                format!("{e:x}"),
                format!("{e:X}"),
                format!("{e:e}"),
                format!("{e:E}"),
                format!("{e:o}"),
                format!("{e:p}"),
            ]
            .join("\t")
        }
        other => panic!("operation {other}"),
    }
}

#[test]
fn text_of_epochs() {
    check("format.csv", |row| (outcome(|| run(row)), row.last().unwrap().clone()));
}

#[test]
fn the_constants_are_what_their_texts_say() {
    for (constant, text) in [
        (consts::ISO8601, "%Y-%m-%dT%H:%M:%S.%f %T"),
        (consts::ISO8601_FLEX, "%Y-%m-%dT%H:%M:%S.%f? %T?"),
        (consts::ISO8601_STD, "%Y-%m-%dT%H:%M:%S.%f "),
        (consts::ISO8601_DATE, "%Y-%m-%d"),
        (consts::ISO8601_ORDINAL, "%Y-%j"),
        (consts::RFC3339, "%Y-%m-%dT%H:%M:%S.%f%z"),
        (consts::RFC3339_FLEX, "%Y-%m-%dT%H:%M:%S.%f?%z"),
        (consts::RFC2822, "%a, %d %b %Y %H:%M:%S"),
        (consts::RFC2822_LONG, "%A, %d %B %Y %H:%M:%S"),
    ] {
        assert_eq!(constant, text.parse().unwrap(), "{text}");
    }
}

#[test]
fn names() {
    assert_eq!(format!("{0} {0:x} {0:?}", Weekday::Wednesday), "Wednesday Wed Wednesday");
    assert_eq!(format!("{0} {0:x} {0:>12}", MonthName::from(9)), "September Sep September");
    assert_eq!(format!("{0} {0:x}", TimeScale::GST), "GST GAL");
}

#[test]
fn weekday_arithmetic() {
    use Weekday::{Friday, Monday, Saturday, Sunday, Tuesday};
    let days = |n: i64| leaptick::Unit::Day * n;
    assert_eq!((Monday - Tuesday, Tuesday - Monday, Friday - Friday), (days(1), days(6), days(0)));
    assert_eq!((Sunday + 1, Saturday + Tuesday, Monday - 1), (Monday, Sunday, Sunday));
    assert_eq!((Tuesday + 255, Monday - 129), (Monday, Tuesday));
    let mut day = Friday;
    day += 10;
    assert_eq!(day, Monday);
    day -= 3;
    assert_eq!(day, Friday);
}

#[test]
fn only_the_offset_changes_with_set_timezone() {
    let epoch = leaptick::Epoch::from_gregorian_utc_hms(2024, 2, 29, 12, 0, 0);
    let hour = leaptick::Unit::Hour * 1;
    let mut formatter = Formatter::new(epoch, consts::RFC3339_FLEX);
    formatter.set_timezone(hour);
    assert_eq!(formatter.to_string(), "2024-02-29T12:00:00+01:00");
    let shifted = Formatter::with_timezone(epoch, hour, consts::RFC3339_FLEX);
    assert_eq!(shifted.to_string(), "2024-02-29T13:00:00+01:00");
}
