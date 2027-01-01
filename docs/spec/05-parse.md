# 05 Text input: FromStr of Epoch and of the enums

Observed behaviour of `hifitime` 4.3.3. "Model" = reproduces the crate on the inputs counted at the end.
Parsing by a format string is in 05b, `Duration` in 02b. Notation: `P(X, "d")` = `HifitimeError::Parse { source: ParsingError::X, details: "d" }`.
Lengths and indexes are in bytes of UTF-8. "Trim" = `str::trim` (Unicode white space).

## 1. Enums

| type | accepted | error |
|---|---|---|
| `TimeScale` | after trim, case-sensitive: `TAI TT ET TDB UTC TCG TCB TL TCL`; `GPST GPS` -> GPST; `GST GAL` -> GST; `BDT BDS` -> BDT; `QZSST QZSS` -> QZSST; `IRNSST IRNSS IRN` -> IRNSST | `ParsingError::TimeSystem` |
| `Weekday` | after trim: the full name or its first three letters, written `Capitalised`, `lower` or `UPPER` (`saTurday`, `sAT` are rejected) | `UnknownWeekday` |
| `MonthName` | after trim: the same three spellings of the full name or its first three letters (`Sept` is rejected) | `UnknownMonthName` |

`Format::from_str`: 04, section 3.

## 2. `Epoch::from_str`

1. Trim. If fewer than 7 bytes are left: `P(UnknownFormat, "less than 7 characters")`. (So `2020-1` and `1-1-1` fail.)
2. If the text starts with `JD`, `MJD` or `SEC` (upper case): section 3.
3. Otherwise section 4.

`Epoch::from_gregorian_str(s)` is: trim, then section 4, with no length check; prefixes are not recognised.

## 3. `JD`, `MJD`, `SEC`

1. The scale is the **last three bytes**: not on a character boundary: `P(UnknownFormat, "invalid character boundary")`;
   else trim and `TimeScale::from_str`; failure: `P(TimeSystem, "parsing from string")`. So a scale is required, the two-letter scales need
   white space before them (`SEC 5 TT`; `SEC 5TT` fails), and of the longer names only the three-letter forms work
   (`SEC 5 GPS`, not `SEC 5 GPST`; QZSST cannot be given at all).
2. The number is the text from the end of the prefix up to `L - k`, where `L` is the length and `k` is **3, except 4 for GPST and 6 for IRNSST**.
   - `L - k` not on a character boundary: `P(UnknownFormat, "invalid character boundary for numeric portion")`.
   - `L - k` before the end of the prefix (possible with `SEC1IRN`): panics, `byte range starts at 3 but ends at 1`.
   - So `SEC 123456789GPS` reads 12345678 and `SEC 12345 IRN` reads 123. With one space before `GPS` the result is right; with `IRN`
     the last two characters of the number and the space are lost (three spaces would be needed).
3. Trim the number and parse it by the number grammar of 02b (sign, digits, fraction, exponent, `inf`, `nan`);
   failure: `P(ValueError, "parsing as JD, MJD, or SEC")`.
4. Result by prefix and scale. `JDE ...` and `SECONDS ...` fail in step 3.

| prefix | scale | result |
|---|---|---|
| `SEC` | any | `Epoch { duration: Duration::from_seconds(x), time_scale }` |
| `MJD` | TAI UTC GPST GST BDT IRNSST | `from_mjd_in_time_scale(x, scale)` |
| `MJD` | other | `P(UnsupportedTimeSystem, "for Modified Julian Date")` |
| `JD` | TAI, UTC | `from_jde_tai(x)`, `from_jde_utc(x)` |
| `JD` | ET, TDB | `from_jde_et(x)`, `from_jde_tdb(x)` (a TAI epoch, file 13) |
| `JD` | other | `P(UnsupportedTimeSystem, "for Julian Date")` |

**A non-finite number in a supported pair panics**: `Attempted to create a Duration from a non-finite number` (`SEC nan TAI`, `MJD 1e400 UTC`).
In an unsupported pair it is the error of the table.

## 4. Gregorian text

Shape: `Y-M-D[(T| )h[:m[:s[.f]]]][offset][scale]`. Examples accepted: `2020-01-01`, `2020-1-1T1:2:3`, `12345-01-01`, `2020-01-01T10`,
`2020-01-01T10:`, `2020-01-01 10:20:30.`, `...30Z`, `...30.5 TAI`, `...30+05:30`, `...30+05`, `...30-05:30 GPST`.
Default scale UTC. Missing time parts are 0.

Model: one pass over the characters. `state = Year`, `prev = 0`, all fields 0, `scale = UTC`.
For each character `c` at byte `i`; `last` means `i` is the last **byte** of the text (never true for a final multi-byte character).
Nothing happens unless `last` or `c` is not numeric (`char::is_numeric`, which includes digits outside ASCII and `½`). Then:

1. If `state == Scale`: if `last`, stop (the character is ignored). Otherwise the scale is `TimeScale::from_str(text[i..])`, failing with
   `P(TimeSystem, "parsing as Gregorian date with time scale")`; stop.
2. If `c` is not numeric: it must be in the row of the state below, else `P(UnknownFormat, <message A>)`. The field is `text[prev..i]`.
   If `c` is numeric (so `last`): the field is `text[prev..]` and the state stays.
3. The field must be a decimal integer up to 2^31 - 1, ASCII digits only. Otherwise `P(Lexical { err }, "parsing as Gregorian")`, with
   `Empty(0)`, `InvalidDigit(k)` (index of the first bad byte) or `Overflow(k)` (index of the digit at which 2^31 - 1 is exceeded), whichever comes first from the left.
4. A value above the maximum: `P(ValueError, <message B>)`.
5. Store it, take the next state, `prev = i + len(c)`.

| state | characters -> next state | message A | max | message B |
|---|---|---|---|---|
| Year | `-` Month | `invalid year` | | |
| Month | `-` Day | `invalid month` | 13 | `invalid month` |
| Day | `T` or space: Hour | `invalid day` | 31 | `invalid day` |
| Hour | `:` Minute | `invalid hour` | 23 | `invalid hour` |
| Minute | `:` Second | `invalid minutes` | 59 | `invalid minutes` |
| Second | `.` Subsecond; `Z` or space: Scale; `+` `-` OffsetHours | `invalid seconds` | 60 | `invalid seconds` |
| Subsecond | `Z` or space: Scale; `+` `-` OffsetHours | `invalid subseconds` | | |
| OffsetHours | `:` OffsetMinutes | `invalid hours offset` | 23 | `invalid hour` |
| OffsetMinutes | `Z` or space: Scale | `invalid minutes offset` | 59 | `invalid minutes` |
| Scale | (rule 1) | | | |

Subsecond: with `n` digits the value is `digits * 10^(9-n)` ns; if `n > 9` and all are ASCII digits only the first nine count
(truncated, any length). If the field holds another character, rule 3 applies to the whole field.

After the pass: `maybe_from_gregorian(year, month, day, h, m, s, ns, scale)` (its errors are returned unchanged:
month 0 or 13, day 0, 30 February, second 60 elsewhere than at a leap second in UTC, years out of range), then

- `+hh:mm` is **subtracted**, `-hh:mm` is **added** (saturating), in the scale given.

Consequences to reproduce:
- **No negative years**: `-005-01-01` gives `Lexical { err: Empty(0) }`. `Display` of an epoch before year 0, and therefore its serde
  form, cannot be read back.
- Date with a scale but no time fails: `2020-01-01 TAI` -> `invalid hour`. Also `2020-01-01Z`, and any offset or scale before the seconds are given.
- 24:00:00 is rejected here (`invalid hour`), though `maybe_from_gregorian` accepts it.
- Lower-case `t` and `z`, `,` as decimal sign, `/` and the compact ISO forms are rejected; `20200101` is read as a year and fails as `InvalidGregorianDate`.
- `+0100` is rejected (`invalid hour`), `+01`, `+1:00` and `+01:3` (3 minutes) are accepted; a lone `+` or `-` at the end is ignored.
- `Z` may be followed by another scale, which wins: `...30Z TAI` is TAI. Digits after `Z` or the space are skipped: `...30 5TAI` is TAI, `...30Z5` UTC.
  One single character after `Z` is ignored: `...30Zx` is UTC.
- A last numeric character of more than one byte makes its whole field vanish: `...30.5½` reads as `...30`, `10:20:3１` as `10:20:00`.

No input of this form panicked, in builds with and without overflow checks.

## 5. Comparison with the crate

| item | inputs | mismatches |
|---|---|---|
| `Epoch::from_str`, mutated dates and random strings over digits, separators, letters, non-ASCII digits | 250 000 | 0 |
| the same with overflow checks on | 250 000 | 0 |
| `Epoch::from_gregorian_str`, same strings | 250 000 | 0 |
| `Weekday`, `MonthName` names in random case | 20 000 each | 0 |
| `JD`, `MJD`, `SEC` strings, all scales: acceptance, error, panic | 97 889 | 0 |
| value of those strings = the constructor of section 3 | 1 560 000 | 0 |

Golden cases: `cases/epoch_parse.csv`.
