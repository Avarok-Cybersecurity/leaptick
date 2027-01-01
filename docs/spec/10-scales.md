# 10. Time scales

Observed with hifitime 4.3.3 as a black box plus its published API pages. All instants
below are integers of nanoseconds ("ns"). `NPC` = 3_155_760_000_000_000_000 ns (one Julian
century). `sat(x)` clamps to the range of `Duration`: `-32768*NPC ..= 32768*NPC`. The maximum
is the parts pair `(32767, NPC)`, the only value whose ns part equals a full century.

## 10.1 What an epoch is

`Epoch { pub duration: Duration, pub time_scale: TimeScale }`. `duration` is the count since
the zero of *that* scale. Nothing is normalised on construction:
`Epoch::from_duration(d, s)` stores both values unchanged. `Epoch::default()` is zero, TAI.

## 10.2 Variants

`#[non_exhaustive]`, default `TAI`. Declaration order, which is also the derived
`Ord`/`PartialOrd` order, is:
TAI, TT, ET, TDB, UTC, GPST, GST, BDT, QZSST, **IRNSST**, TCG, TCB, TL, TCL.
The `u8` numbers do not follow that order: IRNSST sorts tenth but is number 13.

| Scale | u8 | `Display` | `{:x}` | also parsed | gnss | leap | relativistic |
|---|---|---|---|---|---|---|---|
| TAI | 0 | TAI | TAI | | no | no | no |
| TT | 1 | TT | TT | | no | no | no |
| ET | 2 | ET | ET | | no | no | no |
| TDB | 3 | TDB | TDB | | no | no | no |
| UTC | 4 | UTC | UTC | | no | **yes** | no |
| GPST | 5 | GPST | GPS | GPS | yes | no | no |
| GST | 6 | GST | GAL | GAL | yes | no | no |
| BDT | 7 | BDT | BDS | BDS | yes | no | no |
| QZSST | 8 | QZSST | QZSS | QZSS | yes | no | no |
| TCG | 9 | TCG | TCG | | no | no | yes |
| TCB | 10 | TCB | TCB | | no | no | yes |
| TL | 11 | TL | TL | | no | no | yes |
| TCL | 12 | TCL | TCL | | no | no | yes |
| IRNSST | 13 | IRNSST | IRN | IRN, IRNSS | yes | no | no |

- `is_relativistic` is false for ET and TDB. `uses_leap_seconds` is true for UTC only.
- `From<u8>`: 0..=13 as above, every value 14..=255 gives TAI. `From<TimeScale> for u8` inverts it.
- `Debug` prints the variant name. `Display` and `LowerHex` ignore width, fill, alignment
  and `#`: `{:>8}` of TAI prints `TAI`.
- `FromStr` trims Unicode white space at both ends, then matches exactly and
  case-sensitively the names in columns `Display`, `{:x}` and "also parsed".
  Everything else, including `""`, `tai`, `Z`, `GMT`, `UT1`, `TDT`, `GLO`, is
  `ParsingError::TimeSystem`. (All strings of up to 4 characters over A-Z0-9 and over
  a-z were tried: 17 and 0 accepted.)

## 10.3 Zeros

`reference_epoch(s)` is `{ duration: 0, time_scale: s }`.
`reference_epoch_tai(s)` is `{ duration: R(s), time_scale: TAI }`.
`G(s)` is the Gregorian offset: count `c` in scale `s` carries the calendar label of
`c + G(s)` ns after 1900-01-01T00:00:00 (proleptic, 86400 s days, no leap seconds).

| Scale | R(s) ns (TAI) | G(s) ns | Label of count 0 |
|---|---|---|---|
| TAI, TT, UTC | 0 | 0 | 1900-01-01T00:00:00 |
| ET, TDB | 3155716800000000000 | 3155716800000000000 | 2000-01-01T12:00:00 |
| GPST, QZSST | 2524953619000000000 | 2524953600000000000 | 1980-01-06T00:00:00 |
| GST, IRNSST | 3144268819000000000 | 3144268800000000000 | 1999-08-22T00:00:00 |
| BDT | 3345062433000000000 | 3345062400000000000 | 2006-01-01T00:00:00 |
| TCG | 2429913632184000000 | 2429913632184000000 | 1977-01-01T00:00:32.184 |
| TCB | 2429913632184065500 | 2429913632184065500 | 1977-01-01T00:00:32.1840655 |
| TL, TCL | 2429913632184000000 | **2429913600184000000** | 1977-01-01T00:00:00.184 |

`R(s)` is a nominal value. It is the true TAI instant of count zero only for TAI, UTC and the
GNSS scales. Count zero really is, through `to_time_scale`:
TT: TAI -32184000000. ET: 3155716767816072737. TDB: 3155716767816072704.
TCG, TL, TCL: 2429913600000000000 (1977-01-01T00:00:00 TAI). TCB: 2429913600000051847.

The TL and TCL labels are 32 s behind what the 1977 convention gives (section 15).
50,000 random counts per scale: label and inverse agree with `G(s)`, 0 mismatches.

Public constants: `GPST_REF_EPOCH`, `QZSST_REF_EPOCH`, `GST_REF_EPOCH`, `BDT_REF_EPOCH` are
`{R(s), TAI}`. `J1900_REF_EPOCH` = `{-43200 s, TT}` (1899-12-31T12:00:00 TT, although its
page says 1900-01-01 at noon TAI). `J2000_REF_EPOCH` = `{3155716800 s, TT}`.
`UNIX_REF_EPOCH` = `{2208988800 s, TAI}`.

## 10.4 Conversion

`e.to_time_scale(t)`:
1. if `t == e.time_scale`, return `e` unchanged, bit for bit;
2. otherwise compute `x = to_tai(e)`, then `from_tai(x, t)`. There are no direct routes.

Checked for all 196 pairs, 20,000 instants each in 1900-2100 and over the full range:
the only differences between "direct" and "through TAI" are the same-scale pairs of step 1.

For the scales without relativity (200,000 inputs for each scale in each of seven ranges,
including the last 50 s at both limits: 0 mismatches):

| s | to_tai(n) | from_tai(x) |
|---|---|---|
| TAI | n | x |
| TT | sat(n - 32184000000) | sat(x + 32184000000) |
| GPST, QZSST, GST, IRNSST, BDT | sat(n + R(s)) | sat(x - R(s)) |
| UTC | sat(n + L(n)) | sat(x - L(x)) |

`L` is the leap-second step function of 11.2, in ns, and **is evaluated on the count it is
given**: on the UTC count going out, on the TAI count coming back. That asymmetry is
described in 11.3 and must be reproduced. ET, TDB, TCG, TCB, TL and TCL are in section 12.

Saturation is silent and loses information: GPST MAX to TAI is MAX, TAI MAX to GPST is
MAX - R. No conversion panics or returns an error.

`to_duration_in_time_scale(t)` is `to_time_scale(t).duration`.

## 10.5 Arithmetic

`epoch + Duration`, `+ Unit`, `+ f64` (seconds), `-` of the same, and the assigning forms
change `duration` (saturating) and keep the scale. They never look at leap seconds:
2016-12-31T23:59:59 UTC + 1 s is 2017-01-01T00:00:00 UTC although two SI seconds separate
those instants.

`a - b` (both epochs) is `a.duration - b.to_time_scale(a.time_scale).duration`, saturating:
the **left** operand's scale decides. 588,000 pairs, 0 mismatches. Consequences:

- UTC - UTC across a leap second counts 86400 s days: 2017-01-02 minus 2016-12-31 is
  172800 s in UTC and 172801 s when the left operand is the same instant in TAI.
- `a - b` and `-(b - a)` may differ when the scales differ.

## 10.6 Equality, order, hash

**Equality** compares parts exactly, in a scale that depends on the operands:

- same scale: the two durations;
- left operand UTC, right operand another scale `s`: `a.to_time_scale(s).duration == b.duration`;
- every other case: `a.duration == b.to_time_scale(a.time_scale).duration`.

(5,880,000 pairs at offsets of -2..+2 ns, including the leap second of 2017: 0 mismatches.)
Because conversions to and from relativistic scales round, `a == b` and `b == a` can differ
there, within +-1 ns.

**Order** (`Ord`, `PartialOrd`) compares `to_tai` of both operands. It is total and symmetric.
It is *not* always consistent with equality: `cmp` may say `Equal` while `==` is false, or
`Less` while `==` is true, in both cases only for instants 1 ns apart or less in a
relativistic scale. Without ET, TDB, TCG, TCB, TL and TCL the two agree.

Inherent `min(&self, other)` returns `self` on a tie, `max(&self, other)` returns `other` on a
tie. `Ord::min` and `Ord::max` behave the same. The result keeps the scale of the chosen operand.

**Hash** feeds the hasher exactly what hashing `to_tai(e).duration` feeds: centuries as
`i16`, then nanoseconds as `u64`. The scale is not hashed. Two epochs equal through the
rounding described above can therefore hash differently.

## 10.7 Golden cases

- `cases/scale-pairs.csv`: 9 instants x 14 x 14 pairs, then both limits of every scale to and from TAI.
- `cases/scale-compare.csv`: `==` both ways, `cmp` (-1, 0, 1) and `a - b` for every pair.
