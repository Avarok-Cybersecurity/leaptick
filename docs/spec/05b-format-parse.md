# 05b Parsing an epoch with a format

Observed behaviour of `hifitime` 4.3.3. Notation of 05; items, separators and limits of `Format` are in 04, section 3.

| function | behaviour |
|---|---|
| `Format::parse(&self, s)` | the model below |
| `Epoch::from_str_with_format(s, format)` | the same |
| `Epoch::from_format_str(s, text)` | `Format::from_str(text)`, whose error `E` becomes `Parse { source: E, details: "when using format string" }`; then the same |

The parser has many accidental properties. They are described because the results have to be identical; a
short list of what a user notices is in section 4.

## 1. Variables

Trim `s`; `n` = its length in bytes. A format without items: `P(NothingToParse, "format string contains no tokens")`.

Fields start at 0: `Y m d H M S f oh om`; `doy`, `weekday` unset; `scale = UTC`; `sign = +`.
`cur = 0` (index of the item), `tok` = token of item 0, `prev = 0` (start of the field), `before` = separators of item 0
(later: of the item used last).

For an item, `sep` is the list of its 0, 1 or 2 separators. An item is *fixed* if `sep` is empty **and it has no `?`**.
That is the only effect of `?` on parsing; on an item with a separator it has none.
Widths, used only for a fixed item: `Y` 4; `m d H M S y z` and `offset minutes` 2; `j` 3; `w` 1; `f J T a A b B` none.
*Names* are `a A b B`. "Numeric" is `char::is_numeric`.

## 2. The pass

For each character `c` at byte `i`, `last = (i == n - 1)`. The first rule that applies is used; "next" = go on with the next character.

1. `tok` is a name, `last`, `i == prev`, and `skip(c)` holds: stop the pass.
   `skip(c)`: `before` has fewer than two separators, or its second one is `c`.
2. The item is fixed, `c != 'Z'`, `tok` has a width and `i + 1 - prev == width`: the field is `s[prev..i+1]`; go to step 8 (*full*).
3. `c` not numeric, `i == prev`, `skip(c)`, and: for a name or `T`, `c` is the first separator of the item; for `w` in a fixed item, never;
   for the others always. Then `prev = prev + 1` (one byte, also for a longer character); next.
4. `c` numeric and not `last`: next.
5. `tok` is a name or `T`, not `last`, and `c` is not the first separator of the item (or there is none): next.
6. `tok == T` and `last`: stop.
7. `c == 'Z'`: the field is `s[prev..i]`.
   Else if `c` is not numeric: if `sep` is not empty and does not contain `c`:
   `P(UnexpectedCharacter { found: c, option1: first separator, option2: second separator or None }, "when parsing from format string")`;
   if this is the last item and `tok != T`, stop, **without using the field**; the field is `s[prev..i]`.
   Else (numeric and `last`) the field is `s[prev..]`.
8. Use the field (section 3). For `T`: the scale is `TimeScale::from_str(s[i..])` (from the separator on), failing with
   `P(TimeSystem, "when parsing from format string")`; then stop.
9. `c == 'Z'`, and not *full*: stop.
10. Advance: `before = sep`; `old = tok`; if there is a next item, `cur += 1` and `tok` = its token (else both stay). `prev = i + 1`.
    - If `old == z`: **`tok` becomes "offset minutes"**, whatever the item is; the separators, the `?` and the place of the item stay.
    - Else if the new `tok == z` and there was a next item: if *full*, `prev = i + 2` and the sign character is the byte at `i + 1`, otherwise it is the byte at `i`.
      If it is `-`, `sign = -` (it is never set back).
    Next.

Taking a field: if `prev` or the end is not on a character boundary (and below `n`): `P(ISO8601, "invalid character boundary")`.
If the start is beyond the end: **panic**, `byte range starts at 14 but ends at 13`.

## 3. Use of a field

Integers: optional sign, ASCII digits, range of `i32`. Errors `P(Lexical { err }, D)` with `Empty(0)`, `Empty(1)` (only a sign), `InvalidDigit(k)`, `Overflow(k)` as in 05;
`D = "could not parse numerical"` unless given.

| token | effect | error |
|---|---|---|
| `Y` | `Y = x` | |
| `y` | `Y = x + 2000` (`99` is 2099; `2020` is 4020). Wraps in `i32`; with overflow checks it panics | any integer error is `P(ValueError, "could not parse year as i32")` |
| `m` `d` `H` `M` `S` | the field | above 13, 31, 23, 59, 60: `P(ValueError, "invalid month" / "invalid day" / "invalid hour" / "invalid minutes" / "invalid seconds")` |
| `z` | `oh = x` | above 23: `P(ValueError, "invalid hour")` |
| offset minutes | `om = x` | above 59: `P(ValueError, "invalid minutes")` |
| `f` | if the field is ASCII, its first 9 bytes as integer, else the whole; times `10^(9 - min(9, length))` | |
| `j` | `doy = x` | above 366: `P(ValueError, "invalid day of year")` |
| `J` | `doy = x` as `f64` (only digits can reach this point) | `P(ValueError, "could not parse day of year as f64")` |
| `w` | weekday, 0 = Sunday | `D = "could not parse weekday decimal"`; above 6: `P(ValueError, "invalid weekday decimal (must be 0-6)")` |
| `a` `A` | weekday by `Weekday::from_str` (so both tokens accept both lengths, and only the three spellings of 05) | `P(UnknownWeekday, "could not parse weekday")` |
| `b` `B` | month by `MonthName::from_str`, both lengths | `P(ValueError, "could not parse month name")` |

After the pass:

1. If `doy` is set: `e = from_day_of_year(Y, doy, scale) + H h + M min + S s + f ns` (`m`, `d` are ignored; second 60 simply adds; a year outside
   the range of 03 **panics** with `invalid Gregorian date: ...`). Otherwise `e = maybe_from_gregorian(Y, m, d, H, M, S, f, scale)`, errors returned unchanged.
2. If a weekday was read and differs from `e.weekday()` (the **TAI** weekday, before the offset):
   `P(WeekdayMismatch { found: <read>, expected: <of e> }, "weekday and day number do not match")`.
3. Result: `e - (oh:om)` for `sign = +`, `e + (oh:om)` for `-`.

## 4. What a user notices

- Missing trailing parts are 0 and are not an error: `2020-01-02` with `%Y-%m-%d %H:%M:%S`. Without month or day the result is `InvalidGregorianDate`, as they stay 0.
- **A scale at the end is ignored**: `...30.5 TAI` with `ISO8601` (`... %T`) gives a **UTC** epoch, and `TimeSystem` never occurs there. A scale is only read when the
  separator of the `%T` item occurs after it, and then from the text **after** that separator: `2020-01-02 UTC TAI` with `%Y-%m-%d %T %H` gives TAI.
  So the output of `ISO8601` for a scale other than UTC does not survive a round trip.
- A weekday or month name at the end of a format is ignored as well.
- `?` does not make anything optional when parsing: `ISO8601_FLEX` rejects `10:20:30 TAI`, and both `RFC3339` and `RFC3339_FLEX` reject `10:20:30+01:00`
  (`UnexpectedCharacter { found: '+', option1: Some('.'), .. }`); with a fraction they work, `10:20:30.5+01:00` and `-01:30`.
  `10:20:30Z` is accepted by both.
- `?` on a number without separator turns its fixed width off: `%Y?%m?%d` reads `2020-01-02`, and `%S?%z` reads `10:20:30-01:00` and `10:20:30Z`
  correctly, unlike `%S%z` below.
- **`%S%z` (no fraction) ignores the offset**: `10:20:30+01:00` gives 10:20:30, and `10:20:30Z` **panics**
  (`byte range starts at 20 but ends at 19`). `%S %z` reads the offset but loses the sign: `10:20:30 -01:00` is treated as `+01:00`.
- A leading `-` of a year is dropped: `-2020-01-02` is the year 2020.
- Text after the last item is not an error; if that item has no separator it may overwrite it: `2020-01-02-03` with `%Y-%m-%d` is the 3rd,
  `2020-01-02 10:20:30` with `%Y-%m-%d` is the **30th**.
- `%J` reads whole days only: `60.5` is dropped when last (the day stays as given by other items), or is `UnexpectedCharacter` before a separator.
- With `%a` or `%A` a UTC time in the last 37 s of a day is rejected as `WeekdayMismatch`, since the TAI weekday is compared.

## 5. Comparison with the crate

Strings were made from 1 to 7 random items with values, separators, and up to 8 random edits.

| generator | inputs | mismatches |
|---|---|---|
| all tokens | 300 000 | 0 |
| all tokens, edits with non-ASCII characters | 100 000 | 0 |
| many `%z` | 200 000, and 200 000 with non-ASCII | 0 |
| many names, `%T`, `%w`, `%J` | 200 000, and 400 000 with non-ASCII and `%z` | 0 |
| with overflow checks on | 300 000 | 0 |
| new random seeds, no `?` (two runs over all four generators) | 1 800 000 | 0 |

| items with `?`, with and without separators, all four generators, new seed | 900 000 | 0 |
| the same with overflow checks on | 100 000 | 0 |

The rules were fitted on the first five rows; the effect of `?` was added later from a report of the implementation's own comparison with the crate,
and confirmed here. About a third of the inputs parse to an epoch, the rest are errors. `Format::parse` was compared with `from_format_str` on
1 438 golden cases (0 differences), `from_str_with_format` only on a few examples.

Golden cases: `cases/format_parse.csv`.
