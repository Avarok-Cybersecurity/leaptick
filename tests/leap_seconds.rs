//! docs/spec/11-leap-seconds.md, sections 11.6 and 11.7: the providers.
use leaptick::leap_seconds::{LatestLeapSeconds, LeapSecondProvider, LeapSecondsFile};
use leaptick::{Epoch, HifitimeError, ParsingError};

fn error(content: &str) -> (ParsingError, &'static str) {
    match LeapSecondsFile::from_content(content.into()) {
        Err(HifitimeError::Parse { source, details }) => (source, details),
        other => panic!("{content:?}: {other:?}"),
    }
}

#[test]
fn both_ends_of_the_table_meet() {
    let mut table = LatestLeapSeconds::default();
    assert_eq!(table.size_hint(), (42, Some(42)));
    let newest = table.next_back().unwrap();
    assert_eq!((newest.delta_at, newest.announced_by_iers), (37.0, true));
    assert_eq!(table.by_ref().count(), 41);
    assert!(table.next().is_none() && table.next_back().is_none());
    assert_eq!(table[41].timestamp_tai_s.to_bits(), newest.timestamp_tai_s.to_bits());
}

#[test]
#[should_panic(expected = "index out of bounds: the len is 42 but the index is 42")]
fn there_is_no_43rd() {
    let _ = LatestLeapSeconds::default()[42];
}

#[test]
fn a_file_replaces_the_table() {
    let file = LeapSecondsFile::from_content(
        "#@ 1\n\n 2272060800 10 # 1 Jan 1972\r\n3692217600\t+37\tmore\n".into(),
    )
    .unwrap();
    assert_eq!((file.data.len(), file[0].delta_at, file[1].delta_at), (2, 10.0, 37.0));
    let day = Epoch::from_gregorian_utc_at_midnight(2000, 1, 1);
    assert_eq!(day.leap_seconds_with(true, file), Some(10.0));
    assert_eq!(day.leap_seconds_with(true, LeapSecondsFile::default()), None);
    fn takes_any(_: &dyn LeapSecondProvider<Output = leaptick::leap_seconds::LeapSecond>) {}
    takes_any(&LatestLeapSeconds::default());
}

#[test]
fn what_is_wrong_with_a_file() {
    let (columns, first, second) = (
        "leap seconds file should have two columns exactly",
        "first column value is not numeric",
        "second column value is not numeric",
    );
    assert_eq!(error("2272060800"), (ParsingError::UnknownFormat, columns));
    assert_eq!(error("  "), (ParsingError::UnknownFormat, columns));
    assert_eq!(error("-5 10"), (ParsingError::ValueError, first));
    assert_eq!(error("2e9 10"), (ParsingError::ValueError, first));
    assert_eq!(error("5 256"), (ParsingError::ValueError, second));
    assert_eq!(error("5 10.5"), (ParsingError::ValueError, second));
    let missing = LeapSecondsFile::from_path("no such file").unwrap_err();
    let source = ParsingError::InOut { err: std::io::ErrorKind::NotFound };
    assert_eq!(missing, HifitimeError::Parse { source, details: "opening leap seconds file" });
}
