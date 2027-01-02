# How equal results are checked

| Check | Where | What it shows |
|---|---|---|
| Golden cases | `docs/spec/cases`, `tests/spec_*.rs` | inputs and the exact results of hifitime 4.3.3 for every chapter of the specification |
| Random comparison | `oracle/` | the same random and damaged input goes through both libraries; every result, error text and panic has to be equal |
| hifitime's own tests | `compat/run-upstream-suite.sh` | all 131 tests of its four files for default features pass, unmodified |
| Dependents, one line | `compat/run-dependents.sh` | `mwalib`, `ccsds`, `cggtts`, `sp3`, `ionex` and `marlu` build with that one line changed, and each of their tests ends as with hifitime |
| Dependents, whole graph | the same | `rinex` shares hifitime's types with other crates, so all of them get leaptick; its tests end as with hifitime |
| The surface | `tests/surface.rs` | every function of `Epoch` exists |
| Fuzzing | `fuzz/` | no panic on any text or number, and the laws that hold exactly |
| WebAssembly | `scripts/wasm` | 50,000 moments, converted, written and read, give the same bits as the native build |
| Every feature, no operating system | the job `features` | the oldest supported Rust builds each, and `thumbv6m-none-eabi` |

All of them run in CI on every change. Two larger dependents were checked by hand on 31 December 2026, because their tests need
several hundred megabytes of data: `anise` (291 tests) and `nyx-space` (113), each with its whole graph on leaptick, and every
test ended as with hifitime.

The oracle is a separate workspace, so that hifitime never gets into the crate's own dependency graph. hifitime's tests and the
dependents are downloaded at a pinned version when the check runs. None of them is part of this repository.

## What the random comparison draws

Most of its moments lie where something changes: within a minute of a leap second, of midnight, of the zero of a scale or of the
limits of a `Duration`. Texts are valid ones with up to three random edits, and formats are random too. It compares the whole number of
nanoseconds, the bits of every `f64`, and the text of errors.

## What it leaves out

- It counts the differences that [COMPAT.md](../COMPAT.md) names instead of failing on them.
- The one file of hifitime's tests for its `ut1` feature is not run, because it downloads a table through a function that leaptick does
  not have. UT1 is covered by golden cases and by the random comparison.
- The accuracy of the formulas is not tested against hifitime, which has the same ones. [spec/15-primary-sources.md](../spec/15-primary-sources.md)
  compares them with the documents of IERS, NAIF, the IAU and the operators of the satellite systems.

## Reproduce

```sh
cargo test --features serde,ut1
cargo run --release --manifest-path oracle/Cargo.toml -- all 50000 1
bash compat/run-upstream-suite.sh /tmp/upstream
bash compat/run-dependents.sh /tmp/dependents
cargo +nightly fuzz run -a read
node scripts/wasm/check.mjs
```
