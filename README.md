<div align="center">

<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/mark-ondark.svg"> <img src="assets/mark.svg"
alt="leaptick" height="72">
</picture>

# leaptick

**A drop-in replacement for hifitime: epochs, durations and time scales in Rust, exact to the nanosecond.**

Converts between UTC with its leap seconds, TAI, TT, ET, TDB, TCG, TCB and the times of GPS, Galileo, BeiDou, QZSS and NavIC,
and reads and writes them as text. The API and the results are those of the hifitime crate 4.3, whose tests pass
unmodified. MIT OR Apache-2.0, no `unsafe`, 0 dependencies where hifitime has 19, `no_std`, runs in WebAssembly, Rust 1.83.

[![crates.io](https://img.shields.io/crates/v/leaptick?style=flat-square&color=3730a3)](https://crates.io/crates/leaptick)
[![docs.rs](https://img.shields.io/docsrs/leaptick?style=flat-square)](https://docs.rs/leaptick)
[![CI](https://img.shields.io/github/actions/workflow/status/Avarok-Cybersecurity/leaptick/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/Avarok-Cybersecurity/leaptick/actions/workflows/ci.yml)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square)](#license)
[![MSRV](https://img.shields.io/badge/MSRV-1.83-9a4a00?style=flat-square)](#compatibility)
[![dependencies](https://img.shields.io/badge/dependencies-0%20(hifitime%2019)-9a4a00?style=flat-square)](docs/DEPENDENCIES.md)
[![drop-in](https://img.shields.io/badge/hifitime%204.3.3-suite%20passing-3730a3?style=flat-square)](docs/COMPAT.md)
[![speed](https://img.shields.io/badge/navigation%20records%20to%20GPS%20week-15.65%C3%97%20faster%20than%20hifitime-9a4a00?style=flat-square)](#benchmarks)

[Quick start](#quick-start) · [Migrating from hifitime](#migrating-from-hifitime) · [Benchmarks](#benchmarks) ·
[Limits](#what-this-does-not-prove) · [FAQ](#questions-people-ask) · Website: [leaptick.avarok.net](https://leaptick.avarok.net)

</div>

---

**What it is.** A satellite says when it sent a signal in GPS time. A log has UTC. A planetary ephemeris wants ET seconds. These
clocks differ by whole seconds, by 32.184 s, or by a slow wave of 1.7 ms. leaptick holds a moment as a whole number of nanoseconds
and the clock it is counted on, and moves it between them. It is a drop-in replacement for the
[hifitime](https://crates.io/crates/hifitime) crate 4.3: rename the dependency and keep your source.

**How fast.** <!-- headline:start -->15.65× faster than hifitime 4.3.3 from the epoch of a satellite navigation record to its GPS week (13.0 ns against 203 ns)<!-- headline:end -->.
The full tables, with the operations where it gains little, are under [Benchmarks](#benchmarks).

## Quick start

```toml
[dependencies]
leaptick = { version = "=0.1.0" }
```

```rust
use leaptick::{Epoch, TimeScale, Unit};

let pass: Epoch = "2024-02-14T12:30:00 UTC".parse()?;
let gps = pass.to_time_scale(TimeScale::GPST);
assert_eq!(gps.to_string(), "2024-02-14T12:30:18 GPST");
assert_eq!(gps, pass); // the same moment

let (week, nanoseconds) = gps.to_time_of_week();
assert_eq!((week, nanoseconds / 1_000_000_000), (2301, 304_218));

let later = pass + Unit::Hour * 1.5;
assert_eq!((later - pass).to_string(), "1 h 30 min");
```

[`examples/time_scales.rs`](examples/time_scales.rs) prints one moment on several clocks. Without an operating system:
`default-features = false`.

## Migrating from hifitime

One line in Cargo.toml and no source change. The pin is exact, so no later version reaches you before you choose it:

```diff
 [dependencies]
- hifitime = "4.3"
+ hifitime = { package = "leaptick", version = "=0.1.0" }
```

If you serialise epochs or durations, ask for it: `features = ["serde"]`. hifitime brings serde with its default features;
here it is a choice, and the serialised form is the same.

`mwalib`, `marlu`, `ccsds`, `cggtts`, `sp3` and `ionex` build with that line changed, and each of their own tests ends as it does with
hifitime; CI repeats this on every change.

**If another of your dependencies uses hifitime too** (`anise`, `nyx-space`, `rinex`, `gnss-rtk`), its epochs are a different type from
leaptick's, and the compiler will say so. Then all of them have to change together, with Cargo's `[patch]` table.
[compat/run-dependents.sh](compat/run-dependents.sh) does this for `rinex` and shows the few lines it takes.

| | hifitime 4.3.3 | leaptick |
|---|---|---|
| [dependencies](docs/DEPENDENCIES.md), all levels, default features | 19 | 0 |
| `serde` | with the default features | a feature |
| text it cannot handle | an error, for some a panic | an error |
| ET, TDB and TCB | can differ in the last bit between platforms | the same bits on every platform |
| downloading leap seconds and UT1 | with the features `lts` and `ut1` | not here: pass the file in |
| Python package | yes | no |

Every public item has a row in [docs/COMPAT.md](docs/COMPAT.md), which also names results that both share and that may surprise you.

## Benchmarks

leaptick against hifitime 4.3.3, the crate it replaces, with the same calls and the same input. The first table uses the epochs of
published files: the [ephemeris of the International Space Station](bench/inputs/README.md), and a day of broadcast navigation messages
and a clock solution of the International GNSS Service. The others make one call each for moments between 1980 and 2035. The run
checks that the results are the same. Method: [docs/design/05-bench.md](docs/design/05-bench.md). Reproduce:
`node scripts/bench/drive.mjs --max-load 2`.

<!-- bench:start (generated by scripts/bench-charts.mjs; do not edit) -->
29 of 34 operations are at least twice as fast. The weakest result is "day of the week", 1.20×.

Machine: AMD EPYC 9V74 80-Core Processor, 4 logical cores, 16 GB, Linux 7.0.0-1024-azure x64, rustc 1.101.0 (4fe83d837 2026-12-22). One-minute load average before the runs: 1.48 to 2.37. Each cell is the time for one item: the median of 5 fresh processes, each of which takes the median of 51 samples over 4,096 different items after a warm-up. Raw data: [`bench/results/2027-01-01-amd-epyc-9v74-80-core-processor.jsonl`](bench/results/2027-01-01-amd-epyc-9v74-80-core-processor.jsonl).

### Epochs of published data files

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/bench-real-dark.svg">
  <img src="assets/bench-real.svg" alt="Epochs of published data files: millions per second for each workload, from the times in the table below" width="100%">
</picture>

| operation | leaptick 0.1.0 | hifitime 4.3.3 | faster |
|---|---:|---:|---:|
| space station ephemeris, read | 34.5 ns | 260 ns | 7.54× |
| the same, to ET seconds | 98.9 ns | 416 ns | 4.21× |
| the same, written | 70.0 ns | 213 ns | 3.05× |
| navigation records to GPS week | 13.0 ns | 203 ns | 15.65× |
| the same, to UTC text | 58.5 ns | 352 ns | 6.01× |
| satellite clock epochs, built | 10.5 ns | 187 ns | 17.87× |

### Calendar and text

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/bench-calendar-dark.svg">
  <img src="assets/bench-calendar.svg" alt="Calendar and text: millions per second for each workload, from the times in the table below" width="100%">
</picture>

| operation | leaptick 0.1.0 | hifitime 4.3.3 | faster |
|---|---:|---:|---:|
| date to epoch | 10.2 ns | 170 ns | 16.70× |
| epoch to date | 9.01 ns | 41.9 ns | 4.65× |
| GPS epoch to UTC date | 16.9 ns | 80.4 ns | 4.77× |
| day of the year | 18.9 ns | 215 ns | 11.40× |
| read ISO 8601 | 36.2 ns | 265 ns | 7.30× |
| read RFC 3339 | 37.0 ns | 271 ns | 7.33× |
| read with a format | 129 ns | 284 ns | 2.21× |
| write ISO 8601 | 53.1 ns | 175 ns | 3.30× |
| write RFC 3339 | 46.9 ns | 239 ns | 5.09× |
| write with a format | 88.9 ns | 288 ns | 3.24× |
| write a duration | 67.7 ns | 190 ns | 2.80× |

### Time scales

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/bench-scales-dark.svg">
  <img src="assets/bench-scales.svg" alt="Time scales: millions per second for each workload, from the times in the table below" width="100%">
</picture>

| operation | leaptick 0.1.0 | hifitime 4.3.3 | faster |
|---|---:|---:|---:|
| UTC to TAI | 3.30 ns | 34.2 ns | 10.35× |
| GPST to UTC | 4.63 ns | 36.4 ns | 7.86× |
| UTC to GPST | 4.64 ns | 37.8 ns | 8.15× |
| UTC to Unix seconds | 2.83 ns | 190 ns | 67.22× |
| UTC to TDB seconds | 54.7 ns | 225 ns | 4.11× |
| ET to UTC | 28.3 ns | 88.6 ns | 3.13× |
| compare UTC with TT | 6.20 ns | 39.1 ns | 6.31× |
| TT from UTC | 6.64 ns | 40.5 ns | 6.10× |

### Arithmetic on one scale

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/bench-arithmetic-dark.svg">
  <img src="assets/bench-arithmetic.svg" alt="Arithmetic on one scale: millions per second for each workload, from the times in the table below" width="100%">
</picture>

| operation | leaptick 0.1.0 | hifitime 4.3.3 | faster |
|---|---:|---:|---:|
| add 30 s | 1.09 ns | 1.37 ns | 1.25× |
| subtract two epochs | 1.71 ns | 5.79 ns | 3.39× |
| compare two epochs | 6.87 ns | 68.7 ns | 10.00× |
| to seconds | 2.18 ns | 3.10 ns | 1.42× |
| from seconds | 1.64 ns | 2.08 ns | 1.27× |
| round to a minute | 3.92 ns | 28.1 ns | 7.18× |
| GPS week and time of week | 0.82 ns | 3.27 ns | 3.98× |
| day of the week | 4.13 ns | 4.97 ns | 1.20× |
| next of a series | 7.64 ns | 10.8 ns | 1.41× |
<!-- bench:end -->

## What this does not prove

- **Nanoseconds are small.** Either crate takes well under a microsecond. You notice it with millions of epochs, or not at all.
- **Simple arithmetic gains little.** Adding a duration, finding the weekday and turning an epoch into seconds were fast already.
- **Two kinds of machine.** The tables come from one virtual machine. A second one, an [AMD EPYC 7763](bench/results/2027-01-01-amd-epyc-7763-64-core-processor.jsonl), gives
  15.25× for the navigation records, and adding 30 s is no faster there (1.04×).
- **Reading a file is more than reading its dates.** A parser that also reads numbers and builds tables gains less than the tables say.
- **It is as accurate as hifitime, not more.** The formulas are the same on purpose. TDB is within about 35 µs of a fuller formula for the
  years 1972 to 2030. Whoever needs better needs an ephemeris.
- **hifitime has proofs that this crate has not.** It checks functions with the Kani model checker. leaptick is tested, compared and fuzzed,
  which is evidence and not a proof.
- **It is new.** Version 0.1 has no history in production and one maintainer.

## Compatibility

- Rust 1.83 or newer. Without default features the crate needs no `std` and does not allocate.
- Features: `std` (default), `serde`, `ut1`. WebAssembly: `wasm32-unknown-unknown`, with the same bits as the native build. `Epoch::now()` is an error there.
- Item by item: [docs/COMPAT.md](docs/COMPAT.md). How equal results are checked: [docs/design/04-proof.md](docs/design/04-proof.md).

## How it works

- **A moment is a whole number.** An epoch is a count of nanoseconds since the zero of its clock, over 65,536 centuries. Adding never
  rounds, and a result out of range stops at the limit.
- **Dates are arithmetic.** A date becomes a day number with one formula, without a loop over years.
- **Leap seconds are looked up once.** A small table says which of the 28 rows can apply, and one comparison decides.
- **One sine.** ET, TDB and TCB need a sine, and the crate has its own, so a result does not depend on the platform.

Design notes: [docs/DESIGN.md](docs/DESIGN.md). Where each number about time comes from:
[docs/spec/15-primary-sources.md](docs/spec/15-primary-sources.md).

## Questions people ask

**Is leaptick a drop-in replacement for hifitime?** Yes, for hifitime 4.3: rename the dependency as shown above, and add the feature
`serde` if you use it. The 131 tests
of hifitime for its default features pass unmodified, and random input gives the same results from both on every change.

**Why not contribute to hifitime instead?** A fix belongs there. A licence and a new core don't fit in a pull request; [this
article](docs/should-you-replace-hifitime.md) makes the case against leaptick first and then answers it.

**How do I convert UTC to GPS time in Rust?** `epoch.to_time_scale(TimeScale::GPST)`, and `to_time_of_week()` for the week and the
nanoseconds in it.

**Does the difference of two UTC epochs count leap seconds?** No, as in hifitime. Convert one of them to TAI, and the difference has them.

**What happens when a new leap second is announced?** A release gets it. Until then, a program can read the newest list of IERS or
IANA with `LeapSecondsFile::from_path`. The bulletin of July 2026 announces none for December 2026.

**Should I use it for calendar apps and time zones?** No. It has no time zones. `jiff`, `chrono` and `time` are made for that.

**Can I use it in a commercial or closed-source project?** Yes: leaptick is licensed MIT OR Apache-2.0 at your option. hifitime can be
used there too; its licence, MPL-2.0, asks that changes to its own files stay open.

## Contributing and security

See [CONTRIBUTING.md](CONTRIBUTING.md) (clean-room rules apply) and [SECURITY.md](SECURITY.md) for private reports.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in leaptick by you, as
defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions. See
[NOTICE](NOTICE) for how it was written.

---
<!-- more-software:begin -->Enjoy superior, free, open-source, non-GPL licensed software? Consider following Thomas Braun
([GitHub](https://github.com/tbraun96) ◆ [thomaspbraun.com](https://thomaspbraun.com) ◆ [LinkedIn](https://linkedin.com/in/tpbraun) ◆ [Medium Blog](https://blog.thomaspbraun.com/)).
Here's a list of more software: [leafmark](https://leafmark.avarok.net) (PDF to Markdown) ◆ [scribal](https://scribal.avarok.net) (HTML to Markdown) ◆ [perennial](https://perennial.avarok.net) (persistent collections) ◆ [tinto](https://tinto.avarok.net) (terminal colours) ◆ [heic-rs](https://heic-rs.avarok.net) (HEIC codec) ◆ [heapdex](https://heapdex.avarok.net) (indexed priority queue) ◆ [glance](https://glance.avarok.net/) (accessibility checker) ◆ [swath](https://swath.avarok.net) (image processing) ◆ [contourist](https://contourist.avarok.net) (bitmap to SVG tracing) ◆ [figtrim](https://figtrim.avarok.net) (short float formatting) ◆ [hueline](https://hueline.avarok.net) (ANSI to HTML) ◆ [spanwise](https://spanwise.avarok.net) (intervals for Python) ◆ [vtgrid](https://vtgrid.avarok.net) (terminal screen for Python) ◆ [geocrumb](https://geocrumb.avarok.net) (geohashes for Python) ◆ [flintstack](https://flintstack.avarok.net) (flame graphs) ◆ [atlas](https://atlasinference.io) (LLM inference engine) ◆ [dgx-vllm](https://github.com/Avarok-Cybersecurity/dgx-vllm) (vLLM for DGX) ◆ [Citadel Workspace](https://work.avarok.net) (post-quantum workspace) ◆ [Citadel Protocol SDK](https://avarok.net) (post-quantum encryption SDK) ◆ [vortex](https://vortex.avarok.net) (worker pool) ◆ [zstd-rs](https://zstd-rs.avarok.net) (Zstandard codec) ◆ [rsadb](https://rsadb.avarok.net) (Android Debug Bridge client) ◆ [lattice-db](https://avarok-cybersecurity.github.io/lattice-db/) (graph and vector database) ◆ [rillz](https://github.com/Avarok-Cybersecurity/rillz) (small-frame lossless codec) ◆ [geoharness](https://geo.avarok.net) (site build and deploy) ◆ [ccox](https://github.com/Avarok-Cybersecurity/ccox) (code compliance checks) ◆ [atsgate](https://ats.express) (resume scorer)<!-- more-software:end -->
