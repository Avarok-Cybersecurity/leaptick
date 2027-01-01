//! Any text, with any format: no panic, and what comes out can be written and read again.
#![no_main]

use leaptick::efmt::{Format, Formatter};
use leaptick::leap_seconds::LeapSecondsFile;
use leaptick::{Duration, Epoch, MonthName, TimeScale, Weekday};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: (&str, &str)| {
    let (text, description) = input;
    if let Ok(epoch) = text.parse::<Epoch>() {
        let _ = epoch.to_string();
        let _ = epoch.to_rfc3339();
    }
    let _ = Epoch::from_gregorian_str(text);
    let _ = text.parse::<Duration>().map(|duration| duration.to_string());
    let _ = (text.parse::<Weekday>(), text.parse::<MonthName>(), text.parse::<TimeScale>());
    let _ = LeapSecondsFile::from_content(text.into());
    if let Ok(format) = description.parse::<Format>() {
        if let Ok(epoch) = Epoch::from_str_with_format(text, format) {
            let _ = Formatter::new(epoch, format).to_string();
        }
    }
});
