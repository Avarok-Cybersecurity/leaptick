# Compatibility with hifitime

leaptick matches the public API and the results of **hifitime 4.3.3**. What is matched is written down in
[spec/](spec/); how it is checked is in [design/04-proof.md](design/04-proof.md). "Same" means the same path,
signature, traits and result, to the last nanosecond and the last bit of an `f64`, except where a row says more.

## The API

| hifitime 4.3.3 | leaptick | Notes |
|---|---|---|
| `Epoch`, all 200 functions, `duration` and `time_scale`, operators, every formatting trait | same | `now` on `wasm32-unknown-unknown` is an error: see below |
| `Duration`, `Unit`, `Freq`, `TimeUnits`, `Frequencies` | same | |
| `TimeScale`, its 14 scales, names and numbers | same | |
| `Weekday`, `MonthName` | same | |
| `Polynomial`, `Epoch::precise_timescale_conversion` | same | |
| `TimeSeries` | same | also the behaviour when `next` and `next_back` are mixed |
| `efmt`: `Format`, `Formatter`, `consts` | same | |
| `leap_seconds`: `LatestLeapSeconds`, `LeapSecond`, `LeapSecondsFile`, `LeapSecondProvider` | same | without the functions that download |
| `ut1`: `Ut1Provider`, `DeltaTaiUt1`, the four methods of `Epoch` | same | without the functions that download |
| `HifitimeError`, `DurationError`, `ParsingError` | same | except for the type inside `Lexical`, and without `DownloadError` |
| `prelude`, the public constants, `is_gregorian_valid` | same | |
| feature `std` (default) | same | but `serde` is a feature of its own |
| feature `ut1` | same | |
| Rust | 1.83 | |

## What is not here

| hifitime 4.3.3 | Instead |
|---|---|
| `serde` as a part of `std` | ask for it: `features = ["serde"]`. The serialised form is the same |
| `LatestLeapSeconds::is_up_to_date`, `LeapSecondsFile::from_url` and `from_iana` (feature `lts`) | fetch the file your own way and use `from_path` or `from_content` |
| `Ut1Provider::download_from_jpl`, `download_short_from_jpl` (feature `ut1`) | the same with `from_eop_file` or `from_eop_data` |
| feature `python` | none |
| `tabled::Tabled`, `snafu::ErrorCompat` for some types | none; `std::error::Error` is there |
| the error type of `lexical-core` inside `ParsingError::Lexical` | `NumberError`, with the same variants where a text can lead to them |

A time library that opens network connections brings a web client and a TLS library into the build. That is why the
downloads were left out.

## Differences in behaviour

| Input | hifitime 4.3.3 | leaptick |
|---|---|---|
| A text, or a text and a format, that makes hifitime panic: `SEC inf TAI`, `1e400 s`, `SEC1IRN`, `10:20:30Z` with `%H:%M:%S%z` | panic | an error |
| `Weekday + u8` and `- u8` past 255 | a panic in builds with overflow checks | wraps, as it does there without them |
| Conversions to and from ET, TDB and TCB | use the sine of the platform's mathematics library | use one sine for every platform, so results are the same on all of them. Where a platform rounds differently, a result can differ by 1 ns or in the last place of an `f64`: for about one moment in 10^11 between two good libraries |
| `Epoch::now()` on `wasm32-unknown-unknown` | asks the browser | `SystemTimeError`; pass the time in |

The comparison that runs on every change finds no other difference. A difference that is not in this file is a bug: please open
an issue with the input.

## The same, and worth knowing

Results have to stay comparable, so these are kept. Most are choices that a user of either crate should know about.

**Leap seconds**

- The difference of two UTC epochs does not contain the leap seconds between them. Convert one to TAI to have them.
- TAI to UTC changes its offset when the TAI count reaches the number of the new UTC day, which is 10 to 36 s before
  that day begins in UTC. For that long, UTC made from another scale is 1 s behind: in the last 36 s of 2016, for example.
- `23:59:60` is accepted on the days that have it, and stored as `23:59:59`.
- Before 1972 UTC is equal to TAI in conversions. `leap_seconds(false)` knows the offsets of 1960 to 1971.

**Scales**

- TDB and ET use a short formula with one yearly term. Its rate constant is slightly smaller than the published one: 9 µs at most
  between 1972 and 2030, 31 µs in 1900 and 2100. Both formulas are within about 35 µs of the fuller one in
  [USNO Circular 179](https://arxiv.org/abs/astro-ph/0602086) between 1972 and 2030. ET is the formula of [NAIF's leap second kernel](https://naif.jpl.nasa.gov/pub/naif/generic_kernels/lsk/naif0012.tls).
- TCB is 13.7 µs ahead of its definition ([IAU 2006 Resolution B3](https://www.iau.org/static/resolutions/IAU2006_Resol3.pdf)) at the start of 1977.
- `from_jde_et` and `from_jde_tdb` are the same function and use a constant offset, up to 2.6 ms off.
- For TL and TCL the calendar and the Julian date disagree by 32 s.
- UT1 is not interpolated between the rows of the table, which is up to 4.4 ms. It carries the scale TAI, and an empty table gives TAI.

**Weeks and days**

- `weekday()`, `next()` and `previous()` use the day in TAI, which starts 37 s before the day in UTC.
- `weekday_in_time_scale` counts days from the zero of the scale. For GPST, GST, BDT and QZSST, which start on a Sunday, it is one day late.
- "Midnight" in ET and TDB is 12:00, because their zero is a noon.

**Text**

- `-16 μs`, as a duration of less than a millisecond below zero is written, is read as −16 hours.
- A year before 0 is written but cannot be read.
- With a [`Format`](https://docs.rs/leaptick/latest/leaptick/efmt/struct.Format.html), a `%T` at the end is not read: the result is UTC. `%S%z` loses the offset. Text after the
  last item can replace its value. [spec/05b-format-parse.md](spec/05b-format-parse.md) has every rule.
- Names of days and months are read as `Monday`, `monday` or `MONDAY`, and not in other mixtures.

**Series and rounding**

- `TimeSeries::len()` is one less than the number of epochs of an inclusive series.
- `ceil()` of an exact multiple goes to the next one.

The table of leap seconds, TT, TCG and the offsets of GPS, Galileo, BeiDou, QZSS and NavIC time were compared with the documents that
define them, and agree: [spec/15-primary-sources.md](spec/15-primary-sources.md) names each document, quotes
what it says and sizes every difference in this section.
