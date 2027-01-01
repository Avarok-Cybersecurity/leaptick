# 01 Public API: modules, types, traits, constants

Target: `hifitime` 4.3.3 with default features (`std`) plus `ut1` and `lts`. Taken from the published
rustdoc item pages and checked by compiling probes. The methods of `Epoch` are in 01b. Semantics are in the
files named in brackets. Items that exist only with the `python` feature are listed at the end and are out of scope.

## 1. Crate layout

Root items: `Duration`, `Epoch`, `Polynomial`, `TimeSeries`, `Freq`, `MonthName`, `TimeScale`, `Unit`, `Weekday`,
traits `Frequencies`, `TimeUnits`, fn `is_gregorian_valid`, the constants of section 6, and the re-exports
`DurationError`, `HifitimeError`, `ParsingError`. (There is no public `timeunits` module.)

| module | content |
|---|---|
| `efmt` | re-exports `Format`, `Formatter`; modules `consts`, `format` (`Format`), `formatter` (`Formatter`) |
| `efmt::consts` | `ISO8601`, `ISO8601_DATE`, `ISO8601_FLEX`, `ISO8601_ORDINAL`, `ISO8601_STD`, `RFC2822`, `RFC2822_LONG`, `RFC3339`, `RFC3339_FLEX`, each `pub const X: Format` |
| `errors` | `DurationError`, `HifitimeError`, `ParsingError` |
| `leap_seconds` | `LatestLeapSeconds`, `LeapSecond`, `LeapSecondsFile` (std), trait `LeapSecondProvider` |
| `ut1` (feature `ut1`) | `DeltaTaiUt1`, `Ut1Provider` |
| `prelude` | `Format, Formatter, Duration, DurationError, Epoch, Freq, Frequencies, HifitimeError, ParsingError, TimeScale, TimeSeries, TimeUnits, Unit, Weekday` (not `MonthName`, not `Polynomial`) |
| `initializers`, `ops`, `parse` | public but empty |

Features: `default = [std]`; `std` (serde, system clock, `String` outputs, `LeapSecondsFile`); `ut1 = [std]` plus
download code; `lts = [std, ut1]`; `python`. Without `std` the crate is `no_std`. No function carries a
`#[must_use]` in the published pages.

## 2. Types

| type | definition | size / align (64-bit) |
|---|---|---|
| `Duration` | struct, private fields | 16 / 8 |
| `Epoch` | `#[repr(C)] struct { pub duration: Duration, pub time_scale: TimeScale }` | 24 / 8, offsets 0 and 16 |
| `Unit` | enum `Nanosecond, Microsecond, Millisecond, Second, Minute, Hour, Day, Week, Century` = 0..8 | 1 / 1 |
| `Freq` | enum `GigaHertz, MegaHertz, KiloHertz, Hertz` = 0..3 | 1 / 1 |
| `TimeScale` | `#[non_exhaustive]` enum `TAI, TT, ET, TDB, UTC, GPST, GST, BDT, QZSST, IRNSST, TCG, TCB, TL, TCL` = 0..13 | 1 / 1 |
| `Weekday` | `#[repr(u8)]` enum `Monday` = 0 ... `Sunday` = 6 | 1 / 1 |
| `MonthName` | `#[repr(u8)]` enum `January` = 0 ... `December` = 11 | 1 / 1 |
| `Polynomial` | `struct { pub constant: Duration, pub rate: Duration, pub accel: Duration }` | 48 / 8 |
| `TimeSeries` | struct, private fields | 72 / 8 |
| `efmt::Format` | struct, private fields | 200 / 8 |
| `efmt::Formatter` | struct, private fields | 240 / 8 |
| `DurationError` | `#[non_exhaustive]` enum `Overflow, Underflow` | 1 / 1 |
| `HifitimeError` | `#[non_exhaustive]` enum, section 5 | 40 / 8 |
| `ParsingError` | `#[non_exhaustive]` enum, section 5 | 24 / 8 |
| `LeapSecond` | `#[repr(C)] struct { pub timestamp_tai_s: f64, pub delta_at: f64, pub announced_by_iers: bool }` | 24 / 8 |
| `LatestLeapSeconds` | struct, private fields | 24 / 8 |
| `LeapSecondsFile` | `struct { pub data: Vec<LeapSecond>, .. }` plus private fields | 40 / 8 |
| `Ut1Provider` | struct, private fields | 32 / 8 |
| `DeltaTaiUt1` | `struct { pub epoch: Epoch, pub delta_tai_minus_ut1: Duration }` | 40 / 8 |

`Option<Duration>` and `Option<Epoch>` are 24 bytes. Sizes are information, not a contract.

`u8` conversions: `TimeScale`: the `u8::from` numbering is **not** the discriminant: TAI 0, TT 1, ET 2, TDB 3, UTC 4, GPST 5, GST 6, BDT 7,
QZSST 8, TCG 9, TCB 10, TL 11, TCL 12, IRNSST 13; `From<u8>` is the inverse, any other value is TAI.
The `as u8` cast, `Ord` and `Hash` use the declaration order (IRNSST 9, TCG 10, TCB 11, TL 12, TCL 13).
`Unit`: 02, section 4. `MonthName`: 03, section 8. `Weekday`: `From<u8>` is `n mod 7`;
`From<i8>` is the non-negative `n mod 7` (-1 is Sunday); `u8::from` is the discriminant.

## 3. Trait implementations

All types are `Send, Sync, Unpin, UnwindSafe, RefUnwindSafe`.

| type | implements |
|---|---|
| `Duration` | Clone Copy Default PartialEq Eq PartialOrd Ord Hash Debug Display LowerExp FromStr Serialize Deserialize |
| `Epoch` | Clone Copy Default PartialEq Eq PartialOrd Ord Hash Debug Display LowerHex UpperHex LowerExp UpperExp Octal Pointer FromStr Serialize Deserialize |
| `Unit`, `Freq` | Clone Copy Default PartialEq Eq PartialOrd Ord Debug (no Hash, no serde) |
| `TimeScale` | Clone Copy Default PartialEq Eq PartialOrd Ord Hash Debug Display LowerHex FromStr Serialize Deserialize |
| `Weekday`, `MonthName` | Clone Copy Default PartialEq Eq PartialOrd Ord Debug Display LowerHex FromStr Serialize Deserialize (no Hash) |
| `Polynomial` | Clone Copy PartialEq Eq PartialOrd Ord Hash Debug Display Serialize Deserialize (no Default) |
| `TimeSeries` | Clone PartialEq Eq Debug Display LowerHex UpperHex LowerExp UpperExp Octal Pointer Iterator DoubleEndedIterator ExactSizeIterator |
| `Format` | Clone Copy Default PartialEq Debug FromStr (no Display, no Eq) |
| `Formatter` | Clone Copy PartialEq Debug Display |
| the three errors | PartialEq Debug Display `core::error::Error` (no Clone, no Eq); also `snafu::ErrorCompat` |
| `LeapSecond` | Clone Copy PartialEq Debug |
| `LatestLeapSeconds`, `LeapSecondsFile` | Clone Default Debug Iterator DoubleEndedIterator `Index<usize, Output = LeapSecond>` `LeapSecondProvider` |
| `Ut1Provider` | Clone Default Debug Display Iterator DoubleEndedIterator `Index<usize, Output = DeltaTaiUt1>`; `&Ut1Provider: IntoIterator<Item = &DeltaTaiUt1>` |
| `DeltaTaiUt1` | Clone Copy Default Debug, and `tabled::Tabled` with feature `ut1` |

Defaults: `Duration` 0; `Epoch` 0 in TAI; `Unit::Second`; `Freq::Hertz`; `TimeScale::TAI`; `Weekday::Monday`; `MonthName::January`; `Format` empty.

Operators and conversions:

| left | operators | right -> result |
|---|---|---|
| `Duration` | `+ - += -=` | `Duration`, `Unit` -> `Duration` |
| `Duration` | `* /` | `i64`, `f64` -> `Duration` (no `*=`, `/=`) |
| `i64`, `f64` | `*` | `Duration`, `Unit`, `Freq` -> `Duration` |
| `Duration` | unary `-`; `==`, `partial_cmp` with `Unit` | |
| `Unit` | `+ -` `Unit`; `*` `i64`, `f64` | -> `Duration` |
| `Freq` | `*` | `i64`, `f64` -> `Duration` |
| `Epoch` | `+ - += -=` | `Duration`, `Unit` -> `Epoch` |
| `Epoch` | `+` | `f64` (seconds) -> `Epoch` |
| `Epoch` | `-` | `Epoch` -> `Duration` |
| `Weekday` | `+` | `Weekday`, `u8` -> `Weekday`; `+= u8` |
| `Weekday` | `-` | `u8` -> `Weekday`; `Weekday` -> `Duration`; `-= u8` |

`From`: `core::time::Duration` <-> `Duration`; `u8` <-> `Unit` (also `From<&Unit> for u8`); `u8` <-> `TimeScale`; `u8` <-> `Weekday`;
`i8` -> `Weekday`; `u8` -> `MonthName`; `(f64, f64, f64)` <-> `Polynomial`.
`FromStr::Err`: `HifitimeError` for `Duration` and `Epoch`; `ParsingError` for `TimeScale`, `Weekday`, `MonthName`, `Format`.

## 4. Inherent functions (except `Epoch`)

`const` marks a `const fn`.

`Duration` [02]: associated constants `ZERO, MAX, MIN, EPSILON, MIN_POSITIVE, MIN_NEGATIVE: Duration`.
- const `from_parts(centuries: i16, nanoseconds: u64) -> Self`, const `from_total_nanoseconds(nanos: i128) -> Self`, const `from_truncated_nanoseconds(nanos: i64) -> Self`
- const `from_days, from_hours, from_seconds, from_milliseconds, from_microseconds, from_nanoseconds (value: f64) -> Self`
- `compose(sign: i8, days: u64, hours: u64, minutes: u64, seconds: u64, milliseconds: u64, microseconds: u64, nanoseconds: u64) -> Self`; `compose_f64(sign: i8, ...: f64 x 7) -> Self`; `from_tz_offset(sign: i8, hours: i64, minutes: i64) -> Self`
- const `to_parts(&self) -> (i16, u64)`, `total_nanoseconds(&self) -> i128`, `try_truncated_nanoseconds(&self) -> Result<i64, HifitimeError>`, `truncated_nanoseconds(&self) -> i64`
- `to_seconds(&self) -> f64`, `to_unit(&self, unit: Unit) -> f64`, `abs(&self) -> Self`, const `signum(&self) -> i8`, const `is_negative(&self) -> bool`
- `decompose(&self) -> (i8, u64, u64, u64, u64, u64, u64, u64)`, `subdivision(&self, unit: Unit) -> Option<Duration>`
- `floor, ceil, round (&self, duration: Self) -> Self`, `approx(&self) -> Self`, `min, max (self, other: Self) -> Self`

`Unit` [02]: `in_seconds(&self) -> f64`, `from_seconds(&self) -> f64`.

`TimeScale` [10]: const `is_gnss(&self) -> bool`, const `uses_leap_seconds(&self) -> bool`, const `is_relativistic(&self) -> bool`, const `reference_epoch(self) -> Epoch`, const `reference_epoch_tai(self) -> Epoch`.
`is_gnss`: GPST, GST, BDT, QZSST, IRNSST. `uses_leap_seconds`: UTC only. `is_relativistic`: TCG, TCB, TL, TCL (not ET, TDB).

`Polynomial` [10 series]: `correction_duration(&self, time_interval: Duration) -> Duration`, `from_constant_offset(constant: Duration) -> Self`, `from_constant_offset_nanoseconds(nanos: f64) -> Self`, `from_offset_and_rate(constant: Duration, rate: Duration) -> Self`, `from_offset_rate_nanoseconds(offset_ns: f64, drift_ns_s: f64) -> Self`.

`TimeSeries` [06]: `exclusive(start: Epoch, end: Epoch, step: Duration) -> TimeSeries`, `inclusive(...)` same, `first_epoch(&self) -> Epoch`, `last_epoch(&self) -> Epoch`.

`Format` [04, 05]: `parse(&self, s_in: &str) -> Result<Epoch, HifitimeError>`.
`Formatter` [04]: `new(epoch: Epoch, format: Format) -> Self`, `with_timezone(epoch: Epoch, offset: Duration, format: Format) -> Self`, `to_time_scale(epoch: Epoch, format: Format, time_scale: TimeScale) -> Self`, `set_timezone(&mut self, offset: Duration)`.

`LeapSecond`: const `new(timestamp_tai_s: f64, delta_at: f64, announced: bool) -> Self`.
`LatestLeapSeconds`: `is_up_to_date(&self) -> Result<bool, HifitimeError>` (feature `lts`).
`LeapSecondsFile`: `from_path<P: AsRef<Path>>(path: P) -> Result<Self, HifitimeError>`, `from_content(contents: String) -> Result<Self, HifitimeError>`; feature `lts`: `from_url(url: &str) -> Result<Self, HifitimeError>`, `from_iana() -> Result<Self, HifitimeError>`.
`Ut1Provider`: `as_slice(&self) -> &[DeltaTaiUt1]`, `download_short_from_jpl() -> Result<Self, HifitimeError>`, `download_from_jpl(version: &str) -> Result<Self, HifitimeError>`, `from_eop_file(path: &str) -> Result<Self, HifitimeError>`, `from_eop_data(contents: String) -> Result<Self, HifitimeError>`.

Free function: `pub const fn is_gregorian_valid(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8, nanos: u32) -> bool` [03].

Traits (all methods provided):
- `pub trait TimeUnits: Copy + Mul<Unit, Output = Duration>`: `centuries weeks days hours minutes seconds milliseconds microseconds nanoseconds (self) -> Duration`; implemented for `i64`, `f64`.
- `pub trait Frequencies: Copy + Mul<Freq, Output = Duration>`: `GHz MHz kHz Hz (self) -> Duration`; for `i64`, `f64`.
- `pub trait LeapSecondProvider: DoubleEndedIterator<Item = LeapSecond> + Index<usize> {}` (usable as `dyn` with `Output` named).

Serde, errors, constants and the Python-only list: 01c.
