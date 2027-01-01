# Contributing to leaptick

Thanks for helping. Results that differ from hifitime or from a standard, benchmark results from other machines, and fixes
are all welcome.

## Ground rules

- **Clean room.** leaptick is an independent implementation. Do not copy, paraphrase or consult the source code of
  hifitime or any other copyleft project when writing code here. Their public documentation and black-box behaviour are
  fine. If you have read their source recently, say so in the pull request and limit yourself to tests and documentation.
- **No `unsafe` and no dependencies.** CI checks the first, a reviewer the second.
- **Files stay at or under 250 lines.** Split along a real seam.
- **Tests first.** A bug fix starts with a failing test. A new check is shown to fail once (break the code, watch the test
  go red, restore) and the pull request says how.
- **Compatibility.** Results are those of hifitime 4.3.3, to the nanosecond. A deliberate difference needs a row in
  `docs/COMPAT.md` and a test.
- **A number about time needs its source.** Name the document, its version and the page.

## Before you open a pull request

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --features serde,ut1 -- -D warnings
cargo test --features serde,ut1
bash scripts/guards.sh
cargo run --release --manifest-path oracle/Cargo.toml -- all 20000 1
```

`docs/design/04-proof.md` lists the other checks. If you claim a speed-up, include the JSON lines of
`node scripts/bench/drive.mjs --max-load 2` from before and after, run on the same idle machine.

## When a new leap second is announced

Add one row to `TABLE` in `src/leap_seconds/table.rs`, a golden case for the second before and after it, and the number of the
IERS bulletin. Until a release has it, a program can read the newest list with `LeapSecondsFile::from_path`.

## Licence

leaptick is licensed under either of MIT or Apache-2.0 at your option. Unless you explicitly state otherwise, any
contribution intentionally submitted for inclusion in leaptick by you, as defined in the Apache-2.0 licence, shall be dual
licensed as above, without any additional terms or conditions.
