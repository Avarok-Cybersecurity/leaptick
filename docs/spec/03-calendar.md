# 03 Gregorian calendar and epoch arithmetic

Observed behaviour of `hifitime` 4.3.3. "Model" = a computation that reproduces the results; comparison
counts at the end. `t` is `epoch.duration` in nanoseconds, `C`, `MIN`, `MAX`, `sat`, `td` as in 02.
`DAY = 86_400 * 10^9`.

An `Epoch` is the pair of public fields `duration` and `time_scale`: the time elapsed since the reference
epoch of that scale, counted in that scale. **Calendar functions never convert scales by themselves**: the
fields are read or written in the scale of the epoch, or the epoch is first converted with
`to_time_scale` (file 10) where a target scale is given.

## 1. Calendar used

Proleptic Gregorian, astronomical year numbers (year 0 exists and is a leap year, year -1 precedes it).
`D(y,m,d)` = days from 1900-01-01 to that date, negative before. Every day has 86 400 s in every scale,
UTC included: UTC durations do not count leap seconds.

`G(scale)` = `duration` of `1900-01-01T00:00:00` in that scale, in nanoseconds:

| scale | G |
|---|---|
| TAI, TT, UTC | 0 |
| ET, TDB | -3155716800000000000 (reference 2000-01-01 12:00) |
| GPST, QZSST | -2524953600000000000 (1980-01-06) |
| GST, IRNSST | -3144268800000000000 (1999-08-22) |
| BDT | -3345062400000000000 (2006-01-01) |
| TCG | -2429913632184000000 |
| TCB | -2429913632184065500 |
| TL, TCL | -2429913600184000000 |

## 2. `is_gregorian_valid(year: i32, month, day, hour, minute, second: u8, nanos: u32) -> bool`

True if all hold:
- `1 <= month <= 12`, `1 <= day <=` length of that month;
- `hour <= 24` (**24 is accepted with any minute, second and nanosecond**), `minute <= 59`;
- `nanos <= 1_000_000_000` (**the value 10^9 itself is accepted**);
- `second <= 59`, or `second == 60` with `hour == 23`, `minute == 59` and the date one of the days that
  end in an announced leap second (any valid `nanos`):
  30 June of 1972, 1981, 1982, 1983, 1985, 1992, 1993, 1994, 1997, 2012, 2015;
  31 December of 1971, 1972, 1973, 1974, 1975, 1976, 1977, 1978, 1979, 1987, 1989, 1990, 1995, 1998, 2005, 2008, 2016.
  (1971-12-31 is in the list although that change was 10 s.)

The year is not checked. The function has no scale argument.

## 3. From calendar fields to an epoch

`Epoch::maybe_from_gregorian(year, month, day, hour, minute, second, nanos, scale) -> Result<Epoch, HifitimeError>`.
Model, checks in this order:

1. not valid by section 2: `Err(InvalidGregorianDate)`.
2. `dy = year - 1900`. If `dy` does not fit `i32` (year below -2 147 481 748):
   `Err(Duration { source: Underflow })`. Else if `365*|dy|` does not fit `i32`, that is `|dy| > 5_883_516`:
   `Err(Duration { source: Overflow })`, **for both signs**. Accepted years: -5 881 616 to 5 885 416.
3. `second == 60` and `scale != UTC`: `Err(InvalidGregorianDate)`.
4. `a = sat(D(year,1,1)*DAY)`;
   `a = sat(a + (D(year,month,day) - D(year,1,1))*DAY + hour*3600e9 + minute*60e9 + min(second,59)*1e9 + nanos)`;
   `duration = sat(a + G(scale))`.

Notes:
- **Second 60 is stored as second 59** plus the nanoseconds: `23:59:60` and `23:59:59` give the same epoch.
- Hour 24 and `nanos == 10^9` carry into the next day or second.
- Dates outside the range of `Duration` (before -3274968-09-18 or after 3278767-04-16 in TAI) are not
  errors: they saturate, in the two steps shown (so 31 December of a year far below the range gives `MIN` plus 364 or 365 days).
- The time taken by the crate grows with `|year - 1900|` (about 2 ms at 4 million years); the
  results do not depend on that.

Shorthands, each equal to the general function (21 888 checks):

| function | fixed part |
|---|---|
| `maybe_from_gregorian_tai`, `maybe_from_gregorian_utc` `(y,m,d,h,mi,s,ns)` | scale |
| `from_gregorian(y,m,d,h,mi,s,ns,scale)`, `from_gregorian_tai(...)`, `from_gregorian_utc(...)` | panics instead of `Err` |
| `from_gregorian_hms(y,m,d,h,mi,s,scale)`, `from_gregorian_tai_hms`, `from_gregorian_utc_hms` | `ns = 0`, panics |
| `from_gregorian_at_midnight(y,m,d,scale)`, `..._tai_at_midnight`, `..._utc_at_midnight` | 00:00:00, panics |
| `from_gregorian_at_noon(y,m,d,scale)`, `..._tai_at_noon`, `..._utc_at_noon` | 12:00:00, panics |

Panic message: `invalid Gregorian date: <Debug of the error>`, for instance
`invalid Gregorian date: InvalidGregorianDate` or `invalid Gregorian date: Duration { source: Overflow }`.
The published text of the `..._at_midnight(.., scale)` family says "in UTC"; the given scale is used.

## 4. From an epoch to calendar fields

`to_gregorian(scale) -> (i32 year, u8 month, u8 day, u8 hour, u8 minute, u8 second, u32 nanos)`:

1. `u = to_time_scale(scale)` (no change when it is already that scale);
2. `x = sat(t_u - G(scale))`; day number `x // DAY`, remainder `x - day*DAY >= 0`; convert to a date.

`to_gregorian_utc()` and `to_gregorian_tai()` are the same with the scale fixed.

- **The result never has second 60.** An instant inside the inserted second of 2016-12-31 (TAI duration
  `(1, 536457636000000000)`) reads `(2016,12,31,23,59,59,0)`, the same as one second before. The
  introduction of the published documentation says such instants can be formatted as 23:59:60.
- `MIN` in TAI is -3274968-09-18T00:00:00; `MAX` is 3278767-04-16T00:00:00.

## 5. Parts of an epoch, in its own scale

With `(y, m, d)` the date of section 4 in the epoch's own scale and `x` as there:

| method | result |
|---|---|
| `year() -> i32`, `day_of_month() -> u8` | `y`, `d` |
| `month_name() -> MonthName` | of `m` |
| `duration_in_year() -> Duration` | `x - D(y,1,1)*DAY` (zero on 1 January 00:00) |
| `day_of_year() -> f64` | `duration_in_year().to_unit(Unit::Day) + 1.0` (starts at 1.0) |
| `year_days_of_year() -> (i32, f64)` | `(year(), day_of_year())` |
| `hours() minutes() seconds() milliseconds() microseconds() nanoseconds() -> u64` | see below |

**`hours()` ... `nanoseconds()` are not the calendar time of day.** They are the corresponding
elements of `self.duration.decompose()`, the magnitude of the time since the reference epoch. They
agree with the calendar only when the duration is not negative and the reference epoch is at midnight:
- ET and TDB (reference at noon) are 12 h off: 2000-01-01T12:00:00 ET has `hours() == 0`;
- TCG, TCB, TL, TCL are off by the odd part of `G`;
- a negative duration gives mirrored values: 1899-12-31T23:00:00 TAI has `hours() == 1`, `minutes() == 0`.

The published text says "of the Gregorian representation". Milliseconds, microseconds and nanoseconds are each 0..=999.

`Epoch::from_day_of_year(year: i32, days: f64, scale) -> Epoch`:
`sat( from_gregorian_at_midnight(year,1,1,scale) + (days - 1.0) * Unit::Day )`, the subtraction in `f64`
first, then the conversion of 02 section 5. Day 1.0 is 1 January; 0, negative and large values are accepted. It panics
for an impossible year (message of section 3) and for non-finite `days`
(`Attempted to create a Duration from a non-finite number`). The same formula holds for ET and TDB; the
error of 750 ns mentioned in the published text was not seen.

## 6. Replacing the time of day

All act on the epoch's own scale and keep it. Let `(sg, D, h, mi, s, ms, us, ns) = self.duration.decompose()`
and `o = other.to_time_scale(self.time_scale).duration.decompose()`. The new duration is
`Duration::compose(sg, D, ...)` with:

| method | h, mi, s | ms, us, ns |
|---|---|---|
| `with_hms(h: u64, mi: u64, s: u64)` | arguments | own |
| `with_hms_strict(h, mi, s)` | arguments | 0 |
| `with_hms_from(other)` | from `o` | own |
| `with_hms_strict_from(other)` | from `o` | 0 |
| `with_time_from(other)` | from `o` | from `o` |

Values above 23 or 59 overflow into the larger units; nothing is rejected. As in section 5 this is
arithmetic on the duration, not on the calendar: for a negative duration the time is counted backwards from
the reference, and for ET/TDB from noon. `compose` passes through `f64` (02, section 9), visible only for very large values.

## 7. Epoch arithmetic and comparison

- `e + Duration`, `e - Duration`, `+=`, `-=`, and the same with `Unit`: `sat` on `duration`, scale unchanged.
  No leap second is taken into account: in UTC, 2016-12-31T23:59:59 + 1 s is 2017-01-01T00:00:00.
- `e + f64`: adds `Duration::from_seconds(x)` (panics if not finite). There is no `- f64`.
- `a - b -> Duration`: `sat(a.duration - b.to_time_scale(a.time_scale).duration)`. Hence
  UTC minus the TAI epoch with the same fields is the number of leap seconds.
- `floor(d)`, `ceil(d)`, `round(d)`: 02 section 8 applied to `duration`, scale unchanged (the
  published text says "in TAI"; the epoch's own scale is used). Step 0 gives the reference epoch.
- `==`: same scale: durations equal. Different scales: if `a` is UTC, `a.to_time_scale(b.time_scale).duration == b.duration`;
  otherwise `a.duration == b.to_time_scale(a.time_scale).duration`. (UTC is never the target.) The
  choice is visible only through rounding in the relativistic and dynamic scales and around leap seconds.
- `cmp`, `partial_cmp`, `<` ...: compares both durations after conversion to TAI. So `cmp` and `==`
  can disagree: near the limits where the conversion saturates, and by a nanosecond or so between
  UTC and TCL/TL/TCB.
- `a.min(b)`: `b` if `b < a` by `cmp`, else `a`. `a.max(b)`: `a` if `a > b` by `cmp`, else `b`. The returned epoch keeps its scale.
  Both take `&self`, so they shadow `Ord::min` / `Ord::max`.
- `Hash`: hashes the duration after conversion to TAI (two writes, `i16` then `u64`), not the scale.
- `Default`: duration zero in TAI.

## 8. MonthName

Variants `January` = 0 ... `December` = 11 (`repr(u8)`), `Default` = `January`.
`From<u8>`: **1 to 12** map to January to December, every other value (0 and 13 to 255 included) to
`January`. So `m as u8` and `From<u8>` differ by one. There is no conversion back. Text forms: files 04 and 05.

## 9. Weekday arithmetic

`n(w)` = 0 (Monday) ... 6 (Sunday). Results are weekdays by number.

- `a + b` (both `Weekday`): `(n(a) + n(b)) mod 7`.
- `a - b` (both `Weekday`) `-> Duration`: **`((n(b) - n(a)) mod 7)` days, 0 to 6, never negative**: the time
  forward from `a` to `b`. Monday - Tuesday = 1 day, Tuesday - Monday = 6 days, equal days 0.
- `a + k`, `k: u8`: `((n(a) + k) mod 256) mod 7`, so the plain `(n(a) + k) mod 7` as long as `n(a) + k <= 255`. The 21 pairs above that
  are off by the wrap (Tuesday + 255 = Monday); a build with overflow checks panics there: `attempt to add with overflow`.
- `a - k`, `k: u8`: read `k` as `i8` (128..=255 become -128..=-1); `d = n(a) - k` wrapped to `i8`; result `d mod 7`, non-negative.
  Right for `k <= 127` only: Monday - 129 gives Tuesday instead of Friday. With overflow checks it panics when `d > 127`
  (`attempt to subtract with overflow`).
- `a += k`, `a -= k`: the same as `a = a + k`, `a = a - k`.

All 49 pairs and all 1792 `(weekday, u8)` pairs were run for each operator, with and without overflow checks: 0 mismatches.

## 10. Comparison with the crate

| item | inputs | mismatches |
|---|---|---|
| is_gregorian_valid (all month ends 1955-2035, random) | 158 748 | 0 |
| maybe_from_gregorian, 14 scales, years within ±3 270 000, leap second days | 200 392 | 0 |
| maybe_from_gregorian, years around and beyond the limits | 20 000 | 0 |
| to_gregorian in the own scale | 153 000 | 0 |
| to_gregorian, _utc, _tai = to_time_scale then section 4 | 103 500 each | 0 |
| hours ... nanoseconds, year, day_of_month, month_name | 120 000 | 0 |
| duration_in_year, day_of_year, year_days_of_year | 120 000 each | 0 |
| from_day_of_year | 60 000 | 0 |
| with_hms, with_hms_strict | 65 000 each | 0 |
| with_hms_from, with_hms_strict_from, with_time_from | 59 999 each | 0 |
| floor, ceil, round, + Duration, - Duration, + f64 | 80 000 each | 0 |
| epoch - epoch | 79 999 | 0 |
| ==, cmp, min, max across scales, neighbours within 2 ns | 400 000 each | 0 |

Conversions between scales were taken from the crate for the cross-scale rows; file 10 gives their models.

Golden cases: `cases/calendar.csv`, `cases/epoch_ops.csv`.
