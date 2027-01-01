//! Golden cases of docs/spec/06-series.md.
mod common;
use common::*;
use leaptick::TimeSeries;

fn run(row: &[String]) -> String {
    let (start, end, step) = (epoch(&row[2]), epoch(&row[3]), duration(&row[4]));
    let mut series = match row[1].as_str() {
        "i" => TimeSeries::inclusive(start, end, step),
        "e" => TimeSeries::exclusive(start, end, step),
        other => panic!("kind {other}"),
    };
    if row[0] == "serd" {
        return [
            format!("{series}"),
            format!("{series:?}"),
            format!("{series:x}"),
            format!("{series:X}"),
            format!("{series:e}"),
            format!("{series:E}"),
            format!("{series:o}"),
            format!("{series:p}"),
        ]
        .join("\t");
    }
    let mut out = vec![
        format!("{:?}/{}", series.size_hint(), series.len()),
        show_epoch(series.first_epoch()),
        show_epoch(series.last_epoch()),
    ];
    for call in row[5].chars() {
        let element = if call == 'f' { series.next() } else { series.next_back() };
        out.push(element.map_or("-".into(), show_epoch));
    }
    out.push(format!("{:?}", series.size_hint()));
    out.join(" ")
}

#[test]
fn series() {
    check("series.csv", |row| (outcome(|| run(row)), row.last().unwrap().clone()));
}
