//! Any text, with any format: no panic, and an epoch or a duration is the same once written and read again.
#![no_main]

use leaptick::efmt::{Format, Formatter};
use leaptick::leap_seconds::LeapSecondsFile;
use leaptick::{Duration, Epoch, MonthName, TimeScale, Weekday};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: (&str, &str)| {
    let (text, description) = input;
    if let Ok(epoch) = text.parse::<Epoch>() {
        let written = epoch.to_string();
        // A year before 0 is written and cannot be read, as in hifitime.
        if !written.starts_with('-') {
            assert_eq!(written.parse::<Epoch>(), Ok(epoch), "{written}");
        }
        let _ = epoch.to_rfc3339();
    }
    let _ = Epoch::from_gregorian_str(text);
    if let Ok(duration) = text.parse::<Duration>() {
        let written = duration.to_string();
        // As in hifitime, each number is read as an `f64`, which is exact for days of 100 centuries, and
        // `-14 μs` as the clock offset `-14` (docs/spec/02b-duration-parse.md).
        let offset = written.starts_with('-') && written.ends_with("μs");
        if (-100..100).contains(&duration.to_parts().0) && !(offset && written.len() <= 9) {
            assert_eq!(written.parse::<Duration>(), Ok(duration), "{written}");
        }
    }
    let _ = (text.parse::<Weekday>(), text.parse::<MonthName>(), text.parse::<TimeScale>());
    let _ = LeapSecondsFile::from_content(text.into());
    if let Ok(format) = description.parse::<Format>() {
        if let Ok(epoch) = Epoch::from_str_with_format(text, format) {
            let _ = Formatter::new(epoch, format).to_string();
        }
    }
});
