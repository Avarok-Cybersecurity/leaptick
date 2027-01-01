#!/usr/bin/env bash
# Builds and tests real projects that use hifitime, with that one dependency line pointed at leaptick
# and nothing else changed. Their tests run first with hifitime and then with leaptick, and every
# test has to end the same way. Each project is fetched at a pinned commit into the work directory
# and is never committed here.
#
# Usage: compat/run-dependents.sh <work-dir> [name ...]     (default: every project)
set -euo pipefail

work=${1:?usage: run-dependents.sh <work-dir> [name ...]}
shift
root=$(cd "$(dirname "$0")/.." && pwd)

# name | repository | commit | directory of its manifest | cargo arguments
projects='mwalib|https://github.com/MWATelescope/mwalib|a182f67c0a3f5e6738a55724a286138f04d5c372|.|test --lib
ccsds|https://github.com/bmflynn/ccsds-rs|101e38037cc519dd5a8f2ec02f6d892775b6e366|ccsds-lib|test --lib
cggtts|https://github.com/nav-solutions/cggtts|4e450182725f200bce4fe8fe32c4276a6fe6f898|.|test --lib --features scheduler,tracker
sp3|https://github.com/nav-solutions/sp3|5851df85e2bc0b52898fa61a1dddc9e79f76d57c|.|test --lib
ionex|https://github.com/nav-solutions/ionex|203c1239ff766ac3a680a3913c3c0a98653b7e0a|.|test --lib --features qc,log
marlu|https://github.com/MWATelescope/marlu|289b73fb433bb1b50be05b9613fe6b23ab0c8355|.|test --lib --no-default-features --features serde,approx
anise|https://github.com/nyx-space/anise|3ca637eb84103755cac671ea44c38845a04694a0|anise|test --lib -- --skip metaload'

wanted() { [ "$#" -eq 1 ] && return 0; local n=$1; shift; printf '%s\n' "$@" | grep -qx "$n"; }

# outcomes <dir> <file> <cargo arguments...>: one sorted `test NAME ... RESULT` line per test.
outcomes() {
  local dir=$1 file=$2
  shift 2
  (cd "$dir" && cargo "$@" 2>&1) | tee "$file.log" | grep -E '^(error|test result)' || true
  { grep -oE '^test [^ ]+ (- .* )?\.\.\. (ok|FAILED|ignored)' "$file.log" || true; } | sort > "$file"
  grep -q '^test result:' "$file.log" || { echo "::error::the tests did not run; see above" >&2; exit 1; }
}

mkdir -p "$work"
work=$(cd "$work" && pwd)
ran=0
while IFS='|' read -r name repo commit manifest args; do
  wanted "$name" "$@" || continue
  top="$work/$name"
  if [ ! -d "$top/.git" ]; then
    git init -q "$top"
    git -C "$top" remote add origin "$repo"
  fi
  git -C "$top" fetch -q --depth 1 origin "$commit"
  git -C "$top" checkout -q --force "$commit"
  git -C "$top" submodule update -q --init --depth 1
  dir="$top/$manifest"
  read -ra cargo_args <<<"$args"
  echo "$name with hifitime"
  outcomes "$dir" "$work/$name.hifitime" "${cargo_args[@]}"
  LEAPTICK_PATH="$root" python3 -I "$root/compat/swap-dependency.py" "$top"
  git -C "$top" --no-pager diff --stat
  echo "$name with leaptick"
  outcomes "$dir" "$work/$name.leaptick" "${cargo_args[@]}"
  diff "$work/$name.hifitime" "$work/$name.leaptick" || { echo "::error::$name: tests differ" >&2; exit 1; }
  (cd "$dir" && cargo tree -i leaptick >/dev/null) || { echo "::error::$name does not build leaptick" >&2; exit 1; }
  echo "$name: the same $(wc -l < "$work/$name.leaptick" | tr -d ' ') tests end the same way," \
    "$(grep -c ' ok$' "$work/$name.leaptick" || true) pass"
  ran=$((ran + 1))
done <<<"$projects"
[ "$ran" -gt 0 ] || { echo "no project matched" >&2; exit 1; }
echo "$ran dependent project(s) work the same"
