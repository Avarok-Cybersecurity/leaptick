# 01c Serde, errors, constants, Python-only items

## 1. Serde (feature `std`)

| type | serialised as | JSON example |
|---|---|---|
| `Duration` | string, its `Display` | `"-5 h 256 ms"`, `"0 ns"` |
| `Epoch` | string, its `Display` (own scale) | `"2020-01-01T00:00:00 UTC"`, `"2020-01-01T00:01:09.183901020 TDB"` |
| `TimeScale`, `Weekday`, `MonthName` | unit variant, the variant name | `"UTC"`, `"IRNSST"`, `"Monday"`, `"May"` |
| `Polynomial` | struct with fields in this order | `{"constant":"1 ns","rate":"0 ns","accel":"0 ns"}` |

No other type implements serde. Deserialisation:
- `Duration`, `Epoch`: a string, parsed by `FromStr`; its error text becomes the custom error message (`"1 foo"` -> `UnknownOrMissingUnit, unknown unit`).
  Another JSON type: `invalid type: integer `5`, expected a string`.
- the three enums: exact variant names only (not the forms of `FromStr`): `"GPS"` -> ``unknown variant `GPS`, expected one of `TAI`, `TT`, ...`` in declaration order.
- `Polynomial`: map or sequence of three; missing field is an error; unknown fields are ignored.

## 2. Errors

`Display` texts are exact.

`DurationError`: `Overflow` -> "Overflow", `Underflow` -> "Underflow".

`HifitimeError`:

| variant | Display | `source()` |
|---|---|---|
| `InvalidGregorianDate` | `InvalidGregorianDate` | none |
| `Parse { source: ParsingError, details: &'static str }` | `<source>, <details>` | the `ParsingError` |
| `SystemTimeError` | `epoch initialization from system time failed` | none |
| `Duration { source: DurationError }` | `epoch computation failed because <source>` | the `DurationError` |
| `PythonError { reason: String }` | python feature only | |

`ParsingError` (Display is always just the variant name, whatever the fields hold; `source()` is none):
`ParseIntError { err: core::num::ParseIntError }`, `NothingToParse`, `ValueError`, `TimeSystem`, `ISO8601`, `Lexical { err: lexical_core::Error }`,
`UnknownFormat`, `UnknownOrMissingUnit`, `UnsupportedTimeSystem`, `UnknownWeekday`, `UnknownMonthName`, `UnknownToken { token: char }`,
`UnexpectedCharacter { found: char, option1: Option<char>, option2: Option<char> }`, `WeekdayMismatch { found: Weekday, expected: Weekday }`,
`InvalidTimezone`, `InOut { err: std::io::ErrorKind }` (std), `DownloadError { code: u16 }` (ut1).

`Debug` is as derived. `Lexical` exposes a type of the third-party crate `lexical-core` 1.x, and the errors implement
`snafu::ErrorCompat` (its `backtrace()` is `None`); a replacement without dependencies needs its own error type in that field.

## 3. Constants (all at the crate root, `pub const`)

`f64`, with the exact bits where the decimal text could be misread:

| name | value |
|---|---|
| `DAYS_PER_CENTURY` / `DAYS_PER_WEEK` / `DAYS_PER_YEAR` / `DAYS_PER_YEAR_NLD` | 36525.0 / 7.0 / 365.25 / 365.0 |
| `SECONDS_PER_MINUTE` / `SECONDS_PER_HOUR` / `SECONDS_PER_DAY` | 60.0 / 3600.0 / 86400.0 |
| `SECONDS_PER_YEAR` / `SECONDS_PER_CENTURY` | 31557600.0 / 3155760000.0 |
| `SECONDS_PER_SIDEREAL_YEAR` | 31558150.0 |
| `SECONDS_PER_TROPICAL_YEAR` | 31556925.9747 (`417e1853df985f07`) |
| `MJD_OFFSET` / `MJD_J1900` / `MJD_J2000` | 2400000.5 / 15020.0 / 51544.5 |
| `JD_J1900` / `JD_J1900_NOON` / `JD_J2000` | 2415020.0 / 2415020.5 / 2451545.0 |
| `SECONDS_GPS_TAI_OFFSET` | 2524953619.0 |
| `SECONDS_GST_TAI_OFFSET` | 3144268819.0 |
| `SECONDS_BDT_TAI_OFFSET` | 3345062433.0 |
| `DAYS_GPS_TAI_OFFSET` | 29224.000219907408 (`40dc8a00039a5bc8`) = 2524953619.0 / 86400.0 |
| `NAIF_K` / `NAIF_EB` / `NAIF_M0` / `NAIF_M1` | 1.657e-3 / 1.671e-2 / 6.239996 / 1.99096871e-7 |
| `LB` | 1.550519768e-8 (`3e50a60949f9cf0c`) |
| `LG` | 6.969290134e-10 (`3e07f2409f5ddc8f`) |
| `ELB` | 1.550519792041116e-8 (`3e50a6094e4e8272`) |
| `TDB0_S` | -6.55e-5 (`bf112ba16e7a311f`) |

`i64`: `DAYS_PER_CENTURY_I64` 36525, `DAYS_PER_WEEK_I64` 7, `SECONDS_PER_DAY_I64` 86400, `SECONDS_PER_YEAR_I64` 31557600,
`ET_EPOCH_S` 3155716800, `SECONDS_GPS_TAI_OFFSET_I64` 2524953619, `SECONDS_GST_TAI_OFFSET_I64` 3144268819, `SECONDS_BDT_TAI_OFFSET_I64` 3345062433.

`u64`: `DAYS_PER_CENTURY_U64` 36525, `NANOSECONDS_PER_MICROSECOND` 10^3, `NANOSECONDS_PER_MILLISECOND` 10^6, `NANOSECONDS_PER_SECOND` 10^9,
`NANOSECONDS_PER_MINUTE` 6e10, `NANOSECONDS_PER_HOUR` 3.6e12, `NANOSECONDS_PER_DAY` 8.64e13, `NANOSECONDS_PER_CENTURY` 3155760000000000000.

`Epoch` (parts of `duration`, scale):

| name | parts | scale | Display |
|---|---|---|---|
| `J1900_REF_EPOCH` | (-1, 3155716800000000000) | **TT** | 1899-12-31T12:00:00 TT |
| `J2000_REF_EPOCH` | (0, 3155716800000000000) | **TT** | 2000-01-01T12:00:00 TT |
| `GPST_REF_EPOCH`, `QZSST_REF_EPOCH` | (0, 2524953619000000000) | TAI | 1980-01-06T00:00:19 TAI |
| `GST_REF_EPOCH` | (0, 3144268819000000000) | TAI | 1999-08-22T00:00:19 TAI |
| `BDT_REF_EPOCH` | (1, 189302433000000000) | TAI | 2006-01-01T00:00:33 TAI |
| `UNIX_REF_EPOCH` | (0, 2208988800000000000) | TAI | 1970-01-01T00:00:00 TAI |

The published text calls the two J epochs "TAI" and the first one "1900-01-01 at noon"; the values are as shown.

## 4. Hash, order, equality

- `Duration`: `Hash` writes `i16` then `u64`; order and equality are those of the number of nanoseconds.
- `Epoch`: 03, section 7. `TimeScale`: `Hash` writes the discriminant as `isize` (as derived). `Polynomial`: derived, in field order.
- Enums: derived order = declaration order.

## 5. Python-only items (out of scope)

Module `python` (`PyDurationError`, `PyHifitimeError`, `PyParsingError`); all methods whose name starts with `py_` and `__new__`;
`Epoch::leap_seconds_with_file`; `Ut1Provider::as_list`; `HifitimeError::PythonError`; the pyo3 trait implementations
on `Duration, Epoch, Unit, Freq, TimeScale, Weekday, MonthName, Polynomial, TimeSeries, LatestLeapSeconds, LeapSecondsFile, Ut1Provider`.
