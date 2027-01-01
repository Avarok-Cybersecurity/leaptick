# 01b Public API: methods of `Epoch`

Signatures from the published rustdoc of 4.3.3. `const` marks a `const fn`; all others are plain. "std" and "ut1" name the
feature that is required. In the lists, `f(a: T) -> R` with several names in front means one function per name.

## Calendar [03]

`Date7 = (year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8, nanos: u32)` stands for seven separate arguments;
`Date6` is the same without `nanos`; `Date3 = (year: i32, month: u8, day: u8)`.

- `maybe_from_gregorian(Date7, time_scale: TimeScale) -> Result<Self, HifitimeError>`
- `maybe_from_gregorian_tai, maybe_from_gregorian_utc (Date7) -> Result<Self, HifitimeError>`
- `from_gregorian(Date7, time_scale: TimeScale) -> Self`; `from_gregorian_tai, from_gregorian_utc (Date7) -> Self`
- `from_gregorian_hms(Date6, time_scale: TimeScale) -> Self`; `from_gregorian_tai_hms, from_gregorian_utc_hms (Date6) -> Self`
- `from_gregorian_at_midnight, from_gregorian_at_noon (Date3, time_scale: TimeScale) -> Self`
- `from_gregorian_tai_at_midnight, from_gregorian_tai_at_noon, from_gregorian_utc_at_midnight, from_gregorian_utc_at_noon (Date3) -> Self`
- `from_day_of_year(year: i32, days: f64, time_scale: TimeScale) -> Self`
- `to_gregorian(&self, time_scale: TimeScale) -> (i32, u8, u8, u8, u8, u8, u32)`; `to_gregorian_utc, to_gregorian_tai (&self)` -> same tuple
- `year(&self) -> i32`, `day_of_month(&self) -> u8`, `month_name(&self) -> MonthName`
- `hours, minutes, seconds, milliseconds, microseconds, nanoseconds (&self) -> u64`
- `duration_in_year(&self) -> Duration`, `day_of_year(&self) -> f64`, `year_days_of_year(&self) -> (i32, f64)`
- `with_hms, with_hms_strict (&self, hours: u64, minutes: u64, seconds: u64) -> Self`
- `with_hms_from, with_hms_strict_from, with_time_from (&self, other: Self) -> Self`

## Comparison and rounding [03]

- `min, max (&self, other: Self) -> Self`
- `floor, ceil, round (&self, duration: Duration) -> Self`

## Text [04, 05]

- `from_gregorian_str(s_in: &str) -> Result<Self, HifitimeError>`
- `from_str_with_format(s_in: &str, format: Format) -> Result<Self, HifitimeError>`
- `from_format_str(s_in: &str, format_str: &str) -> Result<Self, HifitimeError>`
- std: `to_gregorian_str(&self, time_scale: TimeScale) -> String`, `to_isoformat(&self) -> String`, `to_rfc3339(&self) -> String`

## Scales and raw durations [files 10 and up]

- const `from_duration(duration: Duration, ts: TimeScale) -> Self`, const `from_tai_duration(duration: Duration) -> Self`
- `to_time_scale(&self, ts: TimeScale) -> Self`, `to_duration_in_time_scale(&self, ts: TimeScale) -> Duration`, `to_duration_since_j1900(&self) -> Duration`
- `from_tai_parts(centuries: i16, nanoseconds: u64) -> Self`, `to_tai_parts(&self) -> (i16, u64)`
- `from_X_duration(duration: Duration) -> Self` for X = `utc tt gpst qzsst gst bdt ptp unix`; `from_et_duration, from_tdb_duration (duration_since_j2000: Duration) -> Self`
- `from_X_seconds(seconds: f64) -> Self` for X = `tai utc tt gpst qzsst gst bdt ptp unix`; `from_et_seconds(seconds_since_j2000: f64) -> Epoch`, `from_tdb_seconds(seconds_j2000: f64) -> Epoch`; `from_unix_milliseconds(millisecond: f64) -> Self`
- `from_X_days(days: f64) -> Self` for X = `tai utc gpst qzsst gst bdt`
- `from_X_nanoseconds(nanoseconds: u64) -> Self` for X = `gpst qzsst gst bdt ptp`
- `from_mjd_X(days: f64) -> Self` for X = `tai utc gpst qzsst gst bdt`; `from_mjd_in_time_scale(days: f64, time_scale: TimeScale) -> Self`
- `from_jde_X(days: f64) -> Self` for X = `tai utc gpst qzsst gst bdt et tdb`; `from_jde_in_time_scale(days: f64, time_scale: TimeScale) -> Self`
- `to_X_duration(&self) -> Duration` for X = `tai utc tt gpst qzsst irnss gst bdt unix et tdb tcg tcb jde_tai jde_utc jde_tt mjd_tt jde_et jde_tdb`
- `to_X_seconds(&self) -> f64` for X = `tai utc tt gpst qzsst irnss gst bdt unix et tdb tcg tcb mjd_tai mjd_utc jde_tai jde_utc`; `to_unix_milliseconds(&self) -> f64`
- `to_X_days(&self) -> f64` for X = `tai utc tt gpst qzsst irnss gst bdt unix mjd_tai mjd_utc mjd_tt jde_tai jde_utc jde_tt jde_et jde_tdb`
- `to_X(&self, unit: Unit) -> f64` for X = `tai utc unix mjd_tai mjd_utc jde_tai jde_et`
- `to_X_nanoseconds(&self) -> Result<u64, HifitimeError>` for X = `gpst qzsst irnss gst bdt`
- `to_tt_centuries_j2k(&self) -> f64`, `to_tt_since_j2k(&self) -> Duration`
- `to_tdb_days_since_j2000, to_tdb_centuries_since_j2000, to_et_days_since_j2000, to_et_centuries_since_j2000 (&self) -> f64`
- `precise_timescale_conversion(&self, forward: bool, reference_epoch: Self, polynomial: Polynomial, target: TimeScale) -> Result<Self, HifitimeError>`

Not present, although one might look for them: constructors for IRNSST, TCG, TCB, TL, TCL by name, `to_ptp_*`, `from_unix_nanoseconds`, `to_mjd_tai_duration`, `to_mjd_utc_duration`, `to_jde_tt_seconds`.

## Leap seconds

- `leap_seconds_iers(&self) -> i32`, `leap_seconds(&self, iers_only: bool) -> Option<f64>`
- `leap_seconds_with<L: LeapSecondProvider>(&self, iers_only: bool, provider: L) -> Option<f64>`

## Weeks

- `from_time_of_week(week: u32, nanoseconds: u64, time_scale: TimeScale) -> Self`, `from_time_of_week_utc(week: u32, nanoseconds: u64) -> Self`, `to_time_of_week(&self) -> (u32, u64)`
- `weekday, weekday_utc (&self) -> Weekday`, `weekday_in_time_scale(&self, time_scale: TimeScale) -> Weekday`
- `next, next_weekday_at_midnight, next_weekday_at_noon, previous, previous_weekday_at_midnight, previous_weekday_at_noon (&self, weekday: Weekday) -> Self`

## System clock and UT1

- std: `now() -> Result<Self, HifitimeError>`: the system clock read as UTC (result in scale UTC). `HifitimeError::SystemTimeError`
  ("epoch initialization from system time failed") is the variant for a failing clock; the failure itself was not provoked.
- ut1: `from_ut1_duration(duration: Duration, provider: &Ut1Provider) -> Self`, `ut1_offset(&self, provider: &Ut1Provider) -> Option<Duration>`, `to_ut1_duration(&self, provider: &Ut1Provider) -> Duration`, `to_ut1(&self, provider: &Ut1Provider) -> Self`
