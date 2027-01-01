"""Point every `hifitime` line in the manifests under a directory at leaptick, keeping other keys.

A dependent that serialises epochs gets hifitime's serde support without asking, because it is part
of `std` there. leaptick's has to be asked for, so the feature `serde` is added to each line.
"""
import os
import pathlib
import re
import sys

source = f'package = "leaptick", path = "{os.environ["LEAPTICK_PATH"]}"'


def table(body):
    """The keys of an inline table without its version and features, and the list of features."""
    found = re.search(r"features\s*=\s*\[([^\]]*)\]", body)
    features = re.findall(r'"([^"]+)"', found.group(1)) if found else []
    rest = re.sub(r'(version|features)\s*=\s*("[^"]*"|\[[^\]]*\])\s*,?\s*', "", body)
    return rest.strip(" ,"), features


def swap(match):
    name, value = match.group(1), match.group(2)
    rest, features = table(value[1:-1]) if value.startswith("{") else ("", [])
    names = ", ".join(f'"{feature}"' for feature in dict.fromkeys([*features, "serde"]))
    keys = ", ".join(part for part in (source, rest, f"features = [{names}]") if part)
    return f"{name}{{ {keys} }}"


changed = 0
for manifest in pathlib.Path(sys.argv[1]).rglob("Cargo.toml"):
    if "target" in manifest.parts:
        continue
    text = manifest.read_text(encoding="utf-8")
    text, count = re.subn(r'(?m)^(hifitime\s*=\s*)("[^"]*"|\{(?![^}]*workspace\s*=)[^}]*\})', swap, text)
    if count:
        manifest.write_text(text, encoding="utf-8")
        changed += count
if changed == 0:
    sys.exit("no hifitime line was found")
print(f"{changed} line(s) changed")
