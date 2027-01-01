# 11. Leap seconds

Observed with hifitime 4.3.3. Times are ns counts as in section 10.

## 11.1 The built-in table

`LatestLeapSeconds::default()` yields 42 `LeapSecond { timestamp_tai_s: f64, delta_at: f64,
announced_by_iers: bool }`, oldest first. Despite the field name, `timestamp_tai_s` is the
count of 86400 s **UTC** days since 1900-01-01 (the NTP timestamp of the IERS list).
The `delta_at` column is the shortest decimal that parses to the exact f64.

| i | timestamp_tai_s | UTC day | delta_at | bits | IERS |
|---|---|---|---|---|---|
| 0 | 1893369600 | 1960-01-01 | 1.417818 | 3ff6af61ed5ae1ce | no |
| 1 | 1924992000 | 1961-01-01 | 1.422818 | 3ff6c3dccea28fe2 | no |
| 2 | 1943308800 | 1961-08-01 | 1.372818 | 3ff5f71001d5c316 | no |
| 3 | 1956528000 | 1962-01-01 | 1.845858 | 3ffd88a265f0f5a1 | no |
| 4 | 2014329600 | 1963-11-01 | 1.945858 | 3fff223bff8a8f3b | no |
| 5 | 2019600000 | 1964-01-01 | 3.24013 | 4009ebc947064ecf | no |
| 6 | 2027462400 | 1964-04-01 | 3.34013 | 400ab89613d31b9b | no |
| 7 | 2040681600 | 1964-09-01 | 3.44013 | 400b8562e09fe868 | no |
| 8 | 2051222400 | 1965-01-01 | 3.54013 | 400c522fad6cb535 | no |
| 9 | 2056320000 | 1965-03-01 | 3.64013 | 400d1efc7a398202 | no |
| 10 | 2066860800 | 1965-07-01 | 3.74013 | 400debc947064ecf | no |
| 11 | 2072217600 | 1965-09-01 | 3.84013 | 400eb89613d31b9b | no |
| 12 | 2082758400 | 1966-01-01 | 4.31317 | 401140afa2f05a71 | no |
| 13 | 2148508800 | 1968-02-01 | 4.21317 | 4010da493c89f40a | no |
| 14 | 2272060800 | 1972-01-01 | 10.0 | 4024000000000000 | yes |
| 15 | 2287785600 | 1972-07-01 | 11.0 | 4026000000000000 | yes |
| 16 | 2303683200 | 1973-01-01 | 12.0 | 4028000000000000 | yes |
| 17 | 2335219200 | 1974-01-01 | 13.0 | 402a000000000000 | yes |
| 18 | 2366755200 | 1975-01-01 | 14.0 | 402c000000000000 | yes |
| 19 | 2398291200 | 1976-01-01 | 15.0 | 402e000000000000 | yes |
| 20 | 2429913600 | 1977-01-01 | 16.0 | 4030000000000000 | yes |
| 21 | 2461449600 | 1978-01-01 | 17.0 | 4031000000000000 | yes |
| 22 | 2492985600 | 1979-01-01 | 18.0 | 4032000000000000 | yes |
| 23 | 2524521600 | 1980-01-01 | 19.0 | 4033000000000000 | yes |
| 24 | 2571782400 | 1981-07-01 | 20.0 | 4034000000000000 | yes |
| 25 | 2603318400 | 1982-07-01 | 21.0 | 4035000000000000 | yes |
| 26 | 2634854400 | 1983-07-01 | 22.0 | 4036000000000000 | yes |
| 27 | 2698012800 | 1985-07-01 | 23.0 | 4037000000000000 | yes |
| 28 | 2776982400 | 1988-01-01 | 24.0 | 4038000000000000 | yes |
| 29 | 2840140800 | 1990-01-01 | 25.0 | 4039000000000000 | yes |
| 30 | 2871676800 | 1991-01-01 | 26.0 | 403a000000000000 | yes |
| 31 | 2918937600 | 1992-07-01 | 27.0 | 403b000000000000 | yes |
| 32 | 2950473600 | 1993-07-01 | 28.0 | 403c000000000000 | yes |
| 33 | 2982009600 | 1994-07-01 | 29.0 | 403d000000000000 | yes |
| 34 | 3029443200 | 1996-01-01 | 30.0 | 403e000000000000 | yes |
| 35 | 3076704000 | 1997-07-01 | 31.0 | 403f000000000000 | yes |
| 36 | 3124137600 | 1999-01-01 | 32.0 | 4040000000000000 | yes |
| 37 | 3345062400 | 2006-01-01 | 33.0 | 4040800000000000 | yes |
| 38 | 3439756800 | 2009-01-01 | 34.0 | 4041000000000000 | yes |
| 39 | 3550089600 | 2012-07-01 | 35.0 | 4041800000000000 | yes |
| 40 | 3644697600 | 2015-07-01 | 36.0 | 4042000000000000 | yes |
| 41 | 3692217600 | 2017-01-01 | 37.0 | 4042800000000000 | yes |

Rows 0-13 are constants; the drift terms that the real 1960-1971 definition had are absent.

## 11.2 The step function used for conversions

`L(c)` = 0 for `c < 2272060800e9`, else `1e9 * delta_at` of the last IERS row whose
`timestamp_tai_s * 1e9 <= c`. The comparison is exact to 1 ns and inclusive.
Rows 0-13 never take part in a conversion, so:

- before 1972-01-01 UTC and TAI are the same count (offset 0), at any distance in the past;
- on 1972-01-01 the offset jumps from 0 to 10 s;
- after 2017-01-01 the offset stays 37 s for ever.

## 11.3 The seconds around a leap: two different switch points

Let `T` be a table timestamp, `p` the offset before it (0 in 1972, else `D-1`) and `D` the
offset after it, all in seconds.

- UTC to TAI switches at UTC count `T`. That is correct: the label 00:00:00 UTC.
- TAI to UTC switches at **TAI** count `T`, which is `D` seconds before the instant that
  has the UTC label 00:00:00 and `p` seconds before the true start of 23:59:60.

So for TAI counts in `[T, T+p)` the UTC value is one second smaller than the published
definition gives (for 1972 `p` = 0 and the interval is empty), and the repeated second is the
one *ending at* TAI `T`, not 23:59:60. In 1972 ten seconds are repeated. Example, `T` = 2017-01-01, p = 36, D = 37:

| TAI | UTC returned | UTC by definition |
|---|---|---|
| 2016-12-31T23:59:59 | 23:59:23 | 23:59:23 |
| 2017-01-01T00:00:00 | 23:59:**23** | 23:59:24 |
| 2017-01-01T00:00:35 | 23:59:**58** | 23:59:59 |
| 2017-01-01T00:00:36 | 23:59:59 | 23:59:60 |
| 2017-01-01T00:00:37 | 2017-01-01T00:00:00 | 2017-01-01T00:00:00 |

Round trips, exactly:

- UTC -> TAI -> UTC returns the input, except for UTC counts in `[T-p, T)`, where the result
  is **1 s less**. For 1972 the interval is empty.
- TAI -> UTC -> TAI returns the input, except for TAI counts in `[T, T+D)`, where the result
  is `D-p` seconds less (1 s, or 10 s in 1972).

Checked at 1 ns steps, 20,000 each side of eight points around each of the 28 leap seconds
(8,960,224 inputs): 0 mismatches against this model. The same holds for every other scale
converted to UTC, as all go through TAI.

Two UTC counts one second apart never map to one TAI instant, so the UTC -> TAI direction is
injective; its image skips the TAI interval `[T+p, T+D)`, that is 23:59:60 itself.

## 11.4 23:59:60

- There is no representation of the inserted second. A UTC epoch is a count of 86400 s days.
- Accepting: in UTC only, second 60 is valid when the time is 23:59 and the day is the one
  before an IERS row (28 dates, from **1971-12-31** to 2016-12-31; on 1971-12-31 no leap second
  took place). The same label in any other scale, on any other day or minute, or with second
  61, is `HifitimeError::InvalidGregorianDate`.
- Storing: 23:59:60.x is stored as **23:59:59.x**. `23:59:60` and `23:59:59` of the same day
  are equal, and both print as `23:59:59`.
- The rule applies to the fields as written, before a UTC offset is applied:
  `2016-12-31T18:59:60-05:00` is rejected.
- Output never contains `:60`, from any function, for any instant.
- With second 60 the nanosecond argument 1_000_000_000 is accepted and gives the next midnight.

## 11.5 Methods of `Epoch`

`x` = `to_tai(self)`. Note that the argument is the TAI count even for a UTC epoch.

- `leap_seconds_with(iers_only, provider) -> Option<f64>`: walk the provider from the back;
  return `delta_at` of the first row with `x >= Duration(timestamp_tai_s seconds)` and
  (`!iers_only` or `announced_by_iers`). `None` if there is none.
  The timestamp is turned into a `Duration` by the usual f64-seconds product (a sub-ns
  fraction is lost; NaN or infinity panics with
  `Attempted to create a Duration from a non-finite number`).
  An unsorted list is not sorted: the last matching row in list order wins.
  Rows already consumed from the iterator at either end are not considered.
- `leap_seconds(iers_only)`: the same with the built-in table.
  `iers_only = true`: `None` before 1972-01-01 TAI, then 10.0 to 37.0.
  `iers_only = false`: `None` before 1960-01-01, then also rows 0-13.
- `leap_seconds_iers() -> i32`: `leap_seconds(true)` with `None` as 0.

For a UTC epoch the switch is therefore at UTC count `T - p` (36 s before midnight in 2016),
whereas `to_time_scale(TAI)` of the same epoch switches at `T`.

## 11.6 `LeapSecondProvider`, `LatestLeapSeconds`, `LeapSecond`

`trait LeapSecondProvider: DoubleEndedIterator<Item = LeapSecond> + Index<usize>`, no methods,
dyn compatible (with its associated output named). Implementors: both types below.

`LatestLeapSeconds`: `Clone`, `Default`, `Debug`. As an iterator it owns two cursors:
`next` and `next_back` meet in the middle and then both return `None`; after exhaustion it
stays `None`. `size_hint` is exact (42 at the start). `Index` addresses the whole table whatever was
consumed; index 42 panics with `index out of bounds: the len is 42 but the index is 42`.

`LeapSecond::new(timestamp, delta, announced)` is a `const fn`; the fields are public.

`is_up_to_date(&self) -> Result<bool, HifitimeError>` (feature `lts`): documented to download
the IANA list and report whether the table is still current. Not run here.

## 11.7 `LeapSecondsFile` (feature `std`)

`pub data: Vec<LeapSecond>`, private cursors; `Clone`, `Default` (empty), same iteration rules,
`Index` into `data`. Constructors: `from_path(impl AsRef<Path>)`, `from_content(String)`, and with
`lts` `from_url(&str)`, `from_iana()` (network; URL
`https://data.iana.org/time-zones/data/leap-seconds.list`).

Format, line by line (`\n` or `\r\n`):

1. an empty line is skipped; a line whose **first character** is `#` is skipped;
2. the rest is split on Unicode white space; leading white space is allowed;
3. fewer than two columns is an error; columns after the second are ignored, comment or not;
4. column 1 must parse as `u64`, column 2 as `u8` (Rust integer syntax: a leading `+` is accepted);
5. push `{ column 1 as f64, column 2 as f64, true }`. No sorting, no removal of duplicates,
   no use of the `#$`, `#@` and `#h` lines, no check of expiry or hash.

Errors, all `HifitimeError::Parse { source, details }`:

| Cause | source | details |
|---|---|---|
| one column, or only white space | `UnknownFormat` | `leap seconds file should have two columns exactly` |
| column 1 not a `u64` (also `-5`, `1.5`, `2e9`, ` # x`) | `ValueError` | `first column value is not numeric` |
| column 2 not a `u8` (also `10.5`, `256`, `10#x`, `-1`) | `ValueError` | `second column value is not numeric` |
| cannot open | `InOut { err: ErrorKind }` | `opening leap seconds file` |
| cannot read, not UTF-8 (`InvalidData`), a directory | `InOut { err }` | `reading leap seconds file` |

Empty content gives an empty list, no error. The IERS file `Leap_Second.dat` (MJD columns)
is another format and is rejected. The IANA list fetched on 2026-12-31 gives 28 rows,
identical to the built-in IERS rows.

Golden cases: `cases/leap-boundaries.csv`, ten instants around every row in both directions.
The column `leap_seconds_all_f64_bits` is `leap_seconds(false)`.
