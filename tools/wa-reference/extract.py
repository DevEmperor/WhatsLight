#!/usr/bin/env python3
"""Reads module names, English labels and colour sets from the files fetch.sh downloaded.

Usage: python3 -I tools/wa-reference/extract.py [folder]

Writes modules.txt, strings_en.json (labels grouped by module) and wds-themes.json
(one entry per colour set, private accounts use WDSLightTheme and WDSDarkTheme).
"""
import bisect
import collections
import json
import pathlib
import re
import sys

MODULE = re.compile(r'__d\("([A-Za-z0-9_.$-]+)"')
LABEL = re.compile(
    r'(?:\b[a-z]\._|fbt\._)\(/\*BTDS\*/"((?:[^"\\]|\\.)*)"|/\*BTDS\*/\s*"((?:[^"\\]|\\.)*)"'
)


def read_scripts(folder):
    modules = set()
    labels = collections.defaultdict(list)
    urls = (folder / "js.txt").read_text(encoding="utf-8").split("\n")
    for number, url in enumerate(filter(None, urls), 1):
        text = (folder / "js" / f"{number}.js").read_text(encoding="utf-8", errors="replace")
        found = [(match.start(), match.group(1)) for match in MODULE.finditer(text)]
        modules.update(name for _, name in found)
        if "en_US" not in url:
            continue
        starts = [start for start, _ in found]
        for match in LABEL.finditer(text):
            index = bisect.bisect(starts, match.start()) - 1
            label = json.loads(f'"{match.group(1) or match.group(2) or ""}"')
            if label:
                labels[found[index][1] if index >= 0 else "?"].append(label)
    return modules, labels


def read_theme_names(folder):
    """Maps the style class of a colour set to its name, for example WDSDarkTheme."""
    for path in (folder / "js").glob("*.js"):
        text = path.read_text(encoding="utf-8", errors="replace")
        start = text.find('__d("WDSThemes"')
        if start < 0:
            continue
        end = text.find('__d("', start + 5)
        module = text[start:end if end > 0 else None]
        classes = dict(re.findall(r'(\w+)=\{\w+:"(x[a-z0-9]+) ', module))
        return {classes[var]: name for name, var in re.findall(r"\.(WDS\w+)=(\w+)", module) if var in classes}
    return {}


def read_themes(folder):
    names = read_theme_names(folder)
    css = (folder / "all.css").read_text(encoding="utf-8", errors="replace")
    themes = {}
    for selector, body in re.findall(r"([^{}]+)\{([^{}]*)\}", css):
        found = re.search(r"\.(x[a-z0-9]+)", selector)
        name = names.get(found.group(1)) if found else None
        values = dict(re.findall(r"(--WDS-[A-Za-z0-9-]+):([^;]+)", body))
        # The first rule of a set is complete, dark mode media queries repeat the class
        if name and len(values) > 100:
            themes.setdefault(name, values)
    return themes


def main():
    default = pathlib.Path(__file__).resolve().parents[2] / "reference" / "wa-web"
    folder = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else default
    modules, labels = read_scripts(folder)
    themes = read_themes(folder)
    (folder / "modules.txt").write_text("\n".join(sorted(modules)), encoding="utf-8")
    for name, data in (("strings_en.json", labels), ("wds-themes.json", themes)):
        text = json.dumps(data, ensure_ascii=False, indent=0)
        (folder / name).write_text(text, encoding="utf-8")
    count = sum(map(len, labels.values()))
    print(f"{len(modules)} modules, {count} labels in {len(labels)} modules, {len(themes)} colour sets")
    if not (modules and labels and themes):
        sys.exit("Something is missing, WhatsApp Web has probably changed its files")


if __name__ == "__main__":
    main()
