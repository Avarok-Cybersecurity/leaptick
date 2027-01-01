# 13. Julian dates, counts, weeks, polynomials

Observed with hifitime 4.3.3. `sat`, `sec`, `dur` as in 12.1, `G(s)` as in 10.3.
`{n, S}` is an epoch with count `n` ns in scale `S`; `S(e)` is `e.to_time_scale(S).duration` in ns.
"Truncation" is toward zero; conversions f64 -> ns saturate. NaN and infinities panic with
`Attempted to create a Duration from a non-finite number` in every constructor taking an f64.

## 13.1 Two conversions carry everything

**f64 to ns**: `days(y)` = `sat((y * 86400000000000.0) as i128)`: one rounding of the product, then
truncation. In the same way ms use `1e6` and seconds `1e9`. Checked with 1,000,000 values for each unit.

**ns to f64**: `unit(n, u)` = `sec(n) * f(u)` with `f(u)` the f64 quotient `1.0 / (seconds in u)`:

| unit | f(u) | bits |
|---|---|---|
| Century | 3.168808781402895e-10 | 3df5c6a09ace800f |
| Week | 1.6534391534391535e-6 | 3ebbbd779334ef0b |
| Day | 1.1574074074074073e-5 | 3ee845c8a0ce5129 |
| Hour | 0.0002777777777777778 | 3f323456789abcdf |
| Minute | 0.016666666666666666 | 3f91111111111111 |
| Second | 1.0 | 3ff0000000000000 |
| Millisecond | 1000.0 | 408f400000000000 |
| Microsecond | 1000000.0 | 412e848000000000 |
| Nanosecond | **999999999.9999999** | 41cdcd64ffffffff |

It is a product, not a quotient: dividing by 86400.0 differs in the last bit for about a third of all
values. `to_x(Unit::Nanosecond)` is therefore slightly below the integer count.

## 13.2 Constructors

| Function | Result |
|---|---|
| `from_tai_/utc_/tt_/gpst_/qzsst_/gst_/bdt_/et_/tdb_seconds(x)` | `{dur(x), S}` |
| `from_tai_/utc_/gpst_/qzsst_/gst_/bdt_days(y)` | `{days(y), S}` |
| `from_gpst_/qzsst_/gst_/bdt_nanoseconds(u64)` | `{u, S}` (any u64, no error) |
| `from_S_duration(d)` for tai, utc, tt, gpst, qzsst, gst, bdt, et, tdb | `{d, S}` |
| `from_tai_parts(c, n)` | `{Duration::from_parts(c, n), TAI}` |
| `from_unix_duration(d)` | `{sat(d + U), UTC}`, U = 2208988800e9 |
| `from_unix_seconds(x)`, `from_unix_milliseconds(x)` | the same with `dur(x)`, `(x * 1e6) as i128` |
| `from_ptp_duration/_seconds/_nanoseconds` | the same with scale **TAI** |
| `from_mjd_in_time_scale(y, S)`, `from_mjd_tai/utc/gpst/qzsst/gst/bdt(y)` | `{sat(days(y - 15020.0) - G(S)), S}` |
| `from_jde_in_time_scale(y, S)`, `from_jde_tai/utc/gpst/qzsst/gst/bdt(y)` | `{sat(days((y - 15020.0) - 2400000.5) - G'(S)), S}` |
| `from_jde_et(y)`, `from_jde_tdb(y)` | `{sat(days((y - 15020.0) - 2400000.5) - 32184935000), TAI}` |

Notes:
- The subtractions are f64 operations in this order. `y - 2415020.5` gives the same for dates in 1900-2100
  (1,000,000 values), but another result for about 1 in 500 values below 1e6.
- `G'(S)` = `G(S)` except for TL and TCL, where `G'` = 2429913632184000000. The MJD and JD
  constructors of those two scales disagree by 32 s.
- There are no `from_irnss_*` or `from_tcg_*`, `from_tcb_*`, `from_tl_*`, `from_tcl_*` constructors.
- **`from_jde_et` and `from_jde_tdb` are identical, return a TAI epoch, and use the constant offset
  32.184935 s** instead of the periodic formula. They do not invert `to_jde_et_days` /
  `to_jde_tdb_days`: `from_jde_tdb(2451545.0).to_tdb_duration()` is -1.007704 ms. For a real ET or
  TDB Julian date use `from_jde_in_time_scale(y, ET)`, which gives exactly 0 there.
  The text forms `JD x ET` and `JD x TDB` behave like these two functions.

400,000 to 1,000,000 values per function, up to +-2e9 days: 0 mismatches.

An f64 Julian date near 2.45e6 has a spacing of 4.7e-10 days, 40 us; an MJD near 6e4 about 0.6 us.

## 13.3 Getters

With `S(e)` as above; `_seconds` is `sec`, `_days` is `unit(.., Day)`.

| Function | Value |
|---|---|
| `to_S_duration/_seconds/_days`, S in tai, utc, tt, gpst, qzsst, gst, irnss, bdt | of `S(e)` |
| `to_et_/tdb_/tcg_/tcb_duration/_seconds` | of `S(e)` (no `_days`) |
| `to_tai(u)`, `to_utc(u)` | `unit(TAI(e), u)`, `unit(UTC(e), u)` |
| `to_tai_parts()`, `to_duration_since_j1900()` | parts of, or, `TAI(e)` |
| `to_tt_since_j2k()`, `to_tt_centuries_j2k()` | `sat(TT(e) - 3155716800e9)`; its `Century` |
| `to_unix_duration/_seconds/_milliseconds/_days`, `to_unix(u)` | of `sat(UTC(e) - U)` |
| `to_mjd_tai_*`, `to_mjd_utc_*`, `to_mjd_tt_*` | of `sat(S(e) + D1)`, D1 = 15020 days |
| `to_jde_tai_*`, `to_jde_utc_*`, `to_jde_tt_*` | of `sat(S(e) + D1 + D2)`, D2 = 2400000.5 days |
| `to_jde_et_*`, `to_jde_tdb_*` | of `sat(S(e) + 2451545 days)` |
| `to_et_days_since_j2000`, `to_tdb_days_since_j2000`, `.._centuries_since_j2000` | `unit(S(e), ..)` |
| `to_gpst_/qzsst_/gst_/irnss_/bdt_nanoseconds()` | `Ok(S(e) as u64)` if `0 <= S(e) < NPC`, else error |

- All additions are on integers; the only roundings are those of `sec` and `unit`.
- The nanosecond error is `HifitimeError::Duration { source: DurationError::Overflow }`, also for
  negative counts (never `Underflow`). The range is one century from the zero of the scale.
- The counts are never negative-checked elsewhere; UNIX before 1970 is negative.
- UNIX and UTC day counts use 86400 s days. TAI epochs inside the interval of 11.3 inherit its error.
- At the limits only: `to_bdt_*` always goes through TAI, even from a BDT epoch, and `to_qzsst_days()` is
  `to_gpst_days()`. For counts within R(s) of the maximum these lose what the other getters keep.

600,000 epochs in all scales, 1900-2100, the full range and around the 2017 leap second,
all functions above, all units: 0 mismatches after the last bullet.

## 13.4 Week and time of week

`to_time_of_week() -> (u32, u64)` uses the epoch's own scale: `n < 0` gives `(0, 0)`, otherwise
`(n / W, n % W)` with W = 604800e9. Weeks start at the zero of the scale: a Sunday for the GNSS scales,
but a **Monday** for TAI, TT and UTC (1900-01-01), a Saturday noon for ET and TDB. No roll-over
at 1024 or 8192. The maximum epoch gives week 170978742.

`from_time_of_week(week: u32, ns: u64, S)` = `{week * W + ns, S}`; `ns` may exceed a week.
`from_time_of_week_utc(week, ns)` is the same with UTC.

## 13.5 Weekdays

`D(n)` = weekday number `floor(n / 86400e9) mod 7`, 0 = Monday ... 6 = Sunday.

- `weekday()` = `D(TAI(e))`, whatever the scale of `e`. `weekday_utc()` = `D(UTC(e))`.
- `weekday_in_time_scale(S)` = `D(S(e))`: right only for TAI, TT, UTC, whose zero is a Monday. For GNSS scales
  it is one day late (2024-03-06, a Wednesday, gives Thursday), for the others it is wrong too.
- `next(w)` and `previous(w)` add or subtract 1 to 7 whole days to the count in the own scale,
  counted **from the TAI weekday**; the same weekday gives 7. A UTC epoch in the last 37 s
  of a day already has the next TAI weekday, so there `next(w)` and `previous(w)` land on the
  UTC weekday before `w`.
- `next_weekday_at_midnight(w)`, `previous_weekday_at_midnight(w)`: take `q` = `next`/`previous`, then
  `q / DAY * DAY` if `q >= 0`, else `-((-q) / DAY * DAY)`; `_at_noon` adds 12 h to `q / DAY * DAY`, or for
  `q < 0` gives `-((-q) / DAY * DAY + 12 h)`. This works on the count, not on the calendar: in ET and TDB "midnight"
  is 12:00 and "noon" 00:00 of the next day; in TCG, TCB, TL and TCL the 32.184 s or 0.184 s of the label stay;
  before the zero of a scale the result is mirrored.

300,000 to 1,200,000 epochs per function: 0 mismatches.

## 13.6 `Polynomial`

`pub constant, rate, accel: Duration` (ns resolution: a rate finer than 1e-9 s/s is lost).
`From<(f64, f64, f64)>` uses `dur` of each, `From<Polynomial> for (f64, f64, f64)` uses `sec` of each, so small negative
values return with an error near 1e-16 s (`-2 ns` gives -1.999999943436137e-9).
`from_constant_offset(d)`, `from_constant_offset_nanoseconds(f64)` (truncated),
`from_offset_and_rate(d, d)`, `from_offset_rate_nanoseconds(f64, f64)` (truncated); missing fields are zero.
`Display`: `offset={constant} rate={rate} accel={accel}` with the `Duration` display, for example
`offset=150 ns rate=-2 ns accel=0 ns`. Order, equality and hash are those of the fields in declaration order.

`correction_duration(dt)` = `dur((a0 + a1 * x) + a2 * (x * x))` with `x = sec(dt)` and `a0, a1, a2` the
`sec` of the fields. All in f64. 500,000 inputs: 0 mismatches.

`precise_timescale_conversion(forward, reference, p, target) -> Result<Epoch, HifitimeError>`:
- `c = p.correction_duration(self - reference)` (10.5: the difference in the scale of `self`);
- result = `self.to_time_scale(target) - c` if `forward`, `+ c` otherwise, in scale `target`.
- If `self.time_scale == target` the result is the error `HifitimeError::SystemTimeError`, which prints
  `epoch initialization from system time failed`. That is the only error. The scale of `reference` is free.

400,000 random cases over all scales: 0 mismatches.

Golden cases: `cases/count-constructors.csv`, `count-getters.csv` (f64 as bits, durations with suffix `ns`),
`weeks.csv`, `polynomial.csv`.
