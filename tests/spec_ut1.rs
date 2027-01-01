//! docs/spec/14-ut1.md
#![cfg(feature = "ut1")]
mod common;
use common::*;
use leaptick::ut1::Ut1Provider;
use leaptick::{Epoch, HifitimeError, ParsingError};

const SAMPLE: &str = "EOP2=
59945.0, 0, 0, 37017.5,
59946.0, 0, 0, 37018.5123456,
59948.25, 0, 0, 37020.25,
$END
";

fn read(text: &str) -> Result<Ut1Provider, HifitimeError> {
    Ut1Provider::from_eop_data(text.into())
}

#[test]
fn offsets() {
    let provider = read(SAMPLE).unwrap();
    check("ut1.csv", |row| {
        let count = nanos(&row[1]);
        let epoch = Epoch::from_duration(count, scale(&row[0]));
        let offset = epoch.ut1_offset(&provider);
        let ours = [
            offset.map_or("none".into(), |offset| offset.total_nanoseconds().to_string()),
            epoch.to_ut1_duration(&provider).total_nanoseconds().to_string(),
            Epoch::from_ut1_duration(count, &provider).duration.total_nanoseconds().to_string(),
        ];
        assert_eq!(epoch.to_ut1(&provider).duration, epoch.to_ut1_duration(&provider));
        (ours.join(" "), row[2..].join(" "))
    });
}

#[test]
fn both_ends_share_a_counter() {
    let provider = read(SAMPLE).unwrap();
    let all: Vec<_> = provider.clone().map(|record| record.epoch).collect();
    let mut mixed = provider.clone();
    let order = [mixed.next(), mixed.next_back(), mixed.next()];
    assert_eq!(order.map(|record| record.unwrap().epoch).to_vec(), all);
    assert!(mixed.next().is_none() && mixed.next_back().is_none());
    assert_eq!(provider[2].epoch, all[2]);
    assert_eq!((&provider).into_iter().count(), 3);
}

#[test]
fn rows_are_sorted_and_the_rest_is_ignored() {
    let text = "junk\n EOP2=\r\n\n2,x,y,1000\n1,,,-1.9999999,more\n$END\nx";
    let provider = read(text).unwrap();
    let seconds: Vec<_> =
        provider.as_slice().iter().map(|r| r.delta_tai_minus_ut1.total_nanoseconds()).collect();
    assert_eq!(seconds, [-1_999_999, 1_000_000_000]);
    assert!(read("EOP2= \n1,2").unwrap().as_slice().is_empty());
}

#[test]
fn wrong_rows() {
    let details = |text: &str| match read(text) {
        Err(HifitimeError::Parse { source, details }) => (source, details),
        other => panic!("{other:?}"),
    };
    for text in ["EOP2=\n1,2,3", "EOP2=\n   ", "EOP2=\nx"] {
        let wanted = (ParsingError::UnknownFormat, "missing ΔUT1 column (3)");
        assert_eq!(details(text), wanted);
    }
    assert_eq!(details("EOP2=\n3x,2,3,4").1, "when parsing MJD TAI days (column 0)");
    assert_eq!(details("EOP2=\n3,2,3,").1, "when parsing ΔUT1 in ms (column 3)");
    let missing = Ut1Provider::from_eop_file("no/such/file");
    let Err(HifitimeError::Parse { source, details }) = missing else { panic!() };
    assert_eq!(source, ParsingError::InOut { err: std::io::ErrorKind::NotFound });
    assert_eq!(details, "when opening EOP file");
}
