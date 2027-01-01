# 12. ET, TDB, TCG, TCB, TL, TCL: a bit-exact model

Everything here was found by experiment on hifitime 4.3.3 and by reading its public pages.
"The model" means arithmetic that reproduces the results; it says nothing about how
hifitime is written.

## 12.1 Notation

- `n`, `x` are `i128` ns counts. `sat` clamps to the `Duration` range (10). Write every `sat`:
  each one below was found at the limits.
- `sec(n)` = `floor(n / 1e9) as f64 + (n mod 1e9) as f64 * 1e-9` (Euclidean remainder).
  This is `Duration::to_seconds`.
- `dur(s)` = `(s * 1e9) as i128`: truncation toward zero. This is `Duration::from_seconds`.
- `fm(n, q)` = `(n as f64 * q) as i128`, truncation toward zero, `n as f64` rounds to nearest even.
- `rat(n, a, b)` = `n * a / b` in `i128`, truncation toward zero (the product fits).
- All f64 operations are IEEE 754 binary64, round to nearest even, in the order of the
  parentheses. Do not fuse a multiply-add: 3,000,000 random instants came out the same
  with it, but the inputs of `sin` change, with the same rare effect as in 12.9.

| Name | Value | bits |
|---|---|---|
| `J` (ET, TDB zero) | 3155716800000000000 | |
| `TTO` | 32184000000 | |
| `R` | 2429913632184000000 | |
| `RB` = R + 65500 | 2429913632184065500 | |
| `K` (`NAIF_K`) | 1.657e-3 | 3f5b25f633ce63a6 |
| `EB` (`NAIF_EB`) | 1.671e-2 | 3f911c6d1e108c3f |
| `M0` (`NAIF_M0`) | 6.239996 | 4018f5c182ecaeea |
| `M1` (`NAIF_M1`) | 1.99096871e-7 | 3e8ab8ea9905eaec |
| `A` | 0.001658 | 3f5b2a27f1b69121 |
| `E` | 0.0167 | 3f9119ce075f6fd2 |
| `G0` (357.528 degrees in rad) | 6.240040768070287 | 4018f5cd3f424640 |
| `G1` | 1.990910018065731e-7 | 3e8ab8b6f8c64266 |
| `FG` = LG / (1.0 - LG), LG = 6.969290134e-10 | 6.9692901388571e-10 | 3e07f2409fa58a2a |
| `ELB` = LB / (1.0 - LB), LB = 1.550519768e-8 | 1.550519792041116e-8 | 3e50a6094e4e8272 |
| `QL` = 6.8e-10 / (1.0 + 6.8e-10) | 6.799999995376e-10 | 3e075d57df4cbde4 |
| 32.184 | | 4040178d4fdf3b64 |

`G1` is not the published 35999.050 degrees per century (1.9909687368e-7 rad/s); section 15.
It was isolated by fitting over +-1e14 s; the neighbouring f64 values on either side
give mismatches, this one none in 400,000.

```
pe(t) = { m = M0 + M1 * t;  K * sin(m + EB * sin(m)) }
pt(t) = { g = G0 + G1 * t;  A * sin(g + E * sin(g)) }
```

## 12.2 TT

TT - TAI is the integer `TTO`. `to_tai(n) = sat(n - TTO)`, `from_tai(x) = sat(x + TTO)`.

## 12.3 ET (seconds past J2000, NAIF formula)

```
from_tai(x):  a = sec(sat(x - J))
              s = a
              repeat 2 times: s = a + (32.184 + pe(s))
              sat(sat(x + dur(32.184 + pe(s))) - J)
to_tai(n):    sat(sat(n - dur(32.184 + pe(sec(n)))) + J)
```

- `to_tai` needs no iteration: the argument of the formula is ET itself.
- `from_tai` is a fixed-point iteration. Two passes reach the fixed point; five give the same
  results; one does not (the step where the output changes moves by up to 477 ns).
- `32.184 + pe` is summed *before* truncation here. TDB below truncates `pt` alone. The two
  differ by 1 ns for about half of all instants, so the distinction matters.

## 12.4 TDB (seconds past J2000)

```
j1900(x):     s = sec(sat(x - J))
              repeat 3 times: s = s - pt(s)
              sat(sat(x + dur(pt(s + 32.184))) + TTO)
from_tai(x):  sat(j1900(x) - J)
to_tai(n):    sat(sat(sat(n - dur(pt(sec(n)))) - TTO) + J)
```

`from_tai` does not converge to anything: each pass moves `s` by about -pt, and exactly three
passes reproduce the results (2 or 4 do not). The size of the effect is below 0.0016 ns, so
it is visible only through the truncation. The result is not the exact inverse of `to_tai`.

## 12.5 TCG (from 1977-01-01T00:00:00 TAI)

```
from_tai(x):  t = sat(x + TTO);  e = sat(t - R)
              sat(sat(t + fm(e, FG)) - R)
to_tai(n):    sat(sat(sat(n - rat(n, 6969290134, 10^19)) + R) - TTO)
```

`rat` and not `fm`: LG is applied as the exact decimal 6.969290134e-10. With `fm` about one
result in 400 is 1 ns off at the far limits. (It agrees with multiplying a `Duration`
by the f64 `LG`, so an implementation with an exact `Duration * f64` of section 02/03 can use it.)

## 12.6 TCB

```
from_tai(x):  e = sat(j1900(x) - RB);  f = sat(e + 65500)
              sat(sat(e + fm(f, ELB)) + 65500)
to_tai(n):    o = sat(n - 65500)
              f = sat(sat(o - rat(o, 1550519768, 10^17)) + 65500)
              sat(sat(sat(f - dur(pt(sec(sat(f - 725803167816000000))))) - TTO) + R)
```
725803167816000000 = J - R. `j1900` is the function of 12.4. TCB carries the periodic terms of TDB.

## 12.7 TCL and TL (linear, no periodic terms)

```
TCL from_tai(x):  e = sat(sat(x + TTO) - R);  sat(e + rat(e, 68, 10^11))
TCL to_tai(n):    sat(sat(sat(n - fm(n, QL)) + R) - TTO)
TL  from_tai(x):  c = TCL.from_tai(x);  sat(c - fm(c, QL))
TL  to_tai(n):    c = sat(n + rat(n, 68, 10^11));  TCL.to_tai(c)
```

TL is thus TT counted from 1977 with +-1 ns of noise at large distances (none in 1900-2100).

## 12.8 How well the model was tested

| Inputs | Scales and directions | Mismatches |
|---|---|---|
| 5,000,000 random ns, 1900-2100, each | ET, TDB, TCB, both ways | 0 |
| 2,000,000 the same | TCG, TCL, TL, both ways | 0 |
| the same numbers again over the full range | all six, both ways | 0 |
| 250,000 to 500,000 in each of: last 120 s and last 2 centuries at both limits, +-60 s around J2000, zero, and the saturation points of `x - J` and `n + J` | all | 0 |
| 14,000,000 random (from, to) pairs of all 14 scales | model of 10 and 12 | 0 |
| about 19,000 "switch points" per direction in each of three ranges | ET, TDB | 0 |

Random instants alone are **not** enough. A wrong order of operations in `from_tai` passed
25 million of them with one failure. The switch-point test found it at once: take a
random `x`, look at `out(x) - x`, which changes by 1 ns every few seconds, bisect for the
exact ns where it steps, and compare that position. Use it for any faster implementation;
`cases/relativistic-steps.csv` holds 1,800 such points.

Largest round-trip errors in 1,000,000 instants, 1900-2100: ET, TCG, TL, TCL 0 ns;
TDB +-1 ns (0.07 %); TCB +2 ns (0.17 % non-zero). Full range: ET, TDB, TCG, TCL +-1, TL and TCB +-2 ns.

## 12.9 How accurate must `sin` be?

- With the `std` feature hifitime uses the platform's `sin`, without it the one of the `libm`
  crate. The model fed with each of these matches the corresponding build exactly, switch
  points included. The two functions differ in the last bit for 4.4 % of arguments in this
  range, so **hifitime itself is not bit-identical between platforms and builds**.
- 5,000,000 random instants per direction and scale (ET, TDB, TCB): replacing every `sin` by
  one that is 1 ulp higher, 1 ulp lower, or mixed changes **no** result.
- Of about 12,600 switch points per direction, 1 ulp moves 0.5 to 0.75 % of them, by at most
  1431 ns. Swapping platform `sin` for `libm` moves 2 to 6 of them.
  With one step about every 5 s this means roughly one instant in 2e9 changes by
  1 ns for a 1 ulp `sin`, and about one in 1e11 between two good libraries.

So any `sin` with error below 1 ulp is enough for identical results on any practical
set of instants; bit identity on *every* instant is only defined relative to one `sin`.
The arguments in 1900-2100 stay below 640 rad, over the full range below 2.1e7 rad. A port that reduces
the argument or evaluates `sin(g + E sin g)` by a series must keep the absolute error of `pe` and `pt`
near 2e-19 s to stay in that class; an error of `d` seconds changes a fraction of about `2e9 * d` of all results.

## 12.10 Methods

`to_et_duration`, `to_tdb_duration`, `to_tcg_duration`, `to_tcb_duration` equal
`to_time_scale(s).duration`; the `_seconds` forms are `sec` of it. There are no such methods for TL and TCL.
`from_et_duration(d)`, `from_tdb_duration(d)` build `{d, ET}` and `{d, TDB}`;
`from_et_seconds(s)`, `from_tdb_seconds(s)` build the same from `dur(s)`.
No special case for dates before 1972 exists in any of them, although the page of `to_et_duration` speaks of one.

Golden cases: `cases/relativistic.csv` (limits, fixed points, random; `out_seconds_f64_bits` is
`to_seconds()` of the result) and `cases/relativistic-steps.csv` (pairs just before and at a
step, kept only where a 1 ulp change of `sin` does not matter).
