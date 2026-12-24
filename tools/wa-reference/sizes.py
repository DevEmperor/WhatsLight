#!/usr/bin/env python3
"""Prints the plain CSS behind the style names of a WhatsApp Web module.

Usage: python3 -I tools/wa-reference/sizes.py 'WAWeb(ChatCell|DrawerHeader)\\.react'

WhatsApp Web ships atomic CSS: a module only names classes such as "x1n2onr6".
This resolves them, so sizes and colours can be read without a login.
"""
import glob
import pathlib
import re
import sys

BASE = pathlib.Path(__file__).resolve().parents[2] / "reference" / "wa-web"


def load_rules():
    css = (BASE / "all.css").read_text(encoding="utf-8", errors="replace")
    rules = {}
    for selector, body in re.findall(r"([^{}]+)\{([^{}]*)\}", css):
        if "--" in body and len(body) > 400:
            continue  # theme blocks, not layout
        rest = re.sub(r"\.x[a-z0-9]+|:not\(#\\#\)", "", selector).strip(" ,")
        for name in re.findall(r"\.(x[a-z0-9]+)", selector):
            rules.setdefault(name, set()).add((rest[:40], body))
    return rules


def load_variables():
    """Values of the generated names, for example --xkyfeqk is 12px."""
    css = (BASE / "all.css").read_text(encoding="utf-8", errors="replace")
    variables = {}
    for name, value in re.findall(r"(--x[a-z0-9]+):([^;}]+)", css):
        variables.setdefault(name, value)
    return variables


def main():
    wanted = re.compile(sys.argv[1])
    variables = load_variables()
    rules = {
        name: {(rest, re.sub(r"var\((--x[a-z0-9]+)\)", lambda m: variables.get(m.group(1), m.group(0)), body))
               for rest, body in found}
        for name, found in load_rules().items()
    }
    seen = set()
    for path in sorted(glob.glob(str(BASE / "js" / "*.js"))):
        text = pathlib.Path(path).read_text(encoding="utf-8", errors="replace")
        modules = list(re.finditer(r'__d\("([A-Za-z0-9_.$-]+)"', text))
        for i, module in enumerate(modules):
            name = module.group(1)
            if name in seen or not wanted.fullmatch(name):
                continue
            seen.add(name)
            end = modules[i + 1].start() if i + 1 < len(modules) else None
            print(f"### {name}")
            body = text[module.start():end]
            styles = r'([A-Za-z0-9_]+):\{((?:[A-Za-z0-9_$]+:(?:"[^"]*"|null|!0),?)+)\}'
            for style in re.finditer(styles, body):
                out = []
                for _, value in re.findall(r'([A-Za-z0-9_$]+):"([^"]*)"', style.group(2)):
                    for cls in value.split():
                        for rest, rule in sorted(rules.get(cls, ())):
                            out.append(f"{rest} {rule}".strip())
                if out:
                    print(f"  {style.group(1)}: {'; '.join(dict.fromkeys(out))}")


if __name__ == "__main__":
    main()
