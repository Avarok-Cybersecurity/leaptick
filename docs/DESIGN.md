# Design

leaptick counts time. A moment is a number of nanoseconds and the scale it is counted on, and everything else
turns such numbers into each other, into dates and into text.

| Note | What it covers |
|---|---|
| [01-interface.md](design/01-interface.md) | why the API is hifitime's, and what was left open |
| [02-architecture.md](design/02-architecture.md) | modules, and how a scale is converted |
| [03-speed.md](design/03-speed.md) | where the time goes and what was done about it |
| [04-proof.md](design/04-proof.md) | how equal results are checked |
| [05-bench.md](design/05-bench.md) | how the benchmarks are measured |

Rules the code keeps:

- **No dependencies.** One optional package, `serde_core`, for the traits of serde.
- **No `unsafe`**, enforced with `#![forbid(unsafe_code)]`.
- **No `std` needed, and no allocation.** With `default-features = false` the crate builds for a microcontroller without an
  operating system. CI builds it for `thumbv6m-none-eabi`.
- **The same bits everywhere.** No function of the platform's mathematics library is called. CI runs 50,000 moments
  through WebAssembly and through the native build and compares the results bit for bit.
- **No I/O in the core.** Two functions open a file and one reads the clock. Each hands over to a function that takes the
  content or the count.
- **No panic on text.** A text from outside gives an epoch or an error. Two fuzz targets look for panics on every change.
- **Whole numbers, and never a wrap.** Counting is exact, and a result out of range stops at the limit.

## Fuzzing

`fuzz/` holds two cargo-fuzz targets. Each runs for two minutes on every change and for half an hour every week, with
overflow checks on, from the seeds and what earlier runs collected.

- `compute`: any two durations on any two scales: the laws that hold exactly.
- `read`: any text with any format: an epoch or a duration is the same once written and read again.

Without a target: files of Earth orientation data (UT1), `serde`, and the almanac functions.
