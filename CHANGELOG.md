# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2027-01-01

### Added

- `Epoch`, `Duration`, `TimeScale`, `Unit`, `Weekday`, `TimeSeries`, `Polynomial` and the formatting module `efmt`, with
  the public API and the results of hifitime 4.3.3, whose tests pass unmodified.
- The scales UTC, TAI, TT, ET, TDB, TCG, TCB, TL, TCL, GPST, GST, BDT, QZSST and IRNSST, compared with the documents
  that define them (docs/spec/15-primary-sources.md).
- `serde` (feature): the serialised form of hifitime, without a derive macro.
- `ut1` (feature): UT1 from a table of the Jet Propulsion Laboratory.
- No dependencies, no `unsafe`, no allocation and no `std` in the core; Rust 1.83; WebAssembly.

### Differences from hifitime 4.3.3

- `serde` has to be asked for.
- Text that makes hifitime panic gives an error.
- The functions that download tables are not here.
- See [docs/COMPAT.md](docs/COMPAT.md) for every row.

[Unreleased]: https://github.com/Avarok-Cybersecurity/leaptick/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Avarok-Cybersecurity/leaptick/releases/tag/v0.1.0
