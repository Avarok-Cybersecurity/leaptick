# 04 Text output: Display, format strings, Formatter

Observed behaviour of `hifitime` 4.3.3. `G(scale)`, calendar fields: 03. Comparison counts at the end.

## 1. Names of the enums

| type | `Display` and `Debug` | `{:x}` |
|---|---|---|
| `Weekday` | full English name, `Monday` | first three letters, `Mon Tue Wed Thu Fri Sat Sun` |
| `MonthName` | full name, `January` | first three letters, `Jan ... May ... Sep ... Dec` |
| `TimeScale` | variant name | the same, except `GPST` -> `GPS`, `GST` -> `GAL`, `BDT` -> `BDS`, `QZSST` -> `QZSS`, `IRNSST` -> `IRN` |

`Unit`, `Freq`, error enums: derived `Debug` only (plus the `Display` of 01c).

Width, precision, fill and the flags `#`, `+`, `0` are ignored by `Display` and `{:x}` of these enums, and
by every formatting trait of `Epoch`, `Formatter`, and `Display` of `Duration`. `{:>12?}` of the enums is unpadded too.

## 2. Epoch

`GT(e)` = the epoch written in its own scale as `YYYY-MM-DDThh:mm:ss[.nnnnnnnnn] SCALE`. The fraction is
absent when the nanoseconds are 0, otherwise it has exactly nine digits. Calendar fields by 03 section 4.

| trait | text |
|---|---|
| `Display` `{}` | `GT(e)` |
| `Debug` `{:?}` | `GT(e in UTC)` (not a derived struct form; `{:#?}` the same) |
| `LowerHex` `{:x}` | `GT(e in TAI)` |
| `UpperHex` `{:X}` | `GT(e in TT)` |
| `LowerExp` `{:e}` | `GT(e in TDB)` |
| `UpperExp` `{:E}` | `GT(e in ET)` |
| `Octal` `{:o}` | whole nanoseconds of the GPST duration, decimal, with `-` if negative |
| `Pointer` `{:p}` | `to_unix_seconds()` printed with `f64` `Display` (`951836249`, `951836184.814616`) |

Year: at least four characters **including the sign**: `{:04}`. Examples: `0009`, `0000`, `-005`, `-099`, `-1234`, `12345`, `-123456`.
Month, day, hour, minute, second: two digits.

| method | text |
|---|---|
| `to_gregorian_str(scale)` | `GT(e in scale)` |
| `to_rfc3339()` | UTC, `YYYY-MM-DDThh:mm:ss[.nnnnnnnnn]+00:00`, whatever the scale of `e` |
| `to_isoformat()` | **own scale**, `YYYY-MM-DDThh:mm:ss.nnnnnnnnn` always with nine digits, then cut to the first 26 characters |

`to_isoformat` therefore gives microseconds, truncated, for years of four characters
(`2000-02-29T14:57:29.000000`), and fewer digits for longer years (`12345-01-01T00:00:00.00000`). No scale is shown.

## 3. Format strings: `Format::from_str`

`Format` holds up to 16 items, each a token, up to two separator characters, and an "optional" flag.
Model of the parser:

1. Split the string at every `%` and drop empty pieces. (So a leading `%` is not needed: `Y-%m` equals
   `%Y-%m`; `%%` is not an escape and disappears; text before the first `%` is read as a token.)
2. For each piece, in order: if 16 items exist already: `Err(UnknownFormat)`. Else the first character is the token:

| token | Debug name | printed as |
|---|---|---|
| `%Y` | `Year` | year, `{:04}` |
| `%y` | `YearShort` | `year mod 100`, non-negative, two digits (-1 gives 99) |
| `%m` | `Month` | 2 digits |
| `%b` | `MonthNameShort` | `{:x}` of the month |
| `%B` | `MonthName` | full name |
| `%d` | `Day` | 2 digits |
| `%j` | `DayOfYearInteger` | 1 to 366, 3 digits |
| `%J` | `DayOfYear` | `day_of_year()` with `f64` `Display` (`60.62325231481524`, `60`) |
| `%A` | `Weekday` | full name of `weekday()` |
| `%a` | `WeekdayShort` | three letters |
| `%w` | `WeekdayDecimal` | 0 = Sunday, 1 = Monday ... 6 = Saturday |
| `%H` `%M` `%S` | `Hour` `Minute` `Second` | 2 digits |
| `%f` | `Subsecond` | nanoseconds of the second, always 9 digits |
| `%T` | `Timescale` | `Display` of the scale |
| `%z` | `OffsetHours` | offset, section 4 |

   Any other character, including `?`, a space or a digit: `Err(UnknownToken { token })`. The error for a
   17th piece comes before the look at its token.
3. Only the **next two characters** of the piece matter; the rest is ignored. Each of the two is either `?`, which marks the
   item optional, or a separator. `%Y?-` and `%Y-?` are the same. `%Y-a?` has separators `-a` and is not optional;
   `%Y??-` is optional without separator.

The empty string, `%` and `%%` give an empty format. Separators may be any character.
`Format::default()` is the empty format.

`Debug`: ``EpochFormat:`...` `` with the names above; each item is written as name, first separator, `?` if optional,
second separator: ``EpochFormat:`Year-Month-DayTHour:Minute:Second.Subsecond ?Timescale?` ``.
`PartialEq` compares the items, with separators and flags.

### Constants in `efmt::consts`

| name | equal to parsing |
|---|---|
| `ISO8601` | `%Y-%m-%dT%H:%M:%S.%f %T` |
| `ISO8601_FLEX` | `%Y-%m-%dT%H:%M:%S.%f? %T?` |
| `ISO8601_STD` | `%Y-%m-%dT%H:%M:%S.%f ` (with a space after `%f`; `==` to the text without it is false) |
| `ISO8601_DATE` | `%Y-%m-%d` |
| `ISO8601_ORDINAL` | `%Y-%j` |
| `RFC3339` | `%Y-%m-%dT%H:%M:%S.%f%z` |
| `RFC3339_FLEX` | `%Y-%m-%dT%H:%M:%S.%f?%z` |
| `RFC2822` | `%a, %d %b %Y %H:%M:%S` |
| `RFC2822_LONG` | `%A, %d %B %Y %H:%M:%S` |

## 4. Formatter

`Formatter` holds an epoch, an offset and a format.

| constructor | epoch kept | offset |
|---|---|---|
| `new(e, f)` | `e` | 0 |
| `with_timezone(e, off, f)` | **`e + off`** (saturating) | `off` |
| `to_time_scale(e, f, ts)` | `e.to_time_scale(ts)` | 0 |
| `set_timezone(&mut self, off)` | **unchanged** | `off` |

So `with_timezone` shifts the clock reading, `set_timezone` only changes what `%z` prints. The scale is
unchanged and `%T` still shows it.

Offset text for `%z`: sign `-` if the offset is negative, else `+`; then `hh:mm` of the magnitude, where the hours include the days
(at least two digits, `+100:00` is possible); if the whole seconds are not 0 they follow as two digits
**without a colon** (`+01:0001`); parts of a second are dropped (-1 ns gives `-00:00`).

`Display` of `Formatter`. Calendar fields of the kept epoch in its own scale; **weekdays (`%A %a %w`) are `weekday()`,
that is the day in TAI**, so a UTC epoch in the last 37 s of a day shows the next weekday, and in ET, TCB and so on likewise.
An item is *skipped* if it is optional and it is `%f` with zero nanoseconds or `%T` with the scale UTC; the flag has no
effect on any other token.

For a format with at least one token outside `{%j, %J, %T, %w}`:

    previous = ""                        # separators of the item before
    for item in items:
        if not skipped: write previous, then the value
        previous = separators of item    # also when it was skipped

Thus separators after the last item are never printed, and a skipped item drops the separators before it
but not those after it: `%f?-%T` with zero nanoseconds gives `-TAI`.

**If all items are among `%j %J %T %w`**, there is one more step at the end of each round of the loop, also for skipped
items: write the first separator character of the item. So `%w.%j-` gives `5..247-`, `%T<>` gives `TAI<`, `%w<>%j[]` gives `1<<>244[`.
(Plainly a defect, reproduced here for the record; `ISO8601_ORDINAL` is not affected as it has `%Y`.)

`Debug` of `Formatter` is the derived form: `Formatter { epoch: <Debug of Epoch>, offset: Duration { centuries: .., nanoseconds: .. }, format: <Debug of Format> }`.

## 5. Comparison with the crate

| item | inputs | mismatches |
|---|---|---|
| `Formatter::with_timezone` with random formats of 1 to 8 tokens, 14 scales, offsets to ±10^14 ns | 120 000 | 0 |
| random format strings (valid and invalid) parsed and printed | 120 000 | 0 |
| `Display`, `Debug`, `x`, `X`, `e`, `E`, `o` of `Epoch` | 40 000 each | 0 |
| `to_isoformat`, `to_rfc3339`, `to_gregorian_str` | 40 000 each | 0 |
| `{:p}` | 40 000 | 0 (6 differ in the last digit from a printer that breaks exact ties to even: use Rust's `f64` `Display`) |

Golden cases: `cases/format.csv`.
