# Sources and experiments for sections 01 to 06

Author A. Target: hifitime 4.3.3, features `ut1` and `lts` besides the default ones, run as a black box. Date: 2026-12-31 (local time).

## Read

| what | where |
|---|---|
| item pages of version 4.3.3 | `https://docs.rs/hifitime/4.3.3/hifitime/` and below: `all.html`, the crate index (it includes the README), `prelude`, `efmt` and its submodules and constants, the other public modules, and the page of every public struct, enum, trait, function and constant |
| versions and features | the crates.io sparse index entry of `hifitime` |
| names and text of error types of a dependency | black-box output of `lexical-core` 1.0.1 and `snafu` |

A log of the project was read in part for the scope of the task. It holds no source of the crate.

## Not opened

- No `.rs` file of hifitime: not in its repository, not in the local package cache, not in the docs.rs source view.
- No source of another MPL or GPL time library. No code was copied from anywhere.
- The CHANGELOG was allowed but not read. A prototype directory of the project was not opened.

## Method

A small program calls public functions of the crate with arguments read from standard input and prints the results. Models written from the behaviour
(integer and IEEE double arithmetic in Python) were compared with it. Toolchain: rustc 1.100.1; optimised build, and a build with
overflow checks where 01 to 06 mention a difference. Only one platform (64-bit ARM) was used.

## Experiments

Inputs are random values of every magnitude plus the boundaries of the range; details are in the last section of each file.

| subject | inputs | mismatches |
|---|---|---|
| Duration: arithmetic, float conversions, rounding, text, parsing | see 02 and 02b | see there |
| Epoch `==` across scales | 400 000 | 0 |
| shorthand constructors against the general ones | 21 888 | 0 |
| weekday arithmetic | all 49 pairs, all 1 792 pairs with `u8` | 0 |
| `Format` and `Formatter` output | 240 000 | 0 |
| Epoch text forms (traits, ISO, RFC 3339, Gregorian) | 40 000 each | 0; `{:p}` 6 in the last digit, traced to the float printer of the model |
| `Epoch::from_str` | 250 000 | 0 |
| `from_gregorian_str` | 250 000 | 0 |
| `JD`, `MJD`, `SEC` strings | 97 889 | 0 |
| names of weekdays and months | 20 000 each | 0 |
| parsing by format, while fitting | see 05b | 0 in the final runs |
| parsing by format, new seeds, no `?` in the format | 1 800 000 | 0 |
| parsing by format with `?` items (gap reported by the implementer's comparison with the crate, then confirmed) | 1 000 000 | 0 |
| `TimeSeries`, while fitting; new seeds | 104 000; 104 000 | 0 |

Golden cases in `cases/` were produced by the crate, not by the models.

## Incidents

- No source line was seen. Panic messages were seen and are quoted in the specification where they are behaviour
  (`Attempted to create a Duration from a non-finite number`, `attempt to divide by zero`, `invalid Gregorian date: ...`,
  `byte range starts at .. but ends at ..`, `attempt to add with overflow`, `attempt to subtract with overflow`).
- The README, part of the crate index page, has a section on adding a time scale that names source files. The names were not followed or used.
- The public documentation of one item mentions a "precision-finding loop". It was not used; the behaviour was found by experiment.

## Not determined

- Whether results that depend on `f64` library functions are the same on other platforms.
- The parser by format was fitted to its behaviour. Inputs unlike those generated (more than 7 items, very long strings) may show rules not described.
