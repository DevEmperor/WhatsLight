#!/usr/bin/env python3
"""Prints the license texts of every Rust library in WhatsLight, equal texts only once.

Usage: tools/licenses.py > licenses.txt
"""
import collections
import json
import pathlib
import subprocess

root = pathlib.Path(__file__).resolve().parent.parent
command = ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", "x86_64-unknown-linux-gnu"]
data = json.loads(subprocess.run(command, cwd=root, check=True, capture_output=True, text=True).stdout)
used = {node["id"] for node in data["resolve"]["nodes"]}
own = set(data["workspace_members"])

texts = collections.defaultdict(list)
without = []
for package in data["packages"]:
    if package["id"] not in used or package["id"] in own:
        continue
    folder = pathlib.Path(package["manifest_path"]).parent
    name = f"{package['name']} {package['version']}"
    # A library in a larger repository often keeps the text at the top of it
    places = [folder, folder.parent, folder.parent.parent] if ".cargo/git" in str(folder) else [folder]
    for place in places:
        files = sorted(file for file in place.iterdir()
                       if file.is_file() and file.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "UNLICENSE", "THIRD-PARTY")))
        if files:
            break
    if not files:
        without.append(f"{name}: {package['license']}")
    for file in files:
        texts[file.read_text(errors="replace").strip()].append(name)

for text, names in sorted(texts.items(), key=lambda item: item[1]):
    print("=" * 100, ", ".join(names), "=" * 100, "", text, "", sep="\n")
print("=" * 100, "Without a text of their own, by the license they name:", "", *sorted(without), sep="\n")
