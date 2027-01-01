# 02 Duration, Unit, Freq

Behaviour of `hifitime` 4.3.3 as observed from outside. Every model below was compared with the
crate; the comparison table is at the end. "Model" means "a computation that reproduces the
results", not a statement about how the crate is written.

Notation: `t` is the exact signed integer number of nanoseconds. `C = 3_155_760_000_000_000_000`
(36 525 days). `f64` operations are IEEE-754 binary64, round to nearest even, one operation at a
time, no fused multiply-add. Integer division written `td(a,b)` truncates toward zero; `//` floors.

## 1. Value, normal form, limits

- Observable state (`to_parts`, `Debug`, `Hash`): `(centuries: i16, nanoseconds: u64)` with
  `t = centuries*C + nanoseconds` and `0 <= nanoseconds < C`, so -1 ns is `(-1, C-1)`.
- One exception: the maximum is `(32767, C)`, that is `t = 32768*C`.
- `MAX = 32768*C` ns = 1 196 851 200 days; `MIN = -32768*C`, parts `(-32768, 0)`.
- `ZERO (0,0)`, `EPSILON = MIN_POSITIVE = (0,1)`, `MIN_NEGATIVE = (-1, C-1)`. `Default` is `ZERO`.
- `sat(t)` = clamp `t` to `[MIN, MAX]`, then normalise. **No integer operation here panics on
  overflow or wraps, in debug or in release; everything saturates.**
- `from_parts(c, n)`: accepts any `n: u64`; result `sat(c*C + n)`. `(-1, C)` gives zero.
- `from_total_nanoseconds(i128)`: `sat`. `from_truncated_nanoseconds(i64)`: exact, never saturates.
- `total_nanoseconds() -> i128`: exact `t`.
- `try_truncated_nanoseconds()`: `Ok(t)` for every `t` that fits `i64` (including `i64::MIN` and
  `i64::MAX`), else `Err(HifitimeError::Duration { source })` with `Overflow` when `t > i64::MAX`
  and `Underflow` when `t < i64::MIN`.
- `truncated_nanoseconds()`: the same but clamps to `i64::MIN` / `i64::MAX`.
- `Eq`, `Ord`, `PartialOrd`: exact comparison of `t`. (The documentation of `Epoch` mentions a
  special case in which durations of opposite sign compare equal; no such case was found in
  236 373 pairs including `(a, -a)`, `(a, -a+1)`. Implement plain equality.)
- `Hash`: feeds `centuries` as `i16`, then `nanoseconds` as `u64`.
- `min(self, other)`, `max(self, other)` are inherent methods with the obvious result.

## 2. Sign

- `is_negative()`: `t < 0`.
- `signum() -> i8`: **the sign of the `centuries` part**, not of `t`. Hence `-1` when `t < 0`, `0` for
  every `0 <= t < C` (so `signum()` of 1 hour is 0), `1` when `t >= C`.
- `abs()`: `sat(|t|)`; `-d` is `sat(-t)`. `-MIN = MAX`, `-MAX = MIN`.

## 3. Integer arithmetic

- `a + b`, `a - b`, `+=`, `-=`: `sat(ta ± tb)`.
- `d + unit`, `d - unit`, `+=`, `-=`: with one unit of that size.
- `d * i64`, `i64 * d`: `sat(t*i)`.
- `d / i64`: `sat(td(t, i))`. `i == 0` panics with the standard message
  `attempt to divide by zero`. `MIN / -1 = MAX`.
- `unit ± unit -> Duration`.
- `Unit * i64`, `i64 * Unit`: `sat(size*i)`, exact.
- `d == unit`, `d < unit` ...: compares `t` with the unit's size.

## 4. Unit

| variant (declaration order = `Ord`) | ns | `in_seconds()` | `from_seconds()` bits | `u8::from` |
|---|---|---|---|---|
| Nanosecond | 1 | 1e-9 | `41cdcd64ffffffff` | 1 |
| Microsecond | 10^3 | 1e-6 | `412e848000000000` | 2 |
| Millisecond | 10^6 | 1e-3 | `408f400000000000` | 3 |
| Second (`Default`) | 10^9 | 1.0 | `3ff0000000000000` | 0 |
| Minute | 6e10 | 60.0 | `3f91111111111111` | 4 |
| Hour | 3.6e12 | 3600.0 | `3f323456789abcdf` | 5 |
| Day | 8.64e13 | 86400.0 | `3ee845c8a0ce5129` | 6 |
| Week | 6.048e14 | 604800.0 | `3ebbbd779334ef0b` | 7 |
| Century | C | 3155760000.0 | `3df5c6a09ace800f` | 8 |

- `from_seconds()` is `1.0 / in_seconds()` in `f64`.
- `Unit::from(u8)` is the inverse of the last column; 0 and any value above 8 give `Second`.
  (The published text stops at "7: Century"; the behaviour is the table.)

## 5. Floating point into Duration

`Unit * f64`, `f64 * Unit`, and `Duration::from_days/hours/seconds/milliseconds/microseconds/nanoseconds(f64)`
all give the same result:

1. if the argument is NaN or infinite: panic, message
   `Attempted to create a Duration from a non-finite number` (at compile time in a const context);
2. `x = value * (size_in_ns as f64)` (one `f64` multiplication; it may become infinite);
3. `sat(x as i128)`: truncation toward zero, saturating cast.

So 1.1 centuries is `(1, 315576000000000512)`, 0.9 ns is 0, and 1e300 s is `MAX`.

`TimeUnits` (implemented for `i64` and `f64`): `centuries, weeks, days, hours, minutes, seconds,
milliseconds, microseconds, nanoseconds` are `self * Unit::X`.

### Duration * f64, f64 * Duration

Model, exact on all inputs tried:

```text
mul(t, q):
  if q is NaN or infinite: return MIN if the sign bit of q is set, else MAX   // whatever t is, even 0
  for p in 0..=19:
     x = q * 10^p                     // 10^p as f64, exact for these p
     if x has no fractional part:     // exact test, x == trunc(x)
        m = x as i128                 // saturating
        return sat( td( saturating_mul_i128(t, m), 10^p ) )
  return sat( ((t as f64) * q) as i128 )        // t as f64 rounds to nearest even; truncating, saturating cast
```

Consequences to keep:
- The integer branch saturates at the `i128` limits **before** the division, so a product that would
  fit a `Duration` can come out wrong: `10^22 ns * (10.0/3.0)` gives 17 014 118 346 046 923 173 168 ns,
  which is `i128::MAX / 10^16`. Reproduce it.
- `10^9 ns * 0.1` is exactly `10^8`.
- The result depends on the sign bit of a NaN. A NaN produced at run time by `0.0/0.0` has that bit
  set on x86-64 and clear on AArch64; the constant `f64::NAN` has it clear.

### Duration / f64

This is **not** the inverse of multiplication. The divisor is first cut to a whole number:

1. NaN or infinite: panic with the non-finite message of step 1 above;
2. `b = clamp(q as i128, MIN, MAX)` (truncation toward zero);
3. `b == 0` (any `|q| < 1`): panic `attempt to divide by zero`;
4. otherwise `sat(td(t, b))`.

So `1 day / 1.9 == 1 day`, `1 day / 0.5` panics, `MAX / 1e300 == 1 ns`.

## 6. Duration into floating point

- `to_seconds()`: with `w = nanoseconds / 10^9` and `s = nanoseconds % 10^9` (integers):
  `((centuries as f64) * 3155760000.0 + (w as f64)) + (s as f64) * 1e-9`.
  The order matters; multiplying by `1e-9` is not the same as dividing by `1e9`. Because negative
  values are stored as a negative century plus a large remainder, small negative durations lose
  precision: -1 ns gives bits `be112e0be0000000` (about -0.99999997e-9).
- `to_unit(u)`: `to_seconds() * u.from_seconds()` (a multiplication by the rounded reciprocal).
  80 ns in `Nanosecond` is 79.99999999999999.

## 7. Freq

`GigaHertz, MegaHertz, KiloHertz, Hertz` (declaration order, `Default` = `Hertz`), with period
constants `K = 1.0, 1e3, 1e6, 1e9` ns. `Freq * f64`, `f64 * Freq`, `Freq * i64`, `i64 * Freq`:
`sat((K / (q as f64)) as i128)`.

- It truncates, it does not round (the docs say "rounded to the closest"): 3 MHz is 333 ns, 240 MHz is 4 ns.
- Zero gives `MAX`; `-0.0` gives `MIN`; infinities and NaN give 0. No panic.
- `Frequencies` (for `i64`, `f64`): `GHz, MHz, kHz, Hz`.

## 8. Rounding to a step

With `s = |step|` and `k = t // s` (floor division):

- `floor(step)`: `sat(k*s)`. Rounds toward negative infinity: `(-3 h).floor(2 h) = -4 h`.
- `ceil(step)`: `sat(k*s + s)`. **An exact multiple still advances by one step.**
- `step == 0`: both return `ZERO`.
- `round(step)`: `f = floor`, `c = ceil` (already saturated); returns `f` if
  `sat(t-f) < |sat(c-t)|`, else `c`. A tie goes to `c`, that is upward, also for negative values
  (`-3 ns` with step 2 gives `-2 ns`). An exact multiple returns itself. Step 0 returns `ZERO`.
- `approx()`: `round(1 u)` with `u` the largest of day, hour, minute, second, ms, µs, ns with
  `|t| >= u`; zero returns zero.

## 9. Parts

- `decompose() -> (i8, u64 days, hours, minutes, seconds, ms, us, ns)`: the first element is
  `signum()` of section 2 (so **0 for every value from zero up to one century**); the others
  decompose `|t|`. `MIN` and `MAX` give 1 196 851 200 days.
- `subdivision(unit)`: for Day, Hour, Minute, Second, Millisecond, Microsecond, Nanosecond
  `Some(part * unit)` from `decompose()`; always non-negative, also for negative durations.
  `Week` and `Century` give `None`.
- `compose_f64(sign, days, hours, minutes, seconds, ms, us, ns)`: start at 0; in the order given, add
  (saturating) the duration of section 5 for each argument; negate at the end if `sign < 0`.
  `sign` of 0 or more is positive. Negative arguments are allowed. Non-finite arguments panic.
- `compose(sign, u64 x 7)`: converts each `u64` to `f64` and does the same. Large values therefore
  lose precision (`ns = u64::MAX` counts as 2^64).
- `from_tz_offset(sign, hours: i64, minutes: i64)`: `sat(sat(hours*1h) + sat(minutes*1min))`,
  negated if `sign < 0`. No range check.

## 10. core::time::Duration

- `core::time::Duration::from(d)`: negative gives zero, otherwise exact (`MAX` gives 103 407 943 680 000 s).
- `Duration::from(core)`: exact, saturating at `MAX`.

## 11. Text output

- `Display`: `0 ns` for zero. Otherwise an optional `-` then the non-zero parts of `decompose()`
  separated by one space, each `<integer> <label>` with labels `days h min s ms μs ns`; `day` is used
  instead of `days` when the number of days is exactly 1. The micro sign is U+03BC (Greek mu).
  Width, precision, sign and `#` flags are ignored.
  Example: `-36525 days`, `1 day 2 h 3 min 4 s 5 ms 6 μs 7 ns`.
- `Debug`: as derived for a struct with fields `centuries`, `nanoseconds`
  (`Duration { centuries: 0, nanoseconds: 1 }`; flags work as for a derive).
- `LowerExp` (`{:e}`): one number in one unit. With `s = to_seconds()`, `a = |s|`:

| condition | number | label |
|---|---|---|
| `a < 1e-5` | `s * 1e9` | `ns` |
| `a < 1e-2` | `s * 1e3` | `ms` |
| `a < 180.0` | `s` | `s` |
| `a < 3600.0` | `s / 60.0` | `min` |
| `a < 86400.0` | `s / 3600.0` | `h` |
| else | `s / 86400.0` | `days` |

  The number is written with the `Display` of `f64` and receives the caller's width and precision
  (`{:.3e}` of -1.03416 h is `-1.034 h`; `{:>40e}` pads the number, not the label), then a space and
  the label. 999 ns prints `999.0000000000001 ns`.

Serde: the `Display` text as a string; deserialisation is `FromStr` on a string (see 01).
`FromStr` is described in 02b.

## 12. Comparison with the crate

Random and boundary inputs (`t` log-uniform over the whole range plus limits and neighbours;
`f64` from decimal strings, random bit patterns, powers, non-finite). Release and debug builds.

| item | inputs | mismatches |
|---|---|---|
| add, sub, mul i64, neg, from_total_nanoseconds | 120 000 each | 0 |
| div i64 | 115 626 | 0 |
| eq 236 373; cmp, min, max | 236 373 each | 0 |
| Unit * f64, f64 * Unit, Unit * i64 | 150 000 each | 0 |
| from_days ... from_nanoseconds | 99 733 | 0 |
| Duration * f64, f64 * Duration | 298 878 + 149 160 each | 0 |
| Duration / f64 | 150 000 | 0 |
| Freq * f64, Freq * i64 | 150 000 each | 0 |
| to_seconds, to_unit | 150 000 each | 0 |
| floor, ceil / round | 300 000 each / 310 000 | 0 |
| approx | 150 000 | 0 |
| signum, decompose, Display, LowerExp, compose, from_tz_offset | 120 000 each | 0 |
| compose_f64 | 116 677 | 0 |

Golden cases: `cases/duration_boundary.csv`, `duration_random.csv`, `duration_compose.csv`
(format in `cases/README.md`).
