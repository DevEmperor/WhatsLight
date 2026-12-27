#!/usr/bin/env python3
"""Looks for links to pages, headings and pictures that do not exist, in docs/wiki, the README and the files next to it."""

import glob
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WIKI = ROOT + "/docs/wiki/"
problems = []


def headings(path):
    """As GitHub makes anchors out of them."""
    with open(path) as file:
        text = re.sub(r"^```.*?^```", "", file.read(), flags=re.M | re.S)
    return {re.sub(r"[^\w\- ]", "", line.lower()).strip().replace(" ", "-") for line in re.findall(r"^#+ (.*)$", text, re.M)}


def targets(path):
    with open(path) as file:
        text = re.sub(r"^```.*?^```", "", file.read(), flags=re.M | re.S)
    return re.findall(r"\]\(([^)\s]+)\)", text) + re.findall(r'(?:src|srcset|href)="([^"]+)"', text)


def look(path, wiki):
    for target in targets(path):
        page, _, anchor = target.partition("#")
        prefix = "https://github.com/DevEmperor/WhatsLight/"
        if page.startswith(prefix + "wiki"):
            file = WIKI + (page[len(prefix + "wiki/"):] or "Home") + ".md"
        elif page.startswith(prefix + "blob/main/"):
            file = ROOT + "/" + page[len(prefix + "blob/main/"):]
        elif re.match(r"\w+:", page):
            continue
        elif wiki and page.startswith("pictures/"):
            file = ROOT + "/docs/" + page
        elif wiki:
            file = WIKI + page + ".md" if page else path
        else:
            file = os.path.join(os.path.dirname(path), page) if page else path
        if not os.path.exists(file):
            problems.append(f"{os.path.relpath(path, ROOT)}: there is no {target}")
        elif anchor and file.endswith(".md") and anchor not in headings(file):
            problems.append(f"{os.path.relpath(path, ROOT)}: no heading for {target}")


pages = sorted(glob.glob(WIKI + "*.md"))
for page in pages:
    look(page, True)
others = [ROOT + "/" + name for name in ("README.md", "CHANGELOG.md", "PRIVACY_POLICY.md", "THIRD-PARTY.md")] + glob.glob(ROOT + "/docs/*.md") + glob.glob(ROOT + "/.github/*.md")
for page in others:
    look(page, False)
with open(WIKI + "_Sidebar.md") as sidebar:
    listed = sidebar.read()
problems += [f"_Sidebar.md does not have {name}" for name in (os.path.basename(page)[:-3] for page in pages) if not name.startswith("_") and f"]({name})" not in listed]
used = {os.path.basename(target) for page in pages + others for target in targets(page)}
print("Not used:", *sorted(set(os.listdir(ROOT + "/docs/pictures")) - used))
print(*problems, sep="\n")
print(f"{len(pages)} pages, {len(problems)} problems")
sys.exit(bool(problems))
