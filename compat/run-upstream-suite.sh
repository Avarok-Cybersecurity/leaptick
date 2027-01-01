#!/usr/bin/env bash
# Runs the test files of hifitime 4.3.3, unmodified, against leaptick.
#
# Only the tests are fetched, at a pinned commit, into the work directory; the library's own source
# is not. The tests are never committed here and are not meant to be read: only their names and
# results are printed. The one file left out is that of the `ut1` feature, because it downloads a
# table through a function that leaptick does not have. The rest is built in a scratch package named
# `hifitime` that re-exports leaptick.
#
# Usage: compat/run-upstream-suite.sh <work-dir>
set -euo pipefail

COMMIT=2009fea59c1f35d5d14d3af3b022886674d6cec8

work=${1:?usage: run-upstream-suite.sh <work-dir>}
root=$(cd "$(dirname "$0")/.." && pwd)
mkdir -p "$work"
work=$(cd "$work" && pwd)
source="$work/tests-source"

[ -d "$source/.git" ] || git init -q "$source"
git -C "$source" config remote.origin.url https://github.com/nyx-space/hifitime
git -C "$source" sparse-checkout set --no-cone '/tests/' '/data/'
git -C "$source" fetch -q --depth 1 --filter=blob:none origin "$COMMIT"
git -C "$source" checkout -q --force "$COMMIT"

shim=$work/shim
mkdir -p "$shim/src"
rm -rf "$shim/tests" "$shim/data"
cp -R "$source/tests" "$shim/tests"
[ ! -d "$source/data" ] || cp -R "$source/data" "$shim/data"
printf 'pub use leaptick::*;\n' > "$shim/src/lib.rs"
cat > "$shim/Cargo.toml" <<TOML
[package]
name = "hifitime"
version = "4.3.3"
edition = "2021"
publish = false

[features]
default = ["std"]
std = ["leaptick/std", "leaptick/serde"]
ut1 = ["leaptick/ut1"]

[dependencies]
leaptick = { path = "$root" }

[dev-dependencies]
serde = { version = "1", features = ["derive"] }
serde_derive = "1"
serde_json = "1"
sofars = "0.6.1"
web-time = "1"

[workspace]
TOML

cd "$shim"
set +e
cargo test --no-fail-fast --tests >"$work/output.txt" 2>&1 </dev/null
set -e
# Of a failure, the messages only: no line of a test is shown.
grep -E '^(test |test result|error(\[|:))' "$work/output.txt"
grep -q '^test result' "$work/output.txt"
! grep -qE '^(error|test .*FAILED)' "$work/output.txt"
