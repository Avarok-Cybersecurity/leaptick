# Golden cases

CSV with a header, UTF-8, LF. `op` names the operation, `arg1..n` the inputs, `expected` what
hifitime 4.3.3 returned (aarch64, release build). All values were produced by running the crate.

- duration: `centuries,nanoseconds` as given to `from_parts` / returned by `to_parts`
- `f64`: 16 hex digits, the IEEE-754 bits, most significant first
- epoch: `centuries,nanoseconds@SCALE`, the two public fields of `Epoch`
- units: `ns us ms s min h d w c`; frequencies: `G M k H`
- results of fallible calls: `ERR <Debug of the error> | <Display of the error>`
- `PANIC <message>`: the call panicked
- in strings: `⇥` is a tab, `⏎` a line feed

Operations on durations: `neg abs signum isneg tosec(to_seconds) tounit dec(decompose) subdiv approx disp(Display)
lexp({:e}) total trunc(truncated_nanoseconds) trytrunc add sub cmp(cmp, then partial_cmp) eq muli(* i64) divi(/ i64)
mulf(* f64) divf(/ f64) floor ceil round unitf(Unit * f64) uniti freqf freqi compose composef tz(from_tz_offset)
dparse(FromStr)`.

Calendar and epoch operations: `valid(is_gregorian_valid: y m d h mi s ns) greg(maybe_from_gregorian: ... scale)
fdoy(from_day_of_year: year, f64 bits, scale) togreg(to_gregorian in scale arg2) togregutc togregtai
fields(year day_of_month hours minutes seconds milliseconds microseconds nanoseconds month_name) diy(duration_in_year)
ydoy(year_days_of_year) hms(with_hms) hmss(with_hms_strict) hmsf(with_hms_from) timef(with_time_from) ediff(a - b)
efloor eceil eround`.

Formatting: `fdbg(Debug of Format::from_str(arg1), or "ERR <Debug> | <Display>") edisp(tab-separated: Display, Debug, {:x}, {:X}, {:e}, {:E}, {:o}, {:p})
iso(to_isoformat) rfc(to_rfc3339) gstr(to_gregorian_str) fmt(Formatter::new: epoch, format string or constant name)
fmttz(Formatter::with_timezone: epoch, offset, format or constant name)`.

Parsing: `eparse(Epoch::from_str) tsparse(TimeScale::from_str) wparse(Weekday::from_str) mparse(MonthName::from_str)`; the enum results are the
`Debug` text of the whole `Result`; `PANIC <message>` marks a panic.

Series: `ser(i = inclusive or e = exclusive, start, end, step, calls)`: `calls` is a string of `f` (next) and `b` (next_back). Expected, separated by spaces:
`size_hint/len`, first_epoch, last_epoch, one entry per call (`-` is None), size_hint afterwards.
`serd(kind, start, end, step)`: tab-separated Display, Debug, `{:x}`, `{:X}`, `{:e}`, `{:E}`, `{:o}`, `{:p}`.

Parsing by format: `fparse(Epoch::from_format_str: text, format string) cparse(Epoch::from_str_with_format: text, name of a constant)`.
