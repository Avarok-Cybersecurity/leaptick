# 06 TimeSeries

Observed behaviour of `hifitime` 4.3.3. "Model" = reproduces the crate on the inputs counted at the end.
`sat` clamps to the range of `Duration` (02).

## 1. State

`TimeSeries` holds (names visible in `Debug`): `start: Epoch`, `duration: Duration`, `step: Duration`, `cur` (a count, starts at 0), `incl: bool`.

- `TimeSeries::inclusive(start, end, step)`, `TimeSeries::exclusive(start, end, step)`:
  `duration = end - start` (Epoch subtraction of 03: `end` is converted to the scale of `start`). Every epoch produced has the
  scale of `start`. Nothing is checked; no constructor panics.
- `first_epoch()` = `start`.
- `last_epoch()` = `start + duration` if inclusive, `(start + duration) - step` if exclusive. This is **the end given, not the last
  element**: with 0 to 3.5 h in steps of 1 h it is 3.5 h (inclusive) or 2.5 h (exclusive), though `next()` ends with 3 h. It does not depend on `cur`.

## 2. Iteration

Both directions use **the same counter** `cur`. Model, `o` exact before `sat`:

    next():       o = sat(step * cur)
                  if inclusive: none when o >  duration
                  if exclusive: none when o >= duration
                  cur += 1; return start + o

    next_back():  k = cur if inclusive, cur + 1 if exclusive
                  cur += 1                         # also when the result is none
                  o = sat(step * k)
                  none when o > duration
                  return (start + duration) - o

Consequences to reproduce:
- `next_back` counts from the end given, so with a duration that is not a multiple of the step the backward elements differ from the
  forward ones: 0 to 3 h + 1 ns gives 3 h + 1 ns, 2 h + 1 ns, 1 h + 1 ns, 1 ns.
- **Mixing the two directions is not a proper double-ended iteration**: over 0..=50 in steps of 10, `next, next_back, next` gives 0, 40, 20
  (each call moves the shared counter), and elements can be skipped or repeated. All-forward or all-backward use is right.
- After the end, `next()` stays `None`. With a positive step so does `next_back()`.
- Step 0: `next()` returns `start` for ever, `next_back()` returns `start + duration` for ever (inclusive, duration >= 0).
- Negative step: `next()` from an earlier `start` to a later `end` never ends (it walks away from the end); from a later to an earlier
  one it gives nothing. `next_back()` from a later to an earlier end first gives `None` and then epochs.
- `step * cur` is exact (integer arithmetic); there is no drift.

`size_hint()` and `len()` (`ExactSizeIterator`) **do not depend on `cur` and, when inclusive, are usually one too small**:

    q = | duration.to_seconds() / step.to_seconds() |
    n = ceil(q) as usize   if inclusive
        floor(q) as usize  if exclusive            # as usize: NaN -> 0, too large -> usize::MAX
    size_hint() = (n, Some(n + 1));  len() = n

- Inclusive 0 to 3 h by 1 h: `size_hint = (3, Some(4))`, `len() = 3`, four elements. Exclusive with a remainder (0 to 3 h + 1 ns): `len() = 3`, four elements.
- `n + 1` wraps: step 0 gives `(usize::MAX, Some(0))`; with overflow checks it panics, `attempt to add with overflow`. `len()` alone does not panic.
- A replacement whose `Iterator` methods trust `len()` (for instance a specialised `collect`) must allow for the extra element.

Other iterator methods are the provided ones (`count`, `last`, `nth` walk through `next`).

## 3. Text

For each trait the form is `TimeSeries [A : B : STEP]` with `A = first_epoch()`, `B = last_epoch()`, `STEP` the `Display` of the step.
`A` and `B` are written with the same trait of `Epoch` (04, section 2):

| trait | example |
|---|---|
| `{}` | `TimeSeries [2000-01-01T00:00:00 UTC : 2000-01-01T02:00:00 UTC : 1 h]` (own scale) |
| `{:x}` `{:X}` `{:e}` `{:E}` | TAI, TT, TDB, ET |
| `{:o}` | `TimeSeries [630720013000000007 : 630723613000000007 : 1 h]` |
| `{:p}` | `TimeSeries [946684800 : 946688400 : 1 h]` |

The step is always in the `Display` form. Width and flags are ignored. `Debug` is the derived form:
`TimeSeries { start: <Debug of Epoch>, duration: Duration { .. }, step: Duration { .. }, cur: 0, incl: false }`.

`PartialEq`/`Eq` compare all five parts: a series that has been advanced differs from a fresh one; an exclusive one never equals an inclusive one.
`Clone` keeps `cur`. Not `Copy`, no `Default`, no `Hash`, no serde, not `FusedIterator`.

## 4. Comparison with the crate

| item | inputs | mismatches |
|---|---|---|
| mixed sequences of 1 to 12 `next`/`next_back`, `first_epoch`, `last_epoch`, `size_hint`, `len` | 100 000 series | 0 |
| the same at the limits of the range, steps 0, 1 ns to `MAX`, negative | 4 000 series | 0 |
| element `i` = `start + i * step`, four steps, both directions | 1 600 008 elements | 0 |

Golden cases: `cases/series.csv`.
