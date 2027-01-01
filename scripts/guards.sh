#!/usr/bin/env bash
# CI guards: every tracked source file is at most 250 lines, the crate forbids unsafe code, and every
# shown dependency line pins this version exactly.
set -euo pipefail
limit=250
offenders=0
while IFS= read -r file; do
  lines=$(wc -l < "$file" | tr -d '[:space:]')
  if [ "$lines" -gt "$limit" ]; then
    echo "::error file=${file}::${file} has ${lines} lines (limit ${limit})"
    offenders=$((offenders + 1))
  fi
done < <(git ls-files '*.rs' '*.js' '*.mjs' '*.sh' '*.py' '*.yml' '*.md' ':!:CHANGELOG.md')
for lib in src/lib.rs bench/src/main.rs; do
  grep -q '^#!\[forbid(unsafe_code)\]' "$lib" || { echo "::error file=${lib}::missing #![forbid(unsafe_code)]"; offenders=$((offenders + 1)); }
done
if git grep -n -E '\bunsafe\b' -- 'src/*.rs' | grep -v 'forbid(unsafe_code)\|unsafe_code = "forbid"'; then
  echo "::error::the word unsafe appears in crate sources"; offenders=$((offenders + 1))
fi
# Whoever copies a line from our texts gets an exact pin of this version.
version=$(awk -F'"' '/^version *=/{print $2; exit}' Cargo.toml)
pins=$(git grep -n -E '(package = "leaptick", |leaptick = \{ )version = ' -- README.md llms.txt refresh.toml src/lib.rs 'docs/*.md')
[ "$(wc -l <<<"$pins")" -ge 5 ] || { echo "::error::the pins are no longer where this check looks"; offenders=$((offenders + 1)); }
if grep -v -F "\"=${version}" <<<"$pins" | grep -v -F "\\\"=${version}"; then
  echo "::error::a pin above is not \"=${version}\""; offenders=$((offenders + 1))
fi
[ "$offenders" -eq 0 ] || { echo "${offenders} guard failure(s)"; exit 1; }
echo "guards: all clear"
