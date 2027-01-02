//! Any two durations on any two scales: no panic, no overflow, and the laws that hold exactly: sums and
//! differences are those of the counts of nanoseconds, cut to the range.
#![no_main]

use leaptick::{Duration, Epoch, TimeScale, TimeSeries};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: (i16, u64, i16, u64, u8, u8)| {
    let (c1, n1, c2, n2, from, to) = input;
    let (a, b) = (Duration::from_parts(c1, n1), Duration::from_parts(c2, n2));
    assert_eq!(a + b, b + a);
    assert_eq!(a.cmp(&b), a.total_nanoseconds().cmp(&b.total_nanoseconds()));
    assert_eq!(Duration::from_total_nanoseconds(a.total_nanoseconds()), a);
    let (total, other) = (a.total_nanoseconds(), b.total_nanoseconds());
    assert_eq!(a + b, Duration::from_total_nanoseconds(total + other));
    assert_eq!(a - b, Duration::from_total_nanoseconds(total - other));
    if let Ok(nanoseconds) = i64::try_from(total) {
        assert_eq!(Duration::from_truncated_nanoseconds(nanoseconds), a);
    }
    let _ = (a.round(b), a.floor(b), a.ceil(b), a.approx(), a.decompose(), a * 7, a * 0.37);

    let (from, to) = (TimeScale::from(from), TimeScale::from(to));
    let epoch = Epoch::from_duration(a, from);
    let other = epoch.to_time_scale(to);
    let _ = (other - epoch, other.partial_cmp(&epoch), epoch.year(), epoch.day_of_year());
    let _ = (epoch.to_time_of_week(), epoch.weekday(), epoch.to_et_seconds(), epoch.to_rfc3339());
    let (year, month, day, hour, minute, second, nanosecond) = epoch.to_gregorian(from);
    let again =
        Epoch::maybe_from_gregorian(year, month, day, hour, minute, second, nanosecond, from);
    // Closer to the limits, the offset of the scale does not fit.
    if a.to_parts().0.unsigned_abs() < 32_766 {
        assert_eq!(again.map(|epoch| epoch.duration), Ok(a));
    }
    let _ = TimeSeries::inclusive(epoch, other, b).take(4).count();
    let _ = TimeSeries::exclusive(epoch, other, b).rev().take(4).count();
});
