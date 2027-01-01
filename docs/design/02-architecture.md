# Architecture

```mermaid
graph LR
    T["text"] -->|"text/, efmt/"| G["date and time"]
    G -->|"calendar.rs"| D["Duration"]
    N["seconds, days, weeks"] -->|"epoch/counts.rs"| D
    D --- E["Epoch: Duration + TimeScale"]
    E -->|"timescale/convert.rs"| E
    E -->|"epoch/getters.rs, fields.rs"| O["numbers"]
    E -->|"text/write.rs, efmt/"| W["text"]
```

An `Epoch` is a `Duration` since the zero of its scale. A `Duration` is a number of centuries (`i16`) and the
nanoseconds within it (`u64`), which covers 65,536 centuries to the nanosecond.

## Converting a scale

Every conversion goes through TAI:

1. To TAI: TT, GPST, GST, BDT, QZSST and IRNSST have a constant offset. UTC looks up its leap seconds. ET and TDB subtract
   their yearly term, which is defined as a function of the result; a few rounds of iteration settle it. TCG, TCB, TL and
   TCL scale by a constant rate.
2. From TAI: the same backwards.

If both scales have a constant offset, steps 1 and 2 are one addition. Two epochs on different scales are compared and
subtracted after such a conversion.

## Modules

| Path | What |
|---|---|
| `duration/` | the number: arithmetic, rounding, parts, text |
| `epoch/` | constructors, getters, dates, weeks, the clock |
| `timescale/` | the scales, `convert.rs` between them, `periodic.rs` for ET and TDB |
| `calendar.rs` | day numbers and dates |
| `leap_seconds/` | the table of IERS, a lookup, and lists from a file |
| `text/`, `efmt/` | reading and writing |
| `sine.rs` | the sine |
| `series.rs`, `polynomial.rs`, `ut1/`, `serialize.rs` | the rest |

`buffer.rs` holds text on the stack until it is complete, so nothing here allocates and a formatter is called once.
Only `epoch/clock.rs`, `leap_seconds/file.rs` and `ut1/read.rs` touch the system.
