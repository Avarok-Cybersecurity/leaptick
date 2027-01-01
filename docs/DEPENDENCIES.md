# Dependencies

With default features, on all levels, run-time and build-time, on 64-bit Linux, counted 31 December 2026:

| | packages besides itself |
|---|---:|
| leaptick 0.1 | 0 |
| hifitime 4.3.3 | 19 |

Count them: a project with the one dependency, then `cargo tree -e normal,build --prefix none | sort -u`.

Every package in a build is a place where somebody else's mistake or stolen account can reach you. Two of
hifitime's 19 are procedural macros and six have build scripts, both of which run on your machine while it compiles. leaptick has none, and no
build script.

## The one that can be asked for

| Package | Feature | What it does here | Why it stays | Published by |
|---|---|---|---|---|
| [`serde_core`](https://crates.io/crates/serde_core) | `serde` | the traits `Serialize` and `Deserialize` | a type can only be used with serde by implementing serde's own traits | David Tolnay and the serde project |

The implementations are written by hand, so the derive macro and the packages that come with it are not needed. Most
programs that ask for it have serde in their build already.

## What was written here instead

| hifitime uses | For | Here |
|---|---|---|
| `lexical-core` and its parts | reading and writing numbers | the standard library for `f64`, a few lines for integers |
| `num-traits`, `libm` | the sine and rounding without `std` | one sine, in [`src/sine.rs`](../src/sine.rs), which gives the same bits on every platform |
| `snafu` and its macro | error types | written out in [`src/errors.rs`](../src/errors.rs) |
| `serde`, `serde_derive` | serialisation, by default | `serde_core`, when asked for |
| `web-time` | the clock in a browser | none: see [COMPAT.md](COMPAT.md) |

Releases are published from [`release.yml`](../.github/workflows/release.yml) by trusted publishing: crates.io accepts
them from that workflow alone, without a stored token. An exact pin (`"=0.1.0"`) means that no later version reaches you
before you choose it.
