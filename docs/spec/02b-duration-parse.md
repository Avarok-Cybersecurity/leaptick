# 02b Duration::from_str

`type Err = HifitimeError`. The grammar below is a model that agreed with the crate on 270 176 strings
(0 mismatches), plus 60 000 long decimal numbers (0 mismatches). Lengths are in bytes of UTF-8.

## Step 0: trim

Remove leading and trailing Unicode white space (as `str::trim`). Empty result:
`Parse { source: NothingToParse, details: "input string is empty" }`.

## Step 1: try a clock offset

Only if the first byte is `+` or `-`. Let `L` be the byte length including the sign. Field positions
(half-open byte ranges):

| L | hours | minutes | seconds | example |
|---|---|---|---|---|
| 3 | 1..3 | | | `+01` |
| 4 | 1..3 | | | `+01:` or `+123` (third digit ignored: 12 h) |
| 5 | 1..3 | 3..5 | | `-0530` |
| 6 | 1..3 | 4..6 | | `-05:30` (byte 3 may be anything) |
| 7 | 1..3 | 3..5 | 5..7 | `+010030` |
| 9 | 1..3 | 4..6 | 7..9 | `-01:15:30` (bytes 3 and 6 may be anything) |

Any other `L`: not an offset, go to step 2. Read the fields from left to right:

- A field whose range does not fall on character boundaries: if it is the hours, not an offset;
  otherwise stop reading, that field and the later ones count as 0.
- A field must be a complete decimal integer with an optional `+` or `-`; otherwise not an offset.

If all is well the result is `±(hours*3600 + minutes*60 + seconds)` seconds, with `-` for a leading `-`.
There is no range check: `+99:99:99` is accepted, `+12:-4` is 11 h 56 min.

Consequence to reproduce: a two-digit negative microsecond value as printed by `Display` with the
Greek mu has `L = 7` and byte 5 inside the `μ`, so **`"-16 μs"` parses as minus 16 hours**. `"-16 us"`
has `L = 6`, its minutes field is `us`, and it parses as -16 µs. `"-16 ns"` is right as well.

## Step 2: value and unit pairs

If the text starts with `-`, remember a negative sign and drop that one byte. (`+` is not dropped; it is
part of the first number.) If nothing is left, the result is 0 (the input `-`).

Split on the ASCII space U+0020 only (tabs, line breaks and other white space inside are ordinary
characters). Alternate between "number" and "unit":

- number expected, empty token (two spaces in a row): before the first number it is the error
  `Parse { UnknownOrMissingUnit, "expect a unit after a numeric" }`; later it is skipped.
- number expected, token followed by a space: must parse as `f64` by the grammar below, else
  `Parse { ValueError, "could not parse what precedes the space" }`.
- number expected, last token (no space after it), not empty:
  `Parse { UnknownOrMissingUnit, "expect a unit after the last numeric" }`. This is also the error
  for `"1"`, `"h"`, `"1h"`, `"+"`, `"1 h foo"`.
- unit expected: matched by **prefix**, case sensitive:
  `d` day, `h` hour, `min` minute, `s` second, `ms` or `millisecond` ms,
  `us` or `μs` (U+03BC) or `microsecond` µs, `ns` or `nanosecond` ns. Anything may follow
  the prefix: `days`, `hr`, `hours2`, `secs`, `mins`, `min.`, `h,` are all accepted.
  No match (also the empty token of a double space, and `m`, `mi`, `milli`, `D`, `week`, `µs` with
  U+00B5): `Parse { UnknownOrMissingUnit, "unknown unit" }`.

Each unit has one slot; a repeated unit overwrites the earlier value (`"1 h 1 h"` is 1 h,
`"1 day 2 days"` is 2 days). Order does not matter. At the end:
`compose_f64(sign, days, hours, minutes, seconds, ms, us, ns)` (02, section 9), so each value is cut
to whole nanoseconds on its own and the leading `-` applies to the sum. Signs inside are allowed:
`"5 h -3 min"` is 4 h 57 min, `"--1 h"` is 1 h.

Errors are reported in reading order; nothing is checked after the first one.

### Number grammar

`[+-]? ( digits [. digits?] | . digits ) ( [eE] [+-]? digits )?` or, in any letter case, `nan`, `inf`, `infinity` with an
optional sign. Correctly rounded to `f64`. `1e400` is infinite. No `_`, no thousands separator.
**A non-finite value is accepted by the parser and then panics** in `compose_f64`
(`Attempted to create a Duration from a non-finite number`): `"inf s"`, `"nan s"`, `"1e400 s"`.

## Round trip

`from_str(to_string(d)) == d` held for all but one of 135 757 random durations with `|d|` below 6 832 000
days; the exception was of the `-NN μs` kind above. Beyond that the day count is multiplied in `f64` and the last digits change.

Golden cases: `cases/duration_parse.csv`. In that file `⇥` stands for a tab and `⏎` for a line feed.
