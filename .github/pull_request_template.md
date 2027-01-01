## What this changes

<!-- One or two sentences. Link the issue if there is one. -->

## Checklist

- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` passes
- [ ] `cargo test --all-features` passes
- [ ] `cargo doc --no-deps` is warning-free, and new public items have doc comments
- [ ] Every tracked `.rs` file is still 250 lines or fewer
- [ ] No `unsafe` (`#![forbid(unsafe_code)]` stays)
- [ ] Output changes: the golden cases and the differential tests against hifitime 4.3.3 pass, and new behaviour has a negative control
- [ ] `CHANGELOG.md` updated under `[Unreleased]` if this changes observable behaviour
- [ ] Title follows conventional commit style, e.g. `fix(parse): accept a comma as the decimal sign`

## Notes for the reviewer

<!-- Anything non-obvious: a specification reference, a tradeoff. -->
